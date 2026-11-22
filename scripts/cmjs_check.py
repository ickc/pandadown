#!/usr/bin/env python3
"""pandadown (`-f commonmark`) against commonmark.js, CommonMark's reference
implementation, on random documents: where the spec decides, it is the
oracle, not pandoc (DESIGN.md, "Deliberate deviations from pandoc"). Their
trees are compared in a common form (what pandoc's AST cannot tell apart
is left out: spaces around line endings, how text is split, a tight
list's paragraphs). pandoc is asked only about the documents that differ,
to say whose reading pandadown has.

    npm install --prefix target/cmjs commonmark@0.31.2     # once
    pixi run python scripts/cmjs_check.py [-n 20000] [--seed 1]
    pixi run python scripts/cmjs_check.py --minimize target/cmjs_check/*.md

Differences go to target/cmjs_check/ (the smallest first). Two are
commonmark.js's own and no finding: of two definitions of a label, the
later wins if a setext underline follows it; a tab after a definition's
destination.
"""
import argparse
import json
import os
import random
import re
import subprocess
import sys
import unicodedata
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parent.parent
PANDOC = "pandoc"
CANON = ROOT / "scripts" / "cmjs_canon.js"
# (where `npm install --prefix target/cmjs` puts the package)
NODE_ENV = {**os.environ, "NODE_PATH": str(ROOT / "target" / "cmjs" / "node_modules")}
ALPHABET = "*_`[]()!<>#-+.:|{}~^$\"'\\&=@/ \n\n\n\t ab1é"
# closer to CommonMark's own syntax, so that more documents mean something
CORE = "*_`[]()!<>#-+.\\&\"'= \n\n\n  ab1:/"


def corpus():
    out = []
    for p in sorted((ROOT / "tests" / "expected").glob("*.json")):
        if not (p.name.startswith("spec.") or p.name.startswith("regression.")):
            continue
        for c in json.loads(p.read_text())["cases"]:
            out.append(c["markdown"])
    return sorted(set(out))


def random_doc(rng, inputs):
    kind = rng.random()
    if kind < 0.3:
        return "".join(rng.choice(inputs) for _ in range(rng.randint(2, 3)))
    if kind < 0.6:
        lines = [l for s in rng.sample(inputs, 4) for l in s.split("\n")]
        rng.shuffle(lines)
        return "\n".join(lines[: rng.randint(1, 10)]) + "\n"
    if kind < 0.8:
        return "".join(rng.choice(CORE) for _ in range(rng.randint(1, 40))) + "\n"
    return "".join(rng.choice(ALPHABET) for _ in range(rng.randint(1, 50))) + "\n"


def nfc(s):
    return unicodedata.normalize("NFC", s)


def text_norm(s):
    return re.sub(r"[ \t]+", " ", nfc(s))


def merge(xs, top=False):
    """Adjacent text joined, empty text dropped; spaces around breaks
    dropped, a soft break beside a hard one dropped, a line ending in text
    (an entity's) a soft break: what pandoc's AST cannot tell apart."""
    flat = []
    for x in xs:
        if x[0] == "text":
            parts = re.split(r"\n+", x[1])
            for k, part in enumerate(parts):
                if k:
                    flat.append(["soft"])
                flat.append(["text", part])
        else:
            flat.append(x)
    out = []
    for x in flat:
        if x[0] == "text" and out and out[-1][0] == "text":
            out[-1] = ["text", out[-1][1] + x[1]]
        else:
            out.append(x)
    for x in out:
        if x[0] == "text":
            x[1] = text_norm(x[1])
    brk = ("soft", "hard")
    for k, x in enumerate(out):
        if x[0] != "text":
            continue
        if k + 1 < len(out) and out[k + 1][0] in brk or (top and k + 1 == len(out)):
            x[1] = x[1].rstrip(" ")
        if k > 0 and out[k - 1][0] in brk or (top and k == 0):
            x[1] = x[1].lstrip(" ")
    out = [x for x in out if not (x[0] == "text" and x[1] == "")]
    res = []
    for x in out:
        if x[0] in brk and res and res[-1][0] in brk:
            if x[0] == "hard":
                res[-1] = ["hard"]
            continue
        if x[0] == "text" and res and res[-1][0] == "text":
            res[-1] = ["text", res[-1][1] + x[1]]
            continue
        # (pandoc's Builder: Emph next to Emph is one Emph)
        if x[0] in ("emph", "strong") and res and res[-1][0] == x[0]:
            res[-1] = [x[0], merge(res[-1][1] + x[1])]
            continue
        res.append(x)
    return res


def url(s):
    return nfc(unquote(s, errors="replace"))


def canon_inlines_cm(xs, top=False):
    out = []
    for x in xs:
        t = x[0]
        if t in ("emph", "strong"):
            out.append([t, canon_inlines_cm(x[1])])
        elif t in ("link", "image"):
            out.append([t, url(x[1]), nfc(x[2]), canon_inlines_cm(x[3])])
        elif t in ("code", "html"):
            out.append([t, nfc(x[1])])
        else:
            out.append(list(x))
    return merge(out, top)


def canon_blocks_cm(bs):
    out = []
    for b in bs:
        t = b[0]
        if t in ("para", "plain"):
            if b[1]:
                out.append([t, canon_inlines_cm(b[1], True)])
        elif t == "heading":
            out.append([t, b[1], canon_inlines_cm(b[2], True)])
        elif t == "quote":
            out.append([t, canon_blocks_cm(b[1])])
        elif t == "code":
            out.append([t, nfc(b[1]), nfc(b[2]).rstrip("\n")])
        elif t == "html":
            out.append([t, nfc(b[1]).rstrip("\n")])
        elif t == "bullets":
            out.append([t, [canon_blocks_cm(i) for i in b[1]]])
        elif t == "ordered":
            out.append([t, b[1], b[2], [canon_blocks_cm(i) for i in b[3]]])
        else:
            out.append(list(b))
    return out


def canon_inlines_pd(xs, top=False):
    out = []
    for x in xs:
        t, c = x["t"], x.get("c")
        if t == "Str":
            out.append(["text", c])
        elif t == "Space":
            out.append(["text", " "])
        elif t == "SoftBreak":
            out.append(["soft"])
        elif t == "LineBreak":
            out.append(["hard"])
        elif t == "Code":
            out.append(["code", nfc(c[1])])
        elif t == "RawInline":
            out.append(["html", nfc(c[1])])
        elif t == "Emph":
            out.append(["emph", canon_inlines_pd(c)])
        elif t == "Strong":
            out.append(["strong", canon_inlines_pd(c)])
        elif t in ("Link", "Image"):
            out.append([t.lower(), url(c[2][0]), nfc(c[2][1]), canon_inlines_pd(c[1])])
        else:
            out.append(["?" + t])
    return merge(out, top)


def canon_blocks_pd(bs):
    out = []
    for b in bs:
        t, c = b["t"], b.get("c")
        if t == "Para":
            out.append(["para", canon_inlines_pd(c, True)])
        elif t == "Plain":
            out.append(["plain", canon_inlines_pd(c, True)])
        elif t == "Header":
            out.append(["heading", c[0], canon_inlines_pd(c[2], True)])
        elif t == "BlockQuote":
            out.append(["quote", canon_blocks_pd(c)])
        elif t == "HorizontalRule":
            out.append(["hr"])
        elif t == "CodeBlock":
            classes = c[0][1]
            out.append(["code", nfc(classes[0]) if classes else "", nfc(c[1]).rstrip("\n")])
        elif t == "RawBlock":
            out.append(["html", nfc(c[1]).rstrip("\n")])
        elif t == "BulletList":
            out.append(["bullets", [canon_blocks_pd(i) for i in c]])
        elif t == "OrderedList":
            delim = ")" if c[0][2]["t"] == "OneParen" else "."
            out.append(["ordered", c[0][0], delim, [canon_blocks_pd(i) for i in c[1]]])
        else:
            out.append(["?" + t])
    return out


def run(cmd, text):
    try:
        p = subprocess.run(cmd, input=text.encode(), capture_output=True, timeout=30)
    except subprocess.TimeoutExpired:
        return None
    return p.stdout.decode() if p.returncode == 0 else None


def canon_pair(text, pandadown):
    cm = subprocess.run(["node", str(CANON)], input=json.dumps([text]).encode(), capture_output=True, check=True, env=NODE_ENV)
    ref = canon_blocks_cm(json.loads(cm.stdout)[0])
    got = run([pandadown, "-f", "commonmark", "--preserve-tabs", "-t", "json"], text)
    mine = canon_blocks_pd(json.loads(got)["blocks"]) if got else None
    return mine, ref


def ddmin(units, test):
    n = 2
    while len(units) >= 2:
        chunk = max(1, len(units) // n)
        reduced = False
        for i in range(0, len(units), chunk):
            cand = units[:i] + units[i + chunk:]
            if cand and test(cand):
                units = cand
                n = max(n - 1, 2)
                reduced = True
                break
        if not reduced:
            if chunk == 1:
                break
            n = min(n * 2, len(units))
    return units


def minimize(path, pandadown):
    text = Path(path).read_text()

    def t(u):
        s = "".join(u)
        mine, ref = canon_pair(s, pandadown)
        return mine != ref

    if not t(text):
        print(f"{path}: no difference")
        return
    lines = ddmin(text.splitlines(keepends=True), t)
    chars = ddmin(list("".join(lines)), t)
    chars = ddmin(chars, t)
    text = "".join(chars)
    mine, ref = canon_pair(text, pandadown)
    pd = run([PANDOC, "-f", "commonmark", "--preserve-tabs", "-t", "json"], text)
    pdc = canon_blocks_pd(json.loads(pd)["blocks"]) if pd else None
    who = "as pandoc" if pdc == mine else ("pandoc as cm.js" if pdc == ref else "all differ")
    print(f"{path}: {text!r}  [{who}]")
    print("  pandadown:", json.dumps(mine, ensure_ascii=False))
    print("  cm.js  :", json.dumps(ref, ensure_ascii=False))
    if who == "all differ":
        print("  pandoc :", json.dumps(pdc, ensure_ascii=False))


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("-n", type=int, default=20000)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--pandadown", default=str(ROOT / "target" / "release" / "pandadown"))
    ap.add_argument("--out", default=str(ROOT / "target" / "cmjs_check"))
    ap.add_argument("--minimize", action="store_true")
    ap.add_argument("files", nargs="*")
    a = ap.parse_args()
    if a.minimize:
        for f in a.files:
            minimize(f, a.pandadown)
        return
    if a.files:
        docs = [Path(f).read_text() for f in a.files]
    else:
        rng = random.Random(a.seed)
        inputs = corpus()
        docs = [random_doc(rng, inputs) for _ in range(a.n)]
    # (lone surrogates cannot be; NUL is replaced by both)
    cm = subprocess.run(
        ["node", str(CANON)],
        input=json.dumps(docs).encode(),
        capture_output=True,
        check=True,
        env=NODE_ENV,
    )
    cm = json.loads(cm.stdout)

    def one(i):
        got = run([a.pandadown, "-f", "commonmark", "--preserve-tabs", "-t", "json"], docs[i])
        if got is None:
            return (i, "<pandadown failed>", None)
        mine = canon_blocks_pd(json.loads(got)["blocks"])
        ref = canon_blocks_cm(cm[i])
        if mine != ref:
            return (i, mine, ref)
        return None

    with ThreadPoolExecutor(max_workers=8) as pool:
        bad = [r for r in pool.map(one, range(len(docs))) if r]
    out = Path(a.out)
    out.mkdir(parents=True, exist_ok=True)
    for f in out.glob("*"):
        f.unlink()
    bad.sort(key=lambda r: len(docs[r[0]]))
    with_pandoc = 0
    for k, (i, mine, ref) in enumerate(bad):
        pd = run([PANDOC, "-f", "commonmark", "--preserve-tabs", "-t", "json"], docs[i])
        pdc = canon_blocks_pd(json.loads(pd)["blocks"]) if pd else None
        who = "as-pandoc" if pdc == mine else ("pandoc-as-cmjs" if pdc == ref else "all-differ")
        with_pandoc += who == "as-pandoc"
        (out / f"{k:04}.{who}.md").write_text(docs[i])
        (out / f"{k:04}.{who}.json").write_text(
            json.dumps({"pandadown": mine, "commonmark.js": ref, "pandoc": pdc}, ensure_ascii=False, indent=1)
        )
    print(f"{len(bad)} of {len(docs)} differ from commonmark.js ({with_pandoc} as pandoc); see {out}")


if __name__ == "__main__":
    main()

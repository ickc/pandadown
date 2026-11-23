#!/usr/bin/env python3
"""The source spans (`source_spans`) against pandoc's sourcepos: each
element that pandoc's `+sourcepos` gives a `data-pos` (the inlines it
wraps in a `Span`, those with attributes of their own, the blocks it wraps
in a `Div`, list items), compared with the span of its kind, in order
(DESIGN.md, "Source positions").

    pixi run python scripts/check_spans.py [-n 4000] [--seed 1] [--show KIND]

The inputs are the test inputs (tests/expected) in their formats, then
random documents as scripts/difftest.py makes them, in commonmark,
commonmark_x and gfm (pfm has no oracle). Left out: the documents whose AST
differs from pandoc's on purpose (difftest.known_deviation), and those with
a carriage return (which the pandoc command drops). Inlines are compared
by their first and last character, blocks by where they begin and the
line they end on. Each difference is put in a kind (KINDS, each explained
in DESIGN.md); a difference of no known kind fails, and its documents go
to target/spans/.
"""

from __future__ import annotations

import argparse
import json
import random
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from difftest import FORMATS, corpus, known_deviation, random_doc  # noqa: E402

SPANS = ROOT / "target" / "release" / "examples" / "spans"

# our kinds as pandoc's elements
OURS = {
    "emphasis": "Emph",
    "strong": "Strong",
    "strikeout": "Strikeout",
    "superscript": "Superscript",
    "subscript": "Subscript",
    "code": "Code",
    "link": "Link",
    "autolink": "Link",
    "wikilink": "Link",
    "image": "Image",
    "inline_math": "Math",
    "display_math": "Math",
    "raw_html": "Raw",
    "raw_inline": "Raw",
    "html_comment": "Raw",
    "emoji": "Span",
    "span": "Span",
    "footnote_reference": "Note",
    "code_block": "CodeBlock",
    "raw_block": "Raw",
    "html_block": "Raw",
    "block_quote": "BlockQuote",
    "thematic_break": "HorizontalRule",
    "table": "Table",
    "div": "Div",
}
COMPARED = set(OURS.values()) | {"Header", "RawBlock", "RawInline"}
BLOCKS = {"Header", "CodeBlock", "RawBlock", "BlockQuote", "HorizontalRule", "Table", "Div"}
ALERTS = {"note", "tip", "important", "warning", "caution"}
KNOWN = {
    "next-line",
    "to-end",
    "setext",
    "table-header",
    "attributes",
    "quote-marker",
    "tab",
    "closer-run",
    "html-indent",
}


def pos_of(attr) -> str | None:
    return dict(map(tuple, attr[2])).get("data-pos") if attr else None


def parse_pos(pos: str) -> tuple[int, int, int, int]:
    """`19:1-20:1;20:3-21:1`: the first range's start, the last's end."""
    ranges = [r.split("-") for r in pos.split(";")]
    (l1, c1), (l2, c2) = (map(int, ranges[0][0].split(":")), map(int, ranges[-1][1].split(":")))
    return l1, c1, l2, c2


def pandoc_elements(text: str, fmt: str) -> list[tuple[str, tuple[int, int, int, int]]] | None:
    """Each element pandoc's sourcepos places, in document order, outside
    notes (a note's text is at its reference); None if pandoc refuses."""
    p = subprocess.run(["pandoc", "-f", fmt + "+sourcepos", "-t", "json"], input=text.encode(), capture_output=True, timeout=60)
    if p.returncode != 0:
        return None
    out: list[tuple[str, tuple[int, int, int, int]]] = []

    def wrapper(attr) -> bool:
        return ["wrapper", "1"] in attr[2]

    def put(t: str, attr) -> None:
        pos = pos_of(attr)
        if pos and t in COMPARED:
            # (raw HTML, inline or a block, is one kind of ours: in order)
            out.append(("Raw" if t.startswith("Raw") else t, parse_pos(pos), t))

    # (these have attributes, and their position, of their own)
    own = ("Code", "Link", "Image", "Span", "Div", "CodeBlock", "Table", "Header")

    def walk(v) -> None:
        if isinstance(v, list):
            for x in v:
                walk(x)
            return
        if not isinstance(v, dict):
            return
        t, c = v.get("t"), v.get("c")
        if t is None:  # a citation's prefix and suffix
            for x in v.values():
                walk(x)
            return
        if t == "Note":
            return
        if t in ("Span", "Div") and wrapper(c[0]):
            # sourcepos's wrapper: the position of what it holds
            if len(c[1]) == 1 and isinstance(c[1][0], dict):
                inner = c[1][0]
                it = inner.get("t")
                if it == "Note":
                    put("Note", c[0])
                    return
                if it not in own:
                    put(it, c[0])
            walk(c[1])
            return
        alert = t == "Div" and set(c[0][1]) & ALERTS and c[1] and c[1][0].get("t") == "Div"
        if alert and c[1][0]["c"][0][1] == ["title"]:
            put("BlockQuote", c[0])  # an alert: a div of a title and the text
        elif t in ("Code", "Link", "Image", "Span", "Div", "CodeBlock", "Table"):
            put(t, c[0])
        elif t == "Header":
            put(t, c[1])
        if t == "Figure":  # its caption is its image's text again
            return walk(c[2])
        walk(c)

    walk(json.loads(p.stdout)["blocks"])
    return out


def line_cols(text: str) -> list[tuple[int, int]]:
    """Each byte offset's line and column (from 1), as pandoc counts them:
    characters, with tabs to stops of 4."""
    out = []
    line, col = 1, 1
    for ch in text:
        for _ in range(len(ch.encode())):
            out.append((line, col))
        if ch == "\n":
            line, col = line + 1, 1
        elif ch == "\t":
            col += 4 - (col - 1) % 4
        else:
            col += 1
    out.append((line, col))
    return out


def our_elements(text: str, spans: list) -> list[tuple[str, tuple[int, int, int, int], int, int]]:
    """Our spans as pandoc's elements, outside footnotes' definitions:
    (type, (line, col, end line, end col), start, end)."""
    lc = line_cols(text)
    out = []
    skip_to = 0
    for start, end, kind in spans:
        if start < skip_to:
            continue
        if kind == "footnote_definition":
            skip_to = end
            continue
        t = "Header" if kind[len("heading") :].isdigit() else OURS.get(kind)
        if t:
            out.append((t, (*lc[start], *lc[end]), start, end))
    return out


def col_text(line: str, a: int, b: int) -> str:
    """The text of a line from column `a` to column `b` (tabs to stops of
    4; the lines the tests compare have them only at their starts)."""
    out, col = [], 1
    for ch in line:
        w = 4 - (col - 1) % 4 if ch == "\t" else 1
        if a <= col < b:
            out.append(ch)
        col += w
    return "".join(out)


def tab_at(line: str, c: int) -> bool:
    """Is the character at column `c` a tab?"""
    col = 1
    for ch in line:
        if col == c:
            return ch == "\t"
        col += 4 - (col - 1) % 4 if ch == "\t" else 1
    return False


def kind(text: str, t: str, ours, theirs, start: int, end: int) -> str | None:
    """The kind of a difference (DESIGN.md, "Source positions"), else
    "other"."""
    lines = text.split("\n")
    ol, oc, oel, oec = ours
    tl, tc, tel, tec = theirs
    if t in BLOCKS:
        tel = tel - 1 if tec == 1 and tel > tl else tel
    line = lines[ol - 1]
    # a position inside a tab's spaces: ours is the tab's (an offset of
    # the input is never inside a character)
    if (ol, oel) == (tl, tel) and tab_at(line, oc) and oc < tc < oc + 4 and (t in BLOCKS or oec == tec):
        return "tab"
    if t not in BLOCKS:
        if (ol, oc, oel, oec) == (tl, tc, tel, tec):
            return None
        # emphasis whose closing run another match inside it shares:
        # pandoc's ends inside the run, ours after it
        closing = col_text(lines[oel - 1], tec, oec)
        if (ol, oc, oel) == (tl, tc, tel) and tec < oec and closing and set(closing) <= set("*_~^="):
            return "closer-run"
        return "other"
    # a block: where it begins, and its last line (an end at column 1 is
    # the line ending before)
    if (ol, oc, oel) == (tl, tc, tel):
        return None
    after = next((i + 1 for i in range(oel, len(lines)) if lines[i].strip(" \t")), None)
    blank = lambda a, b: all(not l.strip(" \t") for l in lines[a:b])  # noqa: E731
    if (ol, oc) == (tl, tc):
        # its end: the line that ends it, or the end of the text
        if tel > oel and after is not None and tel == after:
            return "next-line"
        if tel > oel and (after is None or blank(oel, tel)):
            return "to-end"
        # a block quote's own `>` on its last lines, which ours keeps
        if t == "BlockQuote" and tel < oel and all(l.strip(" \t>") == "" for l in lines[tel:oel]):
            return "quote-marker"
        return "other"
    if t == "Header" and (tl, tel) == (oel, oel) and ol < oel:
        return "setext"
    if t == "Table" and tl == ol + 1:
        return "table-header"
    # an HTML block's indentation is its text (pandoc's begins with it)
    if t == "RawBlock" and (tl, oel) == (ol, tel) and tc < oc and not col_text(line, tc, oc).strip(" "):
        return "html-indent"
    if tl > ol and all(not l.strip(" \t") or l.strip(" \t").startswith("{") for l in lines[ol - 1 : tl - 1]):
        return "attributes"
    return "other"


def check(job: tuple[str, str], spans: list):
    text, fmt = job
    theirs = pandoc_elements(text, fmt)
    if theirs is None:
        return None
    ours = our_elements(text, spans)
    kinds: list[str] = []
    for t in sorted({x[0] for x in ours} | {x[0] for x in theirs}):
        a = [x for x in ours if x[0] == t]
        b = [x for x in theirs if x[0] == t]
        if len(a) != len(b):
            kinds.append(f"count:{t}")
            continue
        for (_, o, s, e), (_, p, pt) in zip(a, b):
            k = kind(text, pt, o, p, s, e)
            if k:
                kinds.append(k if k != "other" else f"other:{t}")
    return (fmt, text, ours, theirs, kinds) if kinds else None


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("-n", type=int, default=4000)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--show", help="write the documents of this kind too")
    args = ap.parse_args()
    subprocess.run(["cargo", "build", "--release", "-q", "--example", "spans"], cwd=ROOT, check=True)

    jobs: list[tuple[str, str]] = []
    for p in sorted((ROOT / "tests" / "expected").glob("*.json")):
        if p.name.startswith("pfm."):
            continue
        for c in json.loads(p.read_text())["cases"]:
            if "sourcepos" not in c["format"] and not c["format"].startswith("pfm"):
                jobs.append((c["markdown"], c["format"]))
    tests = len(jobs)
    rng = random.Random(args.seed)
    inputs = corpus()
    for _ in range(args.n):
        jobs.append((random_doc(rng, inputs), rng.choice(FORMATS)))
    total = len(jobs)
    jobs = [j for j in jobs if "\r" not in j[0] and not known_deviation(j[0], j[1])]

    feed = "".join(json.dumps([fmt, text]) + "\n" for text, fmt in jobs)
    run = subprocess.run([str(SPANS)], input=feed.encode(), capture_output=True, check=True)
    ours = [json.loads(l) for l in run.stdout.splitlines()]
    with ThreadPoolExecutor(max_workers=16) as pool:
        results = list(pool.map(check, jobs, ours))

    counts: dict[str, int] = {}
    docs: dict[str, int] = {}
    for r in results:
        if r:
            for k in r[4]:
                counts[k] = counts.get(k, 0) + 1
            for k in set(r[4]):
                docs[k] = docs.get(k, 0) + 1
    differ = sum(1 for r in results if r)
    compared = sum(len(our_elements(j[0], o)) for j, o in zip(jobs, ours))
    print(
        f"{total} documents ({tests} test inputs, {args.n} random), {total - len(jobs)} left out;"
        f" of {len(jobs)} with {compared} elements, {differ} differ"
    )
    for k in sorted(counts):
        print(f"  {k}: {counts[k]} elements in {docs[k]} documents")
    out = ROOT / "target" / "spans"
    out.mkdir(parents=True, exist_ok=True)
    for f in out.glob("*"):
        f.unlink()
    bad = sorted((r for r in results if r and (set(r[4]) - KNOWN or args.show in r[4])), key=lambda r: len(r[1]))
    for i, (fmt, text, o, t, kinds) in enumerate(bad):
        (out / f"{i:04}.{fmt}.md").write_text(text)
        (out / f"{i:04}.{fmt}.txt").write_text(
            f"kinds: {kinds}\nours:   {[(x[0], x[1]) for x in o]}\npandoc: {t}\n"
        )
    print(f"unexplained: {len(bad)}; see {out}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()

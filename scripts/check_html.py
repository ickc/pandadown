#!/usr/bin/env python3
"""The HTML writer against pandoc's, on any AST: each document's AST (as
pandoc writes it) goes through both writers, `pandadown -f json -t html` and
`pandoc -f json -t html5 --math-method=mathjax --syntax-highlighting=none
--wrap=preserve`, and the HTML must be the same.

    pixi run python scripts/check_html.py [--random N] [--seed S] [--panir DIR]
        [--filters DIR] [--real DIR...] [--json FILE...] [--show N] [--no-shrink]

The documents:
- `--random N`: random ASTs from panir's fuzzer (`fuzz/gen.py` in the panir
  checkout `--panir`, by default ../panir), each one read and written by
  pandoc first (as panir's fuzz/run.py does), seeds `S/0` to `S/N-1`;
- `--filters DIR`: the filter collection's recorded outputs
  (DIR/*/cases/expected.jsonl, the key "output");
- `--real DIR...`: every .md/.markdown/.txt file under the directories, as
  `pandoc -f markdown -t json` reads it;
- `--json FILE...`: ASTs as they are (pandoc's JSON, e.g. what pandoc made of documents in other formats).

The differences recorded in KNOWN and KNOWN_AST (below; DESIGN.md, "The
HTML writer on any AST") are taken out first; a document then the same is
counted as known. Any other difference is grouped by its kind: the first
token (tag, text or line ending) where the two outputs part, tag and
attribute names only, with the token before it. Each kind's smallest
document is shrunk (elements taken out of the AST's lists, nodes replaced
by nodes inside them, strings made short, while the same kind of
difference stays) and shown with both outputs. Everything goes to
target/check_html/ (report.txt, and each kind's smallest AST, kindNN.json).
`--pandadown` runs another build (before and after a change).

The exit status is 1 if any document differs in a way not recorded.
"""

from __future__ import annotations

import argparse
import collections
import json
import os
import random
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PANDADOWN = ROOT / "target" / "release" / "pandadown"
OUT = ROOT / "target" / "check_html"
HTML_ARGS = ["-t", "html5", "--math-method=mathjax", "--syntax-highlighting=none", "--wrap=preserve"]
REAL_SUFFIXES = {".md", ".markdown", ".txt"}

# The recorded differences (DESIGN.md, "The HTML writer on any AST"): each
# a name, the side it changes ("pandoc" or "pandadown"), a pattern and its
# replacement that make that side's HTML the other's there. A document
# that is the same once they are applied is "known"; one that still
# differs is compared after them, so a known difference hides no other.
DEFINITION = r"\\(?:(?:re|provide)?command|newcommand|(?:g|e|x)?def|let|DeclareMathOperator|(?:re)?newenvironment)"
KNOWN: list[tuple[str, str, re.Pattern, str]] = [
    # raw TeX that is only definitions, given to MathJax (DESIGN.md,
    # "Phase 3", latex_macros): pandoc leaves it out. On its own line (a
    # block, or a paragraph of it alone) and in a line.
    (
        "definitions for MathJax",
        "pandadown",
        re.compile(r'^<span class="math inline">\\\(\s*(?:%[^\n]*\n\s*)*' + DEFINITION + r'[\s\S]*?\\\)</span>\n', re.M),
        "",
    ),
    (
        "definitions for MathJax",
        "pandadown",
        re.compile(r'<span class="math inline">\\\(\s*(?:%[^\n]*\n\s*)*' + DEFINITION + r'[\s\S]*?\\\)</span>'),
        "",
    ),
    # pandoc's empty bullet list has the class task-list (every item of
    # none is a task)
    ("an empty list is no task list", "pandoc", re.compile(r'<ul class="task-list">\n</ul>'), "<ul>\n</ul>"),
    # pandoc writes a second `class` (Upstream issues 22, 23)
    (
        "one class attribute",
        "pandoc",
        re.compile(r'<ol class="incremental"((?: start="[^"]*")?) class="example"'),
        r'<ol class="incremental example"\1',
    ),
    ("one class attribute", "pandoc", re.compile(r'<ul class="incremental" class="task-list"'), '<ul class="incremental task-list"'),
    (
        "one class attribute",
        "pandoc",
        re.compile(r'<span class="smallcaps"((?: id="[^"]*")?) class="([^"]*)"'),
        r'<span class="smallcaps \2"\1',
    ),
    # a column's width past what 64 bits hold, or not finite (only the
    # fuzzer's): pandoc writes all its digits, pandadown a saturated number
    ("absurd column widths", "both", re.compile(r'<col style="width: -?(?:\d{19,}|9223372036854775807|9223372036854775808|0)%" />'), '<col style="width: N%" />'),
]


def nodes_of(x):
    """Every `{"t": ...}` node of a JSON AST."""
    todo = [x]
    while todo:
        y = todo.pop()
        if isinstance(y, dict):
            if "t" in y:
                yield y
            todo.extend(y.values())
        elif isinstance(y, list):
            todo.extend(y)


def section_with_repeated_keys(doc) -> bool:
    """A div that begins with a heading and has a key twice."""
    for n in nodes_of(doc):
        if n["t"] == "Div" and n["c"][1] and n["c"][1][0].get("t") == "Header":
            keys = [k for k, _ in n["c"][0][2]]
            if len(keys) != len(set(keys)):
                return True
    return False


def figure_caption_not_text(doc) -> bool:
    """A figure of one image whose caption is blocks, not one paragraph."""
    for n in nodes_of(doc):
        if n["t"] == "Figure":
            cap, body = n["c"][1][1], n["c"][2]
            one_image = (
                len(body) == 1
                and body[0]["t"] in ("Plain", "Para")
                and [x["t"] for x in body[0]["c"]] == ["Image"]
            )
            if one_image and cap and not (len(cap) == 1 and cap[0]["t"] in ("Plain", "Para")):
                return True
    return False


def link_in_note_in_link(doc) -> bool:
    """A link in a note whose reference is in a link."""
    for n in nodes_of(doc):
        if n["t"] == "Link":
            for m in nodes_of(n["c"][1]):
                if m["t"] == "Note" and any(x["t"] == "Link" for x in nodes_of(m["c"])):
                    return True
    return False


ELEMENT_CLASSES = {"underline", "mark", "dfn", "kbd", "abbr", "smallcaps"}


def class_before_element(doc) -> bool:
    """A span with a class before an element class (pandoc drops it)."""
    for n in nodes_of(doc):
        if n["t"] == "Span":
            cs = n["c"][0][1]
            first = next((i for i, c in enumerate(cs) if c in ELEMENT_CLASSES), 0)
            if any(c not in ELEMENT_CLASSES for c in cs[:first]):
                return True
    return False


def heading_of_nul(doc) -> bool:
    """A heading whose text is one NUL character (pandoc writes nothing)."""
    return any(n["t"] == "Header" and n["c"][2] == [{"t": "Str", "c": "\x00"}] for n in nodes_of(doc))


# Known differences by what the AST holds (a document with one is not
# compared further). Deliberate: a link in a note whose reference is in a
# link is a link (pandoc's is a span); a span's classes before an element
# class are kept (pandoc drops them). Only the fuzzer's: a section's div with a key
# twice (pandoc keeps the last, and moves it; pandadown the first, in
# place); a figure's image whose alt pandoc compares with a caption that is
# not a paragraph (it hides the caption from screen readers if both are
# empty); a heading of one NUL character (pandoc writes no heading at all,
# pandadown an empty one).
KNOWN_AST = [
    ("a span's classes kept", class_before_element),
    ("a note's links in a link", link_in_note_in_link),
    ("a section div's repeated key", section_with_repeated_keys),
    ("a figure's caption not a paragraph", figure_caption_not_text),
    ("a heading of one NUL character", heading_of_nul),
]


def normalized(want: str, got: str) -> tuple[str, str, list[str]]:
    """Both outputs with the known differences taken out, and their names."""
    names = []
    for name, side, pat, repl in KNOWN:
        if side == "pandoc":
            want2, got2 = pat.sub(repl, want), got
        elif side == "pandadown":
            want2, got2 = want, pat.sub(repl, got)
        else:
            want2, got2 = pat.sub(repl, want), pat.sub(repl, got)
        if (want2, got2) != (want, got) and name not in names:
            names.append(name)
        want, got = want2, got2
    return want, got, names


def run(cmd: list[str], data: bytes) -> tuple[int, bytes, bytes]:
    try:
        p = subprocess.run(cmd, input=data, capture_output=True, timeout=120)
        return p.returncode, p.stdout, p.stderr
    except subprocess.TimeoutExpired:
        return 124, b"", b"timeout"


def pandoc_json(data: bytes, fmt: str = "json") -> bytes | None:
    """The AST as pandoc writes it, or None if pandoc refuses the input."""
    c, out, _ = run(["pandoc", "-f", fmt, "-t", "json"], data)
    return out if c == 0 else None


def both(ast: bytes) -> tuple[str | None, str | None]:
    """(pandoc's HTML, pandadown's HTML); None where one fails."""
    c1, want, _ = run(["pandoc", "-f", "json", *HTML_ARGS], ast)
    c2, got, _ = run([str(PANDADOWN), "-f", "json", "-t", "html"], ast)
    return (
        want.decode(errors="replace") if c1 == 0 else None,
        got.decode(errors="replace") if c2 == 0 else None,
    )


# attribute names kept in a kind (any other is `data-x`)
STANDARD = {"id", "class", "style", "href", "src", "title", "alt", "role", "colspan", "rowspan", "width", "height", "start", "type", "checked", "aria-hidden", "data-cites"}
TOKEN = re.compile(r"<[^>]*>|\n|[^<\n]+")
TAG = re.compile(r"<(/?[A-Za-z0-9]+)")
ATTR = re.compile(r'\s([^\s=/>]+)(?:="[^"]*")?')


def mask(tok: str | None) -> str:
    """A token, its tag and attribute names only."""
    if tok is None:
        return "END"
    if tok == "\n":
        return "NL"
    if tok.startswith("<"):
        m = TAG.match(tok)
        if not m:
            return "<?>"
        names = [n if n in STANDARD else "data-x" for n in ATTR.findall(tok[m.end() :])]
        return "<" + " ".join([m.group(1), *names]) + ">"
    return "text"


def kind(want: str, got: str) -> str:
    """Where the outputs part: 'before | pandoc's ≠ pandadown's'."""
    a, b = TOKEN.findall(want), TOKEN.findall(got)
    i = 0
    while i < len(a) and i < len(b) and a[i] == b[i]:
        i += 1
    before = mask(a[i - 1]) if i > 0 else "START"
    x = a[i] if i < len(a) else None
    y = b[i] if i < len(b) else None
    # text that differs: whether it is only the text (an escape, a character)
    if x is not None and y is not None and mask(x) == mask(y) == "text":
        return f"{before} | text ≠ text"
    # a tag that differs only in its attributes' values or order
    tx, ty = TAG.match(x or ""), TAG.match(y or "")
    if tx and ty and tx.group(1) == ty.group(1):
        if mask(x) == mask(y):
            return f"{before} | {mask(x)} values"
        if sorted(ATTR.findall(x)) == sorted(ATTR.findall(y)):
            return f"{before} | {mask(x)} order"
    return f"{before} | {mask(x)} ≠ {mask(y)}"


def first_diff(want: str, got: str, context: int = 2) -> str:
    """The lines around the first difference."""
    a, b = want.split("\n"), got.split("\n")
    i = 0
    while i < len(a) and i < len(b) and a[i] == b[i]:
        i += 1
    lo = max(0, i - context)
    out = [f"  (line {i + 1})"]
    out += ["  " + l for l in a[lo:i]]
    out += ["- " + l for l in a[i : i + context + 1]]
    out += ["+ " + l for l in b[i : i + context + 1]]
    return "\n".join(out)


# -- shrinking ---------------------------------------------------------------


def lists(x, path=()):
    """Paths of every list in a JSON value, outermost first."""
    if isinstance(x, list):
        yield path
        for i, v in enumerate(x):
            yield from lists(v, path + (i,))
    elif isinstance(x, dict):
        for k, v in x.items():
            yield from lists(v, path + (k,))


def nodes(x, path=()):
    """Paths of every `{"t": ...}` node."""
    if isinstance(x, dict):
        if "t" in x:
            yield path
        for k, v in x.items():
            yield from nodes(v, path + (k,))
    elif isinstance(x, list):
        for i, v in enumerate(x):
            yield from nodes(v, path + (i,))


def strings(x, path=()):
    if isinstance(x, str):
        yield path
    elif isinstance(x, dict):
        for k, v in x.items():
            if k != "t":
                yield from strings(v, path + (k,))
    elif isinstance(x, list):
        for i, v in enumerate(x):
            yield from strings(v, path + (i,))


def get(x, path):
    for p in path:
        x = x[p]
    return x


def replaced(x, path, v):
    """A copy of x with the value at path replaced (v is None: deleted from its list)."""
    if not path:
        return v
    head, rest = path[0], path[1:]
    if isinstance(x, list):
        y = list(x)
        if not rest and v is None:
            del y[head]
        else:
            y[head] = replaced(x[head], rest, v)
        return y
    y = dict(x)
    y[head] = replaced(x[head], rest, v)
    return y


def shrink(doc: dict, k: str, budget: int = 400) -> dict:
    """A smaller document with the same kind of difference."""
    tries = 0

    def same(d) -> bool:
        nonlocal tries
        tries += 1
        want, got = both(json.dumps(d).encode())
        if want is None or got is None:
            return False
        want, got, _ = normalized(want, got)
        return want != got and kind(want, got) == k

    doc = dict(doc)
    if doc.get("meta") and same({**doc, "meta": {}}):
        doc["meta"] = {}
    changed = True
    while changed and tries < budget:
        changed = False
        # take elements out of lists, the outermost first, chunks then one by one
        for path in list(lists(doc)):
            try:
                xs = get(doc, path)
            except (KeyError, IndexError, TypeError):
                continue
            if not isinstance(xs, list):
                continue
            n = len(xs)
            size = n // 2
            while size >= 1 and tries < budget:
                i = len(get(doc, path)) - size
                while i >= 0 and tries < budget:
                    xs = get(doc, path)
                    if not isinstance(xs, list):
                        break
                    cand = replaced(doc, path, xs[:i] + xs[i + size :])
                    if same(cand):
                        doc, changed = cand, True
                    i -= size
                size //= 2
        # a node replaced by a node inside it
        for path in list(nodes(doc)):
            if tries >= budget:
                break
            try:
                node = get(doc, path)
            except (KeyError, IndexError, TypeError):
                continue
            for sub in list(nodes(node))[1:6]:
                cand = replaced(doc, path, get(node, sub))
                if same(cand):
                    doc, changed = cand, True
                    break
        # strings made short
        for path in list(strings(doc)):
            if tries >= budget:
                break
            try:
                s = get(doc, path)
            except (KeyError, IndexError, TypeError):
                continue
            for short in ("", "a"):
                if len(s) > len(short) and same(replaced(doc, path, short)):
                    doc, changed = replaced(doc, path, short), True
                    break
    return doc


# -- sources -----------------------------------------------------------------


def random_docs(panir: Path, seed: int, n: int) -> list[tuple[str, bytes | None]]:
    sys.path.insert(0, str(panir / "fuzz"))
    import gen  # panir's fuzz/gen.py

    schema = gen.load_schema()
    raw = []
    for i in range(n):
        rng = random.Random(f"{seed}/{i}")
        g = gen.Gen(rng, schema, max_depth=rng.choice([3, 4, 5, 6]), nasty=rng.choice([0, 0.1, 0.3]))
        raw.append((f"random:{seed}/{i}", gen.dumps(g.document()).encode()))
    return raw


def filter_docs(root: Path) -> list[tuple[str, bytes | None]]:
    out = []
    for exp in sorted(root.glob("*/cases/expected.jsonl")):
        folder = exp.parent.parent.name
        # one JSON case per line ("\n" only: a case may hold other line separators)
        for line in exp.read_text().split("\n"):
            if line.strip():
                case = json.loads(line)
                if "output" in case:
                    out.append((f"filters:{folder}/{case['name']}", json.dumps(case["output"]).encode()))
    return out


def real_files(dirs: list[str]) -> list[Path]:
    files = []
    for d in dirs:
        p = Path(d)
        if p.is_file():
            files.append(p)
            continue
        # (rglob does not follow symbolic links to directories)
        for f in sorted(p.rglob("*")):
            if f.suffix in REAL_SUFFIXES and f.is_file():
                files.append(f)
    return files


def main() -> int:
    global PANDADOWN
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--random", type=int, default=0, metavar="N")
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--panir", default=str(ROOT.parent / "panir"))
    ap.add_argument("--filters", metavar="DIR")
    ap.add_argument("--real", nargs="*", default=[])
    ap.add_argument("--json", nargs="*", default=[])
    ap.add_argument("--show", type=int, default=30, help="kinds shown in full")
    ap.add_argument("--no-shrink", action="store_true")
    ap.add_argument("--pandadown", default=str(PANDADOWN), help="the pandadown command (another build, to compare)")
    ap.add_argument("-j", type=int, default=os.cpu_count() or 4)
    args = ap.parse_args()

    v = subprocess.run(["pandoc", "--version"], capture_output=True, text=True).stdout.split("\n")[0]
    PANDADOWN = Path(args.pandadown)
    if not PANDADOWN.exists():
        sys.exit("cargo build --release first")

    # (name, source, input, how pandoc reads it)
    jobs: list[tuple[str, str, bytes, str]] = []
    if args.random:
        jobs += [(n, "random", d, "json") for n, d in random_docs(Path(args.panir), args.seed, args.random)]
    if args.filters:
        jobs += [(n, "filters", d, "json") for n, d in filter_docs(Path(args.filters))]
    for f in real_files(args.real):
        jobs.append((f"real:{f}", "real", f.read_bytes(), "markdown"))
    for f in args.json:
        jobs.append((f"json:{f}", "json", Path(f).read_bytes(), "json"))

    def one(job):
        name, src, data, fmt = job
        ast = pandoc_json(data, fmt)
        if ast is None:
            return name, src, "pandoc-refuses", None, None, None, None
        want, got = both(ast)
        if want is None:
            return name, src, "pandoc-fails", ast, want, got, None
        if got is None:
            return name, src, "pandadown-fails", ast, want, got, None
        if want == got:
            return name, src, "same", None, None, None, None
        want2, got2, names = normalized(want, got)
        if want2 != got2:
            doc = json.loads(ast)
            found = [n for n, test in KNOWN_AST if test(doc)]
            if found:
                names, want2 = names + found, got2
        if want2 == got2:
            return name, src, "known", None, None, None, "known: " + ", ".join(names)
        return name, src, "differs", ast, want2, got2, kind(want2, got2)

    with ThreadPoolExecutor(args.j) as pool:
        results = list(pool.map(one, jobs))

    counts: dict[str, collections.Counter] = collections.defaultdict(collections.Counter)
    by_kind: dict[str, list] = collections.defaultdict(list)
    known_kinds: collections.Counter = collections.Counter()
    for name, src, status, ast, want, got, k in results:
        counts[src][status] += 1
        if status == "known":
            known_kinds[k] += 1
        elif status in ("differs", "pandadown-fails"):
            by_kind[k or "pandadown fails"].append((name, ast, want, got))

    OUT.mkdir(parents=True, exist_ok=True)
    lines = [f"oracle: {v}"]
    for src, c in counts.items():
        lines.append(f"{src}: {sum(c.values())} documents, " + ", ".join(f"{k} {n}" for k, n in sorted(c.items())))
    for k, n in known_kinds.most_common():
        lines.append(f"  {n:5}  {k}")
    kinds = sorted(by_kind.items(), key=lambda kv: -len(kv[1]))
    lines.append(f"\n{len(kinds)} kinds of difference:")
    for k, docs in kinds:
        lines.append(f"  {len(docs):5}  {k}")

    def show(item):
        i, (k, docs) = item
        # the smallest document of the kind, then shrunk
        name, ast, want, got = min(docs, key=lambda d: len(d[1] or b""))
        doc = json.loads(ast)
        if not args.no_shrink and k != "pandadown fails":
            doc = shrink(doc, k)
        small = json.dumps(doc, ensure_ascii=False)
        want, got = both(small.encode())
        if want is not None and got is not None:
            want, got, _ = normalized(want, got)
        (OUT / f"kind{i:02}.json").write_text(small)
        return "\n".join(
            [
                f"\n== kind {i}: {k} ({len(docs)}; e.g. {name})",
                f"  {json.dumps(doc['blocks'], ensure_ascii=False)[:1500]}",
                first_diff(want or "", got or ""),
            ]
        )

    with ThreadPoolExecutor(args.j) as pool:
        lines += list(pool.map(show, list(enumerate(kinds))[: args.show]))
    report = "\n".join(lines) + "\n"
    (OUT / "report.txt").write_text(report)
    print(report)
    return 1 if by_kind else 0


if __name__ == "__main__":
    sys.exit(main())

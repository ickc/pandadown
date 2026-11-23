#!/usr/bin/env python3
"""The source map of the top level (`markdown_to_html_blocks`) against
pandoc's sourcepos: each top-level block's first and last line, compared
with the `data-pos` pandoc gives it with `+sourcepos` (DESIGN.md, "Source
positions").

    pixi run python scripts/check_sourcepos.py [-n 4000] [--seed 1]

The inputs are the test inputs (tests/expected) in their formats, then
random documents as scripts/difftest.py makes them, in commonmark,
commonmark_x and gfm (pfm has no oracle). Documents whose AST differs from
pandoc's on purpose (difftest.known_deviation) are left out. Each
difference is put in a kind (the kinds below, each explained in DESIGN.md);
a difference of no known kind fails, and the documents go to
target/sourcepos/.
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

KNOWN = {"attributes", "table-header", "setext", "next-line", "to-end"}
BLOCKS = ROOT / "target" / "release" / "examples" / "blocks"


def pandoc_blocks(text: str, fmt: str) -> list[tuple[str, tuple[int, int] | None]] | None:
    """Each top-level block's type and lines in pandoc's sourcepos (None
    where pandoc gives none); None if pandoc refuses the document."""
    p = subprocess.run(
        ["pandoc", "-f", fmt + "+sourcepos", "-t", "json"],
        input=text.encode(),
        capture_output=True,
        timeout=60,
    )
    if p.returncode != 0:
        return None
    out = []
    for b in json.loads(p.stdout)["blocks"]:
        t, c = b["t"], b.get("c")
        attr = None
        if t in ("Div", "CodeBlock", "Table", "Figure"):
            attr = c[0]
        elif t == "Header":
            attr = c[1]
        # (sourcepos wraps a block in a Div of its own)
        if t == "Div" and ("wrapper", "1") in [tuple(kv) for kv in attr[2]] and c[1]:
            t = c[1][0]["t"]
        pos = dict(attr[2]).get("data-pos") if attr else None
        out.append((t, lines_of(pos) if pos else None))
    return out


def lines_of(pos: str) -> tuple[int, int]:
    """`19:1-20:1;20:3-21:1` as lines: the first, and the last that has a
    character of it (an end at column 1 is the line ending before)."""
    ranges = [r.split("-") for r in pos.split(";")]
    first = int(ranges[0][0].split(":")[0])
    end_line, end_col = (int(x) for x in ranges[-1][1].split(":"))
    return first, end_line - 1 if end_col == 1 else end_line


def kind(text: str, ours: tuple[int, int], theirs: tuple[int, int], t: str) -> str | None:
    """The kind of a difference, if it is a known one (DESIGN.md, "Source
    positions"), else "other"."""
    if ours == theirs:
        return None
    lines = text.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    blank = lambda a, b: all(not l.strip(" \t") for l in lines[a:b])  # noqa: E731
    # a setext heading's begins at its underline
    if t == "Header" and theirs == (ours[1], ours[1]) and ours[0] < ours[1]:
        return "setext"
    # an attribute block's lines are the block's (pandoc's begins after;
    # its end may differ as another kind's)
    if theirs[0] > ours[0] and all(
        not l.strip(" \t") or l.strip(" \t").startswith("{") for l in lines[ours[0] - 1 : theirs[0] - 1]
    ):
        if kind(text, (theirs[0], ours[1]), theirs, t) in (None, "next-line", "to-end"):
            return "attributes"
    # a pipe table's begins at its divider row (pandoc's), not its header
    if t == "Table" and theirs == (ours[0] + 1, ours[1]):
        return "table-header"
    if ours[0] == theirs[0] and theirs[1] > ours[1]:
        # the line that ends a block, when it begins what comes next (a
        # block, or a definition that makes none)
        after = next((i + 1 for i in range(ours[1], len(lines)) if lines[i].strip(" \t")), None)
        if after is not None and theirs[1] == after:
            return "next-line"
        # a block that the end of the text closes (a list, a definition
        # list, a code block or HTML left open): to the text's end, past
        # its blank lines, or past it
        if after is None:
            return "to-end"
    return "other"


def check(job: tuple[str, str], ours: list) -> tuple[str, str, list, list, list[str]] | None:
    text, fmt = job
    blocks = pandoc_blocks(text, fmt)
    if blocks is None:
        return None
    ranged = [r for r in ours if r is not None]
    theirs = [lines for _, lines in blocks]
    if len(ranged) != len(theirs):
        return (fmt, text, ranged, theirs, ["count"])
    kinds = []
    for o, (t, lines) in zip(ranged, blocks):
        k = "no-pos" if lines is None else kind(text, tuple(o), lines, t)
        if k:
            kinds.append(k)
    return (fmt, text, ranged, theirs, kinds) if kinds else None


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("-n", type=int, default=4000)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--show", help="write the documents of this kind too")
    args = ap.parse_args()
    subprocess.run(["cargo", "build", "--release", "-q", "--example", "blocks"], cwd=ROOT, check=True)

    jobs: list[tuple[str, str]] = []
    for p in sorted((ROOT / "tests" / "expected").glob("*.json")):
        if p.name.startswith("pfm."):
            continue
        for c in json.loads(p.read_text())["cases"]:
            if "sourcepos" not in c["format"]:
                jobs.append((c["markdown"], c["format"]))
    tests = len(jobs)
    rng = random.Random(args.seed)
    inputs = corpus()
    for _ in range(args.n):
        jobs.append((random_doc(rng, inputs), rng.choice(FORMATS)))
    total = len(jobs)
    jobs = [j for j in jobs if not known_deviation(j[0], j[1])]

    feed = "".join(json.dumps([fmt, text]) + "\n" for text, fmt in jobs)
    ours = [json.loads(l) for l in subprocess.run([str(BLOCKS)], input=feed.encode(), capture_output=True, check=True).stdout.splitlines()]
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
    blocks = sum(sum(1 for r in o if r is not None) for o in ours)
    print(
        f"{total} documents ({tests} test inputs, {args.n} random), {total - len(jobs)} left out (deviations);"
        f" of {len(jobs)} with {blocks} blocks, {differ} differ"
    )
    for k in sorted(counts):
        print(f"  {k}: {counts[k]} blocks in {docs[k]} documents")
    out = ROOT / "target" / "sourcepos"
    out.mkdir(parents=True, exist_ok=True)
    for f in out.glob("*"):
        f.unlink()
    bad = sorted((r for r in results if r and (set(r[4]) - KNOWN or args.show in r[4])), key=lambda r: len(r[1]))
    for i, (fmt, text, o, t, kinds) in enumerate(bad):
        (out / f"{i:04}.{fmt}.md").write_text(text)
        (out / f"{i:04}.{fmt}.txt").write_text(f"kinds: {kinds}\nours:   {o}\npandoc: {t}\n")
    print(f"unexplained: {len(bad)}; see {out}")
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()

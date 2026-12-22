#!/usr/bin/env python3
"""The pfm writer, checked: each input is read by pfm, written as pfm, and
the text read again by pfm, which must give the AST it first read.

And, for advice only, by pandoc: formatting should not change how pandoc's
markdown (`-f markdown-latex_macros`, with commonmark_x's alerts and emoji
where pfm has them on) reads a document, where that costs the text
nothing. The input and the written text are both read by it, and counted
where the two differ (tables' widths aside, which are their dashes'):
"nearer", where the written text is then read as pfm reads it (a list
after a paragraph, given its blank line), or "otherwise".

    pixi run python scripts/check_writer.py [--real DIR...] [--show N]
        [--wrap auto|none|preserve] [--columns N]

Wrapped (`--wrap auto` or `none`; preserve is the default here), the ASTs
are compared with soft breaks as spaces, which take each other's place.
Every way, writing the written text again must give it (a fixed point).

With no --real, the inputs are pfm's spec examples (tests/expected/pfm.*).
Failures go to target/check_writer/ (input, written text), smallest first.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

from conventions import normalise

ROOT = Path(__file__).resolve().parent.parent
PANDADOWN = ROOT / "target" / "release" / "pandadown"
OUT = ROOT / "target" / "check_writer"


def run(cmd: list[str], text: str) -> str | None:
    p = subprocess.run(cmd, input=text.encode(), capture_output=True, timeout=120)
    return p.stdout.decode() if p.returncode == 0 else None


def blocks(js: str | None):
    return None if js is None else json.loads(js)["blocks"]


def spaced(x):
    """Soft breaks as spaces."""
    if isinstance(x, list):
        return [spaced(v) for v in x]
    if not isinstance(x, dict):
        return x
    if x.get("t") == "SoftBreak":
        return {"t": "Space"}
    return {k: spaced(v) for k, v in x.items()}


LAYOUT: list[str] = []


def without_widths(x):
    """Tables' widths, row header columns, bodies' head rows (as body rows)
    and their attributes taken out."""
    if isinstance(x, list):
        return [without_widths(v) for v in x]
    if not isinstance(x, dict):
        return x
    if x.get("t") == "Table":
        attr, cap, specs, head, bodies, foot = x["c"]
        attr = [attr[0], attr[1], [kv for kv in attr[2] if kv[0] not in ("widths", "row-heads", "body-heads")]]
        specs = [[s[0], {"t": "ColWidthDefault"}] for s in specs]
        bodies = [[b[0], 0, [], b[2] + b[3]] for b in bodies]
        x = {"t": "Table", "c": [attr, cap, specs, head, bodies, foot]}
    return {k: without_widths(v) for k, v in x.items()}


def check(item: tuple[str, str, str]) -> tuple[str, str, str, str] | None:
    """(name, input, format) -> None, or (name, input, written, what)."""
    name, text, fmt = item
    d1 = blocks(run([str(PANDADOWN), "-f", fmt, "-t", "json", *LAYOUT[2:]], text))
    written = run([str(PANDADOWN), "-f", fmt, "-t", fmt, *LAYOUT], text)
    if d1 is None or written is None:
        return (name, text, written or "", "pandadown failed")
    again = run([str(PANDADOWN), "-f", fmt, "-t", fmt, *LAYOUT], written)
    d2 = blocks(run([str(PANDADOWN), "-f", fmt, "-t", "json", *LAYOUT[2:]], written))
    exts = re.sub(
        r"[+-](grid_tables_x|table_captions_x|smart_x|escaped_spaces|source_syntax|table_syntax|table_width_attributes|attributes|alerts|emoji)",
        "",
        fmt[len("pfm"):],
    )
    pandoc_fmt = "markdown-latex_macros" + exts
    # (commonmark_x's alerts and emoji, which pandoc's markdown has too)
    for e in ("alerts", "emoji"):
        if f"-{e}" not in fmt:
            pandoc_fmt += f"+{e}"
    before, after = (
        blocks(run(["pandoc", "-f", pandoc_fmt, "-t", "json", *LAYOUT[2:]], t)) for t in (text, written)
    )
    if "preserve" not in LAYOUT:
        d1, d2, before, after = (spaced(d) for d in (d1, d2, before, after))
    what = []
    if again != written:
        what.append("again")
    if d2 != d1:
        what.append("pfm")
    before, after, own = (normalise(without_widths(d)) for d in (before, after, d1))
    if before != after:
        what.append("pandoc, nearer" if after == own else "pandoc, otherwise")
    return (name, text, written, "+".join(what)) if what else None


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("--real", nargs="*", default=[])
    ap.add_argument("--show", type=int, default=3)
    ap.add_argument("--wrap", choices=["auto", "none", "preserve"], default="preserve")
    ap.add_argument("--columns", type=int, default=72)
    args = ap.parse_args()
    LAYOUT[:] = ["--wrap", args.wrap, "--columns", str(args.columns)]
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=ROOT, check=True)
    items = []
    if args.real:
        for d in args.real:
            for p in sorted(Path(d).expanduser().rglob("*")):
                if p.suffix in (".md", ".qmd", ".markdown", ".txt") and p.is_file():
                    items.append((str(p), p.read_text(errors="replace"), "pfm"))
    else:
        for p in sorted((ROOT / "tests" / "expected").glob("pfm.*.json")):
            for c in json.loads(p.read_text())["cases"]:
                items.append((f"{p.stem}:{c['example']}", c["markdown"], c["format"]))
    with ThreadPoolExecutor(16) as ex:
        bad = [r for r in ex.map(check, items) if r]
    bad.sort(key=lambda b: len(b[1]))
    OUT.mkdir(parents=True, exist_ok=True)
    for old in OUT.glob("*"):
        old.unlink()
    counts: dict[str, int] = {}
    for i, (name, text, written, what) in enumerate(bad):
        counts[what] = counts.get(what, 0) + 1
        (OUT / f"{i}.in.md").write_text(text)
        (OUT / f"{i}.out.md").write_text(written)
        (OUT / f"{i}.name").write_text(f"{name} ({what})\n")
    faults = [b for b in bad if not b[3].startswith("pandoc")]
    print(f"{len(items) - len(faults)} of {len(items)} read back the same by pfm, and written again the same")
    print(f"{len(items) - len(bad)} of {len(items)} read by pandoc's markdown as the input was")
    for what, n in sorted(counts.items()):
        print(f"  {n} differ for {what}")
    if not args.real:
        for name, text, written, what in bad[: args.show]:
            print(f"== {name} ({what})\n{text}-- written\n{written}")


if __name__ == "__main__":
    main()

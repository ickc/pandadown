#!/usr/bin/env python3
"""The pfm writer, checked against pandoc: each input is read by pfm,
written as pfm, and the text read again by pfm, which must give the AST
it first read. pandoc's markdown (`-f markdown-latex_macros`, with
commonmark_x's alerts and emoji where pfm has them on) can't read pfm's
own grid_tables_x and table_captions_x, so the input is also written with
them off, and pandoc must read that text as pfm does (with them off), up
to commonmark_x's AST conventions (scripts/conventions.py; DESIGN.md,
"The AST conventions"); with table_width_attributes (pfm's default),
apart from tables' widths, row header columns, bodies' head rows and
those attributes, which pandoc doesn't read.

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


def default_widths_as(p, d):
    """`p` with each table's widths default where the same table of `d`
    has default widths only: pfm's pipe tables (as commonmark_x's), where
    pandoc's markdown gives a long row's table relative widths (an AST
    convention)."""
    if isinstance(p, list) and isinstance(d, list) and len(p) == len(d):
        return [default_widths_as(a, b) for a, b in zip(p, d)]
    if not (isinstance(p, dict) and isinstance(d, dict)):
        return p
    if p.get("t") == "Table" and d.get("t") == "Table":
        if all(s[1].get("t") == "ColWidthDefault" for s in d["c"][2]):
            c = list(p["c"])
            c[2] = [[s[0], {"t": "ColWidthDefault"}] for s in c[2]]
            p = {**p, "c": c}
    return {k: default_widths_as(v, d.get(k)) if k in d else v for k, v in p.items()}


def check(item: tuple[str, str, str]) -> tuple[str, str, str, str] | None:
    """(name, input, format) -> None, or (name, input, written, what)."""
    name, text, fmt = item
    d1 = blocks(run([str(PANDADOWN), "-f", fmt, "-t", "json", *LAYOUT[2:]], text))
    written = run([str(PANDADOWN), "-f", fmt, "-t", fmt, *LAYOUT], text)
    if d1 is None or written is None:
        return (name, text, written or "", "pandadown failed")
    again = run([str(PANDADOWN), "-f", fmt, "-t", fmt, *LAYOUT], written)
    d2 = blocks(run([str(PANDADOWN), "-f", fmt, "-t", "json", *LAYOUT[2:]], written))
    exts = re.sub(r"[+-](grid_tables_x|table_captions_x|smart_x|escaped_spaces|table_syntax)", "", fmt[len("pfm"):])
    off = "pfm" + exts + "-grid_tables_x-table_captions_x-smart_x"
    written_off = run([str(PANDADOWN), "-f", fmt, "-t", off, *LAYOUT], text) or ""
    d_off = blocks(run([str(PANDADOWN), "-f", off, "-t", "json", *LAYOUT[2:]], written_off))
    widths = "-table_width_attributes" not in exts
    pandoc_fmt = "markdown-latex_macros" + re.sub(r"[+-](table_width_attributes|attributes|alerts|emoji)", "", exts)
    # (commonmark_x's alerts and emoji, which pandoc's markdown has too)
    for e in ("alerts", "emoji"):
        if f"-{e}" not in exts:
            pandoc_fmt += f"+{e}"
    p = blocks(run(["pandoc", "-f", pandoc_fmt, "-t", "json", *LAYOUT[2:]], written_off))
    if "preserve" not in LAYOUT:
        d1, d2, d_off, p = spaced(d1), spaced(d2), spaced(d_off), spaced(p)
    what = []
    if again != written:
        what.append("again")
    if d2 != d1:
        what.append("pfm")
    p = default_widths_as(p, d_off)
    if p is None or normalise(without_widths(p) if widths else p) != normalise(without_widths(d_off) if widths else d_off):
        what.append("pandoc")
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
    print(f"{len(items) - len(bad)} of {len(items)} read back the same by pfm and pandoc")
    for what, n in sorted(counts.items()):
        print(f"  {n} differ for {what}")
    if not args.real:
        for name, text, written, what in bad[: args.show]:
            print(f"== {name} ({what})\n{text}-- written\n{written}")


if __name__ == "__main__":
    main()

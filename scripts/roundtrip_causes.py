#!/usr/bin/env python3
"""Name the cause of each random pfm round-trip failure: a folder of
documents as `random_pfm_documents` saves them (`PANDADOWN_RANDOM_DIR`).
Each document is read as pfm, written as pfm and read again; where the
two ASTs differ (adjacent `Str`s merged, as the test compares), the
cause is an entry of DESIGN.md's "What the writer cannot write" or a
filed issue, recognised by what the first AST holds and where the two
first differ. What no rule names is "unexplained": the target is none.

    PANDADOWN_RANDOM=20000 PANDADOWN_RANDOM_DIR=target/rt \\
        cargo test --release --test roundtrip random_pfm_documents -- --ignored
    python3 scripts/roundtrip_causes.py target/rt
"""

from __future__ import annotations

import collections
import json
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
PANDADOWN = ROOT / "target" / "release" / "pandadown"


def run(args: list[str], text: str) -> str:
    p = subprocess.run([str(PANDADOWN), *args], input=text.encode(), capture_output=True, timeout=60)
    return p.stdout.decode()


def merged(x):
    """Adjacent `Str`s as one."""
    if isinstance(x, list):
        out: list = []
        for e in map(merged, x):
            if isinstance(e, dict) and e.get("t") == "Str" and out and isinstance(out[-1], dict) and out[-1].get("t") == "Str":
                out[-1] = {"t": "Str", "c": out[-1]["c"] + e["c"]}
            else:
                out.append(e)
        return out
    if isinstance(x, dict):
        return {k: merged(v) for k, v in x.items()}
    return x


def first_difference(a, b, path=()):
    """Where `a` and `b` first differ: their parts there, and the node types
    above."""
    if type(a) is not type(b) or not isinstance(a, (list, dict)):
        return a, b, path
    if isinstance(a, dict):
        if a.get("t") != b.get("t") or set(a) != set(b):
            return a, b, path
        p = path + ((a["t"],) if "t" in a else ())
        for k in a:
            if a[k] != b[k]:
                return first_difference(a[k], b[k], p)
        return a, b, p
    for x, y in zip(a, b):
        if x != y:
            if isinstance(x, dict) and isinstance(y, dict) and x.get("t") != y.get("t"):
                return x, y, path
            return first_difference(x, y, path)
    return a, b, path


def has(x, pred, ctx=()) -> bool:
    """Does a node satisfy `pred(node, types above it)`?"""
    if isinstance(x, list):
        return any(has(e, pred, ctx) for e in x)
    if isinstance(x, dict):
        if pred(x, ctx):
            return True
        t = (x["t"],) if "t" in x else ()
        return any(has(v, pred, ctx + t) for v in x.values())
    return False


def adjacent_code(n, _ctx) -> bool:
    if n.get("t") not in ("Para", "Plain") or not isinstance(n.get("c"), list):
        return False
    kinds = [x.get("t") for x in n["c"]]
    return any(a == "Code" and b in ("Code", "RawInline") or a == "RawInline" and b == "Code" for a, b in zip(kinds, kinds[1:]))


def caption_line_ending(n, _ctx) -> bool:
    if n.get("t") != "Table":
        return False
    blocks = n["c"][1][1]
    return bool(blocks) and blocks[0].get("t") in ("Plain", "Para") and blocks[0]["c"][:1] == [{"t": "SoftBreak"}]


def overfull_row(n, _ctx) -> bool:
    if n.get("t") != "Table":
        return False
    columns = len(n["c"][2])
    return any(sum(cell[3] for cell in row[1]) > columns for body in n["c"][4] for row in body[3])


def cause(d1, d2, written: str) -> str:
    a, b, path = first_difference(d1["blocks"], d2["blocks"])
    blocks = d1["blocks"]
    if d1["meta"] != d2["meta"]:
        return "unexplained: metadata"
    if has(blocks, lambda n, c: n.get("t") == "Str" and n["c"] == "" and "Note" in c):
        return "#97: a note's reference in a note (an empty Str)"
    if isinstance(a, int) and "Cite" in path and has(blocks, lambda n, c: n.get("t") == "OrderedList" and n["c"][0][1]["t"] == "Example"):
        return "cannot 2: an example reference"
    if has(blocks, adjacent_code):
        return "cannot 7: two code spans side by side"
    if "Table" in path and has(blocks, caption_line_ending):
        return "#98: a table's caption that begins with a line ending"
    if "Table" in path and has(blocks, overfull_row):
        return "#98: a grid table's row wider than the table"
    if "][" in written and has(blocks, lambda n, c: n.get("t") == "Span" and ["wrapper", "1"] in n["c"][0][2]) and has(
        blocks, lambda n, c: n.get("t") == "Cite"
    ):
        return "#98: a bracketed span right after a citation's ]"
    where = " / ".join(path[-3:])
    return f"unexplained: {where}: {json.dumps(a)[:60]} -> {json.dumps(b)[:60]}"


def main() -> None:
    counts: collections.Counter[str] = collections.Counter()
    example: dict[str, str] = {}
    for f in sorted(Path(sys.argv[1]).glob("*.md"), key=lambda p: len(p.read_text())):
        text = f.read_text()
        d1 = merged(json.loads(run(["-f", "pfm", "-t", "json"], text)))
        written = run(["-f", "pfm", "-t", "pfm", "--wrap=preserve"], text)
        d2 = merged(json.loads(run(["-f", "pfm", "-t", "json"], written)))
        k = "reads back (only wrapped fails)" if d1 == d2 else cause(d1, d2, written)
        counts[k] += 1
        example.setdefault(k, f.name)
    for k, n in counts.most_common():
        print(f"{n:5}  {k}  (e.g. {example[k]})")


if __name__ == "__main__":
    main()

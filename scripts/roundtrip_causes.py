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


def head_alone(n, _ctx) -> bool:
    if n.get("t") != "Table":
        return False
    _attr, _caption, _cols, head, bodies, foot = n["c"]
    return bool(head[1]) and not foot[1] and all(not b[2] and not b[3] for b in bodies)


def tilde_in_tilde(n, _ctx) -> bool:
    """A subscript or strikeout that ends with another."""
    tilde = ("Subscript", "Strikeout")
    return n.get("t") in tilde and bool(n["c"]) and isinstance(n["c"][-1], dict) and n["c"][-1].get("t") in tilde


def cite_then_bracketed(n, _ctx) -> bool:
    """An author-in-text citation right before a bracketed one."""
    if n.get("t") not in ("Para", "Plain") or not isinstance(n.get("c"), list):
        return False
    # (a space or a line ending between)
    xs = [x for x in n["c"] if x.get("t") not in ("Space", "SoftBreak")]
    return any(
        a.get("t") == "Cite" and b.get("t") == "Cite"
        and a["c"][0][-1]["citationMode"]["t"] == "AuthorInText"
        and b["c"][0][0]["citationMode"]["t"] != "AuthorInText"
        for a, b in zip(xs, xs[1:])
    )


def empty_para(n, _ctx) -> bool:
    """A paragraph that is empty or begins with a line ending."""
    return n.get("t") == "Para" and (n.get("c") == [] or n["c"][:1] == [{"t": "SoftBreak"}])


def span_in_emph(n, _ctx) -> bool:
    """Emphasis that holds a native span (#113)."""
    return n.get("t") in ("Emph", "Strong") and any(
        isinstance(x, dict) and x.get("t") == "Span" for x in n["c"]
    )


def head_span_past(n, _ctx) -> bool:
    """A table's head cell that spans past the head's rows (#115)."""
    if n.get("t") != "Table":
        return False
    rows = n["c"][3][1]
    return any(c[3] > len(rows) - i for i, r in enumerate(rows) for c in r[1])


def without_cite_text(x):
    """Every citation's text emptied (its source's spelling)."""
    if isinstance(x, list):
        return [without_cite_text(e) for e in x]
    if isinstance(x, dict):
        if x.get("t") == "Cite":
            return {"t": "Cite", "c": [without_cite_text(x["c"][0]), []]}
        return {k: without_cite_text(v) for k, v in x.items()}
    return x


def cause(d1, d2, written: str) -> str:
    a, b, path = first_difference(d1["blocks"], d2["blocks"])
    blocks = d1["blocks"]
    if d1["meta"] != d2["meta"]:
        return "unexplained: metadata"
    if has(blocks, adjacent_code):
        return "cannot 7: two code spans side by side"
    if "Table" in path and has(blocks, caption_line_ending):
        return "cannot 20: a table's caption that begins with a line ending"
    if "Table" in path and has(blocks, head_alone):
        return "cannot 21: a grid table with a head and no body"
    if ("Subscript" in path or "Strikeout" in path) and has(blocks, tilde_in_tilde):
        return "cannot 22: a subscript that ends a subscript, before punctuation"
    if "Cite" in path or path[-1:] in (("Para",), ("Plain",)):
        if has(blocks, cite_then_bracketed):
            return "cannot 23: an author-in-text citation right before a bracketed one"
    if isinstance(b, dict) and b.get("t") == "CodeBlock" and "\n````" in "\n" + written:
        return "#116: a raw code span that begins a line with a fence's backticks"
    if "Table" in path and has(blocks, head_span_past):
        return "#115: a head cell that spans past the line of `=`"
    if "Cite" in path and "Note" in path:
        return "#114: an inline note's citations inside a citation's brackets"
    if isinstance(a, dict) and a.get("t") == "Cite" and has(blocks, span_in_emph):
        return "#113: a citation right after emphasis around a native span"
    if without_cite_text(d1["blocks"]) == without_cite_text(d2["blocks"]):
        return "cannot 26: a citation's text that spells its source otherwise than the writer"
    if has(blocks, empty_para):
        return "cannot 24: a paragraph empty or beginning with a line ending"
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

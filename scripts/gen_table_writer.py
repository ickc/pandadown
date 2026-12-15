#!/usr/bin/env python3
"""Generate tests/table_writer.json from tests/data/table_writer.txt: for
each case, pandoc's AST (from markdown, HTML or its native blocks) and what
pandoc's CommonMark writers write for it, so that tests/table_writer.rs
needs no pandoc. Run once per pandoc release (the oracle's outputs, not its
code).

    pixi run python scripts/gen_table_writer.py
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SRC = ROOT / "tests" / "data" / "table_writer.txt"
OUT = ROOT / "tests" / "table_writer.json"
FORMATS = ["commonmark", "commonmark_x", "gfm", "gfm-raw_html", "commonmark-raw_html"]


def pandoc(args: list[str], text: str) -> str:
    p = subprocess.run(["pandoc", *args], input=text.encode(), capture_output=True)
    if p.returncode != 0:
        sys.exit(f"pandoc {' '.join(args)}: {p.stderr.decode()}\n{text}")
    return p.stdout.decode()


def cases() -> list[tuple[str, str, str]]:
    """(name, kind, text) for each case."""
    out = []
    # (the comment at the top is before the first case)
    for part in re.split(r"^== ", SRC.read_text(), flags=re.M)[1:]:
        head, _, body = part.partition("\n")
        name, _, kind = head.partition(" ")
        out.append((name.strip(), kind.strip() or "native", body.strip("\n") + "\n"))
    return out


def main() -> None:
    result = []
    names = set()
    for name, kind, text in cases():
        if name in names:
            sys.exit(f"two cases named {name}")
        names.add(name)
        ast = pandoc(["-f", kind, "-t", "json"], text)
        written = {f: pandoc(["-f", "json", "-t", f], ast) for f in FORMATS}
        result.append({"name": name, "ast": json.loads(ast), "pandoc": written})
    version = subprocess.run(["pandoc", "--version"], capture_output=True, text=True).stdout.split("\n")[0]
    OUT.write_text(json.dumps({"pandoc": version, "cases": result}, ensure_ascii=False, indent=1) + "\n")
    print(f"{OUT}: {len(result)} cases")


if __name__ == "__main__":
    main()

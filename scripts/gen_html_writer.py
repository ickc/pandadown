#!/usr/bin/env python3
"""Generate tests/html_writer.json from tests/data/html_writer.txt: for each
case, pandoc's AST (from its native blocks, or from markdown) and pandoc's
HTML for it, so that tests/html_writer.rs needs no pandoc.

    pixi run python scripts/gen_html_writer.py
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from check_html import HTML_ARGS  # noqa: E402

SRC = ROOT / "tests" / "data" / "html_writer.txt"
OUT = ROOT / "tests" / "html_writer.json"


def pandoc(args: list[str], text: str) -> str:
    p = subprocess.run(["pandoc", *args], input=text.encode(), capture_output=True)
    if p.returncode != 0:
        sys.exit(f"pandoc {' '.join(args)}: {p.stderr.decode()}\n{text}")
    return p.stdout.decode()


def cases() -> list[tuple[str, bool, str]]:
    """(name, markdown?, text) for each case."""
    out = []
    # (the comment at the top is before the first case)
    for part in re.split(r"^== ", SRC.read_text(), flags=re.M)[1:]:
        head, _, body = part.partition("\n")
        name, _, kind = head.partition(" ")
        out.append((name.strip(), kind.strip() == "markdown", body.strip("\n") + "\n"))
    return out


def main() -> None:
    result = []
    names = set()
    for name, md, text in cases():
        key = name + (".md" if md else "")
        if key in names:
            sys.exit(f"two cases named {key}")
        names.add(key)
        ast = pandoc(["-f", "markdown" if md else "native", "-t", "json"], text)
        html = pandoc(["-f", "json", *HTML_ARGS], ast)
        case = {"name": key, "ast": json.loads(ast), "html": html}
        if md:
            case["markdown"] = text
        result.append(case)
    version = subprocess.run(["pandoc", "--version"], capture_output=True, text=True).stdout.split("\n")[0]
    OUT.write_text(json.dumps({"pandoc": version, "cases": result}, ensure_ascii=False, indent=1) + "\n")
    print(f"{OUT}: {len(result)} cases")


if __name__ == "__main__":
    main()

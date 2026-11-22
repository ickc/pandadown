#!/usr/bin/env python3
"""pandoc/pandadown.lua, through pandoc: pandadown as pandoc's reader.

    pixi run test-lua        (after `cargo build --release`)

- Every pfm test input: `pandoc -f pandadown.lua -t json` gives what
  `pandadown -f pfm -t json` gives (the reader hands pandoc pandadown's AST
  whole), with extensions switched on and off from pandoc's command line.
- With --citeproc, a document with citations comes out of pandoc's HTML
  writer as it does through pandoc's own markdown reader.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
import gen_expected as g  # noqa: E402

ROOT = g.ROOT
LUA = str(ROOT / "pandoc" / "pandadown.lua")
PANDADOWN = str(ROOT / "target" / "release" / "pandadown")
ENV = {**os.environ, "PANDADOWN": PANDADOWN}

CITEPROC = """---
references:
- id: doe99
  author:
  - family: Doe
    given: John
  title: Frogs
  container-title: Journal of Amphibians
  volume: 44
  issued: 1999
- id: smith04
  author:
  - family: Smith
    given: Susan
  title: Flies
  issued: 2004
---

Blah blah [see @doe99, pp. 33-35 and *passim*; @smith04, chap. 1].

@doe99 [p. 3] says blah, as Smith [-@smith04] does.[^1]

[^1]: In a note, @smith04.
"""


def run(args: list[str], text: str) -> str:
    p = subprocess.run(args, input=text.encode(), capture_output=True, env=ENV)
    if p.returncode != 0:
        raise SystemExit(f"{' '.join(args)} failed: {p.stderr.decode()}")
    return p.stdout.decode()


def main() -> None:
    failures = []
    cases = [c for _, cs in g.pfm_cases() for c in cs]
    for c in cases:
        for extra in ("", "-citations", "-smart+mark"):
            ours = json.loads(run([PANDADOWN, "-f", c["format"] + extra, "-t", "json"], c["markdown"]))
            via = json.loads(run(["pandoc", "-f", LUA + c["format"][3:] + extra, "-t", "json"], c["markdown"]))
            if ours != via:
                failures.append(f"{c['section']} example {c['example']} {extra}")
    md = run(["pandoc", "-f", "markdown", "--citeproc", "-t", "html"], CITEPROC)
    lua = run(["pandoc", "-f", LUA, "--citeproc", "-t", "html"], CITEPROC)
    if md != lua:
        failures.append("--citeproc: HTML differs from pandoc -f markdown's")
    print(f"{len(cases)} inputs x 3 extension sets, and --citeproc: {len(failures)} failures")
    for f in failures:
        print("  " + f)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()

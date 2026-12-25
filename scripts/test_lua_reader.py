#!/usr/bin/env python3
"""pandoc/pandadown.lua, through pandoc: pandadown as pandoc's reader.

    pixi run test-lua        (after `cargo build --release`)

- Every pfm test input: `pandoc -f pandadown.lua -t json` gives what
  `pandadown -f pfm -t json` gives (the reader hands pandoc pandadown's AST
  whole), with extensions switched on and off from pandoc's command line.
- Several files: the reader passes their names on, so that pandoc with it
  gives what the command given the files does (rebase_relative_paths, and a
  metadata block at the top of each).
- With --citeproc, a document with citations comes out of pandoc's HTML
  writer as it does through pandoc's own markdown reader.
"""

from __future__ import annotations

import json
import os
import subprocess
import sys
import tempfile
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


# in two directories; the last without a final line ending
FILES = {
    "notes/a.md": "---\na: 1\n---\n\n![w](wren.jpg) ![o][oak]\n",
    "trees/b.md": "---\nb: 2\n---\n\n![beech](beech.jpg)\n\n[oak]: oak.jpg",
}


def run(args: list[str], text: str, cwd: str | None = None) -> str:
    p = subprocess.run(args, input=text.encode(), capture_output=True, env=ENV, cwd=cwd)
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
    with tempfile.TemporaryDirectory() as tmp:
        for name, content in FILES.items():
            path = Path(tmp, name)
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_text(content)
        for extra in ("", "+rebase_relative_paths"):
            args = ["-t", "json", *FILES]
            ours = json.loads(run([PANDADOWN, "-f", "pfm" + extra, *args], "", tmp))
            via = json.loads(run(["pandoc", "-f", LUA + extra, *args], "", tmp))
            if ours != via:
                failures.append(f"several files {extra}")
            rebased = "trees/oak.jpg" in json.dumps(via)
            if set(via["meta"]) != {"a", "b"} or rebased != bool(extra):
                failures.append(f"several files {extra}: names not passed on")
    md = run(["pandoc", "-f", "markdown", "--citeproc", "-t", "html"], CITEPROC)
    lua = run(["pandoc", "-f", LUA, "--citeproc", "-t", "html"], CITEPROC)
    if md != lua:
        failures.append("--citeproc: HTML differs from pandoc -f markdown's")
    print(f"{len(cases)} inputs x 3 extension sets, several files, and --citeproc: {len(failures)} failures")
    for f in failures:
        print("  " + f)
    sys.exit(1 if failures else 0)


if __name__ == "__main__":
    main()

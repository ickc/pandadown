#!/usr/bin/env python3
"""Fetch pandoc's own tests that read commonmark or gfm, and make their
expected outputs: target/pandoc-tests/pandoc.json, which the Rust tests
use when it is there (tests/common/expected.rs).

pandoc's tests are GPL-2.0-or-later: they may be used, never committed
(DESIGN.md, "Prior art, and what was taken from where"). So they are
fetched from pandoc's public repository at the tag of the pinned pandoc,
into target/ (ignored), and only files under `test/` are fetched.

    pixi run fetch-pandoc-tests              # fetch (once) and generate
    pixi run fetch-pandoc-tests --discover   # list the files to fetch

Offline, it says so and exits 0: the tests then say they skipped these.
At a new pandoc release: set TAG, run with --discover (it reads the list
of test/command/ and every file in it) and put what it prints in FILES.
"""

import json
import sys
import urllib.error
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_expected as g  # noqa: E402

TAG = "3.15"
RAW = f"https://raw.githubusercontent.com/jgm/pandoc/{TAG}/test/command"
TREE = f"https://api.github.com/repos/jgm/pandoc/git/trees/{TAG}:test/command"
# pandoc's test/command/ files with a case that reads commonmark or gfm
FILES = [
    "10631.md", "11479.md", "11712.md", "4038.md", "4742.md", "4743.md",
    "5813.md", "5936.md", "6350.md", "6739.md", "7863.md", "7919.md",
    "7941.md", "alerts.md", "ascii.md", "gfm.md",
    "wikilinks_title_after_pipe.md", "wikilinks_title_before_pipe.md",
]
OUT = g.ROOT / "target" / "pandoc-tests"


def get(url: str) -> bytes:
    req = urllib.request.Request(url, headers={"User-Agent": "pandadown-tests"})
    with urllib.request.urlopen(req, timeout=60) as r:
        return r.read()


def fetch(names: list[str]) -> None:
    for name in names:
        path = OUT / "test" / "command" / name
        if not path.exists():
            path.parent.mkdir(parents=True, exist_ok=True)
            path.write_bytes(get(f"{RAW}/{name}"))


def discover() -> list[str]:
    names = [e["path"] for e in json.loads(get(TREE))["tree"] if e["path"].endswith(".md")]
    fetch(names)
    return sorted({c["section"] for c in g.pandoc_command_cases(OUT)})


def main() -> None:
    try:
        if sys.argv[1:] == ["--discover"]:
            print(json.dumps(discover(), indent=1))
            return
        fetch(FILES)
    except (urllib.error.URLError, OSError) as e:
        print(f"pandoc's tests not fetched ({e}): offline? The Rust tests skip them.")
        return
    cases = [c for c in g.pandoc_command_cases(OUT) if c["section"] in FILES]
    version = g.subprocess.run(["pandoc", "--version"], capture_output=True, text=True).stdout.split("\n")[0]
    results = [g.oracle("pandoc", c) for c in cases]
    doc = {"pandoc": version, "html_args": g.HTML_ARGS, "cases": results}
    (OUT / "pandoc.json").write_text(json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8")
    print(f"{OUT / 'pandoc.json'}: {len(results)} cases from {len(FILES)} of pandoc {TAG}'s test files")


if __name__ == "__main__":
    main()

#!/usr/bin/env python3
"""What the release workflow checks first: the version in Cargo.toml is the
one in Cargo.lock, has an entry in CHANGELOG.md, and, for a tag, is the tag's.

    python3 scripts/release_check.py [--tag vVERSION] [--notes FILE]

Prints `version=`, `panir=` (the version required of panir) and
`prerelease=` lines, as GITHUB_OUTPUT takes them; --notes writes the
CHANGELOG's entry for the version to FILE.
"""

import argparse
import re
import sys
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent


def fail(message):
    sys.exit(f"release_check: {message}")


def toml(name):
    return tomllib.loads((ROOT / name).read_text(encoding="utf-8"))


def notes(version):
    """The lines under `## pandadown VERSION (date)`, to the next `## `."""
    text = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    heading = rf"^## pandadown {re.escape(version)}(?: [^\n]*)?\n"
    entry = re.search(heading + r"(.*?)(?=^## |\Z)", text, re.M | re.S)
    if not entry or not entry[1].strip():
        fail(f"CHANGELOG.md has no entry `## pandadown {version}`")
    return entry[1].strip() + "\n"


def main():
    args = argparse.ArgumentParser()
    args.add_argument("--tag")
    args.add_argument("--notes")
    args = args.parse_args()

    manifest = toml("Cargo.toml")
    version = manifest["package"]["version"]
    locked = [p["version"] for p in toml("Cargo.lock")["package"] if p["name"] == "pandadown"]
    if locked != [version]:
        fail(f"Cargo.toml is {version}, Cargo.lock {locked}")
    panir = manifest["dependencies"]["panir"].get("version")
    if not panir:
        fail("the panir dependency names no version: crates.io needs one")
    if args.tag is not None and args.tag != f"v{version}":
        fail(f"tag {args.tag}, but the package is {version}")
    entry = notes(version)
    if args.notes:
        Path(args.notes).write_text(entry, encoding="utf-8")
    print(f"version={version}")
    print(f"panir={panir}")
    print(f"prerelease={'true' if '-' in version else 'false'}")


if __name__ == "__main__":
    main()

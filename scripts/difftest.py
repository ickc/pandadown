#!/usr/bin/env python3
"""Differential testing: random and real documents through pandoc and
pandadown, comparing their ASTs (JSON).

    pixi run python scripts/difftest.py [-n 2000] [--seed 1] [--real DIR...] [--formats F,...] [--neutral]
        [--classify] [--against markdown|commonmark_x]

Random documents are spliced from the test inputs (tests/expected) and from
characters markdown cares about. With --real, every .md/.txt file under the
given directories is compared too. Differences go to target/difftest/ (the
smallest first), so they can be turned into test cases. A pfm format is
compared with pandoc's markdown (`-latex_macros`), and with
table_width_attributes on, tables apart from their widths. With --neutral,
a pfm document is compared only if it is dialect-neutral (pandoc's markdown
and commonmark read it the same, as for the specs: gen_expected.neutral),
so that what differs is pfm's, not CommonMark's syntax. With --classify,
each difference is sorted into the classes that explain it
(scripts/diffclass.py: DEVIATIONS.md's entries, pfm's rules, filed bugs),
the counts printed, and only the unexplained ones fail.

With --against commonmark_x, a pfm format is compared with pandoc's
commonmark_x instead (pfm's base, the stronger oracle: DESIGN.md, "Which
reading wins"), on documents of commonmark_x's syntax: pfm with
markdown's extensions that commonmark_x lacks off (the `new` kind of
EXTENSIONS.md, but auto_identifiers), commonmark_x with implicit_figures
(pfm's default) and pandoc's own identifiers (gen_expected.oracle_ast);
the entries of DEVIATIONS.md for the CommonMark family are taken out as
for commonmark_x. What differs is unexplained.
"""

from __future__ import annotations

import argparse
import json
import random
import re
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
from check_writer import without_widths  # noqa: E402
PANDADOWN = ROOT / "target" / "release" / "pandadown"
FORMATS = ["commonmark", "commonmark_x", "gfm"]
# (with a non-breaking and an ideographic space: Unicode whitespace
# that CommonMark does not count as blank)
ALPHABET = "*_`[]()!<>#-+.:|{}~^$\"'\\&=@/ \n\n\n\t ab1\u00a0\u3000é"


def corpus() -> list[str]:
    out = []
    # (and pandoc's own tests, if fetched: scripts/fetch_pandoc_tests.py)
    fetched = [ROOT / "target" / "pandoc-tests" / "pandoc.json"]
    for p in sorted((ROOT / "tests" / "expected").glob("*.json")) + [f for f in fetched if f.exists()]:
        for c in json.loads(p.read_text())["cases"]:
            out.append(c["markdown"])
    return sorted(set(out))


def random_doc(rng: random.Random, inputs: list[str]) -> str:
    kind = rng.random()
    if kind < 0.4:
        return "".join(rng.choice(inputs) for _ in range(rng.randint(2, 4)))
    if kind < 0.75:
        lines = [l for s in rng.sample(inputs, 4) for l in s.split("\n")]
        rng.shuffle(lines)
        return "\n".join(lines[: rng.randint(1, 12)]) + "\n"
    return "".join(rng.choice(ALPHABET) for _ in range(rng.randint(1, 60))) + "\n"


# pfm's recorded deviations (its specs' `example deviation`): a superscript
# closed by a note's `^[`, raw TeX that pandoc splits a paragraph at, a
# reference definition whose label is a citation key
SUPER_NOTE = re.compile(r"\^[^\s^]+\^\[")
TEX_SPLIT = re.compile(r"\\(begin\{(?!(?:align|equation|gather|multline|flalign|alignat|eqnarray|math|displaymath)\*?\})|section|subsection|chapter|item|par\b|newcommand|def\b)")
CITE_DEF = re.compile(r"^\s*\[-?@[^\]]*\]:", re.M)
# DEVIATIONS.md 61: a note's reference in a note's definition (on its first
# line, or an indented one), which pfm reads as text and commonmark_x as an
# empty Str
NOTE_IN_NOTE = re.compile(r"^\[\^[^\]\n]+\]:[^\n]*\[\^|^(?: {4}|\t)[^\n]*\[\^", re.M)


# The deliberate deviations of DESIGN.md that a pattern can find, by their
# numbers there, and upstream issue 3. Each takes the documents it matches
# out of the comparison (they may differ for no other reason, and are a
# few in a thousand). Deviations 9 (a closer partly used: about 1 document
# in 30,000) and 10 (control and format characters, which the alphabet has
# none of) have no pattern.
ITEM = r" {0,3}(?:>|[-+*]|\d{1,9}[.)])"
BLANK = re.compile(r"\n[ \t]*\n")
FOOTNOTE = re.compile(r"^\[\^[^\]\n]+\]:", re.M)
DEVIATIONS = [
    # 2: a list item that begins with indented code, or holds some on a
    # later line, and a blank line
    lambda t: (re.search(r"^" + ITEM + r"[ \t]*(?: {5}|\t)[ \t]*\S", t, re.M) or (
        re.search(r"^" + ITEM, t, re.M) and re.search(r"^ {6,}\S", t, re.M))) and BLANK.search(t),
    # 6: a tag's line right after a line of text (a lazy one, perhaps)
    lambda t: re.search(r"\S[^\n]*\n[ \t]*</?[A-Za-z]", t),
    # 7: a declaration without whitespace after its name
    lambda t: re.search(r"<![A-Za-z]+(?![A-Za-z \t\n])[^>]*>", t),
    # 8: whitespace before an inline link's `)`
    lambda t: re.search(
        r"\]\([ \t\n]*(?:<[^<>\n]*>|[^ \t\n<][^ \t\n]*?)(?:[ \t]+|[ \t]*\n[ \t]*)\)", t
    ),
    # 11: an HTML block that ends on its first line
    lambda t: re.search(r"<!--+>|<\?>", t),
    # 12: a fenced div opened in a block quote or an item
    lambda t: re.search(r"^" + ITEM + r"\s*:::", t, re.M),
    # 13: a definition in a list item (indented)
    lambda t: re.search(r"^ +[:~](?:[ \t]|$)", t, re.M),
    # 14: a heading's label with brackets
    lambda t: "![[" in t,
    # 15: a heading in a footnote
    lambda t: FOOTNOTE.search(t) and re.search(r"#|^[ \t]*[-=]+[ \t]*$", t, re.M),
    # 54: a new list's `i.` or `I.` (roman) after another list
    lambda t: re.search(r"(?m)^[ \t>*+-]*\(?[iI][.)]", t),
    # 59: a task item (task and plain items are one list)
    lambda t: re.search(r"(?m)^[ \t>]*(?:[-+*]|\d{1,9}[.)])[ \t]+\[[ xX]\](?:[ \t]|$)", t),
    # upstream issue 3: a letter outside ASCII as a list marker
    lambda t: re.search(r"^(?:\s|>)*[^\x00-\x7f][.)](?:\s|$)", t, re.M),
]


def known_deviation(text: str, fmt: str, random_doc: bool = True) -> bool:
    """Documents where pandadown differs from pandoc on purpose (DESIGN.md);
    pfm's only for random documents (a real one is compared whole)."""
    if fmt.startswith("pfm") and random_doc:
        if SUPER_NOTE.search(text) or TEX_SPLIT.search(text) or CITE_DEF.search(text):
            return True
    if not fmt.startswith("pfm") and any(d(text) for d in DEVIATIONS):
        return True
    if fmt.startswith("commonmark_x") or "+fancy_lists" in fmt:
        # commonmark-hs re-chunks after raw HTML straddling a link
        # destination (regression.md 34); smart quotes then differ
        if "](<" in text and '"' in text:
            return True
    return False


def run(cmd: list[str], text: str) -> str | None:
    p = subprocess.run(cmd, input=text.encode(), capture_output=True, timeout=60)
    return p.stdout.decode() if p.returncode == 0 else None


# pandoc's `#.` items (fancy_lists in pfm), markdown's syntax that
# commonmark_x lacks
HASH_ITEM = re.compile(r"(?m)^[ \t>*+-]*\(?#[.)]")


def cmx_syntax(fmt: str) -> str:
    """pfm's format with markdown's extensions that commonmark_x lacks off
    (EXTENSIONS.md's `new` kind; pandoc's identifiers kept), pfm's own,
    and escaped_line_breaks, the one dialect switch on by default that is
    markdown's reading (a backslash at a paragraph's end a line break)."""
    from gen_expected import extension_table

    for name, (on, kind) in extension_table().items():
        if (kind in ("new", "pfm") or name == "escaped_line_breaks") and on and name != "auto_identifiers" and f"+{name}" not in fmt:
            fmt += f"-{name}"
    return fmt


def compare_cmx(text: str, fmt: str) -> tuple[str, str, str, str] | None:
    """pfm, on commonmark_x's syntax, against pandoc's commonmark_x."""
    from gen_expected import oracle_ast

    if known_deviation(text, "commonmark_x") or HASH_ITEM.search(text):
        return None
    if FOOTNOTE.search(text) and NOTE_IN_NOTE.search(text):
        return None
    fmt = cmx_syntax(fmt)
    try:
        want, _ = oracle_ast("pandoc", fmt, "commonmark_x", text, strict=True)
    except (RuntimeError, ValueError):
        return None  # pandoc refused (e.g. bad YAML), or no oracle: skip
    got = run([str(PANDADOWN), "-f", fmt, "-t", "json"], text)
    if got is None or json.loads(got) != want:
        return (fmt, text, json.dumps(want), got or "<pandadown failed>")
    return None


def compare(
    text: str, fmt: str, neutral_only: bool = False, random_doc: bool = False, against: str = "markdown"
) -> tuple[str, str, str, str] | None:
    if against == "commonmark_x" and fmt.startswith("pfm"):
        return compare_cmx(text, fmt)
    if known_deviation(text, fmt, random_doc):
        return None
    if neutral_only and fmt.startswith("pfm"):
        from gen_expected import neutral

        try:
            if not neutral("pandoc", "", text, dialect=""):
                return None
        except (ValueError, TypeError, RuntimeError):
            return None  # pandoc refused one of them
    # pfm's oracle is pandoc's markdown (without latex_macros); with
    # table_width_attributes, tables are compared apart from their widths
    oracle, same = fmt, lambda a, b: a == b
    if fmt.startswith("pfm"):
        exts = fmt[3:]
        # pfm's own grid_tables_x and table_captions_x are no pandoc's (for
        # random documents; real ones are read as written, with them)
        if random_doc and not re.search(r"[+-](grid_tables_x|table_captions_x|smart_x)", exts):
            fmt = fmt + "-grid_tables_x-table_captions_x-smart_x"
        oracle = "markdown-latex_macros" + re.sub(r"[+-](table_width_attributes|grid_tables_x|table_captions_x|smart_x|escaped_spaces|source_syntax|table_syntax)", "", exts)
        if "-table_width_attributes" not in exts:
            same = lambda a, b: without_widths(a) == without_widths(b)  # noqa: E731
    want = run(["pandoc", "-f", oracle, "-t", "json"], text)
    got = run([str(PANDADOWN), "-f", fmt, "-t", "json"], text)
    if want is None:
        return None  # pandoc refused (e.g. bad YAML): skip
    if got is None or not same(json.loads(got), json.loads(want)):
        return (fmt, text, want, got or "<pandadown failed>")
    return None


def main() -> None:
    ap = argparse.ArgumentParser()
    ap.add_argument("-n", type=int, default=2000)
    ap.add_argument("--seed", type=int, default=1)
    ap.add_argument("--real", nargs="*", default=[])
    ap.add_argument("--formats", default=",".join(FORMATS))
    ap.add_argument("--neutral", action="store_true")
    ap.add_argument("--classify", action="store_true")
    ap.add_argument("--against", choices=["markdown", "commonmark_x"], default="markdown")
    args = ap.parse_args()
    formats = args.formats.split(",")
    subprocess.run(["cargo", "build", "--release", "-q"], cwd=ROOT, check=True)

    jobs: list[tuple[str, str, bool]] = []
    rng = random.Random(args.seed)
    inputs = corpus()
    for _ in range(args.n):
        jobs.append((random_doc(rng, inputs), rng.choice(formats), True))
    for d in args.real:
        for p in sorted(Path(d).rglob("*")):
            if p.suffix in (".md", ".txt", ".markdown") and p.is_file():
                try:
                    text = p.read_text(encoding="utf-8")
                except UnicodeDecodeError:
                    continue
                for fmt in formats:
                    jobs.append((text, fmt, False))

    with ThreadPoolExecutor(max_workers=16) as pool:
        results = list(pool.map(lambda j: compare(j[0], j[1], args.neutral, j[2], args.against), jobs))
    bad = sorted((r for r in results if r), key=lambda r: len(r[1]))
    out = ROOT / "target" / "difftest"
    out.mkdir(parents=True, exist_ok=True)
    for f in out.glob("*"):
        f.unlink()
    for i, (fmt, text, want, got) in enumerate(bad):
        (out / f"{i:04}.{fmt}.md").write_text(text)
        (out / f"{i:04}.{fmt}.pandoc.json").write_text(want)
        (out / f"{i:04}.{fmt}.pandadown.json").write_text(got)
    print(f"{len(bad)} of {len(jobs)} differ; see {out}")
    if args.classify:
        from diffclass import NAMES, classify_pieces

        with ThreadPoolExecutor(max_workers=16) as pool:
            classes = list(pool.map(lambda r: classify_pieces(r[1], r[0]), bad))
        counts: dict[str, int] = {}
        lines = []
        for i, (found, ok) in enumerate(classes):
            key = " + ".join(found + ([] if ok else ["unexplained"]))
            counts[key] = counts.get(key, 0) + 1
            lines.append(f"{i:04} {key}")
        (out / "classes.txt").write_text("\n".join(lines) + "\n")
        for key, n in sorted(counts.items(), key=lambda kv: -kv[1]):
            print(f"{n:5}  {key}")
        for c in sorted({c for found, _ in classes for c in found}, key=lambda c: (len(c), c)):
            print(f"  {c}: {NAMES.get(c, c)}")
        unexplained = sum(1 for _, ok in classes if not ok)
        print(f"{unexplained} unexplained; see {out / 'classes.txt'}")
        sys.exit(1 if unexplained else 0)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    main()

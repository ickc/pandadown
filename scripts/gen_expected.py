#!/usr/bin/env python3
"""Generate tests/expected/*.json: what pandoc (the oracle) makes of each test.

Every case is a markdown input and a pandoc format (with extensions); pandoc
gives its AST (JSON) and its HTML (html5, MathJax, no highlighting, line
breaks preserved). The Rust tests compare pandadown against these, so they need
no pandoc.

    pixi run gen-expected
    pixi run gen-expected --fill

pandoc's own tests (its test/command/*.md that read commonmark or gfm) are
not committed: scripts/fetch_pandoc_tests.py fetches them and makes their
expected outputs in target/ with `pandoc_command_cases` and `oracle` below.

pfm's specs (tests/data/pandoc/EXT.md) read as pfm; their oracle is
`pandoc -f markdown`. An example marked `example deviation` has a third
section: markdown that pandoc reads as pfm should read the first (so even a
deviation's expected output is pandoc's); `example deviation html`, one
whose HTML is what pfm's should be (the AST is pandoc's for the first);
`example deviation native`, pandoc's native AST that pfm should give, for
an AST no markdown gives (pfm's own table_width_attributes, grid_tables_x,
table_captions_x). Each deviation names what it shows after the marker:
the number of its entry in DEVIATIONS.md (`example deviation 25`,
`example deviation native 41`), or the pfm extension of its own
(`example deviation native grid_tables_x`). A spec read
other than as pfm with its extension says so in a line
`<!-- format: pfm-table_width_attributes -->`. `--fill` writes pandoc's HTML into
each example of those specs, so that they read as a spec, and reports the
examples that are not dialect-neutral: with the extension off, pandoc's
markdown and CommonMark (with the same extensions) read them differently, so
`-f markdown` is no oracle for them until each is checked by hand (then
marked `example checked`). smart is off on both sides of that comparison:
pfm's smart is markdown's (a non-breaking space after `p.` and the like).
"""

from __future__ import annotations

import json
import re
import shlex
import subprocess
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
DATA = ROOT / "tests" / "data"
OUT = ROOT / "tests" / "expected"

HTML_ARGS = [
    "-t",
    "html5",
    "--math-method=mathjax",
    "--syntax-highlighting=none",
    "--wrap=preserve",
]

# test file -> the extensions it tests (as commonmark-extensions' test driver)
EXT_FILES = {
    "smart": "+smart",
    "hard_line_breaks": "+hard_line_breaks",
    "strikethrough": "+strikeout",
    "superscript": "+superscript",
    "subscript": "+subscript",
    "pipe_tables": "+pipe_tables",
    "footnotes": "+footnotes",
    "math": "+tex_math_dollars",
    "emoji": "+emoji",
    "autolinks": "+autolink_bare_uris",
    "definition_lists": "+definition_lists",
    "fancy_lists": "+fancy_lists",
    "task_lists": "+task_lists",
    "attributes": "+attributes",
    "raw_attribute": "+raw_attribute",
    "bracketed_spans": "+bracketed_spans",
    "fenced_divs": "+fenced_divs",
    "auto_identifiers": "+gfm_auto_identifiers+attributes",
    "auto_identifiers_ascii": "+gfm_auto_identifiers+ascii_identifiers+attributes",
    "implicit_heading_references": "+gfm_auto_identifiers+attributes+implicit_header_references",
    "wikilinks_title_before_pipe": "+wikilinks_title_before_pipe",
    "wikilinks_title_after_pipe": "+wikilinks_title_after_pipe",
    "alerts": "+alerts",
}

FENCE = "`" * 32
# `example`, `example checked`, or `example deviation [html|native] WHAT`:
# WHAT is the entry of DEVIATIONS.md (its number) or the pfm extension of
# its own that the example shows (tests/deviations.rs checks it)
MARKER = re.compile(
    "^" + FENCE + r" example(?: (?P<kind>checked)|"
    r" (?P<kind_d>deviation)(?: (?P<how>html|native))?(?: (?P<what>[a-z_0-9]+))?)?$"
)

PFM = DATA / "pandoc"


def spec_examples(path: Path):
    """The examples of a file in the CommonMark spec's format.

    Each has its `markdown`, and where its HTML section is (`html_lines`:
    0-based indices of its first line and of the line after it). A deviation (`example deviation`) also has
    `as`: the markdown its expected output is pandoc's for; or (`example
    deviation html`) `as_html`, for its HTML only.
    """
    lines = path.read_text(encoding="utf-8").split("\n")
    section = ""
    i = 0
    n = 0
    while i < len(lines):
        line = lines[i]
        marker = MARKER.match(line)
        if marker:
            start = i + 1
            parts: list[list[str]] = [[]]
            bounds = [start]
            i += 1
            while lines[i] != FENCE:
                if lines[i] == ".":
                    parts.append([])
                    bounds.append(i + 1)
                else:
                    parts[-1].append(lines[i])
                i += 1
            bounds.append(i + 1)
            n += 1

            def text(part: list[str]) -> str:
                return ("\n".join(part) + "\n" if part else "").replace("→", "\t")

            case = {
                "example": n,
                "line": start,
                "section": section,
                "markdown": text(parts[0]),
                "html_lines": (bounds[1], bounds[2] - 1),
            }
            case["checked"] = marker.group("kind") == "checked"
            if marker.group("kind_d"):
                if len(parts) != 3:
                    raise ValueError(f"{path}:{start}: a deviation needs a third section")
                key = {"html": "as_html", "native": "as_native"}.get(marker.group("how"), "as")
                case[key] = text(parts[2])
            yield case
        elif line.startswith("#"):
            section = line.lstrip("#").strip()
        i += 1


def pfm_extensions() -> dict[str, bool]:
    """pfm's extensions and whether each is on by default (EXTENSIONS.md)."""
    exts = {}
    for line in (PFM / "EXTENSIONS.md").read_text(encoding="utf-8").split("\n"):
        cells = [c.strip() for c in line.split("|")[1:-1]]
        if len(cells) == 4 and cells[1] in "+-" and cells[0] != "extension":
            exts[cells[0]] = cells[1] == "+"
    return exts


def pfm_cases():
    """(extension, its cases) for each spec in tests/data/pandoc/; `core`
    is pfm itself, where markdown differs outside any extension."""
    defaults = pfm_extensions()
    for path in sorted(PFM.glob("*.md")):
        name = path.stem
        if name == "EXTENSIONS":
            continue
        fmt = "pfm" if defaults.get(name, True) else f"pfm+{name}"
        m = re.search(r"^<!-- format: (\S+) -->$", path.read_text(encoding="utf-8"), re.M)
        if m:
            fmt = m.group(1)
        yield name, [{**c, "format": fmt} for c in spec_examples(path)]


# pfm's own extensions, which pandoc doesn't have
PFM_OWN = r"[+-](table_width_attributes|grid_tables_x|table_captions_x|smart_x|table_syntax)"


def oracle_format(fmt: str) -> str:
    """pandoc's format for ours: pfm's oracle is pandoc's markdown, without
    latex_macros (pfm keeps a definition as raw TeX and expands nothing), and
    without pfm's own extensions."""
    if not fmt.startswith("pfm"):
        return fmt
    return "markdown" + re.sub(PFM_OWN, "", fmt[3:]) + "-latex_macros"


CMD = re.compile(r"^% pandoc (.*)$")


def pandoc_command_cases(src: Path):
    """pandoc's test/command cases that read commonmark or gfm into one
    document (`src`: a folder with pandoc's test/command/ in it)."""
    for path in sorted((src / "test" / "command").glob("*.md")):
        lines = path.read_text(encoding="utf-8").split("\n")
        i = 0
        while i < len(lines):
            m = CMD.match(lines[i])
            if not m:
                i += 1
                continue
            start = i + 1
            try:
                args = shlex.split(m.group(1))
            except ValueError:
                args = ["--unparsable"]
            body = []
            i += 1
            while i < len(lines) and lines[i] != "^D":
                body.append(lines[i])
                i += 1
            i += 1
            fmt = None
            ok = True
            j = 0
            while j < len(args):
                a = args[j]
                if a in ("-f", "--from", "-r", "--read"):
                    fmt = args[j + 1]
                    j += 2
                elif a in ("-t", "--to", "-w", "--write"):
                    j += 2
                elif a.startswith("--columns") or a in ("--ascii",):
                    j += 1 if "=" in a or a == "--ascii" else 2
                else:
                    ok = False
                    break
            if ok and fmt and re.match(r"^(commonmark|commonmark_x|gfm)([+-]|$)", fmt):
                yield {
                    "example": f"{path.name}:{start}",
                    "line": start,
                    "section": path.name,
                    "markdown": "\n".join(body) + "\n",
                    "format": fmt,
                }


def run(pandoc: str, fmt: str, markdown: str, args: list[str]) -> str:
    p = subprocess.run(
        [pandoc, "-f", fmt, *args],
        input=markdown.encode(),
        capture_output=True,
        check=False,
    )
    if p.returncode != 0:
        raise RuntimeError(f"pandoc -f {fmt} failed: {p.stderr.decode()}")
    return p.stdout.decode()


def oracle(pandoc: str, case: dict) -> dict:
    fmt = oracle_format(case["format"])
    md = case.get("as", case["markdown"])
    if "as_native" in case:
        fmt, md = "native", case["as_native"]
    ast = json.loads(run(pandoc, fmt, md, ["-t", "json"]))
    html = run(pandoc, fmt, case.get("as_html", md), HTML_ARGS)
    case = {k: v for k, v in case.items() if k not in ("html_lines", "checked", "as_native")}
    return {**case, "ast": ast, "html": html}


# commonmark's names for the extensions of markdown's that commonmark_x has
CMX = [
    "attributes", "bracketed_spans", "definition_lists", "fancy_lists",
    "fenced_divs", "footnotes", "implicit_figures", "implicit_header_references",
    "pipe_tables", "raw_attribute", "raw_html", "smart", "strikeout",
    "subscript", "superscript", "task_lists", "tex_math_dollars",
    "yaml_metadata_block", "gfm_auto_identifiers",
]
# markdown's on-by-default extensions that commonmark lacks
NEW = [name for name, kind in (
    (c[0], c[2]) for c in (
        [x.strip() for x in line.split("|")[1:-1]]
        for line in (PFM / "EXTENSIONS.md").read_text(encoding="utf-8").split("\n")
        if line.startswith("| ") and not line.startswith("| extension")
    )
) if kind in ("new", "out")]


def neutral(pandoc: str, ext: str, md: str) -> bool:
    """With `ext` and markdown's other new extensions off, do pandoc's
    markdown and CommonMark (with the same extensions as far as it has them)
    read `md` the same? Then `-f markdown` is an oracle for pfm on it."""
    off = "".join(f"-{e}" for e in NEW if e != ext) + (f"-{ext}" if ext in pfm_extensions() else "")
    off = re.sub(PFM_OWN, "", off)
    a = json.loads(run(pandoc, f"markdown+gfm_auto_identifiers-auto_identifiers-smart{off}", md, ["-t", "json"]))
    b = json.loads(run(pandoc, "commonmark+" + "+".join(e for e in CMX if e != "smart"), md, ["-t", "json"]))
    return a["blocks"] == b["blocks"]


def fill(pandoc: str) -> None:
    """Write pandoc's HTML into pfm's specs; report examples not neutral."""
    for name, cases in pfm_cases():
        path = PFM / f"{name}.md"
        lines = path.read_text(encoding="utf-8").split("\n")
        with ThreadPoolExecutor(max_workers=16) as pool:
            done = list(pool.map(lambda c: (c, oracle(pandoc, c)["html"], neutral(pandoc, name, c["markdown"])), cases))
        # last first, so that earlier line numbers stay put
        for case, html, ok in reversed(done):
            a, b = case["html_lines"]
            lines[a:b] = html.rstrip("\n").split("\n")
            deviation = any(k in case for k in ("as", "as_html", "as_native"))
            if not ok and not case["checked"] and not deviation:
                print(f"{path.name}:{case['line']}: example {case['example']} is not dialect-neutral")
        path.write_text("\n".join(lines), encoding="utf-8")
        print(f"{path.name}: {len(cases)} examples")


def main() -> None:
    pandoc = "pandoc"
    if sys.argv[1:] == ["--fill"]:
        fill(pandoc)
        return
    version = subprocess.run([pandoc, "--version"], capture_output=True, text=True).stdout.split("\n")[0]
    suites: dict[str, list[dict]] = {}

    spec = list(spec_examples(DATA / "spec.txt"))
    regression = list(spec_examples(DATA / "regression.md"))
    for fmt in ("commonmark", "commonmark_x", "gfm"):
        suites[f"spec.{fmt}"] = [{**c, "format": fmt} for c in spec]
        suites[f"regression.{fmt}"] = [{**c, "format": fmt} for c in regression]
    for name, exts in EXT_FILES.items():
        cases = list(spec_examples(DATA / "ext" / f"{name}.md"))
        suites[f"ext.{name}"] = [{**c, "format": "commonmark" + exts} for c in cases]
        suites[f"ext.{name}.commonmark_x"] = [{**c, "format": "commonmark_x"} for c in cases]
    for name, cases in pfm_cases():
        suites[f"pfm.{name}"] = cases

    OUT.mkdir(parents=True, exist_ok=True)
    with ThreadPoolExecutor(max_workers=16) as pool:
        for name, cases in suites.items():
            results = list(pool.map(lambda c: oracle(pandoc, c), cases))
            doc = {"pandoc": version, "html_args": HTML_ARGS, "cases": results}
            (OUT / f"{name}.json").write_text(
                json.dumps(doc, ensure_ascii=False, indent=1) + "\n", encoding="utf-8"
            )
            print(f"{name}: {len(results)}")


if __name__ == "__main__":
    main()

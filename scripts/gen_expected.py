#!/usr/bin/env python3
"""Generate tests/expected/*.json: what pandoc (the oracle) makes of each test.

Every case is a markdown input and a pandoc format (with extensions); pandoc
gives its AST (JSON) and its HTML (html5, MathJax, no highlighting, line
breaks preserved). The Rust tests compare pandadown against these, so they need
no pandoc.

    pixi run gen-expected
    pixi run gen-expected --fill
    pixi run gen-expected --check   # writes nothing; fails if either would change a file

pandoc's own tests (its test/command/*.md that read commonmark or gfm) are
not committed: scripts/fetch_pandoc_tests.py fetches them and makes their
expected outputs in target/ with `pandoc_command_cases` and `oracle` below.

pfm's specs (tests/data/pandoc/EXT.md) read as pfm. pfm is commonmark_x
plus pandoc's markdown's extensions that commonmark_x lacks (DESIGN.md,
"Which reading wins"; Kolen, 2026-12-16), so there are two oracles:

- `pandoc -f commonmark_x`, for syntax commonmark_x reads (the specs of
  its extensions, `core.md`): with implicit_figures on, as pfm, and the
  spec's own `+ext`/`-ext` where commonmark_x has them. pfm's headings'
  identifiers are pandoc's own (auto_identifiers, kept on purpose), so
  commonmark_x reads without identifiers, and each heading with none of
  its own gets the one `pandoc -f markdown` gives a heading of its text
  (`oracle_ast`).
- `pandoc -f markdown` (without latex_macros, with pfm's dialect: the
  dialect extensions as commonmark_x's, alerts and emoji on), for
  markdown's extensions that commonmark_x lacks (citations, raw TeX, grid
  tables...), on examples whose other syntax both read the same
  (dialect-neutral).

A spec's oracle is its kind's in EXTENSIONS.md (`cmx` and `same`, and
`core.md`: commonmark_x; else markdown), or what a line
`<!-- oracle: markdown -->` in it says; an example may name its own after
its marker (`example oracle=markdown`, `example checked oracle=markdown`),
and its own format after that (`example format=pfm-lists_without_preceding_blankline`).

An example marked `example deviation` has a third section: input that
the oracle reads as pfm should read the first (so even a deviation's
expected output is pandoc's); `example deviation html`, one whose HTML is
what pfm's should be (the AST is pandoc's for the first); `example
deviation native`, pandoc's native AST that pfm should give, for an AST
no reader gives (pfm's own table_width_attributes, grid_tables_x,
table_captions_x). Each deviation names what it shows after the marker:
the number of its entry in DEVIATIONS.md (`example deviation 25`,
`example deviation native 41`), or the pfm extension of its own
(`example deviation native grid_tables_x`). A spec read other than as pfm
with its extension says so in a line `<!-- format:
pfm-table_width_attributes -->`. `--fill` writes pandoc's HTML into each
example of those specs, so that they read as a spec, and reports the
markdown-oracled examples that are not dialect-neutral: with the
extension off, pandoc's markdown and commonmark_x read them differently,
so `-f markdown` is no oracle for them until each is checked by hand
(then marked `example checked`).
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
# its own that the example shows (tests/deviations.rs checks it); then,
# for pfm's specs, `oracle=markdown` or `oracle=commonmark_x` if the
# example's oracle is not its spec's
MARKER = re.compile(
    "^" + FENCE + r" example(?: (?P<kind>checked)|"
    r" (?P<kind_d>deviation)(?: (?P<how>html|native))?(?: (?P<what>(?!oracle=)[a-z_0-9]+))?)?"
    r"(?: oracle=(?P<oracle>markdown|commonmark_x))?(?: format=(?P<format>\S+))?$"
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
            if marker.group("oracle"):
                case["oracle"] = marker.group("oracle")
            if marker.group("format"):
                case["format"] = marker.group("format")
            if marker.group("kind_d"):
                if len(parts) != 3:
                    raise ValueError(f"{path}:{start}: a deviation needs a third section")
                key = {"html": "as_html", "native": "as_native"}.get(marker.group("how"), "as")
                case[key] = text(parts[2])
            yield case
        elif line.startswith("#"):
            section = line.lstrip("#").strip()
        i += 1


def extension_table() -> dict[str, tuple[bool, str]]:
    """pfm's extensions: whether each is on by default, and its kind
    (EXTENSIONS.md)."""
    exts = {}
    for line in (PFM / "EXTENSIONS.md").read_text(encoding="utf-8").split("\n"):
        cells = [c.strip() for c in line.split("|")[1:-1]]
        if len(cells) == 4 and cells[1] in ("+", "-") and cells[0] != "extension":
            exts[cells[0]] = (cells[1] == "+", cells[2])
    return exts


def pfm_extensions() -> dict[str, bool]:
    """pfm's extensions and whether each is on by default (EXTENSIONS.md)."""
    return {k: on for k, (on, _) in extension_table().items()}


def pfm_cases():
    """(extension, its cases) for each spec in tests/data/pandoc/; `core`
    is pfm itself, outside any extension. Each case has its format and
    its oracle (`markdown` or `commonmark_x`)."""
    table = extension_table()
    for path in sorted(PFM.glob("*.md")):
        name = path.stem
        if name == "EXTENSIONS":
            continue
        on, kind = table.get(name, (True, "cmx"))
        fmt = "pfm" if on else f"pfm+{name}"
        text = path.read_text(encoding="utf-8")
        m = re.search(r"^<!-- format: (\S+) -->$", text, re.M)
        if m:
            fmt = m.group(1)
        oracle = "commonmark_x" if kind in ("cmx", "same") else "markdown"
        m = re.search(r"^<!-- oracle: (markdown|commonmark_x) -->$", text, re.M)
        if m:
            oracle = m.group(1)
        yield name, [{"oracle": oracle, **c, "format": c.get("format", fmt)} for c in spec_examples(path)]


# pfm's defaults where they are not markdown's, for the markdown oracle:
# commonmark_x's dialect and its alerts and emoji (EXTENSIONS.md). Not
# -all_symbols_escapable: markdown without it escapes less than CommonMark
# (not `@`, `~`, ...), with it all of CommonMark's and more, which the
# examples keep clear of.
PFM_DIALECT = (
    "-blank_before_header-blank_before_blockquote"
    "+lists_without_preceding_blankline+alerts+emoji"
)


# pfm's own extensions, which pandoc doesn't have
PFM_OWN = r"[+-](table_width_attributes|grid_tables_x|table_captions_x|smart_x|escaped_spaces|source_syntax|table_syntax)"


def oracle_format(fmt: str, oracle: str = "markdown") -> str:
    """pandoc's format for ours. For pfm: pandoc's markdown without
    latex_macros (pfm keeps a definition as raw TeX and expands nothing),
    and without pfm's own extensions; or commonmark_x with implicit
    figures (pfm's default) and the format's `+ext`/`-ext` that
    commonmark_x has."""
    if not fmt.startswith("pfm"):
        return fmt
    exts = re.sub(PFM_OWN, "", fmt[3:])
    if oracle == "markdown":
        # (pandoc lets a `+ext` win over a `-ext` whatever their order, so
        # an extension the format turns off is left out of the dialect)
        dialect = PFM_DIALECT
        for name in re.findall(r"-([a-z_]+)", exts):
            dialect = dialect.replace("+" + name, "")
        return "markdown" + dialect + exts + "-latex_macros"
    out = "commonmark_x+implicit_figures-gfm_auto_identifiers"
    for sign, name in re.findall(r"([+-])([a-z_]+)", exts):
        if name in COMMONMARK_EXTS:
            out += sign + name
    return out


# the extensions pandoc's commonmark_x accepts
COMMONMARK_EXTS = {
    "alerts", "ascii_identifiers", "attributes", "autolink_bare_uris",
    "bracketed_spans", "definition_lists", "east_asian_line_breaks", "emoji",
    "fancy_lists", "fenced_divs", "footnotes", "gfm_auto_identifiers",
    "hard_line_breaks", "implicit_figures", "implicit_header_references",
    "pipe_tables", "raw_attribute", "raw_html", "rebase_relative_paths",
    "smart", "sourcepos", "strikeout", "subscript", "superscript",
    "task_lists", "tex_math_dollars", "tex_math_gfm",
    "wikilinks_title_after_pipe", "wikilinks_title_before_pipe",
    "yaml_metadata_block",
}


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


def headers(x, out):
    """Every `Header` of pandoc's JSON, in document order."""
    if isinstance(x, dict):
        if x.get("t") == "Header":
            out.append(x)
        for v in x.values():
            headers(v, out)
    elif isinstance(x, list):
        for v in x:
            headers(v, out)
    return out


def heading_text(x) -> str:
    """A heading's text, as its identifier is made from it: its words,
    code and math, whitespace as single spaces (the invisible separator
    left out)."""

    def go(x) -> str:
        if isinstance(x, list):
            return "".join(go(e) for e in x)
        if isinstance(x, dict):
            t = x.get("t")
            if t == "Str":
                return x["c"].replace("\u2063", "")
            if t in ("Space", "SoftBreak", "LineBreak"):
                return " "
            if t in ("Code", "Math"):
                return x["c"][1]
            if t in ("Link", "Image"):
                return go(x["c"][1])
            if t in ("RawInline", "Note"):
                return ""
            return go(x.get("c"))
        return ""

    return " ".join(go(x).split())


def oracle_ast(pandoc: str, fmt: str, oracle_name: str, md: str, strict: bool = False):
    """The oracle's AST for pfm's `fmt`, and whether its identifiers were
    made here: with commonmark_x (read without identifiers), each heading
    with no identifier of its own gets the one pandoc's markdown gives a
    heading of its text (pfm's identifiers are pandoc's: auto_identifiers),
    found by writing the headings, in order, as markdown and reading them
    back."""
    ast = json.loads(run(pandoc, oracle_format(fmt, oracle_name), md, ["-t", "json"]))
    if oracle_name != "commonmark_x" or not fmt.startswith("pfm"):
        return ast, False
    if "-auto_identifiers" in fmt or "+gfm_auto_identifiers" in fmt:
        return ast, False
    mine = headers(ast, [])
    if not mine:
        return ast, False
    # (an invisible separator, U+2063, after each heading's text, which
    # the identifier drops: so that no text at a heading's end reads back
    # as its attributes)
    # Written and read without smart, so that dashes and quotes stay the
    # characters they are; links' titles left out (pandoc 3.14's markdown
    # writer does not escape a `"` in one).
    def untitled(x):
        if isinstance(x, list):
            return [untitled(e) for e in x]
        if isinstance(x, dict):
            if x.get("t") in ("Link", "Image"):
                return {**x, "c": [x["c"][0], untitled(x["c"][1]), [x["c"][2][0], ""]]}
            return {k: untitled(v) for k, v in x.items()}
        return x

    doc = dict(ast, blocks=[
        {"t": "Header", "c": [h["c"][0], [h["c"][1][0], [], []], untitled(h["c"][2]) + [{"t": "Str", "c": "\u2063"}]]}
        for h in mine
    ])
    text = run(pandoc, "json", json.dumps(doc), ["-t", "markdown-smart"])
    # (and without citations: pandoc's writer leaves a `@` in text bare)
    # (and without raw TeX where the format has none: the writer's `\\`
    # before a command in a superscript reads back as raw TeX)
    read = (
        "markdown-smart-citations"
        + ("+ascii_identifiers" if "+ascii_identifiers" in fmt else "")
        + ("-raw_tex" if "-raw_tex" in fmt else "")
    )
    theirs = headers(json.loads(run(pandoc, read, text, ["-t", "json"])), [])
    if len(theirs) != len(mine):
        print(f"{fmt}: the headings of {md!r} read back otherwise", file=sys.stderr)
        return ast, False
    # (strict: a heading whose text pandoc's markdown writer does not write
    # back, a link's destination ending in a backslash or holding
    # parentheses, gives no oracle)
    if strict and any(heading_text(a["c"][2]) != heading_text(b["c"][2]) for a, b in zip(mine, theirs)):
        raise ValueError("the headings read back otherwise")
    # implicit header references: commonmark_x without identifiers links
    # to `#`; with gfm's, to the heading's gfm identifier, which maps to
    # pandoc's (a heading of its own identifier keeps it)
    gfm = json.loads(run(pandoc, oracle_format(fmt, oracle_name).replace("-gfm_auto_identifiers", ""), md, ["-t", "json"]))
    ids = {}
    for a, g, b in zip(mine, headers(gfm, []), theirs):
        if not a["c"][1][0]:
            ids[g["c"][1][0]] = b["c"][1][0]
            a["c"][1][0] = b["c"][1][0]
    relink(ast, gfm, ids)
    return ast, True


def relink(x, g, ids: dict) -> None:
    """Each link or image to `#` in `x` that is one to `#id` in `g` (the same
    document read with gfm's identifiers) made a link to `#ids[id]`."""
    if isinstance(x, dict) and isinstance(g, dict):
        if x.get("t") in ("Link", "Image") and g.get("t") == x.get("t"):
            url, gurl = x["c"][2][0], g["c"][2][0]
            if url == "#" and gurl.startswith("#") and gurl[1:] in ids:
                x["c"][2][0] = "#" + ids[gurl[1:]]
        for k in x:
            if k in g:
                relink(x[k], g[k], ids)
    elif isinstance(x, list) and isinstance(g, list) and len(x) == len(g):
        for a, b in zip(x, g):
            relink(a, b, ids)


def oracle(pandoc: str, case: dict) -> dict:
    which = case.get("oracle", "markdown")
    md = case.get("as", case["markdown"])
    if "as_native" in case:
        ast = json.loads(run(pandoc, "native", case["as_native"], ["-t", "json"]))
        html = run(pandoc, "native", case["as_native"], HTML_ARGS)
    else:
        ast, replaced = oracle_ast(pandoc, case["format"], which, md)
        fmt = oracle_format(case["format"], which)
        if "as_html" in case:
            html = run(pandoc, fmt, case["as_html"], HTML_ARGS)
        elif replaced:
            html = run(pandoc, "json", json.dumps(ast), HTML_ARGS)
        else:
            html = run(pandoc, fmt, md, HTML_ARGS)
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


def neutral(pandoc: str, ext: str, md: str, dialect: str = PFM_DIALECT) -> bool:
    """With `ext` and markdown's other new extensions off, do pandoc's
    markdown (with pfm's dialect defaults, as the markdown oracle; or
    `dialect`) and commonmark_x (with the same extensions as far as it has
    them) read `md` the same? Then `-f markdown` is an oracle for pfm on
    it."""
    # (markdown has no `attributes`)
    off = "".join(f"-{e}" for e in NEW if e != ext) + (f"-{ext}" if ext in pfm_extensions() and ext != "attributes" else "")
    off = re.sub(PFM_OWN, "", off)
    a = json.loads(run(pandoc, f"markdown{dialect}+gfm_auto_identifiers-auto_identifiers{off}", md, ["-t", "json"]))
    b = json.loads(run(pandoc, "commonmark+" + "+".join(CMX), md, ["-t", "json"]))
    return a["blocks"] == b["blocks"]


def fill(pandoc: str, check: bool = False) -> list[str]:
    """Write pandoc's HTML into pfm's specs; report examples not neutral.
    With `check`, write nothing: the specs that would change."""
    changed = []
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
            if not ok and not case["checked"] and not deviation and case["oracle"] == "markdown":
                print(f"{path.name}:{case['line']}: example {case['example']} is not dialect-neutral")
        text = "\n".join(lines)
        if text != path.read_text(encoding="utf-8"):
            changed.append(str(path.relative_to(ROOT)))
        if not check:
            path.write_text(text, encoding="utf-8")
        print(f"{path.name}: {len(cases)} examples")
    return changed


def main() -> None:
    pandoc = "pandoc"
    if sys.argv[1:] == ["--fill"]:
        fill(pandoc)
        return
    check = sys.argv[1:] == ["--check"]
    changed = fill(pandoc, check=True) if check else []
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
            path = OUT / f"{name}.json"
            text = json.dumps(doc, ensure_ascii=False, indent=1) + "\n"
            if check:
                if not path.exists() or path.read_text(encoding="utf-8") != text:
                    changed.append(str(path.relative_to(ROOT)))
            else:
                path.write_text(text, encoding="utf-8")
            print(f"{name}: {len(results)}")
    if check:
        for c in changed:
            print(f"differs from pandoc's output: {c}")
        print(f"--check: {len(changed)} files differ")
        sys.exit(1 if changed else 0)


if __name__ == "__main__":
    main()

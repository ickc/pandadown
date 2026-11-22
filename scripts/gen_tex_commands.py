#!/usr/bin/env python3
"""Generate src/tex_commands.rs: what pfm's raw_tex needs to know of the
LaTeX commands pandoc's markdown reader knows, asked of pandoc
(`markdown-latex_macros`) for every command and environment named in
public documentation of LaTeX, its packages, KaTeX and MathJax, and in
this repository's test inputs. A command in no list takes every brace
group after it and is not an inline command (src/tex.rs;
cleanroom/notes/raw-tex.md).

    pixi run python scripts/gen_tex_commands.py   # then cargo fmt

At a new pandoc release, run it again (sources are cached in
target/sources/; delete them to fetch the latest) and read the diff.
"""

import json
import re
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sources import ROOT, fetch, header, pandoc_json, rust_list, test_inputs  # noqa: E402

GH = "https://raw.githubusercontent.com"
CTAN = "https://mirrors.ctan.org"
LATEX = f"{GH}/latex3/latex2e/release-2026-11-01"
LATEX_TREE = "https://api.github.com/repos/latex3/latex2e/git/trees/release-2026-11-01?recursive=1"
MATHJAX = f"{GH}/mathjax/MathJax-docs/v4.1/input/tex/macros/index.rst"
SOURCES = [
    (f"{GH}/KaTeX/KaTeX/v0.19.1/docs/support_table.md", "KaTeX's supported functions; MIT"),
    (MATHJAX, "MathJax's TeX commands and environments; Apache-2.0"),
    ("https://mirrors.ctan.org/info/latex2e-help-texinfo/latex2e.texi", "LaTeX2e unofficial reference manual; its own permissive licence"),
    (f"{LATEX}/base/doc/usrguide.tex", "LaTeX for authors (the LaTeX Project); LPPL 1.3c"),
    (LATEX_TREE, "LaTeX's own source: every base/lt*.dtx and required/**.dtx there; LPPL 1.3c"),
    (f"{LATEX}/required/amsmath/amsldoc.tex", "the amsmath user's guide; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/biblatex/doc/biblatex.tex", "biblatex's manual; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/natbib/natbib.dtx", "natbib; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/siunitx/siunitx.tex", "siunitx's manual; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/hyperref/doc/hyperref-doc.tex", "hyperref's manual; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/acronym/acronym.dtx", "acronym; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/glossaries/glossaries-user.tex", "glossaries' user manual; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/csquotes/csquotes.tex", "csquotes' manual; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/etoolbox/etoolbox.tex", "etoolbox's manual; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/listings/listings.dtx", "listings; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/xcolor/xcolor.dtx", "xcolor; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/ulem/ulem.sty", "ulem; LPPL"),
    (f"{CTAN}/macros/unicodetex/latex/polyglossia/doc/polyglossia.tex", "polyglossia's manual; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/required/babel/base/babel.dtx", "babel; LPPL 1.3c"),
    (f"{CTAN}/fonts/fontawesome5/tex/fontawesome5-mapping.def", "fontawesome5's icon names; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/breqn/breqn.dtx", "breqn; LPPL 1.3c"),
    (f"{CTAN}/macros/latex/contrib/cleveref/cleveref.dtx", "cleveref; LPPL 1.2"),
    ("tests/data", "this repository's test inputs"),
]
# documentation's commands that name a command
DOC_CS = "cs|cn|cmd|cmditem|cmddef|csitem|prm"
OUT = ROOT / "src" / "tex_commands.rs"


def kernel(path: str) -> bool:
    return path.endswith(".dtx") and (path.startswith("base/lt") or path.startswith("required/"))


def candidates() -> tuple[set[str], set[str]]:
    """Commands and environments."""
    texts = [fetch(url) for url, _ in SOURCES if url.startswith("http") and url != LATEX_TREE]
    texts += [fetch(f"{LATEX}/{f['path']}") for f in json.loads(fetch(LATEX_TREE))["tree"] if kernel(f["path"])]
    texts += [test_inputs()]
    # `\\name`, and (in documentation) `\\cs{name}` and the like
    commands = {c for t in texts for c in re.findall(r"\\([A-Za-z]+\*?)", t)}
    commands |= {c for t in texts for c in re.findall(rf"\\(?:{DOC_CS})\{{([A-Za-z]+\*?)\}}", t)}
    envs = {e for t in texts for e in re.findall(r"\\(?:begin@?|env)\{([A-Za-z]+\*?)@?\}", t)}
    # (MathJax's list of environments)
    envs |= set(re.findall(r"^   \* - ``([A-Za-z]+\*?)``", fetch(MATHJAX).split("\nEnvironments\n")[1], re.M))
    # (`\\begin` and `\\end` are environments', read apart)
    return commands - {"begin", "end"}, envs


def raws(src: str) -> list[str]:
    return [x["c"][1] for b in pandoc_json(src) if b["t"] == "Para" for x in b["c"] if x["t"] == "RawInline"]


def classify(name: str) -> tuple[str, str, bool, bool]:
    """(arguments: zero, one or all; alone on a line: inline or not; whether
    it takes options in brackets before its groups)"""
    r = raws(f"a \\{name}{{x}}{{y}} b\n")
    if r and r[0].endswith("{x}{y}"):
        args = "all"
    elif r and r[0].endswith("{x}"):
        args = "one"
    elif r:
        args = "zero"
    else:
        args = "all"  # not raw in a paragraph: pandoc's own reading
    alone = pandoc_json(f"\\{name}\n" if args == "zero" else f"\\{name}{{x}}\n")
    inline = len(alone) == 1 and alone[0]["t"] == "Para"
    r = raws(f"a \\{name}[o]{{x}} b\n")
    # a command pandoc reads takes `[` as its argument, unless it reads options
    opts = args == "zero" or not r or "[o]" in r[0]
    return name, args, inline, opts


# a definition with `\C`, then a use of what it defines
DEFINITIONS = [
    ("\\C{\\foo}{bar}", "\\foo $\\foo$"),
    ("\\C\\foo{bar}", "\\foo"),
    ("\\C\\foo{}{bar}", "\\foo"),
    ("\\C{foo}{bar}{baz}", "\\begin{foo}x\\end{foo}"),
    ("\\C{foo}{}{bar}{baz}", "\\begin{foo}x\\end{foo}"),
    ("\\C\\foo\\relax", "\\foo x"),
    ("\\C{foo}{center}", "\\begin{foo}x\\end{foo}"),
    ("\\C\\iffoo", "\\footrue"),
]
UNKNOWN = "zzzunknown"


MARK = {"t": "Para", "c": [{"t": "Str", "c": "MARK"}]}


def definition(c: str, d: str, use: str) -> list | None:
    """pandoc's reading of a use after the definition `d` with `\\c` (None
    if `\\c` took the rest)."""
    bs = pandoc_json(d.replace("\\C", "\\" + c) + "\n\nMARK\n\n" + use + "\n", "markdown")
    return bs[bs.index(MARK) + 1 :] if MARK in bs else None


def defines(name: str, unknown: list) -> bool:
    """Whether `\\name` defines a macro, to pandoc: what it defines is
    expanded after it (with latex_macros), which an unknown command's is
    not (`unknown`: those readings); or it is a prefix of definitions:
    alone it is text (`\\global\\relax`), before `\\def` it is one raw TeX
    with the definition, which still defines (`\\global\\def\\foo{bar}`)."""
    if any(definition(name, d, use) not in (u, None) for (d, use), u in zip(DEFINITIONS, unknown)):
        return True
    text = {"t": "Str", "c": f"\\{name}"} in pandoc_json(f"a \\{name}\\relax b\n")[0]["c"]
    one = raws(f"a \\{name}\\def\\foo{{bar}} b\n") == [f"\\{name}\\def\\foo{{bar}}"]
    return text and one and definition(name, "\\C\\def\\foo{bar}", "\\foo") == [{"t": "RawBlock", "c": ["tex", "bar"]}]


def inline_env(env: str) -> bool:
    """An environment alone on a line is a paragraph (math), not a raw block."""
    bs = pandoc_json(f"\\begin{{{env}}}x\\end{{{env}}}\n")
    return len(bs) == 1 and bs[0]["t"] == "Para"


def first_raw(name: str, text: str) -> str | None:
    """The raw TeX that `\\name` begins in the paragraph `w TEXT`."""
    return next((r for r in raws(f"w {text}\n") if r.startswith(f"\\{name}")), None)


def one_arg_kinds(name: str) -> list[str]:
    """How a one-argument command reads what is not a brace group: only
    a group (`\\cite x` is text): BRACED_ARG; then the command alone if
    the argument is missing (`\\b~`): ARG_OPTIONAL; `~` as its argument
    (`\\xspace~`): ARG_ANY; no letter as its argument (`\\input x` is
    `\\input `): ARG_NO_LETTER (cleanroom/notes/raw-tex.md)."""
    letter, tilde = first_raw(name, f"\\{name} x y"), first_raw(name, f"\\{name}~ y")
    kinds = ["BRACED_ARG"] if letter is None else []
    kinds += ["ARG_OPTIONAL"] if tilde == f"\\{name}" else []
    kinds += ["ARG_ANY"] if tilde == f"\\{name}~" else []
    kinds += ["ARG_NO_LETTER"] if letter == f"\\{name} " and tilde != f"\\{name}~" else []
    return kinds


def declaration(name: str) -> bool:
    """A command without arguments that takes the rest of the text (`\\bf
    x⏎y z`), up to the `}` of a group it is in (`{\\bf x} y`)."""
    rest = first_raw(name, f"\\{name} x\ny z") == f"\\{name} x\ny z"
    return rest and first_raw(name, f"{{\\{name} x}} y") == f"\\{name} x"


def def_or_command(name: str) -> bool:
    """A definition command that is read as any other command when no
    definition follows (`\\newif=` is `\\newif`)."""
    return first_raw(name, f"\\{name}= b") is not None


def main() -> None:
    commands, envs = candidates()
    with ThreadPoolExecutor(16) as pool:
        res = list(pool.map(classify, sorted(commands)))
        unknown = [definition(UNKNOWN, d, use) for d, use in DEFINITIONS]
        # (a `*` is read apart from the name: `\newcommand*`)
        names = sorted(n for n in commands if not n.endswith("*"))
        defs = [n for n, d in zip(names, pool.map(lambda n: defines(n, unknown), names)) if d]
        inline_envs = [e for e, i in zip(sorted(envs), pool.map(inline_env, sorted(envs))) if i]
        zero = [n for n, a, _, _ in res if a == "zero"]
        one = [n for n, a, _, _ in res if a == "one"]
        kinds = dict(zip(one, pool.map(one_arg_kinds, one)))
        decls = [n for n, d in zip(zero, pool.map(declaration, zero)) if d and not n.endswith("*")]
        def_cmds = [n for n, d in zip(defs, pool.map(def_or_command, defs)) if d]
    tables = [
        ("ZERO_ARGS", "Commands that take no brace group.", zero),
        ("ONE_ARG", "Commands that take one brace group.", one),
        (
            "NO_OPTIONS",
            "Commands with groups that take no optional argument: a `[` is their argument.",
            [n for n, a, _, o in res if not o],
        ),
        (
            "INLINE",
            "Commands that, alone on a line, are a paragraph, not a raw block.",
            [n for n, _, i, _ in res if i and n not in defs],
        ),
        ("MACRO_DEFS", "Commands that define macros.", defs),
        ("INLINE_ENVS", "Environments that are inline (math), not a raw block.", inline_envs),
        ("DECLARATIONS", "Font declarations: they take the rest of the text, to its end or to a `}`\n/// that closes a group they are in (`\\bf x y`, `{\\bf x} y`).", decls),
        ("DEF_OR_COMMAND", "Macro definitions that are read as any other command when they are no\n/// definition (`\\newif=`); the others are then no raw TeX at all.", def_cmds),
    ]
    docs = {
        "BRACED_ARG": "One-argument commands whose argument must be a brace group (after their\n/// options): `\\cite x` is no raw TeX.",
        "ARG_OPTIONAL": "One-argument commands whose argument may be missing: then the command\n/// alone is raw TeX (`\\b~`), where `\\emph~` is none.",
        "ARG_ANY": "One-argument commands whose argument may be one of TeX's special\n/// characters (`\\xspace~`).",
        "ARG_NO_LETTER": "One-argument commands whose argument may be missing, and is no letter\n/// nor command when it is there (`\\input 1`, `\\input x`).",
    }
    for kind, doc in docs.items():
        tables.append((kind, doc, [n for n in one if kind in kinds[n] and not n.endswith("*")]))
    OUT.write_text(
        header("gen_tex_commands.py", "pandoc's LaTeX commands, as pfm's raw_tex reads them.", SOURCES)
        + "".join(rust_list(name, doc, xs) for name, doc, xs in tables),
        encoding="utf-8",
    )
    print(f"{OUT.name}: {len(commands)} commands, {len(envs)} environments asked")
    print({name: len(xs) for name, _, xs in tables})


if __name__ == "__main__":
    main()

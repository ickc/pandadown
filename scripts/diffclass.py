"""Sort a document that pfm and pandoc's markdown read differently into the
classes that explain it: pfm's base (commonmark_x's dialect, its AST
conventions, its attributes: DEVIATIONS.md, "pfm against pandoc's
markdown"), entries of DEVIATIONS.md, pfm's own extensions, or filed
bugs. Each class is checked, not guessed: it takes its own part of the
difference away (a source rewrite that pfm reads the same, or an
extension off on both sides) and holds only where what pfm read there is
what its rule says (pandoc's commonmark_x, where pfm's base decides;
commonmark.js where commonmark-hs deviates from the spec; the issue's
reproduction). The AST conventions are taken away from both readings
first (`conventions.normalise`), and named where the readings agree only
so. The steps run in order on what the last left; the document is
explained when the two readings agree. What is left is "unexplained". A
long document is cut into the runs of top-level blocks the readings
differ in, each classified alone (`classify_pieces`).

    from diffclass import classify
    classify(text, fmt)  # -> (["dialect", "conventions"], True), or ([...], False)

Used by `difftest.py --classify` and for the private corpus. Needs
commonmark.js (`npm install --prefix target/cmjs commonmark@0.31.2`).
"""

from __future__ import annotations

import json
import re
import subprocess
import sys
import unicodedata
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
sys.path.insert(0, str(ROOT / "scripts"))
import cmjs_check  # noqa: E402
from check_writer import without_widths  # noqa: E402
from conventions import normalise  # noqa: E402

PANDADOWN = ROOT / "target" / "release" / "pandadown"

# What each class is, for the report (DEVIATIONS.md by number, the rest
# by their rule or issue).
NAMES = {
    "dialect": "commonmark_x's dialect (pandoc's commonmark_x reads so)",
    "conventions": "commonmark_x's AST conventions (scripts/conventions.py)",
    "attributes": "commonmark_x's attributes (pandoc's commonmark_x reads them)",
    "alerts": "commonmark_x's alerts (pandoc's commonmark_x reads them)",
    "emoji": "commonmark_x's emoji (pandoc's commonmark_x reads them)",
    "6": "DEVIATIONS 6: an HTML block of the seventh kind does not interrupt a paragraph",
    "9": "DEVIATIONS 9: the rule of three, and what a failed closer leaves, go by the runs' lengths",
    "7": "DEVIATIONS 7: a declaration needs no whitespace after its name",
    "14": "DEVIATIONS 14: a link label holds no brackets",
    "25": "DEVIATIONS 25: simple and multiline tables are not read",
    "33": "DEVIATIONS 33: a character of no width in a grid table goes with the one before it",
    "38": "DEVIATIONS 38: raw TeX does not cross a blank line",
    "46": "DEVIATIONS 46: a title block's inlines see no reference definitions",
    "49": "DEVIATIONS 49: a note reference with no note takes no note number",
    "50": "DEVIATIONS 50: a `*` or `_` that closes nothing in a citation's brackets is text",
    "53": "DEVIATIONS 53: a line block or raw TeX block takes no lazy lines",
    "58": "DEVIATIONS 58: citations in an inline link's text count for the note numbers after it",
    "62": "DEVIATIONS 62: emphasis around a native span pairs by CommonMark's delimiter rules",
    "63": "DEVIATIONS 63: a note inside a note counts for no citation's note number",
    "64": "DEVIATIONS 64: a reference to a later example counts for no note number",
    "66": "DEVIATIONS 66: a table's caption last in a list item is a caption before the next item too",
    "67": "DEVIATIONS 67: raw TeX's arguments take a superscript's or subscript's closer",
    "grid_tables_x": "pfm's own grid_tables_x",
    "smart_x": "pfm's own smart_x (primes)",
    "table_captions_x": "pfm's own table_captions_x",
    "source_syntax": "pfm's own source_syntax",
    "table_syntax": "pfm's own table_syntax",
    "cm": "CommonMark's reading (commonmark.js), no entry named",
}


def oracle_of(fmt: str) -> str:
    """pandoc's format for a pfm format (as difftest.compare)."""
    exts = fmt[3:]
    return "markdown-latex_macros" + re.sub(
        r"[+-](table_width_attributes|grid_tables_x|table_captions_x|smart_x|escaped_spaces|source_syntax|table_syntax|attributes|alerts|emoji)", "", exts
    )


def _run(cmd: list[str], text: str):
    p = subprocess.run(cmd, input=text.encode(), capture_output=True, timeout=60)
    if p.returncode != 0:
        return None
    return json.loads(p.stdout)


def pfm(text: str, fmt: str):
    return _run([str(PANDADOWN), "-f", fmt, "-t", "json"], text)


def pandoc(text: str, fmt: str):
    return _run(["pandoc", "-f", fmt, "-t", "json"], text)


def same(a, b) -> bool:
    """As difftest.compare (tables apart from their widths), and up to the
    AST conventions."""
    if a is None or b is None:
        return False
    return normalise(without_widths(a)) == normalise(without_widths(b))


def cmx(text: str, fmt: str):
    """pandoc's commonmark_x on a pfm format (pfm's base), with pandoc's
    identifiers (gen_expected.oracle_ast); None where it refuses, and with
    raw_html off, which pandoc's commonmark readers do not switch (they
    read raw HTML still)."""
    if "-raw_html" in fmt:
        return None
    from gen_expected import oracle_ast

    try:
        return oracle_ast("pandoc", fmt, "commonmark_x", text)[0]
    except (RuntimeError, ValueError):
        return None


# --- commonmark.js -------------------------------------------------------


def cmjs(text: str, smart: bool):
    args = ["node", str(cmjs_check.CANON)] + (["--smart"] if smart else [])
    p = subprocess.run(args, input=json.dumps([text]).encode(), capture_output=True, env=cmjs_check.NODE_ENV, check=True)
    return cmjs_check.canon_blocks_cm(json.loads(p.stdout)[0])


QUOTES = {"SingleQuote": ("‘", "’"), "DoubleQuote": ("“", "”")}


def unquote(x):
    """`Quoted` as the characters commonmark.js's smart writes."""
    if isinstance(x, list):
        out = []
        for e in x:
            if isinstance(e, dict) and e.get("t") == "Quoted":
                o, c = QUOTES[e["c"][0]["t"]]
                out += [{"t": "Str", "c": o}, *unquote(e["c"][1]), {"t": "Str", "c": c}]
            else:
                out.append(unquote(e))
        return out
    if isinstance(x, dict):
        return {k: unquote(v) for k, v in x.items()}
    return x


QUOTE_CHARS = "\u2018\u2019\u201c\u201d"


def quotes_of(x, out=None) -> str:
    """The curly quotes of a reading, in order (pandoc's AST, or
    commonmark.js's in cmjs_check's common form)."""
    if out is None:
        out = []
    if isinstance(x, str):
        out.append("".join(c for c in x if c in QUOTE_CHARS))
    elif isinstance(x, list):
        for e in x:
            quotes_of(e, out)
    elif isinstance(x, dict):
        if x.get("t") in ("Code", "CodeBlock", "RawInline", "RawBlock", "Math"):
            return "".join(out)
        for k, v in x.items():
            if k != "meta":
                quotes_of(v, out)
    return "".join(out)


def cm_quotes(x) -> str:
    """The quotes of commonmark.js's reading (no code or raw HTML)."""
    if isinstance(x, list):
        if x and x[0] in ("code", "html"):
            return ""
        if x and x[0] == "text":
            return "".join(c for c in x[1] if c in QUOTE_CHARS)
        return "".join(cm_quotes(e) for e in x)
    return ""


def whitespace(c: str) -> bool:
    """CommonMark's Unicode whitespace (DEVIATIONS.md, 10)."""
    return c in "\t\n\f\r" or unicodedata.category(c) == "Zs"


# --- the classes ----------------------------------------------------------
#
# Each step takes the state (text, pfm's format, pandoc's format) and gives
# None where it does not apply, or its classes and a new state with its
# part taken away (None: it explains all that is left).


def rewrite_each(text: str, pattern, repl, keep) -> str:
    """Each match of `pattern`, last first, rewritten as `repl(match)`
    where `keep(rewritten)` holds."""
    for m in reversed(list(pattern.finditer(text))):
        t = text[: m.start()] + repl(m) + text[m.end() :]
        if keep(t):
            text = t
    return text


OWN = ["smart_x", "grid_tables_x", "table_captions_x", "source_syntax", "table_syntax"]


def own_extensions(state):
    """pfm's own extensions (pandoc has no reading of them; Kolen,
    2026-10-16 and after): each that is on and changes pfm's reading,
    turned off."""
    text, f, o = state
    names = []
    for e in OWN:
        if f"-{e}" in f:
            continue
        g = f + f"-{e}"
        r = pfm(text, g)
        if r is not None and r != pfm(text, f):
            names.append(e)
            f = g
    return (names, (text, f, o)) if names else None


def smart(state):
    """With smart off on both sides they agree: then the dialect if pfm's
    quotes are pandoc's commonmark_x's (quotes by the delimiter rules, as
    commonmark-hs pairs them: #64 asked for commonmark.js's before pfm's
    base was commonmark_x's); else nothing explains it."""
    text, f, o = state
    if not same(pfm(text, f + "-smart"), pandoc(text, o + "-smart")):
        return None
    off = (text, f + "-smart", o + "-smart")
    theirs = cmx(text, cmx_syntax(f))
    if theirs is not None and quotes_of(unquote(pfm(text, cmx_syntax(f)))) == quotes_of(unquote(theirs)):
        return ["dialect"], off
    return None


def cmx_syntax(f: str) -> str:
    """pfm's format with markdown's syntax that commonmark_x lacks off
    (difftest.cmx_syntax)."""
    from difftest import cmx_syntax as c

    return c(f)


def cmx_extensions(state):
    """commonmark_x's extensions that pandoc's markdown lacks (attributes,
    alerts, emoji), on in pfm: each turned off in pfm where that changes
    its reading, and pandoc's commonmark_x reads the extension in the
    document too. (With `attributes` off markdown's four attribute
    extensions stay.)"""
    text, f, o = state
    names = []
    c = cmx_syntax(f)
    for e in CMX_ONLY:
        if f"-{e}" in f:
            continue
        g = f + f"-{e}"
        if same(pfm(text, g), pfm(text, f)):
            continue
        if same(cmx(text, c), cmx(text, c + f"-{e}")):
            continue
        names.append(e)
        f = g
    return (names, (text, f, o)) if names else None


CMX_ONLY = ["attributes", "alerts", "emoji"]


def switched_off(e: str, f: str) -> bool:
    """Whether the format turns extension `e` off (`-grid_tables` is not
    `-grid_tables_x`)."""
    return re.search(rf"-{e}(?!\w)", f) is not None


PIPE_ROW = re.compile(r"(?m)^[^\n|]*\|.*$")
CODE_OR_MATH = re.compile(r"(`+)(?:(?!\1).)+?\1|\$(?!\s)[^$\n]*?(?<!\s)\$")


def pipe_bars(state):
    """The dialect: pfm splits a pipe table's cell at a `|` in code or
    math (commonmark_x's: the row is split before its inlines are read),
    pandoc's markdown does not. Each such `|` written `\\|` (which both
    read as one cell; the convention `pipe_escapes` drops the backslash),
    where that changes pfm's reading and pfm reads the syntax both share
    as commonmark_x."""
    text, f, o = state
    if "-pipe_tables" in f or "|" not in text:
        return None

    def bars(m):
        return CODE_OR_MATH.sub(lambda k: re.sub(r"(?<!\\)\|", r"\\|", k.group()), m.group())

    t = PIPE_ROW.sub(bars, text)
    if t == text or same(pfm(t, f), pfm(text, f)):
        return None
    c = cmx_syntax(f)
    if pfm(text, c) != cmx(text, c):
        return None
    return ["dialect"], (t, f, o)


def markdown_offs(f: str) -> str:
    """cmx_syntax's offs that pandoc's markdown has (EXTENSIONS.md's `new`
    kind, and escaped_line_breaks), for its oracle."""
    from gen_expected import extension_table

    return "".join(
        f"-{n}"
        for n, (on, kind) in extension_table().items()
        if (kind == "new" or n == "escaped_line_breaks")
        and on
        and n != "auto_identifiers"
        and not re.search(rf"[-+]{n}(?!\w)", f)
    )


# markdown's dialect, by the four switches (DEVIATIONS.md, "pfm against
# pandoc's markdown")
MARKDOWN_DIALECT = "+blank_before_header+blank_before_blockquote-lists_without_preceding_blankline+all_symbols_escapable"


def dialect_switches(state):
    """commonmark_x's dialect where markdown's four dialect extensions
    switch it: on in pfm (as markdown's), where that changes pfm's
    reading."""
    text, f, o = state
    g = f + MARKDOWN_DIALECT
    if same(pfm(text, g), pfm(text, f)):
        return None
    return ["dialect"], (text, g, o)


def simple_tables(state):
    """25: pandoc's markdown with simple and multiline tables off."""
    text, f, o = state
    return ["25"], (text, f, o + "-simple_tables-multiline_tables")


def raws(x, kind: str, fmt: str, out=None) -> list[str]:
    """The text of every `kind` (RawBlock, RawInline) of format `fmt`."""
    if out is None:
        out = []
    if isinstance(x, list):
        for e in x:
            raws(e, kind, fmt, out)
    elif isinstance(x, dict):
        if x.get("t") == kind and x["c"][0] == fmt:
            out.append(x["c"][1])
        for v in x.values():
            raws(v, kind, fmt, out)
    return out


TAG_AFTER_TEXT = re.compile(r"\S[^\n]*\n[ \t]*</?[A-Za-z]")


BLANK_LINE = re.compile(r"\n[ \t]*\n")
DECLARATION = re.compile(r"^<![A-Za-z]+[^\sA-Za-z]")


def raw_html(state):
    """Raw HTML off on both sides (and spans of HTML), named by the entry
    that pfm's raw HTML shows: 6, pandoc's markdown starts an HTML block at
    a tag's line right after a line of text, where pfm (as the spec, for a
    tag of the seventh kind) reads the tag in the paragraph; 7, a
    declaration with no whitespace after its name, raw HTML to pfm; the
    dialect, a pfm's HTML block (CommonMark's kinds, to a blank line, as
    commonmark_x's) holds what pandoc's markdown reads as raw HTML
    otherwise (a tag that is no block-level one in a paragraph, matched
    tags with markdown between, an inline comment over a blank line)."""
    text, f, o = state
    a, b = pfm(text, f), pandoc(text, o)
    inline = set(raws(a, "RawInline", "html"))
    names = []
    if TAG_AFTER_TEXT.search(text) and any(
        x.strip().split("\n")[0] in inline for x in raws(b, "RawBlock", "html")
    ):
        names.append("6")
    mine = raws(a, "RawInline", "html") + raws(a, "RawBlock", "html")
    theirs = raws(b, "RawInline", "html") + raws(b, "RawBlock", "html")
    if any(DECLARATION.match(x) and x not in theirs for x in mine):
        names.append("7")
    mine_blocks = raws(a, "RawBlock", "html")
    if any(y.strip() in x for x in mine_blocks for y in raws(b, "RawInline", "html")) or any(
        y.strip() in x and y != x for x in mine_blocks for y in raws(b, "RawBlock", "html")
    ):
        names.append("dialect")
    if any(x.startswith("<!--") and BLANK_LINE.search(x) for x in raws(b, "RawInline", "html")):
        names.append("dialect")
    if not names:
        return None
    off = "-raw_html-native_spans"
    return names, (text, f + off, o + off)


def nodes(x, kind: str, out=None) -> list:
    """Every node of type `kind`."""
    if out is None:
        out = []
    if isinstance(x, list):
        for e in x:
            nodes(e, kind, out)
    elif isinstance(x, dict):
        if x.get("t") == kind:
            out.append(x)
        for v in x.values():
            nodes(v, kind, out)
    return out


def spaced_scripts(state):
    """The dialect: superscript and subscript hold spaces in pfm (as
    commonmark_x: commonmark-hs's specs), not in pandoc's markdown: a
    superscript or subscript of pfm's has a space, and both off on both
    sides takes the difference away."""
    text, f, o = state
    a = pfm(text, f)
    if not any(
        any(e.get("t") == "Space" for e in x["c"]) for k in ("Superscript", "Subscript") for x in nodes(a, k)
    ):
        return None
    off = "-superscript-subscript"
    return ["dialect"], (text, f + off, o + off)


def tex_over_blank_lines(state):
    """38: pandoc's raw TeX (a group, a command's argument) goes over a
    blank line, which ends pfm's paragraph first. Raw TeX off on both
    sides."""
    text, f, o = state
    if not any(BLANK_LINE.search(t) for t in raws(pandoc(text, o), "RawInline", "tex")):
        return None
    return ["38"], (text, f + "-raw_tex", o + "-raw_tex")


NOTE_REF = re.compile(r"\[\^[^\]\s]+\]")


def undefined_notes(state):
    """49: a note reference with no note is text, and pandoc's markdown
    still counts it for citations' note numbers: each one that pfm reads as
    text written escaped (pfm reads the same; pandoc then counts it not)."""
    text, f, o = state
    want = pfm(text, f)
    # (both brackets escaped: an escaped `[` alone leaves its `]` to close
    # a bracket before it)
    t = rewrite_each(text, NOTE_REF, lambda m: "\\" + m.group()[:-1] + "\\]", lambda t: pfm(t, f) == want)
    return (["49"], (t, f, o)) if t != text else None


def without_note_numbers(x):
    """A reading with every citation's note number 0."""
    if isinstance(x, dict):
        return {k: 0 if k == "citationNoteNum" else without_note_numbers(v) for k, v in x.items()}
    if isinstance(x, list):
        return [without_note_numbers(v) for v in x]
    return x


def link_numbers(state):
    """58: pfm counts citations and notes in an inline link's text for the
    note numbers after it; pandoc's markdown forgets them. Where the
    readings differ only in note numbers, and pfm has a citation or a note
    in a link's text."""
    text, f, o = state
    a, b = pfm(text, f), pandoc(text, o)
    if a is None or b is None:
        return None
    links = nodes_where(a["blocks"], lambda y: y.get("t") == "Link")
    if not any(nodes_where(link, lambda y: y.get("t") in ("Cite", "Note")) for link in links):
        return None
    if not same(without_note_numbers(a), without_note_numbers(b)):
        return None
    return ["58"], None


def notes_in_notes(state):
    """63: pandoc's markdown counts an inline note inside a note for the
    note numbers, and its citations after it as outside notes; pfm counts
    none there. Where the readings differ only in note numbers, and pfm
    has a note in a note."""
    text, f, o = state
    a, b = pfm(text, f), pandoc(text, o)
    if a is None or b is None:
        return None
    notes = nodes_where(a["blocks"], lambda y: y.get("t") == "Note")
    if not any(nodes_where(n["c"], lambda y: y.get("t") == "Note") for n in notes):
        return None
    if not same(without_note_numbers(a), without_note_numbers(b)):
        return None
    return ["63"], None


# (an example's marker first on a line, after quotes, list markers, a
# note's label or a grid table's border)
EXAMPLE_MARKER = re.compile(
    r"(?m)^(?:[ \t>|]|[-*+:][ \t]|\d+[.)][ \t]|\[\^[^\]\n]+\]:[ \t])*(?:\(@([\w-]+)\)|@([\w-]+)[.)])(?=[ \t])"
)


def later_examples(state):
    """64: a reference to an example labelled later is its number in both,
    and pandoc's markdown counts it as the citation it read first; pfm
    counts it not. Each such reference (its `@` before the label's first
    marker) written as its number, where pfm reads the same (then pandoc
    counts it not either)."""
    text, f, o = state
    first = {}
    for m in EXAMPLE_MARKER.finditer(text):
        first.setdefault(m.group(1) or m.group(2), m.start())
    want = pfm(text, f)
    t = text
    # (last first, so that the places before stay)
    refs = [
        m
        for k, at in first.items()
        for m in re.finditer("@" + re.escape(k) + r"(?![\w-])", text[:at])
    ]
    for m in sorted(refs, key=lambda m: -m.start()):
        # (any number an example could have: unlabelled items count too)
        for n in range(1, text.count("@") + 1):
            u = t[: m.start()] + str(n) + t[m.end() :]
            if pfm(u, f) == want:
                t = u
                break
    return (["64"], (t, f, o)) if t != text else None


# (a list item's line, after a line that is not blank; a caption's first
# line)
ITEM_AFTER_TEXT = re.compile(r"(?m)(?<=[^\n]\n)(?=[ \t>]*(?:[-+*]|\d{1,9}[.)]|\(?@[\w-]*\)|\(?#\))[ \t])")
CAPTION_LINE = re.compile(r"^[ \t>]*(?::|Table:)[ \t]")


def item_captions(state):
    """66: pandoc's markdown reads a table's caption last in a list item,
    right before the next item, as a paragraph; pfm as the caption. A
    blank line before each item line whose paragraph before it begins as
    a caption, where pfm reads the same (then pandoc reads the caption
    too)."""
    text, f, o = state
    want = pfm(text, f)
    t = text
    for m in sorted(ITEM_AFTER_TEXT.finditer(text), key=lambda m: -m.start()):
        before = text[: m.start()].rstrip("\n").split("\n")
        k = len(before)
        while k > 0 and before[k - 1].strip(" \t>"):
            k -= 1
        if k == len(before) or not CAPTION_LINE.match(before[k]):
            continue
        u = t[: m.start()] + "\n" + t[m.start() :]
        if pfm(u, f) == want:
            t = u
    return (["66"], (t, f, o)) if t != text else None


LIST_LINE = re.compile(r"(?<=\n) {0,3}(?:[-+*]|\d{1,9}[.)])(?:[ \t]|$)", re.M)


BRACKETED_LABEL = re.compile(r"(?m)^ {0,3}\[(?=[^\n]*\[[^\n]*\]:)")


def labels_with_brackets(state):
    """14: a reference definition whose label holds brackets, which pfm
    (as the spec) reads as text and pandoc's markdown as a definition: its
    first bracket written escaped (pfm reads the same)."""
    text, f, o = state
    want = pfm(text, f)
    t = rewrite_each(text, BRACKETED_LABEL, lambda m: m.group()[:-1] + "\\[", lambda t: pfm(t, f) == want)
    return (["14"], (t, f, o)) if t != text else None


EMPTY_ITEM = re.compile(r"(?m)^[ \t>]*(?:[-+*]|\d{1,9}[.)]|[A-Za-z][.)]|#[.)])[ \t]*\n(?=[ \t]*\S)")
LINE_BLOCK_LINE = re.compile(r"(?m)^[^\n]*\|[^\n]*\n(?=[ \t]*\S)")
RAW_TEX_LINE = re.compile(r"(?m)^[^\n]*\\[A-Za-z][^\n]*\n(?=[ \t]*\S)")
# a line of text right before a code fence, which interrupts a paragraph
# in CommonMark (an example item's too, which commonmark_x cannot check)
TEXT_BEFORE_FENCE = re.compile(r"(?m)^[^\n]*\S[^\n]*\n(?=[ \t>]*(?:```|~~~))")
# an indented line (code in an item) before a line that is not indented
CODE_LINE = re.compile(r"(?m)^(?: {4,}|\t)[ \t]*\S[^\n]*\n(?=\S)")


def lazy_lines(state):
    """CommonMark's containers: only a paragraph takes lazy lines, so an
    item that begins empty or ends in indented code, or a paragraph before a
    code fence (the dialect), or a line block or raw TeX block
    in a container (53), ends at a line that is not indented, where pandoc's markdown goes
    on. A blank line there (pfm reads the same) makes pandoc's reading
    pfm's."""
    text, f, o = state
    a = pfm(text, f)
    keep = lambda t: pfm(t, f) == a  # noqa: E731
    names = []
    t = rewrite_each(text, EMPTY_ITEM, lambda m: m.group() + "\n", keep)
    # (an item's indented code, then a line that is not indented: an
    # example item's too, which commonmark_x cannot check)
    t = rewrite_each(t, CODE_LINE, lambda m: m.group() + "\n", keep)
    t = rewrite_each(t, TEXT_BEFORE_FENCE, lambda m: m.group() + "\n", keep)
    if t != text:
        names.append("dialect")
    if '"LineBlock"' in json.dumps(a) or '"RawBlock", "c": ["tex"' in json.dumps(a):
        u = rewrite_each(t, LINE_BLOCK_LINE, lambda m: m.group() + "\n", keep)
        u = rewrite_each(u, RAW_TEX_LINE, lambda m: m.group() + "\n", keep)
        if u != t:
            names.append("53")
        t = u
    return (names, (t, f, o)) if names else None


def without_cite_text(x):
    """A `Cite`'s own text taken out (it is the source as written)."""
    if isinstance(x, list):
        return [without_cite_text(e) for e in x]
    if isinstance(x, dict):
        if x.get("t") == "Cite":
            return {"t": "Cite", "c": [without_cite_text(x["c"][0]), []]}
        return {k: without_cite_text(v) for k, v in x.items()}
    return x


# (brackets inside one level deep)
CITE_BRACKETS = re.compile(r"\[(?:[^\[\]]|\[[^\[\]]*\])*@(?:[^\[\]]|\[[^\[\]]*\])*\]")


def cite_stars(state):
    """50: a `*` or `_` that closes nothing in a citation's brackets is
    text to pfm, and to pandoc's markdown makes them no citation: each such
    `*` or `_` written escaped, pfm reads the same citations (but their
    text, the source)."""
    text, f, o = state
    want = without_cite_text(pfm(text, f))
    t = rewrite_each(
        text,
        CITE_BRACKETS,
        # (not the key `@*`)
        lambda m: re.sub(r"(?<![\\@])[*_]", lambda c: "\\" + c.group(), m.group()),
        lambda t: without_cite_text(pfm(t, f)) == want,
    )
    return (["50"], (t, f, o)) if t != text else None


SPAN_TAG = re.compile(r"<span(?:\s[^<>]*)?>|</span>")


def without_span_attrs(x):
    if isinstance(x, list):
        return [without_span_attrs(e) for e in x]
    if isinstance(x, dict):
        if x.get("t") == "Span":
            return {"t": "Span", "c": [["", [], []], without_span_attrs(x["c"][1])]}
        return {k: without_span_attrs(v) for k, v in x.items()}
    return x


def span_brackets(state):
    """62: emphasis around a native span pairs by CommonMark's delimiter
    rules, the span a unit as a bracketed span is: each span written as a
    bracketed one, pfm reads the same (attributes aside), and pandoc's
    markdown reads the bracketed span so too."""
    text, f, o = state
    if not SPAN_TAG.search(text) or switched_off("native_spans", f):
        return None
    t = SPAN_TAG.sub(lambda m: "]{.s}" if m.group().startswith("</") else "[", text)
    a, a2 = pfm(text, f), pfm(t, f)
    if a is None or a2 is None or without_span_attrs(a) != without_span_attrs(a2):
        return None
    return ["62"], (t, f, o)


ROMAN = {"i": 1, "v": 5, "x": 10, "l": 50, "c": 100, "d": 500, "m": 1000}


def list_styles(x, out=None) -> list:
    """Every ordered list's (start, style), in order."""
    if out is None:
        out = []
    if isinstance(x, list):
        for e in x:
            list_styles(e, out)
    elif isinstance(x, dict):
        if x.get("t") == "OrderedList":
            out.append((x["c"][0][0], x["c"][0][1]["t"]))
        for v in x.values():
            list_styles(v, out)
    return out


def without_list_styles(x):
    if isinstance(x, list):
        return [without_list_styles(e) for e in x]
    if isinstance(x, dict):
        if x.get("t") == "OrderedList":
            return {"t": "OrderedList", "c": [None, without_list_styles(x["c"][1])]}
        return {k: without_list_styles(v) for k, v in x.items()}
    return x


def roman_letters(state):
    """The dialect: a marker that is a letter or a roman numeral (`i`,
    `v`, `x`...) and continues no list is a letter after another list to
    pfm, as to pandoc's commonmark_x, a numeral to pandoc's markdown
    (#66, before pfm's base was commonmark_x's). Checked: the lists'
    styles taken out, the readings agree, each list that differs is such
    a one, and pfm's lists' styles are commonmark_x's."""
    text, f, o = state
    a, b = pfm(text, f), pandoc(text, o)
    if without_list_styles(a) != without_list_styles(b):
        return None
    pairs = [(x, y) for x, y in zip(list_styles(a), list_styles(b)) if x != y]
    letter = lambda n: chr(ord("a") + n - 1) if 1 <= n <= 26 else ""  # noqa: E731
    if not pairs or not all(
        x[1].replace("Alpha", "Roman") == y[1] and ROMAN.get(letter(x[0]).lower()) == y[0] for x, y in pairs
    ):
        return None
    c = cmx_syntax(f)
    theirs = cmx(text, c)
    if theirs is None or list_styles(pfm(text, c)) != list_styles(theirs):
        return None
    return ["dialect"], None


def title_block(state):
    """46: a title block's inlines see no reference definitions in pfm:
    its metadata alone differs, pandoc's holds a link or an image, and the
    title block off on both sides takes it away."""
    text, f, o = state
    a, b = pfm(text, f), pandoc(text, o)
    if a is None or b is None or a["meta"] == b["meta"] or not re.search(r'"t": "(Link|Image)"', json.dumps(b["meta"])):
        return None
    return ["46"], (text, f + "-pandoc_title_block", o + "-pandoc_title_block")


GRID_LINE = re.compile(r"(?m)^[ \t]*[+|][^\n]*\n")


def grid_marks(state):
    """33: a character of no width before a grid table's `|`: pandoc's cell
    holds the mark and the `|`, as one character; the table lines taken
    out, the rest reads the same."""
    text, f, o = state
    b = pandoc(text, o)
    marks = [x for x in strs(b) if any(unicodedata.category(c).startswith("M") and x[i + 1 : i + 2] == "|" for i, c in enumerate(x))]
    if not marks:
        return None
    return ["33"], (GRID_LINE.sub("", text), f, o)


def strs(x, out=None) -> list[str]:
    if out is None:
        out = []
    if isinstance(x, list):
        for e in x:
            strs(e, out)
    elif isinstance(x, dict):
        if x.get("t") == "Str":
            out.append(x["c"])
        for v in x.values():
            strs(v, out)
    return out


PAGE = re.compile(r"(?m)^([ \t>*+-]*)p\. (?=\d)")


def page_numbers(state):
    """The dialect: `p. 222` at a line's start is an ordered list in pfm,
    as in pandoc's commonmark_x (fancy_lists), a paragraph in pandoc's
    markdown (#59, before pfm's base was commonmark_x's). Each written
    `p\\. 222`, which pandoc's markdown reads the same (smart's no-break
    space aside), where commonmark_x reads each such line as pfm does."""
    text, f, o = state
    t = PAGE.sub(lambda m: m.group(1) + "p\\. ", text)
    if t == text or not same(pandoc(t, o + "-smart"), pandoc(text, o + "-smart")):
        return None
    c = cmx_syntax(f)
    for m in re.finditer(r"(?m)^[ \t>*+-]*p\. \d.*$", text):
        line = m.group().lstrip(" \t>*+-") + "\n"
        if pfm(line, c) != cmx(line, c):
            return None
    return ["dialect"], (t, f, o)


def trimmed(blocks):
    """commonmark.js trims a paragraph's text of JavaScript's whitespace
    (a no-break space too): the same taken from both readings."""
    for b in blocks:
        if b[0] in ("para", "plain", "heading") and b[-1]:
            xs = b[-1]
            if xs[0][0] == "text":
                xs[0] = ["text", xs[0][1].lstrip()]
            if xs[-1][0] == "text":
                xs[-1] = ["text", xs[-1][1].rstrip()]
            b[-1] = [x for x in xs if x != ["text", ""]]
        elif b[0] in ("quote",):
            trimmed(b[1])
        elif b[0] == "bullets":
            for i in b[1]:
                trimmed(i)
        elif b[0] == "ordered":
            for i in b[3]:
                trimmed(i)
    return blocks


def as_cmjs(text: str, doc, smart: bool) -> bool:
    """Does pfm's reading `doc` equal commonmark.js's, in cmjs_check's
    common form? False where the document holds what CommonMark has no
    node for (no authority there)."""
    if doc is None or doc.get("meta"):
        return False
    mine = cmjs_check.canon_blocks_pd(unquote(doc["blocks"]))
    if "?" in json.dumps(mine):
        return False
    return trimmed(mine) == trimmed(cmjs(text, smart))


# Where CommonMark decides and pandoc's markdown reads as commonmark-hs
# does (a dialect-neutral document): the register's entries for
# commonmark-hs's deviations from the spec, by a pattern that names them.
CM_ENTRIES = [
    # a tag's line right after a line of text
    ("6", re.compile(r"\S[^\n]*\n[ \t]*</?[A-Za-z]")),
    # two runs of three or more delimiters on a line (the rule of three)
    ("9", re.compile(r"([*_])\1\1[^\n]*?([*_])\2\2")),
]


def commonmark(state):
    """pfm's base decides: pfm reads as pandoc's commonmark_x (pfm with
    markdown's syntax that commonmark_x lacks off, which must not change
    its reading), the dialect. Else, where CommonMark decides and pfm
    reads as commonmark.js but commonmark-hs does not: one of
    commonmark-hs's deviations, named by the register's entry, "cm" if
    none."""
    text, f, o = state
    smart = "-smart" not in f
    mine = pfm(text, f)
    c = cmx_syntax(f)
    if mine == pfm(text, c) and mine == cmx(text, c):
        return ["dialect"], None
    # (pandoc's commonmark_x reads raw HTML with raw_html off too: where
    # an earlier step turned it off, it is on again here, on both sides)
    on = (lambda x: x.replace("-raw_html", "")) if "-raw_html" in f else (lambda x: x)
    shared = pfm(text, on(c))
    if (
        shared is not None
        and shared == cmx(text, on(c))
        and not same(shared, pandoc(text, on(o + markdown_offs(f))))
    ):
        # on the syntax both share, pfm reads as commonmark_x and pandoc's
        # markdown otherwise (an HTML block that holds what markdown reads
        # as text, a list item's raw TeX that markdown's lazy line took
        # in): the dialect, with markdown's own syntax then acting on what
        # the two read otherwise. (A fault of pfm's in markdown's own
        # syntax, in a piece where the dialect acts too, is not seen here:
        # the steps of the known faults run before this one.)
        return ["dialect"], None
    if as_cmjs(text, mine, smart):
        if as_cmjs(text, pandoc(text, "commonmark" + ("+smart" if smart else "")), smart):
            return ["dialect"], None  # commonmark-hs reads it so too
        names = [n for n, pat in CM_ENTRIES if pat.search(text)]
        return names or ["cm"], None
    return None


TRIPLE = re.compile(r"\*\*\*(?=\S)([^*\n]+?)(?<=\S)\*\*\*")


# a YAML metadata block (at the top, or after a blank line)
YAML_BLOCK = re.compile(r"(?ms)(?:\A|(?<=\n\n))---[ \t]*\n(?![ \t]*\n).*?\n(?:---|\.\.\.)[ \t]*\n")


def metadata(state):
    """The dialect: pfm reads metadata strings as pandoc's commonmark_x
    does (`- a` a list, so its inlines `a`), pandoc's markdown otherwise.
    Where pfm's metadata is commonmark_x's and not markdown's: the YAML
    blocks taken out (each left as blank lines; pfm reads the blocks the
    same)."""
    text, f, o = state
    a, b = pfm(text, f), pandoc(text, o)
    if a is None or b is None or normalise(a["meta"]) == normalise(b["meta"]):
        return None
    c = cmx(text, cmx_syntax(f))
    if c is None or normalise(c["meta"]) != normalise(a["meta"]):
        return None
    t = YAML_BLOCK.sub(lambda m: "\n" * m.group().count("\n"), text)
    r = pfm(t, f)
    if r is None or r["blocks"] != a["blocks"]:
        return None
    return ["dialect"], (t, f, o)


# the start of a line that may be a reference definition
DEF_START = re.compile(r"(?m)^( {0,3}\[[^\]\n]*\]):")


def definitions(state):
    """The dialect: a line that pandoc's commonmark_x does not read as a
    reference definition (alone, with a use of its label after it; as
    `[foo]: <bar>(baz)`, no space before the title), and pfm reads as
    text, where pandoc's markdown reads a definition. Each written with
    its `:` escaped (pfm reads the same)."""
    text, f, o = state
    want = pfm(text, f)
    names = []

    def repl(m):
        line_end = text.find("\n", m.start())
        line = text[m.start() : line_end if line_end >= 0 else len(text)]
        r = cmx(line + "\n\n" + m.group(1).strip() + "\n", "pfm")
        if r is None or '"Link"' in json.dumps(r):
            return m.group()
        return m.group(1) + "\\:"

    t = rewrite_each(text, DEF_START, repl, lambda t: pfm(t, f) == want)
    if t != text:
        names.append("dialect")
    return (names, (t, f, o)) if names else None


# a reference definition whose title goes on past its line
OPEN_TITLE = re.compile(r"(?m)^( {0,3}\[[^\]\n]+\]:[ \t]*\S+[ \t]+)([\"'(])([^\n]*)\n")


def title_lines(state):
    """The dialect: a reference definition's title may go over lines in
    CommonMark (pandoc's commonmark_x reads the definition so), not in
    pandoc's markdown. Each such title's line break written as a space
    (pfm reads the same, up to the AST conventions: a title's line
    breaks)."""
    text, f, o = state
    want = normalise(pfm(text, f))
    close = {'"': '"', "'": "'", "(": ")"}

    def repl(m):
        if close[m.group(2)] in m.group(3):
            return m.group()  # closed on its line
        return m.group()[:-1] + " "

    def keep(t):
        return normalise(pfm(t, f)) == want

    t = rewrite_each(text, OPEN_TITLE, repl, keep)
    if t == text:
        return None
    # pandoc's commonmark_x reads the first such definition as one
    m = next(m for m in OPEN_TITLE.finditer(text) if close[m.group(2)] not in m.group(3))
    end = text.find(close[m.group(2)], m.end())
    label = re.match(r" *(\[[^\]]+\])", m.group(1)).group(1)
    r = cmx(text[m.start() : end + 1] + "\n\n" + label + "\n", "pfm")
    if r is None or '"Link"' not in json.dumps(r):
        return None
    return ["dialect"], (t, f, o)


def triple_emphasis(state):
    """The dialect: `***a***` is emphasis around strong emphasis in
    CommonMark, strong around emphasis in pandoc's markdown. Each written
    `*__a__*` (pfm reads the same)."""
    text, f, o = state
    want = pfm(text, f)
    t = rewrite_each(text, TRIPLE, lambda m: "*__" + m.group(1) + "__*", lambda t: pfm(t, f) == want)
    return (["dialect"], (t, f, o)) if t != text else None


def base(state):
    """pfm's base decides the whole document: pfm reads it as pandoc's
    commonmark_x (and as with markdown's syntax that commonmark_x lacks
    off: the document has none). Then its difference from markdown is
    commonmark_x's: attributes where turning them off in pfm changes its
    reading, the AST conventions where the readings then agree up to them,
    the dialect where they still differ."""
    text, f, o = state
    c = cmx_syntax(f)
    mine = pfm(text, f)
    if mine is None or mine != pfm(text, c) or mine != cmx(text, c):
        return None
    names = []
    for e in CMX_ONLY:
        if f"-{e}" not in f and not same(pfm(text, f + f"-{e}"), mine):
            names.append(e)
            f += f"-{e}"
            mine = pfm(text, f)
    theirs = pandoc(text, o)
    if not same(mine, theirs):
        names.append("dialect")
    elif mine is not None and theirs is not None and without_widths(mine) != without_widths(theirs):
        names.append("conventions")
    return names or ["dialect"], None


def nodes_where(x, test, out=None) -> list:
    """The nodes of `x` (JSON) that `test` holds for, outermost, in
    order."""
    out = [] if out is None else out
    if isinstance(x, dict):
        if test(x):
            out.append(x)
            return out
        for v in x.values():
            nodes_where(v, test, out)
    elif isinstance(x, list):
        for v in x:
            nodes_where(v, test, out)
    return out


def tex(x) -> bool:
    return x.get("t") in ("RawInline", "RawBlock") and x["c"][0] in ("tex", "latex")


# markdown's extensions that commonmark_x lacks, each with the nodes its
# syntax makes
SHARED = [
    ("citations", lambda x: x.get("t") == "Cite"),
    ("raw_tex", tex),
    ("line_blocks", lambda x: x.get("t") == "LineBlock"),
    ("inline_notes", lambda x: x.get("t") == "Note"),
    ("grid_tables", lambda x: x.get("t") == "Table"),
    ("native_divs", lambda x: x.get("t") == "Div"),
    ("native_spans", lambda x: x.get("t") == "Span"),
]


# (a key may begin with `*`)
CITE_KEY = re.compile(r"(?<![\w@])@\*?(?=[\w])[\w:.#$%&+?<>~/-]*\w|(?<![\w@])@\*?\w")


def cite_marks(x):
    """`x` with each Cite a `Str "@"`."""
    if isinstance(x, dict):
        if x.get("t") == "Cite":
            return {"t": "Str", "c": "@"}
        return {k: cite_marks(v) for k, v in x.items()}
    if isinstance(x, list):
        return [cite_marks(v) for v in x]
    return x


def shared_syntax(state):
    """Markdown's syntax that commonmark_x lacks, where pfm and pandoc's
    markdown make the same nodes of it: off on both sides (so that what
    is left can be held against commonmark_x), where that changes pfm's
    reading, no node of it is left and the readings still differ. Names
    nothing. Citation keys are first written as plain letters (so that
    a key's `_` or `*` opens no emphasis once citations are off), where
    both read the same citations at the same places."""
    text, f, o = state
    changed = False
    a = pfm(text, f)
    if a is not None and nodes_where(a["blocks"], lambda x: x.get("t") == "Cite"):
        n = iter(range(1, 1 << 30))
        t = CITE_KEY.sub(lambda m: f"@k{next(n)}", text)
        a2 = pfm(t, f)
        b, b2 = pandoc(text, o), pandoc(t, o)
        if t != text and a2 is not None and cite_marks(a2) == cite_marks(a) and cite_marks(b2) == cite_marks(b):
            text, changed = t, True
    for e, test in SHARED:
        if switched_off(e, f) or switched_off(e, o):
            continue
        a, b = pfm(text, f), pandoc(text, o)
        if a is None or b is None:
            return None
        mine = nodes_where(a["blocks"], test)
        if not mine or normalise(mine) != normalise(nodes_where(b["blocks"], test)):
            continue
        g, h = f + f"-{e}", o + f"-{e}"
        a2, b2 = pfm(text, g), pandoc(text, h)
        if a2 is None or b2 is None or nodes_where(a2["blocks"], test) or nodes_where(b2["blocks"], test):
            continue
        if same(a2, b2):
            continue  # the extension had its part in the difference
        f, o, changed = g, h, True
    return ([], (text, f, o)) if changed else None


SCRIPT_OPENER = re.compile(r"(?<!\\)[\^~]")


def script_tex(state):
    """67: raw TeX whose arguments hold a `^` or `~` takes it in pfm (raw
    TeX is read before delimiters, as a code span), where pandoc's
    markdown closes a superscript or subscript there. Each `^` or `~`
    that pfm reads as text escaped, where pfm reads the same."""
    text, f, o = state
    a = pfm(text, f)
    if a is None or not any(c in r for r in raws(a, "RawInline", "tex") for c in "^~"):
        return None
    t = rewrite_each(text, SCRIPT_OPENER, lambda m: "\\" + m.group(), lambda u: pfm(u, f) == a)
    return (["67"], (t, f, o)) if t != text else None


def tex_as_code(state):
    """Raw TeX in text that both read alike, written as a raw code span
    (`` `\\a*`{=tex} ``) where both read the same then: so that
    commonmark_x, which has no raw_tex, can read what is around it (a
    star that the raw TeX took). Names nothing."""
    text, f, o = state
    a, b = pfm(text, f), pandoc(text, o)
    if a is None or b is None:
        return None
    t = text
    for r in sorted(set(raws(a, "RawInline", "tex")), key=len, reverse=True):
        if "`" in r or "\n" in r or not r.strip():
            continue
        t = rewrite_each(
            t,
            re.compile(re.escape(r.strip())),
            lambda m: "`" + m.group() + "`{=tex}",
            lambda u: pfm(u, f) == a and pandoc(u, o) == b,
        )
    return ([], (t, f, o)) if t != text else None


STEPS = [
    base,
    own_extensions,
    simple_tables,
    raw_html,
    spaced_scripts,
    tex_over_blank_lines,
    undefined_notes,
    later_examples,
    item_captions,
    labels_with_brackets,
    lazy_lines,
    cite_stars,
    span_brackets,
    title_block,
    grid_marks,
    roman_letters,
    page_numbers,
    triple_emphasis,
    title_lines,
    definitions,
    metadata,
    cmx_extensions,
    smart,
    pipe_bars,
    script_tex,
    commonmark,
    tex_as_code,
    commonmark,
    dialect_switches,
    link_numbers,
    notes_in_notes,
    shared_syntax,
    base,
]


def classify(text: str, fmt: str) -> tuple[list[str], bool]:
    """The classes that explain the difference, and whether they explain
    all of it."""
    found, ok, _ = explain(text, fmt)
    return found, ok


def explain(text: str, fmt: str):
    """classify's classes, whether they explain all, and the state left."""
    state = (text, fmt, oracle_of(fmt))
    before = pfm(text, fmt), pandoc(text, state[2])

    def done(found, ok, state, readings):
        # the AST conventions, where the readings agree only up to them
        a, b = readings
        if ok and a is not None and b is not None and without_widths(a) != without_widths(b):
            found = found + ["conventions"]
        return [n for i, n in enumerate(found) if n not in found[:i]], ok, state

    if same(*before):
        return done([], True, state, before)
    found = []
    for step in STEPS:
        r = step(state)
        if r is None:
            continue
        names, new = r
        if new is None:  # explains all that is left ("cm": no entry named)
            return done(found + names, "cm" not in names, state, (None, None))
        after = pfm(new[0], new[1]), pandoc(new[0], new[2])
        if after == before and step is not tex_as_code:
            continue  # took nothing away (tex_as_code means not to)
        state, before = new, after
        found += names
        if same(*after):
            return done(found, True, state, after)
    return done(found, False, state, (None, None))


BLOCKS = ROOT / "target" / "release" / "examples" / "blocks"


def lines_of_blocks(text: str, fmt: str) -> list:
    """pfm's top-level blocks' first and last lines (`examples/blocks`)."""
    p = subprocess.run([str(BLOCKS)], input=(json.dumps([fmt, text]) + "\n").encode(), capture_output=True, check=True)
    return [r for r in json.loads(p.stdout) if r is not None]


NOTE_REF = re.compile(r"\[\^([^\]\n]+)\](?!:)")
# a note's definition: its line, and the indented or blank lines after it
NOTE_DEF = re.compile(r"(?m)^ {0,3}\[\^([^\]\n]+)\]:.*\n(?:(?:[ \t]*\n)*(?: {4}|\t).*\n)*")


def classify_pieces(text: str, fmt: str) -> tuple[list[str], bool]:
    """For a long document: classify, and where that leaves some of it
    unexplained, each run of top-level blocks that the two readings differ
    in (the document's own readings, in its format: not the state the
    whole document's steps left), by its own lines (and those between it
    and the block before), alone (`cargo build --release --example
    blocks`); the metadata by its YAML blocks alone. Explained if every
    piece is; a piece that reads the same alone (it needs the rest of the
    document) is unexplained."""
    found, ok, _ = explain(text, fmt)
    if ok:
        return found, ok
    import difflib

    a, b = pfm(text, fmt), pandoc(text, oracle_of(fmt))
    if a is None or b is None:
        return found, False
    ok = True
    if normalise(a["meta"]) != normalise(b["meta"]):
        yaml = "\n".join(m.group() for m in YAML_BLOCK.finditer(text))
        more, ok, _ = explain(yaml, fmt) if yaml else ([], False, None)
        found += [c for c in more if c not in found]
        ok = ok and bool(more)
    ab = [json.dumps(normalise(without_widths(x))) for x in a["blocks"]]
    bb = [json.dumps(normalise(without_widths(x))) for x in b["blocks"]]
    spans = lines_of_blocks(text, fmt)
    if len(spans) != len(ab):
        return found, False
    lines = text.split("\n")
    for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, ab, bb, autojunk=False).get_opcodes():
        if tag == "equal":
            continue
        # pfm's blocks i1..i2, and one more on each side where pfm has none
        lo, hi = max(i1 - (i1 == i2), 0), min(max(i2, i1 + 1), len(spans))
        if lo >= hi:
            ok = False
            continue
        # (from the line after the block before: lines that make no block
        # of their own, as reference definitions, go with the piece)
        start = spans[lo - 1][1] if lo > 0 else 0
        piece = "\n".join(lines[start : spans[hi - 1][1]]) + "\n"
        more, piece_ok, _ = explain(piece, fmt)
        if not more and piece_ok:
            # the same alone: with the definitions of the notes it refers
            # to, which may be far from it
            labels = set(NOTE_REF.findall(piece))
            defs = [m.group() for m in NOTE_DEF.finditer(text) if m.group(1) in labels]
            if defs:
                more, piece_ok, _ = explain(piece + "\n" + "\n".join(defs), fmt)
        found += [c for c in more if c not in found]
        if not more and piece_ok:
            piece_ok = False  # the same alone: it needs the rest
        ok = ok and piece_ok
    return found, ok
    import difflib

    a, b = pfm(t, f), pandoc(t, o)
    if a is None or b is None:
        return found, False
    ok = True
    if normalise(a["meta"]) != normalise(b["meta"]):
        # the metadata by its YAML blocks alone
        yaml = "\n".join(m.group() for m in YAML_BLOCK.finditer(t))
        more, ok, _ = explain(yaml, fmt) if yaml else ([], False, None)
        found += [c for c in more if c not in found]
        ok = ok and bool(more)
    ab = [json.dumps(without_widths(x)) for x in a["blocks"]]
    bb = [json.dumps(without_widths(x)) for x in b["blocks"]]
    spans = lines_of_blocks(t, f)
    if len(spans) != len(ab):
        return found, False
    lines = t.split("\n")
    for tag, i1, i2, j1, j2 in difflib.SequenceMatcher(None, ab, bb, autojunk=False).get_opcodes():
        if tag == "equal":
            continue
        # pfm's blocks i1..i2, and one more on each side where pfm has none
        lo, hi = max(i1 - (i1 == i2), 0), min(max(i2, i1 + 1), len(spans))
        if lo >= hi:
            ok = False
            continue
        # (from the line after the block before: lines that make no block
        # of their own, as reference definitions, go with the piece)
        start = spans[lo - 1][1] if lo > 0 else 0
        piece = "\n".join(lines[start : spans[hi - 1][1]]) + "\n"
        more, piece_ok, _ = explain(piece, fmt)
        if not more and piece_ok:
            # the same alone: with the definitions of the notes it refers
            # to, which may be far from it
            labels = set(NOTE_REF.findall(piece))
            defs = [m.group() for m in NOTE_DEF.finditer(text) if m.group(1) in labels]
            if defs:
                more, piece_ok, _ = explain(piece + "\n" + "\n".join(defs), fmt)
        found += [c for c in more if c not in found]
        if not more and piece_ok:
            piece_ok = False  # the same alone: it needs the rest
        ok = ok and piece_ok
    return found, ok

"""Sort a document that pfm and pandoc's markdown read differently into the
classes that explain it: entries of DEVIATIONS.md, pfm's rules, or filed
bugs. Each class is checked, not guessed: it takes its own part of the
difference away (a source rewrite, or an extension off on both sides),
and holds only if what pfm read there is what its authority reads
(CommonMark's spec, through commonmark.js, where it decides). The steps
run in order on what the last left; the document is explained when the
two readings agree. What is left is "unexplained".

    from diffclass import classify
    classify(text, fmt)  # -> (["39", "48"], True), or ([...], False)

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

PANDADOWN = ROOT / "target" / "release" / "pandadown"

# What each class is, for the report (DEVIATIONS.md by number, the rest
# by their rule or issue).
NAMES = {
    "6": "DEVIATIONS 6: an HTML block of the seventh kind does not interrupt a paragraph",
    "7": "DEVIATIONS 7: a declaration needs no whitespace after its name",
    "14": "DEVIATIONS 14: a link label holds no brackets",
    "23": "DEVIATIONS 23: pfm reads CommonMark's syntax",
    "25": "DEVIATIONS 25: simple and multiline tables are not read",
    "39": "DEVIATIONS 39: dashes as CommonMark's smart spec splits them",
    "38": "DEVIATIONS 38: raw TeX does not cross a blank line",
    "49": "DEVIATIONS 49: a note reference with no note takes no note number",
    "24": "DEVIATIONS 24: HTML blocks are CommonMark's",
    "33": "DEVIATIONS 33: a character of no width in a grid table goes with the one before it",
    "46": "DEVIATIONS 46: a title block's inlines see no reference definitions",
    "50": "DEVIATIONS 50: a `*` that closes nothing in a citation's brackets is text",
    "R": "issue R: an ambiguous letter after a list is a letter, not a roman numeral",
    "D": "issue D: a list marker below a definition is a lazy line",
    "48": "DEVIATIONS 48: quotes pair by CommonMark's delimiter rules",
    "Q": "issue Q: pfm's smart quotes are not commonmark.js's",
    "cm": "CommonMark's reading (commonmark.js), no entry named",
}


def oracle_of(fmt: str) -> str:
    """pandoc's format for a pfm format (as difftest.compare)."""
    exts = fmt[3:]
    return "markdown-latex_macros" + re.sub(
        r"[+-](table_width_attributes|grid_tables_x|table_captions_x|smart_x|table_syntax)", "", exts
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
    """As difftest.compare: tables apart from their widths."""
    if a is None or b is None:
        return False
    return without_widths(a) == without_widths(b)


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


def split_dashes(n: int) -> str:
    """A run of n hyphens as CommonMark's smart spec splits it."""
    if n % 3 == 0:
        return "—" * (n // 3)
    if n % 2 == 0:
        return "–" * (n // 2)
    if n % 3 == 2:
        return "—" * (n // 3) + "–"
    return "—" * (n // 3 - 1) + "–" * 2


DASHES = re.compile(r"-{4,}")


def dashes(state):
    """39: each run of four or more hyphens that pfm reads as dashes,
    written as the spec's dashes (pfm reads the document the same: the
    split was the spec's); a run pfm reads otherwise is left."""
    text, f, o = state
    want = pfm(text, f)
    t = rewrite_each(text, DASHES, lambda m: split_dashes(len(m.group())), lambda t: pfm(t, f) == want)
    return (["39"], (t, f, o)) if t != text else None


def smart(state):
    """With smart off on both sides they agree: then 48 if pfm's quotes
    are commonmark.js's, else the issue of pfm's quotes ("Q")."""
    text, f, o = state
    if not same(pfm(text, f + "-smart"), pandoc(text, o + "-smart")):
        return None
    off = (text, f + "-smart", o + "-smart")
    if quotes_of(unquote(pfm(text, f))) == cm_quotes(cmjs(text, True)):
        return ["48"], off
    return ["Q"], off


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


DECLARATION = re.compile(r"^<![A-Za-z]+[^\sA-Za-z]")


def raw_html(state):
    """Raw HTML off on both sides (and spans of HTML), named by the entry
    that pfm's raw HTML shows: 6, pandoc's markdown starts an HTML block at
    a tag's line right after a line of text, where pfm (as the spec, for a
    tag of the seventh kind) reads the tag in the paragraph; 7, a
    declaration with no whitespace after its name, raw HTML to pfm; 24, a
    line of a tag that is no block-level one, an HTML block to pfm (as the
    spec's seventh kind) and a paragraph's raw inline to pandoc."""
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
    their_inline = set(raws(b, "RawInline", "html"))
    if any(x.strip() in their_inline for x in raws(a, "RawBlock", "html")):
        names.append("24")
    if not names:
        return None
    off = "-raw_html-native_spans"
    return names, (text, f + off, o + off)


BLANK_LINE = re.compile(r"\n[ \t]*\n")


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
    t = rewrite_each(text, NOTE_REF, lambda m: "\\" + m.group(), lambda t: pfm(t, f) == want)
    return (["49"], (t, f, o)) if t != text else None


LIST_LINE = re.compile(r"(?<=\n) {0,3}(?:[-+*]|\d{1,9}[.)])(?:[ \t]|$)", re.M)


def definition_lazy(state):
    """D (an issue): a list marker's line below a definition, outside it,
    is a lazy line in pfm; pandoc's markdown and commonmark_x end the
    definition and start a list. A blank line before each such line, where
    pandoc reads the same, gives pfm's reading pandoc's."""
    text, f, o = state
    if '"DefinitionList"' not in json.dumps(pfm(text, f)):
        return None
    want = pandoc(text, o)
    t = rewrite_each(text, LIST_LINE, lambda m: "\n" + m.group(), lambda t: pandoc(t, o) == want)
    return (["D"], (t, f, o)) if t != text else None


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
LINE_BLOCK_LINE = re.compile(r"(?m)^[^\n]*\|[^\n]*\n(?=\S)")


def lazy_lines(state):
    """23 (CommonMark's containers): only a paragraph takes lazy lines, so
    an item that begins empty, or a line block in a container, ends at a
    line that is not indented, where pandoc's markdown goes on. A blank
    line there (pfm reads the same) makes pandoc's reading pfm's."""
    text, f, o = state
    a = pfm(text, f)
    keep = lambda t: pfm(t, f) == a  # noqa: E731
    t = rewrite_each(text, EMPTY_ITEM, lambda m: m.group() + "\n", keep)
    if '"LineBlock"' in json.dumps(a):
        t = rewrite_each(t, LINE_BLOCK_LINE, lambda m: m.group() + "\n", keep)
    return (["23"], (t, f, o)) if t != text else None


def without_cite_text(x):
    """A `Cite`'s own text taken out (it is the source as written)."""
    if isinstance(x, list):
        return [without_cite_text(e) for e in x]
    if isinstance(x, dict):
        if x.get("t") == "Cite":
            return {"t": "Cite", "c": [without_cite_text(x["c"][0]), []]}
        return {k: without_cite_text(v) for k, v in x.items()}
    return x


CITE_BRACKETS = re.compile(r"\[[^\[\]\n]*@[^\[\]\n]*\]")


def cite_stars(state):
    """50: a `*` that closes nothing in a citation's brackets is text to
    pfm, and to pandoc's markdown makes them no citation: each such `*`
    written escaped, pfm reads the same citations (but their text, the
    source)."""
    text, f, o = state
    want = without_cite_text(pfm(text, f))
    t = rewrite_each(
        text,
        CITE_BRACKETS,
        lambda m: re.sub(r"(?<!\\)\*", lambda _: "\\*", m.group()),
        lambda t: without_cite_text(pfm(t, f)) == want,
    )
    return (["50"], (t, f, o)) if t != text else None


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
    """R (an issue): a marker that is a letter or a roman numeral (`i`,
    `v`, `x`...) and continues no list is a letter to pfm after another
    list, a numeral to pandoc's markdown. Checked: the lists' styles taken
    out, the readings agree, and each list that differs is such a one."""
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
    return ["R"], None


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
]


def commonmark(state):
    """Where CommonMark decides: pfm reads as commonmark.js and pandoc's
    markdown does not; named by the register's entry, "cm" if none."""
    text, f, o = state
    if not as_cmjs(text, pfm(text, f), "-smart" not in f):
        return None
    names = [n for n, pat in CM_ENTRIES if pat.search(text)]
    return names or ["cm"], None


STEPS = [
    dashes,
    simple_tables,
    raw_html,
    tex_over_blank_lines,
    undefined_notes,
    definition_lazy,
    labels_with_brackets,
    lazy_lines,
    cite_stars,
    title_block,
    grid_marks,
    roman_letters,
    smart,
    commonmark,
]


def classify(text: str, fmt: str) -> tuple[list[str], bool]:
    """The classes that explain the difference, and whether they explain
    all of it."""
    state = (text, fmt, oracle_of(fmt))
    before = pfm(text, fmt), pandoc(text, state[2])
    if same(*before):
        return [], True
    found = []
    for step in STEPS:
        r = step(state)
        if r is None:
            continue
        names, new = r
        if new is None:  # explains all that is left
            return found + names, True
        after = pfm(new[0], new[1]), pandoc(new[0], new[2])
        if after == before:
            continue  # took nothing away
        state, before = new, after
        found += names
        if same(*after):
            return found, True
    return found, False

"""commonmark_x's AST conventions, against pandoc's markdown's: where pfm
reads the syntax both have, it builds commonmark_x's AST (DESIGN.md, "Which
reading wins"; Kolen, 2026-12-16), and pandoc's markdown builds its own.
Each convention is a normaliser here, which brings both ASTs to one form;
two readings that agree after `normalise` differ only by the conventions.

    from conventions import normalise, CONVENTIONS
    normalise(blocks) == normalise(other_blocks)

Used by `check_writer.py` (pandoc's markdown reads the pfm writer's text
to the same AST up to these), `diffclass.py` (a class of its own) and
the corpus measurements. Each says what differs; DESIGN.md, "The AST
conventions", lists them.
"""

from __future__ import annotations

import re
from urllib.parse import unquote


def _walk(x, f):
    """`f` on every dict, bottom up."""
    if isinstance(x, list):
        return [_walk(v, f) for v in x]
    if isinstance(x, dict):
        return f({k: _walk(v, f) for k, v in x.items()})
    return x


def plain_para(x):
    """`Plain` or `Para`: markdown decides by what follows a paragraph and
    a list's items as a whole, commonmark_x by a list's tightness."""
    return _walk(x, lambda d: {**d, "t": "Para"} if d.get("t") == "Plain" else d)


def autolink_class(x):
    """An autolink's class: markdown's `uri` or `email`, commonmark_x's
    none."""

    def f(d):
        if d.get("t") == "Link":
            attr = d["c"][0]
            classes = [c for c in attr[1] if c not in ("uri", "email")]
            return {**d, "c": [[attr[0], classes, attr[2]], *d["c"][1:]]}
        return d

    return _walk(x, f)


ENCODED = re.compile(r"%(20|09|0A|0D|3C|3E|7C|22|7B|7D|5B|5D|5E|60)", re.I)


def url_encoding(x):
    """A destination as written (commonmark_x) or with whitespace and
    ``<>|"{}[]^` `` percent-encoded (markdown)."""

    def f(d):
        if d.get("t") in ("Link", "Image"):
            url, title = d["c"][2]
            url = ENCODED.sub(lambda m: unquote(m.group()), url)
            return {**d, "c": [*d["c"][:2], [url, title]]}
        return d

    return _walk(x, f)


def code_spaces(x):
    """A code span's ends: markdown drops every space there, CommonMark
    one at each end when both have one; a raw code span's (`{=format}`)
    commonmark_x keeps, and its line endings, which markdown makes
    spaces."""

    def f(d):
        if d.get("t") in ("Code", "RawInline"):
            return {**d, "c": [d["c"][0], d["c"][1].replace("\n", " ").strip(" ")]}
        return d

    return _walk(x, f)


def pipe_escapes(x):
    """A `\\|` in code or math in a pipe table's cell: commonmark_x drops
    the backslash (the cell's `|` is escaped before its inlines are
    read), markdown keeps it. Every `\\|` in code or math as `|`."""

    def f(d):
        if d.get("t") in ("Code", "Math"):
            return {**d, "c": [d["c"][0], d["c"][1].replace("\\|", "|")]}
        return d

    return _walk(x, f)


def raw_line_ending(x):
    """A raw block's final line ending: commonmark_x keeps it, markdown
    not."""

    def f(d):
        if d.get("t") == "RawBlock":
            return {**d, "c": [d["c"][0], d["c"][1].rstrip("\n")]}
        return d

    return _walk(x, f)


BREAKS = ("Space", "SoftBreak", "LineBreak")


def link_text_ends(x):
    """A link's or image's text (and so an implicit figure's caption):
    markdown trims spaces and line breaks off its ends."""

    def trim(xs):
        xs = list(xs)
        while xs and xs[0].get("t") in BREAKS:
            xs.pop(0)
        while xs and xs[-1].get("t") in BREAKS:
            xs.pop()
        return xs

    def f(d):
        if d.get("t") in ("Link", "Image"):
            return {**d, "c": [d["c"][0], trim(d["c"][1]), d["c"][2]]}
        if d.get("t") == "Figure":
            # (an implicit figure's caption is its image's text)
            short, blocks = d["c"][1]
            blocks = [{**b, "c": trim(b["c"])} if b.get("t") in ("Plain", "Para") else b for b in blocks]
            return {**d, "c": [d["c"][0], [short, blocks], d["c"][2]]}
        return d

    return _walk(x, f)


def title_lines(x):
    """A title over lines: markdown makes each line ending a space,
    commonmark_x keeps it."""

    def f(d):
        if d.get("t") in ("Link", "Image"):
            url, title = d["c"][2]
            title = re.sub(r"[ \t]*\n[ \t]*", " ", title)
            return {**d, "c": [*d["c"][:2], [url, title]]}
        return d

    return _walk(x, f)


def math_ends(x):
    """`$` math's text: markdown trims it, commonmark_x not; and a line's
    indentation in it: markdown keeps it, commonmark_x strips it as it
    does every paragraph line's. TeX reads both the same."""

    def f(d):
        if d.get("t") == "Math":
            return {**d, "c": [d["c"][0], re.sub(r"\n[ \t]+", "\n", d["c"][1].strip())]}
        return d

    return _walk(x, f)


def text_runs(x):
    """Text as words: an entity's character is part of its word in
    markdown (a space too), and markdown's smart puts a no-break space
    after `Mr.`, `p.` and its other abbreviations; commonmark_x reads
    neither. Runs of `Str` and `Space` become one text, a no-break space
    after a period a space, split again into words and spaces."""

    def runs(xs):
        out, text = [], None
        for e in xs:
            if isinstance(e, dict) and e.get("t") in ("Str", "Space"):
                text = (text or "") + (e["c"] if e["t"] == "Str" else " ")
                continue
            if text is not None:
                out += words(text)
                text = None
            out.append(e)
        if text is not None:
            out += words(text)
        return out

    def words(t):
        t = t.replace(". ", ". ")
        out = []
        for i, w in enumerate(t.split(" ")):
            if i:
                out.append({"t": "Space"})
            if w:
                out.append({"t": "Str", "c": w})
        # (runs of spaces as one)
        squeezed = []
        for e in out:
            if e["t"] == "Space" and squeezed and squeezed[-1]["t"] == "Space":
                continue
            squeezed.append(e)
        return squeezed

    def g(v):
        if isinstance(v, list):
            v = [g(e) for e in v]
            if any(isinstance(e, dict) and e.get("t") in ("Str", "Space") for e in v):
                return runs(v)
            return v
        if isinstance(v, dict):
            return {k: g(e) for k, e in v.items()}
        return v

    return g(x)


DASHES = re.compile("[-\u2013\u2014]{2,}|[\u2013\u2014]")


def dashes(x):
    """A run of hyphens under smart: commonmark_x splits it into dashes of
    one kind where it can (`----` two en dashes), markdown greedily (`—-`).
    Each run as its hyphens' count (an en dash two, an em dash three)."""

    def count(m):
        t = m.group()
        return "-" * (t.count("-") + 2 * t.count("\u2013") + 3 * t.count("\u2014"))

    def f(d):
        if d.get("t") == "Str":
            return {**d, "c": DASHES.sub(count, d["c"])}
        return d

    return _walk(x, f)


RENAMED = {"cpp": "c++", "objectivec": "objective-c"}


def code_classes(x):
    """A fenced code block's language: markdown lowercases it, renames
    `c++` and `objective-c`, and puts it before the attributes' classes;
    commonmark_x keeps it as written, after them."""

    def f(d):
        if d.get("t") == "CodeBlock":
            attr = d["c"][0]
            classes = sorted(RENAMED.get(c.lower(), c.lower()) for c in attr[1])
            return {**d, "c": [[attr[0], classes, attr[2]], d["c"][1]]}
        return d

    return _walk(x, f)


def figure_alt(x):
    """A figure's image: markdown takes an `alt` attribute for its
    description and `latex-placement` for the figure's; commonmark_x
    leaves both on the image. The image's description and those two
    attributes taken out."""

    def f(d):
        if d.get("t") == "Figure":
            attr = d["c"][0]
            attr = [attr[0], attr[1], [kv for kv in attr[2] if kv[0] != "latex-placement"]]

            def img(e):
                if e.get("t") == "Image":
                    a = e["c"][0]
                    a = [a[0], a[1], [kv for kv in a[2] if kv[0] not in ("alt", "latex-placement")]]
                    return {**e, "c": [a, [], e["c"][2]]}
                return e

            return {**d, "c": [attr, d["c"][1], _walk(d["c"][2], img)]}
        return d

    return _walk(x, f)


SMALL_CAPS_STYLE = re.compile(r"^\s*font-variant\s*:\s*small-caps\s*;?\s*$")


def implicit_figure(x):
    """An image alone in a paragraph: commonmark_x makes a figure of it
    only from a `Para`, markdown from a `Plain` too (an item of a tight
    list, a definition). A figure that holds one image alone, its caption
    the image's text (no `alt` attribute: figure_alt), made a paragraph of
    the image (the figure's identifier the image's where it has none)."""

    def f(d):
        if d.get("t") == "Figure":
            fattr, (_, caption), body = d["c"]
            if len(body) == 1 and body[0].get("t") in ("Plain", "Para") and len(body[0]["c"]) == 1:
                img = body[0]["c"][0]
                if (
                    img.get("t") == "Image"
                    and not any(k == "alt" for k, _ in img["c"][0][2])
                    and len(caption) == 1
                    and caption[0]["c"] == img["c"][1]
                ):
                    iattr = img["c"][0]
                    attr = [iattr[0] or fattr[0], iattr[1] + fattr[1], iattr[2] + fattr[2]]
                    return {"t": "Para", "c": [{"t": "Image", "c": [attr, img["c"][1], img["c"][2]]}]}
        return d

    return _walk(x, f)


def small_caps(x):
    """A bracketed span of class `smallcaps`, `underline` or `ul`, or of
    style `font-variant: small-caps`: markdown makes `SmallCaps` or
    `Underline` (in a span of the other attributes), commonmark_x a `Span`.
    Each made a span of class `smallcaps` or `underline`, and a span that
    holds one span only merged with it."""

    def f(d):
        t = d.get("t")
        if t == "SmallCaps":
            return merge({"t": "Span", "c": [["", ["smallcaps"], []], d["c"]]})
        if t == "Underline":
            return merge({"t": "Span", "c": [["", ["underline"], []], d["c"]]})
        if t == "Span":
            ident, classes, kvs = d["c"][0]
            classes = ["underline" if c == "ul" else c for c in classes]
            if any(k == "style" and SMALL_CAPS_STYLE.match(v) for k, v in kvs):
                kvs = [kv for kv in kvs if not (kv[0] == "style" and SMALL_CAPS_STYLE.match(kv[1]))]
                classes = classes + ["smallcaps"]
            return merge({"t": "Span", "c": [[ident, classes, kvs], d["c"][1]]})
        return d

    def merge(d):
        (ident, classes, kvs), inner = d["c"]
        if len(inner) == 1 and inner[0].get("t") == "Span":
            (i2, c2, k2), inner = inner[0]["c"]
            ident, classes, kvs = ident or i2, classes + c2, kvs + k2
        return {"t": "Span", "c": [[ident, sorted(set(classes)), sorted(kvs)], inner]}

    return _walk(x, f)


BOXES = {"\u2610": "[ ]", "\u2612": "[x]", "[X]": "[x]"}


def task_boxes(x):
    """A task box: markdown reads one (`☐`, `☒`) in any list's item and
    a definition, from the item's text (an escaped `\\[ ]` too);
    commonmark_x only in a bullet list's item, from the source. Each
    item's or definition's first `Str`, a box, written as one."""

    def box(item):
        if item and item[0].get("t") in ("Plain", "Para") and item[0]["c"]:
            first = item[0]["c"][0]
            if first.get("t") == "Str" and first["c"] in BOXES:
                b = {**item[0], "c": [{"t": "Str", "c": BOXES[first["c"]]}, *item[0]["c"][1:]]}
                return [b, *item[1:]]
        return item

    def f(d):
        if d.get("t") == "OrderedList":
            return {**d, "c": [d["c"][0], [box(i) for i in d["c"][1]]]}
        if d.get("t") == "BulletList":
            return {**d, "c": [box(i) for i in d["c"]]}
        if d.get("t") == "DefinitionList":
            return {**d, "c": [[term, [box(x) for x in defs]] for term, defs in d["c"]]}
        return d

    return _walk(x, f)


def empty_head(x):
    """A pipe table's header of empty cells: markdown's table has no head,
    commonmark_x's a row of empty cells."""

    def f(d):
        if d.get("t") == "Table":
            head = d["c"][3]
            if head[1] and all(not cell[4] for row in head[1] for cell in row[1]):
                c = list(d["c"])
                c[3] = [head[0], []]
                return {**d, "c": c}
        return d

    return _walk(x, f)


def raw_tex_indent(x):
    """Raw TeX over a paragraph's lines: markdown keeps the lines'
    indentation, commonmark_x's paragraph has none."""

    def f(d):
        if d.get("t") == "RawInline" and d["c"][0] == "tex":
            return {**d, "c": [d["c"][0], re.sub(r"\n[ \t]+", "\n", d["c"][1])]}
        return d

    return _walk(x, f)


CONVENTIONS = [
    plain_para,
    autolink_class,
    url_encoding,
    # (before code_spaces, which makes raw TeX's line endings spaces)
    raw_tex_indent,
    code_spaces,
    pipe_escapes,
    raw_line_ending,
    link_text_ends,
    title_lines,
    math_ends,
    code_classes,
    implicit_figure,
    figure_alt,
    small_caps,
    task_boxes,
    empty_head,
    text_runs,
    dashes,
]


def normalise(x):
    """Both readings brought to one form by every convention."""
    for f in CONVENTIONS:
        x = f(x)
    return x

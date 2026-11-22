#!/usr/bin/env python3
"""Generate src/html_attrs_table.rs: the attribute names pandoc's HTML
writer writes as they are; it writes any other key of an element's
attributes with `data-` before it (`{foo=1}` is `data-foo="1"`). Names
with `data-` or `aria-` first, or with a `:`, are written as they are by
a rule (`attr_name` in src/html.rs), checked here and left out of the
table.

The candidates are the attribute names of public indexes (HTML's, old and
new, WAI-ARIA's, RDFa's, SVG's, MathML's) and of this repository's test
inputs; pandoc writes each on a span, and the table is those it does not
prefix.

    pixi run python scripts/gen_html_attrs.py   # then cargo fmt

At a new pandoc release, run it again (sources are cached in
target/sources/; delete them to fetch the latest) and read the diff.
"""

import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sources import ROOT, fetch, header, pandoc, rust_list, test_inputs  # noqa: E402

WHATWG = "https://html.spec.whatwg.org/multipage"
HTML53 = "https://www.w3.org/TR/2018/WD-html53-20181018/fullindex.html"
HTML4 = "https://www.w3.org/TR/html401/index/attributes.html"
ARIA = "https://www.w3.org/TR/wai-aria-1.2/"
RDFA = "https://www.w3.org/TR/rdfa-core/"
SVG = "https://www.w3.org/TR/SVG2/attindex.html"
MATHML = "https://www.w3.org/TR/mathml-core/"
SOURCES = [
    (f"{WHATWG}/indices.html", "WHATWG HTML Living Standard, index of attributes and of event handlers; CC BY 4.0"),
    (f"{WHATWG}/obsolete.html", "the same, obsolete features; CC BY 4.0"),
    (HTML53, "W3C HTML 5.3 Working Draft of 2018, index; W3C Document License"),
    (HTML4, "W3C HTML 4.01, index of attributes; W3C Document License"),
    (ARIA, "W3C WAI-ARIA 1.2; W3C Document License"),
    (RDFA, "W3C RDFa Core 1.1; W3C Document License"),
    (SVG, "W3C SVG 2, attribute index; W3C Document License"),
    (MATHML, "W3C MathML Core; W3C Document License"),
    ("tests/data", "this repository's test inputs"),
]
NAME = r"[A-Za-z_][A-Za-z0-9_.:-]*"
OUT = ROOT / "src" / "html_attrs_table.rs"


def text(html: str) -> str:
    return re.sub(r"<[^>]*>", " ", html)


def first_cells(html: str) -> set[str]:
    """The names in the first cell of every table row."""
    rows = re.split(r"<tr\b[^>]*>", html, flags=re.I)[1:]
    cells = [re.split(r"<td\b", r, maxsplit=1, flags=re.I)[0] for r in rows]
    return {w for c in cells for w in re.split(r"[\s,;]+", text(c))}


def candidates() -> set[str]:
    names = {n for url in [f"{WHATWG}/indices.html", HTML53] for n in first_cells(fetch(url))}
    names |= set(re.findall(r'<td title="Name">\s*<a [^>]*>\s*([^<\s]+)', fetch(HTML4)))
    names |= {text(c).strip() for c in re.findall(r"<code>(.*?)</code>", fetch(f"{WHATWG}/obsolete.html"))}
    names |= {text(c).strip() for c in re.findall(r"<code>(.*?)</code>", fetch(ARIA))}
    names |= set(re.findall(r"@([a-z]+)", fetch(RDFA)))
    names |= set(re.findall(r'class="attr-name"><a [^>]*><span>([^<]+)', fetch(SVG)))
    names |= set(re.findall(r'data-dfn-type="element-attr"[^>]*>([^<]+)<', fetch(MATHML)))
    # an attribute in a test input: `key=value` (pfm), `key="value"` (HTML)
    names |= set(re.findall(rf"(?<![\w-])({NAME})=", test_inputs()))
    return {n for n in names if re.fullmatch(NAME, n)}


def written(names: list[str]) -> list[str]:
    """The names pandoc writes as they are, of `names`."""
    spans = [{"t": "Span", "c": [["", [], [[n, "v"]]], [{"t": "Str", "c": "x"}]]} for n in names]
    doc = {"pandoc-api-version": [1, 23, 1], "meta": {}, "blocks": [{"t": "Para", "c": spans}]}
    html = pandoc(["-f", "json", "-t", "html5", "--wrap=none"], json.dumps(doc))
    attrs = re.findall(r"<span([^>]*)>x</span>", html)
    assert len(attrs) == len(names)
    return [n for n, a in zip(names, attrs) if f' data-{n}="v"' not in a]


def main() -> None:
    # the rule: these are written as they are
    by_rule = ["data-q", "aria-q", "q:r"]
    assert written(by_rule) == by_rule
    cands = sorted(n for n in candidates() if not n.startswith(("data-", "aria-")) and ":" not in n)
    found = written(cands)
    OUT.write_text(
        header("gen_html_attrs.py", "Attributes pandoc's HTML writer knows.", SOURCES)
        + rust_list(
            "HTML_ATTRS",
            "Attribute names pandoc's HTML writer writes as they are (but those of the\n/// rule in `attr_name`); it writes others with `data-` before them.",
            found,
        ),
        encoding="utf-8",
    )
    print(f"{OUT.name}: {len(found)} of {len(cands)} candidates")


if __name__ == "__main__":
    main()

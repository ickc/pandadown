#!/usr/bin/env python3
"""Generate src/block_tags_table.rs: the HTML tags that pandoc's markdown
reader does not read back as the raw HTML inline they were written as, so
that the pfm writer writes a raw HTML inline with such a tag as a raw
code span (`` `<p>`{=html} ``):

- BLOCK_TAGS: not within a paragraph (`a <p> b` is two blocks around a
  raw block; `a <!DOCTYPE x> b` is text);
- EITHER_TAGS: not those, but not first in a paragraph (`<audio> b` is a
  raw block, `a <audio> b` one paragraph).

A name counts if its start tag or its end tag does so (`<?NAME x?>` and
`<!NAME x>` for names with `?` or `!` first). Candidates: the element
names of public vocabularies (HTML's, old and new; SVG's, MathML's,
DocBook's; XML's declarations), and the tags of this
repository's test inputs.

    pixi run python scripts/gen_block_tags.py   # then cargo fmt

At a new pandoc release, run it again (sources are cached in
target/sources/; delete them to fetch the latest) and read the diff.
"""

import re
import sys
from concurrent.futures import ThreadPoolExecutor
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sources import ROOT, fetch, header, pandoc_json, rust_list, test_inputs  # noqa: E402

WHATWG = "https://html.spec.whatwg.org/multipage"
HTML4 = "https://www.w3.org/TR/html401/index/elements.html"
SVG = "https://www.w3.org/TR/SVG2/eltindex.html"
MATHML = "https://www.w3.org/TR/mathml-core/"
DOCBOOK = "https://docs.oasis-open.org/docbook/docbook/v5.2/os/rng/docbook.rng"
XML = "https://www.w3.org/TR/xml/"
SOURCES = [
    (f"{WHATWG}/indices.html", "WHATWG HTML Living Standard, list of elements; CC BY 4.0"),
    (f"{WHATWG}/obsolete.html", "the same, obsolete features; CC BY 4.0"),
    (HTML4, "W3C HTML 4.01, index of elements; W3C Document License"),
    (SVG, "W3C SVG 2, element index; W3C Document License"),
    (MATHML, "W3C MathML Core; W3C Document License"),
    (DOCBOOK, "OASIS DocBook 5.2 schema; the DocBook licence (copy with notice)"),
    (XML, "W3C XML 1.0, its declarations; W3C Document License"),
    ("tests/data", "this repository's test inputs"),
]
# (what the writer reads as a tag's name: `scan`'s pandoc_tag)
NAME = r"[?!]?[a-z][a-z0-9]*"
OUT = ROOT / "src" / "block_tags_table.rs"


def first_cells(html: str) -> set[str]:
    rows = re.split(r"<tr\b[^>]*>", html, flags=re.I)[1:]
    cells = [re.sub(r"<[^>]*>", " ", re.split(r"<td\b", r, maxsplit=1, flags=re.I)[0]) for r in rows]
    return {w for c in cells for w in re.split(r"[\s,;]+", c)}


def candidates() -> set[str]:
    names = first_cells(fetch(f"{WHATWG}/indices.html"))
    names |= set(re.findall(r"<code>([^<]+)</code>", fetch(f"{WHATWG}/obsolete.html")))
    names |= set(re.findall(r'<td title="Name"><a [^>]*>\s*([^<\s]+)', fetch(HTML4)))
    names |= set(re.findall(r'class="element-name">‘<a [^>]*>(?:<span>)?([^<]+)', fetch(SVG)))
    names |= set(re.findall(r'data-dfn-type="element"[^>]*>([^<]+)<', fetch(MATHML)))
    names |= set(re.findall(r'<element name="([^"]+)"', fetch(DOCBOOK)))
    names |= set(re.findall(r"&lt;([!?][A-Za-z]+)", fetch(XML)))
    names |= set(re.findall(r"</?([A-Za-z][A-Za-z0-9]*)", test_inputs()))
    return {n.lower() for n in names if re.fullmatch(NAME, n.lower())}


def tags(name: str) -> list[str]:
    if name[0] == "?":
        return [f"<{name} x?>"]
    if name[0] == "!":
        return [f"<{name} x>"]
    return [f"<{name}>", f"</{name}>"]


def raw(tag: str, before: list) -> list:
    """A paragraph of `before`, the raw inline `tag`, and `b`."""
    inlines = [*before, {"t": "RawInline", "c": ["html", tag]}, {"t": "Space"}, {"t": "Str", "c": "b"}]
    return [{"t": "Para", "c": inlines}]


def classify(name: str) -> tuple[str, str | None]:
    a = [{"t": "Str", "c": "a"}, {"t": "Space"}]
    if any(pandoc_json(f"a {tag} b\n") != raw(tag, a) for tag in tags(name)):
        return name, "block"
    if any(pandoc_json(f"{tag} b\n") != raw(tag, []) for tag in tags(name)):
        return name, "either"
    return name, None


def main() -> None:
    cands = sorted(candidates())
    with ThreadPoolExecutor(16) as pool:
        kinds = dict(pool.map(classify, cands))
    block = [n for n, k in kinds.items() if k == "block"]
    either = [n for n, k in kinds.items() if k == "either"]
    OUT.write_text(
        header("gen_block_tags.py", "Tags pandoc's markdown does not read as raw inlines.", SOURCES)
        + rust_list("BLOCK_TAGS", "Tags that pandoc's markdown does not read as a raw inline within a paragraph.", block)
        + rust_list("EITHER_TAGS", "Tags that pandoc's markdown does not read as a raw inline first in a paragraph.", either),
        encoding="utf-8",
    )
    print(f"{OUT.name}: {len(block)} block, {len(either)} either, of {len(cands)} candidates")


if __name__ == "__main__":
    main()

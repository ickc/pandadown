#!/usr/bin/env python3
"""Generate src/abbreviations_table.rs: the abbreviations after which
pandoc's markdown reader (smart) writes a no-break space (`Mr. x` is
`Str "Mr.\\160x"`), asked of pandoc for every candidate from public lists
of English abbreviations, from this repository's test inputs, and from
`scripts/candidates/abbreviations.txt` (words met in real documents).

    pixi run python scripts/gen_abbreviations.py   # then cargo fmt

It needs `pdftotext` (poppler) for the GPO Style Manual's chapter.

At a new pandoc release, run it again (sources are cached in
target/sources/; delete them to fetch the latest) and read the diff.
Candidates never come from pandoc's own list (its data file), by any route.
"""

import re
import subprocess
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from sources import ROOT, cached, fetch, header, pandoc_json, rust_list, test_inputs  # noqa: E402

CLDR = "https://raw.githubusercontent.com/unicode-org/cldr/release-48/common/segments/en.xml"
SEGMENTER = "https://raw.githubusercontent.com/diasks2/pragmatic_segmenter/v0.3.23/lib/pragmatic_segmenter/languages/common.rb"
WIKIPEDIA = "https://en.wikipedia.org/w/index.php?title=List_of_Latin_abbreviations&action=raw&oldid=1378902106"
CSL = "https://raw.githubusercontent.com/citation-style-language/locales/v0.0.107"
GPO = "https://www.govinfo.gov/content/pkg/GPO-STYLEMANUAL-2016/pdf/GPO-STYLEMANUAL-2016-11.pdf"
SOURCES = [
    (CLDR, "Unicode CLDR, English sentence-break suppressions; Unicode License v3"),
    (SEGMENTER, "pragmatic_segmenter's abbreviations, by Kevin S. Dias; MIT"),
    (WIKIPEDIA, "Wikipedia, List of Latin abbreviations, revision of 2026-10-06; CC BY-SA 4.0"),
    (f"{CSL}/locales-en-US.xml", "Citation Style Language, English terms; CC BY-SA 3.0"),
    (f"{CSL}/locales-en-GB.xml", "the same, British English; CC BY-SA 3.0"),
    (GPO, "U.S. GPO Style Manual 2016, chapter 9, Abbreviations; public domain"),
    ("tests/data", "this repository's test inputs"),
    ("scripts/candidates/abbreviations.txt", "words met in real documents, kept by hand"),
]
WORD = r"[A-Za-z][A-Za-z.]*\."
OUT = ROOT / "src" / "abbreviations_table.rs"


def pdf_text(url: str) -> str:
    # (pdftotext is poppler's)
    return subprocess.run(["pdftotext", "-layout", str(cached(url)), "-"], capture_output=True, text=True, check=True).stdout


def candidates() -> set[str]:
    words = set(re.findall(r"<suppression>([^<]*)</suppression>", fetch(CLDR)))
    rb = re.search(r"ABBREVIATIONS = Set.new\(\[(.*?)\]\)", fetch(SEGMENTER)).group(1)
    words |= {w + "." for w in re.findall(r"'([^']+)'", rb)}
    for url in (WIKIPEDIA, f"{CSL}/locales-en-US.xml", f"{CSL}/locales-en-GB.xml"):
        words |= set(re.findall(rf"\b{WORD}", fetch(url)))
    words |= set(re.findall(rf"\b{WORD}", pdf_text(GPO)))
    words |= set(re.findall(rf"\b{WORD}", test_inputs()))
    extra = (ROOT / "scripts" / "candidates" / "abbreviations.txt").read_text(encoding="utf-8")
    words |= {line.strip() for line in extra.splitlines() if line.strip() and not line.startswith("#")}
    # each in its case as found, all lower, and capitalized
    words = {v for w in words for v in (w, w.lower(), w[:1].upper() + w[1:].lower())}
    return {w for w in words if re.fullmatch(WORD, w)}


def main() -> None:
    cands = sorted(candidates())
    # one paragraph each: `w CANDIDATE x` (a word first: `A. x` is a list)
    blocks = pandoc_json("".join(f"w {c} x\n\n" for c in cands))
    assert len(blocks) == len(cands)
    found = [c for c, b in zip(cands, blocks) if {"t": "Str", "c": f"{c} x"} in b["c"]]
    OUT.write_text(
        header("gen_abbreviations.py", "pandoc's markdown abbreviations.", SOURCES)
        + rust_list(
            "ABBREVIATIONS",
            "The words after which pandoc's markdown (smart) writes a no-break space.",
            found,
        ),
        encoding="utf-8",
    )
    print(f"{OUT.name}: {len(found)} of {len(cands)} candidates")


if __name__ == "__main__":
    main()

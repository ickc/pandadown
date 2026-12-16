# Status

What works now, against which pandoc, and what comes next for the library.
Reasons are in DESIGN.md; how the code works, ARCHITECTURE.md. Last
updated 2026-12-16.

pandadown is at 0.1.0: its Rust API and its command may still change in
any release. It is not on crates.io. The oracle is **pandoc 3.14**
(commonmark 0.3.2, commonmark-extensions 0.2.8): every expected output in
`tests/expected/` is that pandoc's. "The private corpus" below is about
1,100 real documents of the author's in pandoc's markdown, read in place
and never committed (DESIGN.md, "A real-documents corpus").

(Named panmark until 2026-11-22. `pfm` keeps its name: pandoc-flavored
markdown.)

## What works

| | state |
|---|---|
| CommonMark (`commonmark`) | all 652 spec examples, all 37 regressions: pandoc's AST and HTML |
| `commonmark_x`, `gfm`, extensions | all of their extensions; 2566 of 2568 test cases against pandoc 3.14 (the rest: 1 pandoc quirk, 1 sourcepos) |
| also | east_asian_line_breaks, rebase_relative_paths (all 30 extensions but sourcepos, which is not supported on purpose) |
| HTML writer | all 2568 cases, from pandoc's AST; on any AST (`scripts/check_html.py`): 0 unrecorded differences on 75,000 random documents (panir's fuzzer), the 941 outputs of a filter collection ([panir-filters](https://github.com/ickc/panir-filters)), 28 documents of other readers and the private corpus's 1096 readable files (2026-11-21); 31 small cases in `tests/html_writer.rs` (DESIGN.md "The HTML writer on any AST") |
| real documents | pandoc's MANUAL, changelog, docs: identical AST and HTML in all three formats |
| deviations | one register, `DEVIATIONS.md` (2026-12-16): 52 entries (one withdrawn), each with what pandadown and pandoc read, why and its examples; `tests/deviations.rs` (`register`) checks it against the specs' `example deviation`s, its own cases and `known_failures.txt`, both ways |
| CommonMark as pfm | `tests/pfm_vs_commonmark.rs` (2026-12-16): CommonMark's 652 examples, 37 regressions and 23 extension specs (918 cases) read as pfm: 185 differ from CommonMark's reading, each listed with its written rule (143 only in markdown's AST, 42 by pfm's dialect rules); 4 of them also show a bug (#61, #62) |
| differential test | against pandoc 3.14, 90,000 random documents: only the deliberate deviations (`DEVIATIONS.md`); against commonmark.js, the reference implementation, 100,000: 1 differs, commonmark.js's own (`scripts/cmjs_check.py`). pfm against pandoc's markdown, `--neutral --classify` (2026-12-16), 3 seeds × 3,000: 85, 77 and 87 differ, each in a checked class (`scripts/diffclass.py`), none unexplained: 39 dashes 71, 48 quotes as commonmark.js 55, #64 quotes not commonmark.js's 93, and 30 in 6, 7, 14, 23, 24, 25, 33, 38, 46, 49, 50, #65, #66 (`DEVIATIONS.md`, "Random and real documents"); the private corpus, 70 of 974 files differ, none unexplained (23, smart_x, 24 and 41 the most; #59, #64) |
| safety | `forbid(unsafe_code)`; no panic, no stack overflow (1 MiB stack, optimized); no output out of proportion to the input (what references and YAML's aliases add is bounded) |
| time | linear on 118 pathological inputs (DESIGN.md "Linear time, again" and "The review"), and on the same inputs in pfm (`linear_time_pfm`) and through the writer; about 40 MB/s to HTML in commonmark, 30–35 in the others; 36–39× pandoc; against Rust's parsers: `bench/` |
| memory | `markdown_to_html` and `markdown_to_json` (the latter byte-identical to pandoc's): 10–14× the input (pandoc: about 125×); a whole AST (`parse`): about 23× (panir's boxed variants and `Text`) |
| JavaScript | `js/pandadown.mjs`: the wasm32-wasip1 command (1.2 MB optimized for size, 2.0 MB as the release profile builds it, its debug sections stripped; a browser needs them stripped) with its own WASI; Node, browsers; same output as native, same speed |
| `pfm` | `-f pfm`: markdown's 74 extension names and defaults, all read but 6 out of scope (simple and multiline tables among them, decided); pfm's own table_width_attributes (widths, row header columns and bodies' head rows as the caption's attributes), grid_tables_x (the rest of the table AST in grid tables), table_captions_x (short captions, captions of several blocks) and, off by default, table_syntax (since 2026-12-15: each table's syntax as `table-syntax=pipe` or `grid`, and the writer keeps a grid table a grid table; for a formatter; DESIGN.md, "The source's table syntax"); 292 spec examples over 41 specs. The private corpus (2026-11-13): 920 of 1131 files give pandoc 3.14's blocks exactly, tables apart from widths (`scripts/difftest.py --formats pfm`); the rest are CommonMark's syntax and HTML blocks, on purpose (DESIGN.md, open questions 7 and 8). A worked example (2026-11-27): `docs/examples/fancy-table.md`, two tables (MDN's planets, CC0, and a made-up programme) that use all of pandoc's table AST, modelled on pantable's fancy-table example; read to a recorded AST, and through the pfm writer back to it (`tests/examples.rs`) |
| pfm writer | `-t pfm` (`-t pfm-grid_tables` refused since 2026-12-15: pfm writes grid tables where a pipe table won't do): its text reads back to the same AST in pfm, and in pandoc with pfm's own grid_tables_x and table_captions_x off, apart from tables' widths. Spec inputs: 263 of 284 read back the same by pfm and pandoc (`scripts/check_writer.py`; most of the rest are tables read with pandoc's widths, which are not written back, decided); pandoc's own test tables (`examples/table_roundtrip`): 164 of 206 read back the same, the rest markdown's limits; the private corpus (2026-11-13): all in pfm, 1066 of 1131 in both; random pfm documents: 129 of 20,000 fail (`--ignored`; most are example references) |
| source map | `markdown_to_html_blocks`: `markdown_to_html`'s HTML in pieces, each top-level block's with its first and last line (the end piece, footnotes, none); joined, the same HTML on every test input and 200,000 random documents; against pandoc 3.14's sourcepos, on the test inputs and 20,000 random documents (20,047 documents, 41,254 blocks), every difference is one of five kinds of pandoc's (DESIGN.md, "Source positions"); `markdown_to_html` no slower (instructions within noise), the pieces about 1% more |
| source spans | `source_spans` (`-t spans`): where each piece of syntax is in the input, as byte ranges of the input as given (through tabs, NFC, a byte order mark, NUL, line endings): elements (headings, emphasis, code, links and their text, destination and title, a wikilink's text and page on the two sides of its `|`, math, raw HTML and TeX, quotes, list items, divs, notes, citations, tables' parts, rows and cells, definitions, metadata...) and their markers; a grid table's inside too (2026-11-27): its parts, rows, borders, and each cell's text read as a document of its own, an element over several of a cell's lines a span on each (`Span::continued`, `continues`). In order, nested or apart; the same constructs as the AST, kind by kind, on every test input, 1,000,000 random documents and 50,000 random grid tables, but for differences each said and tested (DESIGN.md, "Source spans", has the table); against pandoc 3.14's sourcepos, on the test inputs and 20,000 random documents (20,047 documents, 31,221 elements), every difference is one of six kinds; the other entry points no slower (instructions within noise); the spans themselves cost less than `parse` (0.8–0.9×); some kinds alone (`source_spans_where`, 2026-12-03): the same spans filtered, the others held one block at a time (a note of 13 MB of links in paragraphs: 134 MB where all spans took 481) |
| fragments | `Options::fragments` (2026-11-28): some lines of a text read as one document for references, notes, identifiers, example numbers and implicit references, each fragment with a block structure of its own, the lines between not read; every entry point (`parse_with`, the HTML and JSON writers, `markdown_to_html_blocks`, `source_spans`, `table::tables`). Fragments that refer to nothing read as each alone, exactly, on 3,000 random documents (HTML pieces and spans); a text read whole as before (DESIGN.md, "Fragments") |
| table model | `pandadown::table` (2026-11-27): a pipe or grid table read as cells that keep their source text exactly, each line's place in the input, parts, rows, attributes and caption; written back as an aligned grid table (a fixed point; a cell's change changes no other's text), or as a pipe table where it fits one (`pipe_misfit` says why not); operations (rows and columns inserted, deleted, moved; cells merged and split; alignment; rows between parts) that never lose a cell's text. Same AST written back on every table of the test inputs (87), pandoc's own test tables (530), the private corpus (228) and 100,000 random tables with 160,000 operations, but for named limits (DESIGN.md, "The table model"); pfm's widths never change, pandoc's reading's only where a column must grow |
| TaskPaper | `pandadown::taskpaper`, `-f taskpaper`, `-t taskpaper` (2026-11-27; docs/taskpaper.md): zed-taskpaper's dialect, its tree-sitter corpus's 25 cases the same tree; a model with each item's parts as byte ranges, spans for an editor (with the dimming of `@done`/`@cancelled` subtrees); a reader to pandoc's AST (a project a section `Div` with its heading, tasks a list with pandoc's boxes, notes paragraphs, tags org's spans) and a writer from any AST, `read(write(read(x))) == read(x)` on the corpus, the demo, 20,000 random outlines and fuzzing; HTML in pieces with their lines; TaskPaper 3's queries (birch-outline's grammar and evaluation: every axis, type, predicate, modifier, slice and set operation, `[d]` dates against a now the caller gives; `matches` with the optional feature `taskpaper-regex`, the linear-time `regex` crate, since 2026-11-28), birch's query and date tests passing; the edits of zed-taskpaper's language server (toggles, archive, sort by `@due`, task and note, the formatter, counts); to Markdown and back (`to_markdown`, `from_markdown`, `-f taskpaper -t pfm`): an outline through Markdown is the outline normalised, on the corpus, the demo and 20,000 random hostile outlines. Linear; queries bounded |
| JSON in | `-f json`: pandoc's JSON (API 1.23) to any of pandadown's writers, several files' blocks in turn and their metadata merged as pandoc does |
| pandoc reader | `pandoc/pandadown.lua`: `pandoc -f pandadown.lua --citeproc` gives `pandoc -f markdown --citeproc`'s output; in CI |
| markdown writer | `to_markdown`: all 2568 CommonMark test inputs round-trip (AST and text); 2000 random documents (at 1,000,000: 3 fail, which CommonMark cannot write: DESIGN.md "The markdown writer"); pandoc's docs: fixed point, and pandoc reads it back the same. Tables (2026-12-15, DESIGN.md "Tables in the CommonMark flavours"): as pandoc's writers, a pipe table where one can show the table, else an HTML table (raw_html; its text pandoc's but for line breaks); without raw_html a flattened pipe table (pandoc: `[TABLE]`). 35 shapes in five flavours against pandoc's outputs (11 of 175 pairs differ on purpose, pinned), all fixed points; 100,000 random tables, 318,192 writes, all fixed points (2,000 in the tests); linear |
| wrapping | `to_markdown_with` and `--wrap auto\|none\|preserve`, `--columns`: pandoc's defaults (`auto`, 72) for the command; a fixed point (DESIGN.md "Wrapping"); every round-tripping test input, wrapped at 20 and 72, and 20,000 random documents of each kind read back the same. Wrapped: about 20% more time and 30% more memory than unwrapped |
| writer's style | 2026-12-11 (DESIGN.md, "The writer's style"): a formatter's choices where the AST leaves one, in every flavour: plain YAML (quoted only where YAML needs it), identifiers the reader would make left out, a `:` escaped only before an emoji's alias, `---` rules, aligned pipe tables and grid tables drawn by the table model's own code (each leaves the other's as it is, tested both ways), `::: word` divs, pandoc's `: ` definitions, line blocks' indentation as spaces. Each rule linear (`linear_time_writer_style`: 17 inputs at two sizes, pfm and commonmark_x); the round trips, `check_writer.py` and the CommonMark family against pandoc at their numbers; the writer 0–5% slower (pfm and commonmark_x on text with wide tables, which aligned are larger: 19% more text written and read back; gfm within noise), linear. Reading metadata of many keys was quadratic (keys compared pairwise): fixed |
| writer's spec | 2026-12-16 (DESIGN.md, "The writer's spec"): the text written, pinned byte for byte, in `tests/data/writer/` (`tests/writer_spec.rs`): 122 examples in 8 files (escaping 32, pfm 26, style 20, cannot 15, reverse 14, tables 6, wrapping 5, faults 4), each written in pfm and commonmark_x (gfm and commonmark shown where they write otherwise), each read back and written again; a row of the style table, an escaping rule, a rule run in reverse, a pfm addition each. What the writer cannot write is a closed list of 16, each with its example, checked both ways. 8 faults found and pinned, filed (#68 to #75), with #60 and four known before. A change of style: `PANDADOWN_UPDATE_WRITER=1 cargo test --test writer_spec`, and the diff |
| provenance | pandoc's source code was read in pfm's first days (2026-10-01 to 10-17). The 27 sites written then were written again in a clean room (2026-11-22); the lists of names that came from pandoc's source are made again by scripts from public candidates asked of pandoc; pandoc's own tests are fetched when the tests run, never committed. The account and its limits: DESIGN.md, "Prior art", "The clean room of 2026-11" and "The lists and the test data, made clean"; `cleanroom/` |
| licence | GPL-2.0-or-later (`LICENSE.md`); the BSD and MIT notices of what it takes from others in `THIRD-PARTY-NOTICES.md` |
| CI | on every push to `main` and every pull request: the tests on Linux, macOS and Windows; on Linux also linear time, the Lua reader through pandoc, clippy and fmt, the minimum Rust (1.97), wasm32 and JavaScript. `scripts/ci-local` runs the Linux jobs locally |

## Not supported, on purpose

- pandoc's `sourcepos` (DESIGN.md, "Source positions").
- In pfm: simple and multiline tables, markdown_in_html_blocks,
  markdown_attribute, literate_haskell, gutenberg (DESIGN.md, "Phase 3"
  and "Tables"); markdown inside or next to HTML tags (open question 7).
- HTML: math methods other than MathJax, syntax highlighting,
  `--standalone`.
- Where pandoc and CommonMark's spec disagree, the spec: the deliberate
  deviations (`DEVIATIONS.md`).

## Known differences and limits

- pfm against pandoc's markdown, on random documents that the two
  dialects should read alike (`scripts/difftest.py --neutral`): smart
  quotes (pandoc's are its own recursive parser: about 1 in 10 random
  quote-heavy strings differ); a metadata value's nested list or
  reference definition on its unterminated last line; citations' note
  numbers after an undefined note's reference and in notes in notes
  (accepted: DESIGN.md).
- Reader bugs found by reading CommonMark's spec as pfm (2026-12-16):
  `* * *` after a list item's paragraph is read as empty nested items
  (#61); a line ending right before a link title's closing quote is a
  space (#62).
- From the clean room, not matched yet: an escaped or entity `;` still
  separates authors and citations; a braced citation key is read for at
  most 1 KB; a line block's continuation after an empty line; some rarer
  raw TeX commands (`\cites`, `\texorpdfstring`, `\si`, `\rule`, font
  declarations).
- What the writer cannot write: a closed list of 16 (DESIGN.md, "What
  the writer cannot write"), each pinned with what it reads back to.
- Writer faults, pinned in `tests/data/writer/` (marked with the issue):
  #68 to #75 (needless escapes in gfm, commonmark and commonmark_x, a
  backslash before a space sending a pfm block to the generous fallback,
  smart's characters written as Unicode, a final line ending too many or
  missing, notes in notes, raw TeX before a letter) and #60; known
  before: a note whose only content is an image, a note in a title in
  the metadata, raw TeX that took a line ending (`faults.md`).
- The CommonMark flavours' tables: a pipe table loses what it can't
  show (later head rows, the foot, bodies, attributes, row heads; the
  caption is a paragraph after it), as pandoc's; an HTML table reads back
  as raw HTML; a caption in a tight list's item makes the list loose when
  read back.
- Abbreviations: the generated list misses five lower-case scholarly
  abbreviations that pandoc knows (DESIGN.md, "The lists and the test
  data, made clean").

## Next

1. **pfm**: the known differences above, one at a time, under the reading
   rule (DESIGN.md, "Which reading wins": CommonMark and its extensions'
   specs first, then pandoc's syntax read CommonMark's way, then pandoc
   exactly).
2. **At each pandoc release**: the oracle moved on, the expected outputs
   and the generated lists made again, their differences read (DESIGN.md,
   "pandoc 3.13", "pandoc 3.14").
3. **TaskPaper in Panda** (the editor's half): what it asks of
   `pandadown::taskpaper`; the open questions in DESIGN.md, "TaskPaper"
   (projects as bare headings, `matches`, blank lines, a query's
   keywords) wait on Kolen.
4. When needed: **the source map's next slices** (spans for a changed
   block alone, offsets in UTF-16 for JavaScript: DESIGN.md, "Source
   spans", says what is left); **the table model's** limits, if the
   editor meets them (DESIGN.md, "The table model");
   **an npm package** around
   `js/pandadown.mjs` (when a JavaScript user exists).

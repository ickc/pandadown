# Status

What works now, against which pandoc, and what comes next for the library.
Reasons are in DESIGN.md; how the code works, ARCHITECTURE.md. Last
updated 2026-12-19.

pfm is at **pfm 1.0**, frozen 2026-12-19 ([SPEC.md](SPEC.md), the way in;
[CHANGELOG.md](CHANGELOG.md); what is promised and how it changes:
DESIGN.md, "pfm 1.0: what is promised"). pandadown, the crate, is at
0.1.0, a version not tied to pfm's: its Rust API and its command may
still change in any release. It is not on crates.io. The oracle is **pandoc 3.15**
(commonmark 0.4, commonmark-extensions 0.3; since 2026-12-19: DESIGN.md, "pandoc 3.15"): every expected output in
`tests/expected/` is that pandoc's. Six spec examples keep pfm 1.0's reading against it, pending Kolen's call (DEVIATIONS.md, 71). "The private corpus" below is about
1,100 real documents of the author's in pandoc's markdown, read in place
and never committed (DESIGN.md, "A real-documents corpus").

(Named panmark until 2026-11-22. `pfm` keeps its name: pandoc-flavored
markdown.)

## What works

| | state |
|---|---|
| CommonMark (`commonmark`) | all 652 spec examples, all 37 regressions: pandoc's AST and HTML |
| `commonmark_x`, `gfm`, extensions | all of their extensions; 2569 of 2571 test cases against pandoc 3.15 (the rest: 1 pandoc quirk, 1 sourcepos) |
| also | east_asian_line_breaks, rebase_relative_paths (all 30 extensions but sourcepos, which is not supported on purpose) |
| HTML writer | all 2568 cases, from pandoc's AST; on any AST (`scripts/check_html.py`): 0 unrecorded differences on 75,000 random documents (panir's fuzzer), the 941 outputs of a filter collection ([panir-filters](https://github.com/ickc/panir-filters)), 28 documents of other readers and the private corpus's 1096 readable files (2026-11-21); 31 small cases in `tests/html_writer.rs` (DESIGN.md "The HTML writer on any AST") |
| real documents | pandoc's MANUAL, changelog, docs: identical AST and HTML in all three formats |
| deviations | one register, `DEVIATIONS.md` (2026-12-17): 70 entries (18 withdrawn with pfm's new base, numbers kept; 64 and 65 with example lists, 66 and 67 before the freeze, 2026-12-17; 68 with the last rare issues, 2026-12-18; 69 and 70, `\ ` a no-break space and a final `\` a line break, Kolen, 2026-12-19), each with what pandadown and pandoc read, why and its examples; `tests/deviations.rs` (`register`) checks it against the specs' `example deviation`s, its own cases and `known_failures.txt`, both ways |
| CommonMark as pfm | `tests/pfm_vs_commonmark.rs` (2026-12-16): CommonMark's 652 examples, 37 regressions and 23 extension specs (918 cases) read as pfm: 8 differ from CommonMark's reading (2 pandoc's identifiers, kept on purpose; 6 the two backslashes kept from markdown, 2026-12-19), 185 before pfm's base became commonmark_x's (#61 and #62 among them, now read as commonmark_x) |
| differential test | against pandoc 3.14, 90,000 random documents: only the deliberate deviations (`DEVIATIONS.md`); against commonmark.js, the reference implementation, 100,000: 1 differs, commonmark.js's own (`scripts/cmjs_check.py`). pfm against pandoc's commonmark_x (`--against commonmark_x`), 10 seeds × 3,000 (2026-12-18, the last sweep before the freeze): 2 differ, one entry 61, one filed (#120). pfm against pandoc's markdown, `--neutral --classify`, 10 seeds × 3,000 (the same sweep): 28 to 43 differ a seed, each in a checked class (`scripts/diffclass.py`) but nine, read by hand: eight explained (67, 34, commonmark_x's dialect where commonmark_x lacks the syntax), one filed (#119): commonmark_x's dialect, its extensions alerts and emoji, and the register's entries 6, 25, 33, 38, 49, 50, 53, 58, 62, 64 and 67 (`DEVIATIONS.md`, "Random and real documents"; the three sweeps in DESIGN.md, "The sweep before the freeze"); the private corpus (2026-12-19, pfm 1.0), 477 of 996 files differ (70 on the old base), all but one in a checked class (that one has simple tables, entry 25, and its other differences are not separated by the classifier: for 1.0.x); on 2026-12-18, 477 of 974, none unexplained, 348 only by commonmark_x's AST conventions. pfm's spec examples are all pandoc's output or marked deviations: `gen_expected.py --check` (both generations compared with the files, nothing written) finds no file that differs |
| safety | `forbid(unsafe_code)`; no panic, no stack overflow (1 MiB stack, optimized); no output out of proportion to the input (what references and YAML's aliases add is bounded) |
| time | linear on 147 pathological inputs, and on many files with metadata blocks (`linear_time_files`) (DESIGN.md "Linear time, again" and "The review"), and on the same inputs in pfm (`linear_time_pfm`) and through the writer; about 40 MB/s to HTML in commonmark, 30–35 in the others; 36–39× pandoc; against Rust's parsers: `bench/` |
| memory | `markdown_to_html` and `markdown_to_json` (the latter byte-identical to pandoc's): 10–14× the input (pandoc: about 125×); a whole AST (`parse`): about 23× (panir's boxed variants and `Text`) |
| JavaScript | `js/pandadown.mjs`: the wasm32-wasip1 command (1.2 MB optimized for size, 2.0 MB as the release profile builds it, its debug sections stripped; a browser needs them stripped) with its own WASI; Node, browsers; same output as native, same speed |
| `pfm` | **pfm 1.0** (2026-12-19; SPEC.md). `-f pfm` (its base since 2026-12-16, Kolen: DESIGN.md, "Which reading wins: pfm on commonmark_x's base"): commonmark_x as pandoc reads it (dialect, AST, `attributes`, alerts, emoji) plus markdown's extensions that commonmark_x lacks, with markdown's defaults for them and pandoc's identifiers; markdown's 74 extension names accepted, all read but 6 out of scope (simple and multiline tables among them, decided); markdown's four dialect extensions switch the block rules back; pfm's own table_width_attributes (widths, row header columns and bodies' head rows as the caption's attributes), grid_tables_x (the rest of the table AST in grid tables), table_captions_x (short captions, captions of several blocks) and, off by default, table_syntax (since 2026-12-15: each table's syntax as `table-syntax=pipe` or `grid`, and the writer keeps a grid table a grid table; for a formatter; DESIGN.md, "The source's table syntax"); 500 spec examples over 44 specs at pfm 1.0 (462 before the sweep before the freeze, 479 before the last rare issues, 486 before the backslashes kept from markdown), each with pandoc's output (`commonmark_x` for shared syntax, `markdown` for markdown's extensions). The private corpus (2026-12-16): 475 of 974 files give pandoc's markdown's AST exactly, 293 more up to commonmark_x's AST conventions; the other 206 differ by commonmark_x's dialect and the named classes, none unexplained; 100 of them read in another block structure than on the old base (to be rewritten so that both readers agree). A worked example (2026-11-27): `docs/examples/fancy-table.md`, two tables (MDN's planets, CC0, and a made-up programme) that use all of pandoc's table AST, modelled on pantable's fancy-table example; read to a recorded AST, and through the pfm writer back to it (`tests/examples.rs`) |
| pfm writer | `-t pfm` (`-t pfm-grid_tables` refused since 2026-12-15: pfm writes grid tables where a pipe table won't do): its text reads back to the same AST in pfm, and in pandoc's markdown with pfm's own grid_tables_x and table_captions_x off, apart from tables' widths and up to commonmark_x's AST conventions (2026-12-16; DESIGN.md, "The writer on the new base"). Spec inputs (2026-12-19, pfm 1.0): 463 of 500 read back the same by pfm and pandoc, 466 of 500 wrapped (2026-12-18: 450 of 486 (`scripts/check_writer.py`; of the rest, 26 pandoc's markdown reads otherwise as input already, 10 are tables' widths, decided)); pandoc's own test tables (`examples/table_roundtrip`): 164 of 206 read back the same, the rest markdown's limits; the private corpus (2026-12-19, pfm 1.0): all 996 in pfm, 991 in both (2026-12-17: 974, before the author's files were fixed in source); random pfm documents (2026-12-19, pfm 1.0): 8 of 100,000 fail, all closed-list (5 entry 24, 2 entry 21, 1 entry 26), after one writer fault found by it was fixed (an empty task item's lists in a tight list; DESIGN.md, "At the freeze"); 2026-12-18, the last sweep before the freeze: 13 of 100,000 fail (`--ignored`, `PANDADOWN_RANDOM`; 2 only wrapped), 6 closed-list 24, 2 closed-list 26, 2 closed-list 21, 1 closed-list 23, after 2 writer faults found by it were fixed (the three sweeps before: 26, 16 and 17, 22 writer faults fixed, #116 since); the 7 older faults of the documents before (raw TeX before a note's reference, empty task boxes, raw TeX in a quote's lazy line, a foot's attributes) fixed (DESIGN.md, "The older faults"); the documents before example lists, 51 failures, then 2 (374 before the writer's fixes, 125 before the last faults, 60 after them). The STATUS figure of 129 was stale: 356 on the old base, 374 on the new |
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
| writer's spec | 2026-12-16 (DESIGN.md, "The writer's spec"): the text written, pinned byte for byte, in `tests/data/writer/` (`tests/writer_spec.rs`): 179 examples in 8 files at pfm 1.0 (pfm 69, escaping 36, style 21, cannot 25, reverse 14, tables 9, wrapping 5, faults none; 149 when first pinned, 170 since the sweep before the freeze, 173 since the last rare issues); since 2026-12-19 a no-break space is written `\ ` where it reads back and is not fragile (Kolen; DESIGN.md, "Backslashes kept from markdown"), each written in pfm and commonmark_x (gfm and commonmark shown where they write otherwise), each read back and written again; a row of the style table, an escaping rule, a rule run in reverse, a pfm addition each. What the writer cannot write is a closed list of 26 (2 withdrawn with pfm's new base, 1 with example lists), each with its example, checked both ways. 8 faults found and pinned, filed (#68 to #75), with #60 and four known before; fixed 2026-12-17, and #97 and #98, filed then, the same day (DESIGN.md, "The last faults"); four more found by the random round trip before the freeze, fixed ("Before the freeze"); 22 found by the sweep before the freeze, fixed ("The sweep before the freeze"). A change of style: `PANDADOWN_UPDATE_WRITER=1 cargo test --test writer_spec`, and the diff |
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

- pfm against pandoc's markdown: by design, commonmark_x's dialect and
  AST conventions (DESIGN.md, "Which reading wins: pfm on commonmark_x's
  base"); citations' note numbers after an undefined note's reference
  and in notes in notes (accepted: DESIGN.md). Issues #59, #61, #62, #64,
  #65 and #66 read as commonmark_x now (#65 as markdown too), #60 is
  moot: each has a comment, to be closed after the merge.
- Reader fixes of 2026-12-17 (#78 to #88, #91 to #93; DEVIATIONS.md, 26
  and 54 to 60): pfm reads a metadata block at the top of each file;
  note numbers in document order; task and plain items one list. From
  the clean room, still not matched: a title block's `\;` between
  authors, siunitx's `\SIlist`, `\qtylist` and `\numrange`, a size
  declaration's empty groups (`\tiny{}`), `\(` or `\[` in a
  multi-citation's note.
- What the writer cannot write: a closed list of 26, three of them
  withdrawn (DESIGN.md, "What the writer cannot write"; 2, example
  references and example lists, 2026-12-17: they read back now,
  "Example lists round-trip"), each pinned with
  what it reads back to; 17 (a heading with no text but attributes) and
  18 (in a tight item, what pandoc's markdown needs a blank line for)
  added 2026-12-17, both pfm's text that pandoc's markdown reads
  otherwise; 19 to 22 the same day (commonmark_x's empty `Str` for a
  note's reference in a note, a caption that begins with a line ending,
  a grid table's head with no body, a subscript ending a subscript
  before punctuation); 23 and 24 before the freeze (an author-in-text
  citation right before a bracketed one, a paragraph empty or beginning
  with a line ending); 25 with example lists (a note's examples between
  two of one top-level block's, Claude's call, Kolen's to overrule);
  26 in the sweep before the freeze (a citation's text that spells its
  source otherwise, Claude's call, Kolen's to overrule).
- Writer faults (`tests/data/writer/faults.md`): #68, #71 to
  #75, #89 and #95 fixed 2026-12-17 (DESIGN.md, "The writer's fixes"),
  #96 to #98 the same day ("The last faults"), four found before the
  freeze with #101 to #104 ("Before the freeze"), #108 and one more
  (`table:` before a table) after example lists ("The older faults"),
  22 in the sweep before the freeze ("The sweep before the freeze"),
  #116 and 2 more in the last sweep ("The last rare issues").
- #110 and #111 matched (2026-12-17); #113, #114 and #115 matched, #118
  kept as DEVIATIONS.md 68 (2026-12-18, DESIGN.md, "The last rare
  issues").
- **Open at pfm 1.0, for 1.0.x** (`gh issue list`, 2026-12-19): #119
  (reader: a known command's argument with a `$` that closes no math),
  #120 (reader: commonmark_x's attributes alone in a definition reaching
  a later heading). Not filed yet: one file of the private corpus that
  the classifier does not explain (simple tables with other
  differences); a line break inside a line block's line does not
  round-trip; emphasis whose text ends in a no-break space before a
  word (`*a&#xA0;*b`) is written so that its closer does not flank.
- The CommonMark flavours' tables: a pipe table loses what it can't
  show (later head rows, the foot, bodies, attributes, row heads; the
  caption is a paragraph after it), as pandoc's; an HTML table reads back
  as raw HTML; a caption in a tight list's item makes the list loose when
  read back.

## Next

1. **pfm 1.0.x**: the open issues above, each a bug fix with a
   changelog entry; a change of reading or of the writer's style is a
   spec change (DESIGN.md, "pfm 1.0: what is promised").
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

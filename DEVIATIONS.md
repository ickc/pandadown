# Where pandadown reads otherwise than pandoc

pandadown reads as pandoc 3.15 does, AST for AST, but in the places
below. Each is here once, with a number that stays (other text cites
them), what pandadown reads, what pandoc reads, why, and its examples.
`tests/deviations.rs` (`register`) checks this file both ways: every
example marked as a deviation in the tests names an entry here, and
every entry has an example, which its "Examples" line lists.

For pfm, "pandoc" is pandoc's commonmark_x where the syntax is
commonmark_x's, and pandoc's markdown for markdown's extensions that
commonmark_x lacks (pfm's base since 2026-12-16: DESIGN.md, "Which
reading wins").

**Why** is one of:

- **The reading rule** (DESIGN.md, "Which reading wins"; Kolen,
  2026-12-16, after the rule of 2026-10-16): commonmark_x as pandoc reads
  it (CommonMark's spec and commonmark-hs's extension specs, commonmark.js
  where commonmark-hs contradicts the spec); for markdown's syntax that
  commonmark_x lacks, pandoc's syntax specified as a commonmark extension;
  pandoc's markdown exactly only where the first two leave a question
  open; linear time over all. Its level is named: "the spec", "CommonMark's
  way", "linear time".
- **A decision**: whose and when ("Kolen, 2026-10-02").
- **Known, accepted**: not on purpose, but not worth matching (the
  reason given).

**Examples** are spec examples by their test id (`pfm.core:20` is the
20th example of `tests/data/pandoc/core.md`; its third section is input
that pandoc reads as pandadown reads the first, so the expected output
is still pandoc's), a case in `tests/deviations.rs`, or a conformance
case listed in `tests/known_failures.txt`.

Not here:

- **pfm's own extensions**: `table_width_attributes`, `grid_tables_x`,
  `table_captions_x`, `smart_x`, `source_syntax` and `table_syntax`.
  pandoc has no reading of them, so nothing to deviate from. Their spec examples whose AST no
  markdown gives are marked `example deviation native` with the
  extension's name instead of a number.
- **Where pfm reads as pandoc's markdown and CommonMark does not**: the
  defaults kept from markdown and markdown's extensions (DESIGN.md,
  "Defaults kept from markdown"), and `tests/pfm_vs_commonmark.txt` lists
  every CommonMark spec case they change.
- **Where pfm reads as commonmark_x and pandoc's markdown does not**, on
  syntax both have: one of the three classes below, not an entry.
- **`attributes` where they meet markdown's syntax that commonmark_x
  lacks** (`tests/data/pandoc/attributes.md`): no pandoc reader has both,
  so its examples name `attributes`, as pfm's own extensions do.
- **The HTML writer** on ASTs pandoc's writer gets wrong (DESIGN.md, "The
  HTML writer on any AST", `tests/html_writer_known.txt`), but for the
  macro definitions of 35, a choice about pfm's own documents.
- **Bugs**: pandadown's issues labelled `bug`, each with its closing
  condition.

Entries 1 to 22 hold for the CommonMark family (`commonmark`,
`commonmark_x`, `gfm`) and, where pfm reads the same syntax, for pfm;
entries 23 on are pfm's. Those that were about markdown's dialect or AST
on syntax commonmark_x has are withdrawn since 2026-12-16 (pfm reads
commonmark_x's there, as pandoc's commonmark_x does); their numbers stay.

## pfm against pandoc's markdown

On syntax both have, pfm reads as pandoc's commonmark_x, so where it
reads otherwise than pandoc's markdown the difference is one of three
classes, each checked against `pandoc -f commonmark_x` by
`scripts/diffclass.py` (a document is of the class when commonmark_x
reads it as pfm does), not an entry:

- **commonmark_x's dialect**: which blocks interrupt a paragraph,
  CommonMark's containers, escapes (but `\ `, 69), HTML blocks,
  emphasis and smart quotes by the delimiter rules, code spans, fences,
  superscripts with spaces, task lists, a backslash at the end of a
  block that is no paragraph or heading (70), reference
  definitions (titles over lines, a space before the title), metadata
  strings read as commonmark_x reads them, where a metadata block may
  be in a file (in several files: entry 26).
  markdown's four dialect extensions switch the paragraph rules and
  escapes back (`pfm+blank_before_header+blank_before_blockquote-lists_without_preceding_blankline+all_symbols_escapable`).
- **commonmark_x's AST conventions** (DESIGN.md, "The AST conventions"):
  `Plain` or `Para`, autolinks' class, destinations as written, code
  spans' spaces, raw blocks' final line ending, link text's ends, titles
  over lines, math's text, entities and smart's abbreviations, how smart
  splits a run of hyphens into dashes, the fenced code's language,
  figures' `alt`, bracketed spans of class `smallcaps` or `underline`, a
  pipe table's widths and header of empty cells, raw TeX's indentation.
  `scripts/conventions.py` has a normaliser for each.
- **commonmark_x's extensions that markdown lacks**, on in pfm, each by
  its name: `attributes` (after any inline, a line of attributes before
  a block, CommonMark's attribute syntax), `alerts` and `emoji`, which
  pandoc's markdown reads as text.

## 1. Withdrawn: a thematic break is not a list item

- **Formats:** commonmark_x (fancy_lists).
- **pandadown:** `* * *` is a thematic break, not three nested items.
- **pandoc:** the same since 3.14 (commonmark 0.3.2, jgm/commonmark-hs#180).
- **Why:** the spec.
- **Examples:** none needed: the conformance cases hold it.

## 2. A list item that ends in indented code, then a blank line, makes the list loose

- **Formats:** CommonMark family, pfm.
- **pandadown:** `1.     e`, a blank line, `   p`: a loose list.
- **pandoc:** commonmark-hs gives the blank line to the code block and
  strips it, so the items do not look separated: a tight list.
- **Why:** the spec (items separated by a blank line make the list loose;
  cmark and commonmark.js agree); Kolen, 2026-10-01 (follow the spec).
- **Examples:** `tests/deviations.rs`.

## 3. Nesting is capped

- **Formats:** all.
- **pandadown:** 128 levels of blocks and 128 of inlines; deeper container
  markers are text, deeper emphasis and links flat.
- **pandoc:** no cap.
- **Why:** linear time and a bounded stack: walking, writing, serializing
  or dropping the AST recurses, and without a cap a 100,000-deep input
  crashes any consumer. No real document comes near it. Kolen, 2026-10-01
  (a constant until someone needs another value).
- **Examples:** `tests/deviations.rs` (`nesting_is_capped`).

## 4. A link label of only a no-break space is a label

- **Formats:** CommonMark family, pfm.
- **pandadown:** `[ ]: /u` (a no-break space between the brackets)
  defines a label.
- **pandoc:** commonmark-hs refuses any Unicode whitespace.
- **Why:** the spec (a label needs one character that is not a space, tab
  or line ending).
- **Examples:** `tests/deviations.rs`.

## 5. A lone carriage return ends a line

- **Formats:** all.
- **pandadown:** `# a`, a carriage return, `# b`: two headings. Tabs are
  expanded from the start of each line so ended.
- **pandoc:** the command drops every `\r` before its reader sees the
  text, so it is one heading, `a# b`. (`\r\n` reads the same either way.)
- **Why:** the spec, commonmark-hs as a library, and pandadown agree;
  Kolen, 2026-12-16 (confirmed: as now). DESIGN.md, "Deliberate
  deviations from pandoc", 5.
- **Examples:** `tests/deviations.rs`.

## 6. An HTML block of the seventh kind does not interrupt a paragraph, a lazy one neither

- **Formats:** CommonMark family, pfm.
- **pandadown:** `- o` then `<a href="">`: the tag is the item's lazy
  paragraph line (cmark and commonmark.js: "maybe lazy").
- **pandoc:** commonmark-hs starts an HTML block after the list.
- **Why:** the spec (DESIGN.md, "Upstream issues", 10).
- **Examples:** `tests/deviations.rs`.

## 7. A declaration needs no whitespace after its name

- **Formats:** CommonMark family, pfm.
- **pandadown:** `<!b>` and `<!a~$>` are raw HTML.
- **pandoc:** text: commonmark-hs wants whitespace after the name (the
  older spec's rule).
- **Why:** the spec 0.31.2 (issue #14; DESIGN.md, "Upstream issues", 7).
- **Examples:** `tests/deviations.rs`.

## 8. Withdrawn: Spaces, tabs and one line ending may come before an inline link's `)`

- **Formats:** CommonMark family, pfm.
- **pandadown:** `[a](b )` and `[](a` then `)` on the next line are links.
- **pandoc:** commonmark-hs takes that whitespace only where a title
  follows: text.
- **Why:** the spec (issue #15; DESIGN.md, "Upstream issues", 8).
- **Withdrawn:** 2026-12-19, with pandoc 3.15 (commonmark 0.4), which reads it
  as pandadown does.
- **Examples:** none: withdrawn.

## 9. The rule of three, and what a failed closer leaves, go by the runs' lengths

- **Formats:** CommonMark family, pfm.
- **pandadown:** `a****r***a` is `a*<em><strong>r</strong></em>a`, as
  commonmark.js; smart quotes are matched the same way.
- **pandoc:** 3.14 and 3.15 give `a**<strong>r</strong>*a` (3.10.2 read
  it as the spec: a regression).
- **Why:** the spec's algorithm (DESIGN.md, "Deliberate deviations from
  pandoc", 9; "Upstream issues", 9).
- **Examples:** `tests/deviations.rs`.

## 10. Flanking goes by CommonMark's character classes

- **Formats:** CommonMark family, pfm.
- **pandadown:** Unicode whitespace is Zs, tab, line feed, form feed and
  carriage return; punctuation is the general categories P and S; so a
  zero-width joiner or a private-use character beside a `*` is neither.
- **pandoc:** any character that is no letter, digit, mark or space is
  punctuation, which stops emphasis inside words in Persian and the Indic
  scripts.
- **Why:** the spec's words (a vertical tab is no whitespace, where
  commonmark.js takes JavaScript's `\s`); DESIGN.md, "Upstream issues", 11.
- **Examples:** `tests/deviations.rs`.

## 11. Withdrawn: An HTML block ends on its first line if its end is there

- **Formats:** CommonMark family, pfm.
- **pandadown:** `<!-->`, `<!--->` and `<?>` are blocks of one line.
- **pandoc:** commonmark-hs reads the lines after them into the block.
- **Why:** the spec ("the line contains the string"); DESIGN.md,
  "Upstream issues", 12.
- **Withdrawn:** 2026-12-19, with pandoc 3.15 (commonmark 0.4), which reads it
  as pandadown does.
- **Examples:** none: withdrawn.

## 12. A fenced div's closing fence closes the innermost div that the line reaches

- **Formats:** commonmark_x, pfm.
- **pandadown:** after `::: a` and `> ::: b`, the line `:::` closes `a`
  (the block quote and `b` end first, as every container ends); a `:::`
  that would close a div it does not reach is no lazy line.
- **pandoc:** commonmark-extensions holds the fence for the inner div and
  closes nothing: `:::` is text in `a`.
- **Why:** the spec's containers (DESIGN.md, "Deliberate deviations from
  pandoc", 12; "Upstream issues", 13).
- **Examples:** `tests/deviations.rs`.

## 13. An empty definition does not end the list item it is in

- **Formats:** commonmark_x, pfm.
- **pandadown:** after `- d`, a blank line and `  :`, the line `  b` goes
  on in the item; a blank line between a term and its definition does not
  make the list around them loose.
- **pandoc:** commonmark-extensions ends the whole list there.
- **Why:** the spec's containers (issue #16; DESIGN.md, "Upstream
  issues", 14).
- **Examples:** `tests/deviations.rs`.

## 14. A link label holds no brackets, whatever was defined

- **Formats:** commonmark_x (implicit_header_references), pfm.
- **pandadown:** `# [Foo]` defines no label `[foo]` with brackets, so
  `![[foo]]` is no reference to it. In pfm, `[[[foo]]]: /url` is no
  reference definition either, but text.
- **pandoc:** commonmark-extensions makes the heading's text a label as
  written and then finds it for `![[foo]]`; pandoc's markdown reads
  `[[[foo]]]: /url` as the definition of `[[foo]]`.
- **Why:** the spec (no unescaped brackets in a label; issue #17;
  DESIGN.md, "Upstream issues", 15).
- **Examples:** `tests/deviations.rs`.

## 15. A heading in a footnote is a heading

- **Formats:** commonmark_x, gfm (footnotes), pfm.
- **pandadown:** it gets its identifier and is an implicit reference, as
  in pandoc's markdown.
- **pandoc:** commonmark-hs keeps footnotes' blocks apart, so its
  identifiers pass them by.
- **Why:** the spec's reading of a heading, and pandoc's own markdown
  (DESIGN.md, "Upstream issues", 16).
- **Examples:** `tests/deviations.rs`.

## 16. What references copy into a document is bounded

- **Formats:** all.
- **pandadown:** what references add (a footnote's blocks, a definition's
  destination, title and attributes, copied to each place that refers to
  them) is at most 16 times the document's size and 100 KB always; past
  that a reference stays text, as in cmark.
- **pandoc:** no bound: n references to n bytes are n² bytes.
- **Why:** linear time and memory; Kolen, 2026-11-13. No real document of
  1,700 measured comes near it (DESIGN.md, "Deliberate deviations from
  pandoc", 16).
- **Examples:** `tests/deviations.rs`
  (`references_add_no_more_than_the_document_allows`).

## 17. Withdrawn: pfm with fancy_lists off: `#.` is no marker, `1)` is one

- **Formats:** pfm.
- **pandadown:** `#.` is text and `1)` an item. The list's numbering is
  the writer's (`DefaultStyle`, `DefaultDelim`) and, with startnum off, it
  starts at 1: that much is pandoc's.
- **pandoc:** reads `#.` with fancy_lists off all the same (its manual
  gives `#` to fancy_lists) and only `1.`, not `1)`.
- **Why:** pandoc's manual, and CommonMark's markers (DESIGN.md,
  "Upstream issues", 18).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 18. YAML that pandoc refuses is no metadata block

- **Formats:** all, with yaml_metadata_block.
- **pandadown:** a block pandoc's YAML reader refuses (a key twice, a
  core tag whose value does not fit it, `!!bool yes`, more than 100,000
  nodes from aliases) is no metadata: the lines are read as markdown.
- **pandoc:** fails, and reads no document.
- **Why:** known, accepted: a reader that always gives a document; the
  YAML reader is pandoc's in what it accepts (DESIGN.md, "pandoc 3.13").
- **Examples:** `tests/deviations.rs` (and `yaml_aliases_are_bounded`).

## 19. Smart quotes after raw HTML that straddles a link destination

- **Formats:** commonmark_x (smart).
- **pandadown:** the quotes pair as the text reads.
- **pandoc:** commonmark-hs reads the text after such a raw HTML token
  again, in pieces, and its quotes then do not pair.
- **Why:** known, accepted: an artefact of commonmark-hs's architecture,
  in one regression case.
- **Examples:** regression.commonmark_x:34 (`tests/known_failures.txt`).

## 20. A metadata value's last line is ended by the end of the value

- **Formats:** all, with yaml_metadata_block.
- **pandadown:** `a: "# h"` is a heading's text, `b: "-"` an empty item,
  `c: "***"` a thematic break, as the spec ends a line by a line ending or
  the end of the file.
- **pandoc:** reads them so since 3.14 (commonmark 0.3.2,
  jgm/commonmark-hs#179); before, commonmark-hs took the end of its input
  for no line ending.
- **Why:** the spec; Kolen, 2026-12-16 (confirmed: as now). DESIGN.md,
  "Upstream issues", 5.
- **Examples:** `tests/deviations.rs` (`a_metadata_value_ends_where_the_spec_says`).

## 21. A list marker's letter is one of `a` to `z`

- **Formats:** commonmark_x (fancy_lists), pfm.
- **pandadown:** `é) x` is a paragraph.
- **pandoc:** commonmark-extensions takes any lower-case letter: an
  ordered list numbered 137.
- **Why:** pandoc's manual and pandoc's markdown (DESIGN.md, "Upstream
  issues", 3).
- **Examples:** `tests/deviations.rs`.

## 22. Withdrawn: Block attributes before a line indented by one to three spaces

- **Formats:** commonmark_x.
- **pandadown:** `{#id}` then ` x`: the attributes go to the paragraph,
  as without the spaces.
- **pandoc:** commonmark-hs fails the whole document.
- **Why:** the spec (indentation of up to three spaces does not matter;
  DESIGN.md, "Upstream issues", 6).
- **Withdrawn:** 2026-12-19, with pandoc 3.15 (commonmark-extensions 0.3), which reads it
  as pandadown does.
- **Examples:** none: withdrawn.

## 23. Withdrawn: pfm reads CommonMark's syntax

- **Formats:** pfm.
- **pandadown:** where pandoc's markdown has a syntax of its own for what
  CommonMark also reads, pfm reads CommonMark's: emphasis by its flanking
  rules (`**Time: **overnight` is no strong emphasis; `***a***` is
  emphasis around strong emphasis), an ATX heading indented by up to
  three spaces, a bullet of another character starting a new list, a
  block quote's list going on in lazy lines, a setext underline that is no
  lazy line, CommonMark's containers (only a paragraph takes lazy lines,
  so a line block in a block quote ends at a line without `>`; an item
  that begins empty ends at a line that is not indented; a line of spaces
  is blank), an unclosed fence that runs to the end of its container.
- **pandoc:** its markdown's own rules (on CommonMark's 652 examples, it
  reads 219 otherwise).
- **Why:** the reading rule (the spec); Kolen, 2026-10-02 (DESIGN.md,
  "Open questions", 8: keep CommonMark's, the sources get fixed).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 24. Withdrawn: HTML blocks are CommonMark's

- **Formats:** pfm.
- **pandadown:** a block-level tag starts an HTML block that ends at a
  blank line (CommonMark's kinds); markdown next to a `<div>` tag is in
  the raw block. markdown_in_html_blocks is accepted and does nothing.
- **pandoc:** reads markdown between matched tags.
- **Why:** Kolen, 2026-10-02 (DESIGN.md, "Open questions", 7: matched tags
  only, no markdown next to them; new writing uses `:::`).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 25. Simple and multiline tables are not read

- **Formats:** pfm.
- **pandadown:** a line of dashes under text is a setext underline or a
  thematic break, as in CommonMark; `+simple_tables` and
  `+multiline_tables` are refused.
- **pandoc:** reads them, on by default.
- **Why:** Kolen, 2026-10-02 (DESIGN.md, "Tables"): pandoc's writer is
  their main source, and `pandoc -t
  markdown-simple_tables-multiline_tables` rewrites them as pipe or grid
  tables.
- **Examples:** `tests/deviations.rs`.

## 26. A YAML metadata block at the top of each file, and nowhere else

- **Formats:** pfm.
- **pandadown:** a metadata block is read at the start of each input file
  (`pandadown a.md b.md`; text from stdin is one file), a later file's
  keys replacing an earlier one's; a `---` block after a file's first
  line is a thematic break and what follows.
- **pandoc:** its markdown reads a metadata block anywhere (after a blank
  line), so at the top of each file too, merged the same way; its
  commonmark_x reads one only at the top of the first file.
- **Why:** Kolen, 2026-12-16: the top of each file, as several files
  given to pandoc are read; a `---` line in prose never turns into
  metadata. (From 2026-12-16 to 2026-12-17 this entry was withdrawn, pfm
  reading commonmark_x's: the top of the first file only.) None of the
  private corpus's 974 files has a block below the top that pandoc reads.
- **Examples:** `tests/deviations.rs`.

## 27. Withdrawn: A link destination with spaces needs angle brackets

- **Formats:** pfm.
- **pandadown:** `[a](my file.pdf)` is text; `[a](<my file.pdf>)` a link.
- **pandoc:** its markdown reads the first as a link too.
- **Why:** the reading rule (the spec); Kolen, 2026-10-02 (DESIGN.md,
  "Citations: implemented").
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 28. A reference definition whose label is a citation key is a definition

- **Formats:** pfm.
- **pandadown:** `[@a]: /u` defines `[@a]`.
- **pandoc:** reads a citation and text.
- **Why:** the reading rule (the spec reads definitions before any
  inline); Kolen, 2026-10-02.
- **Examples:** pfm.citations:43.

## 29. Withdrawn: Attributes as CommonMark's attributes spec writes them

- **Formats:** pfm.
- **pandadown:** groups may follow each other (`[t]{}{.x}`), attributes
  are separated by whitespace, and a bare value reads entities.
- **pandoc:** one group, no whitespace needed between attributes, no
  entity in a bare value.
- **Why:** the reading rule (the spec: `tests/data/ext/attributes.md`).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class attributes
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 30. Withdrawn: A heading's attributes come after a space, before a closing sequence

- **Formats:** pfm.
- **pandadown:** `# a{#x}` has no attributes; `# e {#y} ##` has.
- **pandoc:** needs no space before them unless an inline would take the
  `{`, and reads none before a closing sequence of `#`.
- **Why:** the reading rule (the spec: `tests/data/ext/attributes.md`).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class attributes
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 31. Withdrawn: A line ending just before a span's `]` stays

- **Formats:** pfm.
- **pandadown:** `[a` then `]{.x}`: the span ends with a soft break.
- **pandoc:** reads a span's text on its own (since 3.12.1), so that line
  ending meets the end of the text and gives nothing.
- **Why:** CommonMark's way (a quirk not copied; DESIGN.md, "Upstream
  issues", 2).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class AST conventions (link text)
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 32. Withdrawn: A div's closing fence closes the code block it cuts short

- **Formats:** pfm.
- **pandadown:** in a div, an unclosed fenced code block ends with the
  div at its `:::`, as CommonMark ends a block with its container.
- **pandoc:** reads no code block then.
- **Why:** the reading rule (CommonMark's containers).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 33. A character of no width in a grid table goes with the one before it

- **Formats:** pfm.
- **pandadown:** a combining mark or vowel sign belongs to the character
  before it, so a `|` after it is a border.
- **pandoc:** gridtables puts it with the character after, which hides a
  border right after a mark.
- **Why:** Unicode's combining marks follow their base (DESIGN.md,
  "Upstream issues", 1).
- **Examples:** pfm.grid_tables:8.

## 34. An inline note after a superscript's opener

- **Formats:** pfm.
- **pandadown:** `H^2^[n]` is `H`, an unmatched `^`, `2` and a note: the
  `^[` is read with the brackets, before emphasis.
- **pandoc:** reads the superscript from its first `^`, so `[n]` is text.
- **Why:** CommonMark's way (brackets before delimiters).
- **Examples:** pfm.inline_notes:18.

## 35. Macro definitions are given to MathJax in HTML

- **Formats:** pfm (latex_macros), the HTML writer on any AST.
- **pandadown:** a raw TeX block or inline of only definitions is written
  as inline math for MathJax, which shows nothing, so that `$\R$` renders.
  The AST is pandoc's (`-latex_macros`: nothing expanded).
- **pandoc:** drops raw TeX from HTML.
- **Why:** Kolen, 2026-10-02 (math is left to its renderer).
- **Examples:** pfm.latex_macros:1, pfm.latex_macros:2, pfm.latex_macros:3, pfm.latex_macros:4, pfm.latex_macros:5, pfm.raw_tex:18.

## 36. Withdrawn: A run of backticks in a pipe table's row is a code span or text, whole

- **Formats:** pfm.
- **pandadown:** `| ``x | y` |`: two cells, ` ``x ` and `` y` ``.
- **pandoc:** the later backticks of a run that opens nothing may open a
  shorter span, which then holds the pipe.
- **Why:** the reading rule (CommonMark's code spans).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 37. Raw TeX does not split a paragraph

- **Formats:** pfm.
- **pandadown:** an environment that is not math, or a command pandoc
  knows as a block (`\section`, `\item`, `\rule`, `\hrule`), in a
  paragraph's text is raw TeX in the text.
- **pandoc:** splits the paragraph there, and ends a raw block after such
  a command with text after it on the line.
- **Why:** CommonMark's way (blocks first).
- **Examples:** pfm.raw_tex:23, pfm.raw_tex:24.

## 38. Raw TeX does not cross a blank line

- **Formats:** pfm.
- **pandadown:** a blank line ends the paragraph first; a group does not
  close, so the command ends before it (`a \foo{x`: `\foo` raw TeX, then
  the text `{x`), and a command takes no argument after it (`a \b`, a
  blank line, `x`: `\b` alone, then a paragraph).
- **pandoc:** reads the group, or the command's argument, over the blank
  line, so the paragraph goes on.
- **Why:** CommonMark's way (blocks first).
- **Examples:** pfm.raw_tex:25, `tests/deviations.rs`.

## 39. Withdrawn: Dashes as CommonMark's smart spec splits them

- **Formats:** pfm (smart).
- **pandadown:** `----` is two en dashes, `-------` an em dash and two en
  dashes.
- **pandoc:** greedy: `----` is an em dash and a hyphen.
- **Why:** the reading rule (the spec: `tests/data/ext/smart.md`).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class AST conventions (dashes)
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 40. Withdrawn: A single quote may open right after emphasis

- **Formats:** pfm (smart).
- **pandadown:** `*c*'d'` quotes `d`, by the delimiter rules, as
  commonmark.js.
- **pandoc:** opens no single quote there (as right after a word).
- **Why:** the reading rule (the spec).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 41. Withdrawn: Spaces inside superscript and subscript

- **Formats:** pfm (superscript, subscript; not with
  short_subsuperscripts).
- **pandadown:** `^a b^` is a superscript.
- **pandoc:** no spaces between the delimiters in its markdown.
- **Why:** the reading rule (commonmark-hs's superscript and subscript
  specs); the writer writes them with no-break spaces for pandoc (Kolen,
  2026-10-16).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 42. Withdrawn: An escaped bracket starts no task box

- **Formats:** pfm (task_lists).
- **pandadown:** `- \[ ] a` is an item of text `[ ] a`.
- **pandoc:** reads the box from the parsed text, where the escape is
  gone, and shows one.
- **Why:** CommonMark's way (an escaped bracket is text).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 43. Withdrawn: Dollar math by commonmark-hs's syntax

- **Formats:** pfm (tex_math_dollars).
- **pandadown:** a `$$` that does not begin its line opens no fence, so
  blocks start in the math as in any paragraph; inline math whose text
  ends in a line ending (`$a%`, then `$` on the next line) is none.
- **pandoc:** its markdown reads display math from a `$$` anywhere, and
  that inline math.
- **Why:** the reading rule (commonmark-hs's math spec); Kolen, 2026-10-02
  (DESIGN.md, "Open questions", 8).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 44. Backslash math is read before brackets

- **Formats:** pfm (tex_math_single_backslash, tex_math_double_backslash).
- **pandadown:** `a [\(b] c\) d` holds math, as CommonMark reads code
  spans before brackets.
- **pandoc:** the `]` closes the bracket first, and there is no math.
- **Why:** the reading rule (CommonMark's way; DESIGN.md, "Backslash
  math").
- **Examples:** `tests/deviations.rs`.

## 45. Mark closes by CommonMark's delimiter rules

- **Formats:** pfm (mark).
- **pandadown:** `==a == b==` is a mark around `a == b`: a `==` with
  spaces on both sides neither opens nor closes. Marks nest, and
  overlap with emphasis, as delimiters do: `====a====` is a mark in a
  mark, `==a *b==c*` a mark around `a *b`.
- **pandoc:** reads no mark there, nor in the others.
- **Why:** the reading rule (CommonMark's way).
- **Examples:** pfm.mark:3, pfm.mark:8, pfm.mark:9, pfm.mark:10.

## 46. A title block's inlines see no reference definitions

- **Formats:** pfm (pandoc_title_block).
- **pandadown:** `% [a]` with `[a]: /u` below is the title `[a]`, text.
- **pandoc:** the title holds a link.
- **Why:** known, accepted: the title block is read before the document
  (DESIGN.md, "Title block"), and only a link by reference in a title
  shows it.
- **Examples:** pfm.pandoc_title_block:9.

## 47. Bare URIs as commonmark-hs's autolinks extension finds them

- **Formats:** pfm (autolink_bare_uris).
- **pandadown:** `www.` and a domain is a link (to `http://...`), with
  GitHub's rules for where it ends, as commonmark-hs's extension spec
  says; no class, as commonmark_x's other bare links.
- **pandoc:** its markdown takes a scheme or an email address only; its
  commonmark_x (3.14) makes a link of class `uri` around a second link,
  of no class (a link in a link).
- **Why:** the reading rule (the spec: `tests/data/ext/autolinks.md`).
- **Examples:** pfm.autolink_bare_uris:2, pfm.autolink_bare_uris:6.

## 48. Withdrawn: Quotes pair by CommonMark's delimiter rules

- **Formats:** pfm (smart).
- **pandadown:** quotes open and close as commonmark.js pairs them, by
  the delimiter rules: `"_".` is `“_”.`. (40 is one case of it.)
- **pandoc:** its markdown pairs quotes with its own parser: `“_“.`.
- **Why:** the reading rule (the spec: `tests/data/ext/smart.md`, "the
  same method ... as is used in emphasis parsing"; commonmark.js where
  CommonMark's implementations differ, DESIGN.md "Upstream issues", 4).
  Where pfm reads otherwise than commonmark.js it is ickc/pandadown#64.
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 49. A note reference with no note takes no note number

- **Formats:** pfm (citations, footnotes).
- **pandadown:** `[^1]` with no note `[^1]` is text and counts for no
  citation's note number: in `@a [^1] @f`, `@f` is 2.
- **pandoc:** counts it as a note, then reads it as text: `@f` is 3.
- **Why:** decided by Claude under the reading rule, 2026-12-16, Kolen's
  to overrule: note numbers count notes and citations in document order
  (Kolen, 2026-12-16, for the numbers around inline links); text is no
  note.
- **Examples:** `tests/deviations.rs`
  (`a_note_reference_with_no_note_takes_no_number`).

## 50. A `*` or `_` that closes nothing in a citation's brackets is text

- **Formats:** pfm (citations).
- **pandadown:** `[@b x*]` is a citation, its suffix `x*`; so is
  `[@b _]`.
- **pandoc:** with a `*` in some places of the suffix (`[@b*]`, `[@b x*]`,
  `[@b *x]`, but not `[@b x* y]`), or a `_` (`[@b _]`), reads no citation
  in the brackets, only `@b` in text.
- **Why:** CommonMark's way (the brackets are matched first, as a link's;
  a delimiter that closes nothing is text).
- **Examples:** `tests/deviations.rs`.

## 51. Withdrawn: An inline HTML comment does not cross a blank line

- **Formats:** pfm (raw_html).
- **pandadown:** after a line of text, `<!-- b`, a blank line, `c -->` is
  text in two paragraphs: a comment does not interrupt a paragraph
  (`core.md`, "Interrupting a paragraph"), and the blank line ends the
  paragraph before the comment can close.
- **pandoc:** reads one raw inline comment over the blank line.
- **Why:** CommonMark's way (blocks first). A comment of its own, after a
  blank line, is an HTML block, as in CommonMark.
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 52. Withdrawn: A div's closing fence is at least as long as its opening one

- **Formats:** pfm (fenced_divs).
- **pandadown:** after `::::: {.foo}`, a line `:::` is text in the div;
  `::::::` closes it.
- **pandoc:** its markdown closes a div with any fence of three colons or
  more.
- **Why:** the reading rule (the spec: `tests/data/ext/fenced_divs.md`).
- **Withdrawn:** 2026-12-16, with pfm's base (Kolen, 2026-12-16): pfm
  reads commonmark_x's here, and pandoc's commonmark_x reads the same;
  against pandoc's markdown it is of the class commonmark_x's dialect
  ("pfm against pandoc's markdown", above).
- **Examples:** none: withdrawn.

## 53. A line block or raw TeX block takes no lazy lines

- **Formats:** pfm (line_blocks, raw_tex).
- **pandadown:** a line block or a raw TeX block in a block quote or a
  list item ends at a line that does not continue the container
  (`> | a`, then `b`; `- \x`, then `b`: the block, then a paragraph), as
  only a paragraph takes lazy lines in CommonMark's containers.
- **pandoc:** its markdown's block quote or item takes the line in (into
  the line block, or as a paragraph after the raw TeX).
- **Why:** the reading rule (CommonMark's way; this case was entry 23's
  before 2026-12-16).
- **Examples:** `tests/deviations.rs`.

## 54. A new list's `i.` or `I.` is roman, after another list too

- **Formats:** commonmark_x and pfm (fancy_lists).
- **pandadown:** `1. a`, then `i. b`: a decimal list, then a roman one
  (`i` is 1); so after a bullet list, or a list of another delimiter.
- **pandoc:** its commonmark_x reads `i.` as roman only where no list is
  just before it; after one, it is the ninth letter (`9 , LowerAlpha`).
  Its markdown reads roman, as pandadown.
- **Why:** the spec (commonmark-hs's fancy_lists spec: where an item does
  not go on a list, "we prefer to interpret `i.` and `I.` as Roman
  numerals"); decided by Claude under the reading rule, 2026-12-17,
  Kolen's to overrule (ickc/pandadown#88).
- **Examples:** `tests/deviations.rs`.

## 55. An abbreviation's definition is a block, as a link reference definition

- **Formats:** pfm (abbreviations).
- **pandadown:** `- x`, `- y`, a blank line, `  *[a]: b`: the definition is a
  block of the item, after a blank line, so the list is loose (`Para`),
  as a link reference definition there makes it in commonmark_x.
- **pandoc:** its markdown drops the definition and keeps the list tight
  (`Plain`).
- **Why:** CommonMark's way (a list is loose where an item's blocks have
  a blank line between them, and a definition is a block, as a link
  reference definition is); decided by Claude under the reading rule,
  2026-12-17, Kolen's to overrule (ickc/pandadown#79).
- **Examples:** pfm.abbreviations:7.

## 56. A reference link's text holds no link, with spaced_reference_links too

- **Formats:** pfm (spaced_reference_links).
- **pandadown:** `[a [b] c] [r]`, with `[b]` and `[r]` defined: `[a `, a
  link `b`, `c] `, a link `r`, as `[a [b] c][r]` reads without the space.
- **pandoc:** its markdown makes one link, text `a [b] c`, to `r`'s
  destination (and so for `[a [b] c][r]`).
- **Why:** CommonMark's way (links are read from the innermost brackets,
  and a link holds no link: spec, "Links"); the space changes nothing
  of that. Decided by Claude under the reading rule, 2026-12-17, Kolen's
  to overrule (ickc/pandadown#85).
- **Examples:** pfm.spaced_reference_links:6.

## 57. A line that begins with `#` and is no heading ends no paragraph

- **Formats:** pfm (fancy_lists' `#` items).
- **pandadown:** `text`, then `#. a`, with lists_without_preceding_blankline
  off: one paragraph, as for any list marker; `#. a`, then `#.b`: the
  item's paragraph goes on (a lazy line).
- **pandoc:** its markdown with blank_before_header off (pfm's dialect)
  ends a paragraph at any line that begins with `#`, heading or not: the
  text before is a `Plain`, then the list (`#.` or `#)` interrupts it),
  or a paragraph of `#.b`.
- **Why:** the spec (only an ATX heading interrupts a paragraph; pandoc's
  commonmark_x reads `text`, `#b` as one paragraph, as pfm). pandoc's
  reading looks like an accident of its parser (a `Plain` where a
  paragraph's text was). Decided by Claude under the reading rule,
  2026-12-17, Kolen's to overrule. Where the line is CommonMark's syntax
  (`text`, then `#b`), the difference is commonmark_x's dialect, not this
  entry.
- **Examples:** pfm.fancy_lists:8, pfm.lists_without_preceding_blankline:6.

## 58. Citations in an inline link's text count for the note numbers after it

- **Formats:** pfm (citations).
- **pandadown:** citations and notes are numbered in document order
  everywhere: in `[x @a](u) @b`, `@a` is 1 and `@b` 2, as with a
  reference link (`[x @a][r] @b`).
- **pandoc:** its markdown numbers `@b` 1: after an inline link, the count
  is what it was before the link (what was counted in its text is
  forgotten); after a reference link it goes on.
- **Why:** Kolen, 2026-12-16: one rule, document order. pandoc's reading
  looks like an accident of its parser (an inline link's text is read
  again, and the count with it, where a reference link's is not), and
  the AST does not say which kind a link was, so a writer could not give
  pandoc's numbers back.
- **Examples:** pfm.citations:24, pfm.citations:26, pfm.citations:48.

## 59. Task items and plain items are one list

- **Formats:** pfm, commonmark_x, gfm (task_lists).
- **pandadown:** `- [ ] a`, `- b`, `- [x] c` is one bullet list of
  three items, the first and last with a box.
- **pandoc:** its commonmark_x and gfm start a new list wherever a task
  item meets a plain one (three lists here); its markdown keeps one list.
- **Why:** GFM's spec: "a task list item" is a list item whose paragraph
  begins with a task list item marker, so it continues a list as any
  item does, and cmark-gfm reads one list. commonmark-hs contradicts the
  spec, so the reading rule takes the spec (Claude's call, 2026-12-17).
  Attributes at the end of the item before a task item (`- {.x}`, then
  `- [ ] a`) apply to nothing: commonmark_x gives them to the new list,
  which pfm does not make, and on the task item's paragraph they would
  part its box from its text (Claude's call, 2026-12-17, the sweep
  before the freeze).
- **Examples:** pfm.task_lists:1, pfm.task_lists:4, `tests/deviations.rs`.

## 60. siunitx's last argument without braces is one argument

- **Formats:** pfm (raw_tex).
- **pandadown:** `\SI`, `\qty`, `\SIrange` and `\qtyrange` take one
  argument last, a brace group or else one token or command, as any
  command does: in `a \SI{1}\metre b`, the raw TeX is `\SI{1}\metre `,
  and `b` is text.
- **pandoc:** its markdown reads the rest of the line into the raw TeX
  there (`\SI{1}\metre b`).
- **Why:** an accident of its LaTeX reader (the unit read as text to the
  end), which no LaTeX does; braces, which siunitx's manual uses, read
  the same in both.
- **Examples:** `tests/deviations.rs`.

## 61. A note's reference in a note's definition is its text

- **Formats:** pfm (footnotes).
- **pandadown:** in `[^1]: a [^2] b`, with a note `[^2]`, the reference
  is its text, `Str "[^2]"`, as a reference to the note itself is.
- **pandoc:** its commonmark_x reads an empty `Str` there (nothing of the
  source kept); its markdown reads the text, as pandadown.
- **Why:** decided by Claude under the reading rule, 2026-12-17, Kolen's
  to overrule (#97): commonmark-hs's footnote spec has no example of a
  reference inside a definition, so the first level leaves it open, and
  the third (pandoc's markdown) settles it. commonmark_x's empty `Str`
  looks like an accident: it loses the source's text, and no text writes
  it back. pandadown's commonmark_x keeps pandoc's empty `Str` (DESIGN.md,
  "What the writer cannot write", 19).
- **Examples:** pfm.inline_notes:15.

## 62. Emphasis around a native span pairs by CommonMark's delimiter rules

- **Formats:** pfm (native_spans).
- **pandadown:** in `*a <span>b* c</span> *d*`, `*d*` is emphasis and
  the first `*` text: the span is a unit, as a link's text is, and the
  delimiters outside it pair by CommonMark's rules.
- **pandoc:** its markdown pairs the first `*` with the `*` before `d`
  (`<em>a <span>b* c</span> </em>d*`).
- **Why:** the reading rule, CommonMark's way: native spans are
  markdown's syntax, read as a commonmark extension (`<span>` tags as
  brackets: `native_spans.md`), and with native spans off pfm, pandoc's
  markdown and commonmark_x read it alike. Claude's call, 2026-12-17,
  Kolen's to overrule (found by `difftest.py`, seed 3).
- **Examples:** pfm.native_spans:9, pfm.citations:46.

## 63. A note inside a note counts for no citation's note number

- **Formats:** pfm (citations, inline_notes, footnotes).
- **pandadown:** a note inside a note takes no number: in `a ^[b ^[c]
  d [@z]] e [@x]`, `@z` is 1 (the outer note's) and `@x` 2.
- **pandoc:** its markdown counts an inline note inside an inline note
  (`@x` is 4 there), and after the inner note reads the outer note's
  citations as if outside any note (`@z` is 3, counted); an inline note
  inside a note's definition counts for nothing, as pandadown.
- **Why:** known, accepted (Claude, 2026-12-17, Kolen's to overrule):
  the AST does not say whether a note was inline or a definition's, so
  the numbers cannot follow pandoc's two ways after the parse; pandoc's
  numbers inside a note look like a flag not restored; a note in a note
  is rare in real text (no file of the private corpus differs by it). Found by
  `difftest.py`, seed 3, after the specs of #101 and #102 changed its
  documents.
- **Examples:** `tests/deviations.rs` (`a_note_inside_a_note_takes_no_number`).

## 64. A reference to a later example counts for no note number

- **Formats:** pfm (example_lists, citations).
- **pandadown:** in `See (@a) and [@b].` before `(@a) x`, the reference
  is the example's number, `(1)`, and `@b` is the first citation (note
  number 1).
- **pandoc:** its markdown reads the reference as a citation first, which
  counts, then makes it the number: `@b` is 2. A reference after its
  label counts for nothing, in both.
- **Why:** Claude, 2026-12-17, under Kolen's call of document order (58),
  Kolen's to overrule: pandoc's count is an accident of its parser (the
  AST holds a number, no citation), and the writer, which writes the
  number, could not give its note numbers back.
- **Examples:** pfm.example_lists:3, pfm.example_lists:4.

## 65. A grid table's cell and a metadata value number their examples apart

- **Formats:** pfm (example_lists, grid_tables, yaml_metadata_block).
- **pandadown:** each cell of a grid table, and each metadata value, is
  read as a document of its own: its example lists are numbered from 1,
  and its labels are its own (a label of the body's is still read in
  it).
- **pandoc:** its markdown numbers examples on through the metadata, the
  cells and the body, in document order, and a label anywhere is known
  after it.
- **Why:** known, accepted (Claude, 2026-12-17, Kolen's to overrule): the
  reader reads cells and metadata after the body's blocks, as documents
  of their own (the body streams, and each is read in linear time); to
  count through them, the block parser would have to read every cell's
  text as it meets the table. Example lists in a cell or in metadata are
  rare. The writer numbers them apart too, so they read back.
- **Examples:** `tests/deviations.rs` (`a_cell_and_a_metadata_value_number_examples_apart`).

## 66. A table's caption last in a list item is a caption before the next item too

- **Formats:** pfm (table_captions, pipe_tables, grid_tables).
- **pandadown:** in `- | b |`, `  |---|`, a blank line, `  : cap`, then
  `- c` (the next item, no blank line between), `cap` is the table's
  caption, as it is last in the list's last item.
- **pandoc:** its markdown reads `: cap` there as a paragraph of the
  item, and the table has no caption; but for a caption that ends in
  attributes (`: cap {}`), before a blank line, a nested item, the end
  of the document, a div's or a note's end, or with the caption before
  the table, it reads the caption.
- **Why:** the reading rule, CommonMark's way (Claude, 2026-12-17,
  Kolen's to overrule; #109): table_captions is markdown's syntax read as
  a commonmark extension, and a container's blocks are read from its own
  lines: what comes after the item does not change them. pandoc's
  reading looks like an accident of where its list items end, and to
  follow it the reader would look past an item's end at each caption.
  Found by `difftest.py`, seed 2.
- **Examples:** pfm.table_captions:15.

## 67. Raw TeX's arguments take a superscript's or subscript's closer

- **Formats:** pfm (raw_tex, superscript, subscript).
- **pandadown:** in `a ^b\x[c^d]e`, the raw TeX is `\x[c^d]`, and the
  first `^` is text: raw TeX is read before delimiters, as a code span
  is.
- **pandoc:** its markdown reads a superscript (or subscript) without
  spaces first, `^b\x[c^`, and the raw TeX in it ends at its closer
  (`\x` alone); with a space in it there is no superscript, and the raw
  TeX takes its arguments, as pandadown.
- **Why:** the reading rule, CommonMark's way: raw TeX is markdown's
  syntax read as a commonmark extension, which binds as raw HTML and
  code spans do, before emphasis and its kin (pandoc's markdown already
  reads it so around emphasis). Claude's call, 2026-12-17, Kolen's to
  overrule. Found by `difftest.py`, seed 8.
- **Examples:** pfm.raw_tex:26.

## 68. A command with its arguments missing is read by pfm's two rules

- **Formats:** pfm (raw_tex).
- **pandadown:** a command of `BRACED_ARG` (`\cite`, `\footnote`,
  `\url`, `\gls`...: `src/tex_commands.rs`) is text unless a brace
  group follows it on its line (after its options); any other command is
  raw TeX with the options and groups that follow it (a blank line ends
  them, 38). So `\section` or `\href` alone, or before text, is raw TeX,
  and `\cite` then `{x}` on the next line is text.
- **pandoc:** its markdown asks its LaTeX reader, which knows each
  command's arguments and reads them its own way, command by command:
  `\section`, `\section*` and `\href` with no argument are text;
  `\section`, the citation commands, `\footnote` and `\thanks` take a
  group on the next line, where `\href`, `\url` and the acronym and
  glossary commands do not; `\href{x}` takes the word after it as its
  second argument, and a command of `BRACED_ARG` with options on its line
  takes no group on the next.
- **Why:** known, accepted (Claude, 2026-12-18, Kolen's to overrule;
  #118): pandoc's readings are its LaTeX reader's, command by command,
  and do not follow one rule (an accident of its parser); following them
  would take a table of arguments and line endings for each of hundreds
  of commands, for TeX that LaTeX itself refuses (an argument missing).
  None of the random documents and no file of the private corpus differs
  by it. Found by hand during the sweep before the freeze.
- **Examples:** pfm.raw_tex:27, pfm.raw_tex:28.

## 69. `\ ` is a no-break space

- **Formats:** pfm (escaped_spaces, pfm's own, on).
- **pandadown:** a backslash before a space, in text, is a no-break
  space: `i.e.\ the`, `5\ kg`, `p.\ 33`; before a line ending too (then
  a soft break), and at a paragraph's or a heading's end, where it stays
  (it is text, not the spaces trimmed there). A backslash and a space is
  `\\ `. Not in a code span or math, nor in a destination, a title or an
  attribute's value, which read a backslash and a space; nor at a pipe
  table cell's end, which is trimmed first. A tab is spaces by then
  (`--tab-stop`). Off, a backslash and a space.
- **pandoc:** its commonmark_x reads a backslash and a space, as
  CommonMark's spec says (only ASCII punctuation is escaped). Its
  markdown reads a no-break space (all_symbols_escapable), and a space
  in a title or an attribute's value.
- **Why:** a decision: Kolen, 2026-12-19. pandoc's markdown and djot read
  it so, and nobody who types `\ ` means CommonMark's visible backslash;
  pandoc's markdown documents use it (`p.\ 33`). Only this escape:
  CommonMark's others stay (all_symbols_escapable stays a switch, off).
  The writer writes a backslash before a space as `\\ ` and a no-break
  space as `&#xA0;`, as before.
- **Examples:** `tests/deviations.rs`; `tests/data/pandoc/escaped_spaces.md`.

## 70. A backslash at a paragraph's or a heading's end is a line break

- **Formats:** pfm (escaped_line_breaks, on).
- **pandadown:** a backslash at the end of a paragraph (wherever it is:
  a list item's, a block quote's, a note's, a grid table cell's), of a
  heading (ATX or setext) or of a table's caption is a line break, the
  spaces before it gone: `![a](a.png) \` is an image and a break, no
  figure. An even run of backslashes there is text (`a\\` is `a\`). Not
  at the end of a line block's line, a definition's term, a pipe table's
  cell or a metadata value of one line (no line ending after it). Off, a
  backslash.
- **pandoc:** its commonmark_x reads a backslash, as CommonMark's spec
  says (examples 90, 644, 646: a hard line break does not end a block);
  its markdown reads a break, in the same places as pandadown.
- **Why:** a decision: Kolen, 2026-12-19. pandoc's markdown reads it so,
  and its documents use it to keep an image out of a figure
  (`![x](y.png) \`); nobody means a visible backslash there. The writer
  writes such a break as `\` at the block's end (no line ending after
  it), and a backslash there as `\\`.
- **Examples:** `tests/deviations.rs`; `tests/data/pandoc/escaped_line_breaks.md`.

## 71. Backslash math's text as `$` math's

- **Formats:** pfm (tex_math_single_backslash, tex_math_double_backslash).
- **pandadown:** display math's text as written, as commonmark_x keeps
  `$$` math's (`\[`, a line ending, `z`, a line ending and `\]` is
  `"\nz\n"`; `\[  y  \]` is `"  y  "`); inline math's without the
  whitespace at its ends, which `$` math cannot have (`\( x \)` is
  `"x"`); nothing added (`\(a\\\)` is `a\\`).
- **pandoc:** 3.15's markdown trims spaces at both ends but keeps one line
  ending at each end (`trimMath`, jgm/pandoc#12082), and adds a space
  after a final `\\` (`a\\ `; its writer drops it again).
- **Why:** Kolen's call (2026-12-19, pfm 1.1): one rule for every math
  delimiter, the one `$` math has; whitespace at math's ends means nothing
  to TeX, and keeping it as written is lossless (a final `%` comment keeps
  its line ending, the reason for pandoc's change). The added space is
  undocumented and its own writer removes it.
- **Examples:** pfm.tex_math_single_backslash:4, pfm.tex_math_single_backslash:5, pfm.tex_math_double_backslash:3, pfm.tex_math_double_backslash:4.

## 72. Attributes alone in a list item go to the next item's first block

- **Formats:** commonmark_x and pfm (attributes).
- **pandadown:** an item, or a definition, that holds nothing but a line
  of attributes (`- {.y}`) gives them to the first block of the next one,
  and to that block alone, as attributes on a line before any block do. An
  empty item between is passed over, and attributes of the next item's own
  before its first block take their place.
- **pandoc:** commonmark-hs gives them to the next item as a whole, and so
  to each of its blocks: after `: {.y}`, the paragraph `c` and the
  heading `# bar` of the next definition both have the class `y`. An empty
  item takes them, and they are lost; the item's own attributes join them.
- **Why:** known, accepted (Claude, 2026-12-23, Kolen's to overrule): an
  accident of the library. Attributes are for the block after them, and
  are read so everywhere else (in one item, `{.y}`, `c` and `# bar` give
  the heading none); here an identifier (`- {#y}`) would be on every block
  of the item, so in the document more than once. Matching it would mean
  attributes kept on items, which have none in the AST, for text that no
  one means to write. DESIGN.md, "Upstream issues", 26. Found by the
  random documents of the last sweep before the freeze.
- **Examples:** `tests/deviations.rs`.

## 73. A `$` that closes no math, in a command's argument, is TeX

- **Formats:** pfm (raw_tex).
- **pandadown:** a command's argument ends at its closing brace, whatever
  is between: `\emph{x $ y}` is raw TeX, as `\foo{x $ y}` is.
- **pandoc:** its markdown asks its LaTeX reader (68), which reads the
  arguments of the commands it knows to hold text (`\emph`, `\textbf`,
  `\footnote`, `\section`, `\href`'s second, a citation's options) as
  LaTeX: a `$` or `\(` there that opens no closed math fails the argument.
  Then `\emph{x $ y}` is text, and `\b{x $ y}` is `\b` and text. Closed
  math (`\emph{x $y$ z}`), an escaped `\$`, a citation's keys, `\mbox`,
  `\url`, `\label` and a command it does not know are read as pfm does.
- **Why:** known, accepted (Claude, 2026-12-23, Kolen's to overrule), as
  68: following it would take a table of which arguments of hundreds of
  commands are text, and the math looked for in each, for TeX that LaTeX
  itself refuses (a `$` left open). Read as raw TeX, the text is kept as
  it was typed. Found by the random documents of the last sweep before
  the freeze, once in 30,000.
- **Examples:** `tests/deviations.rs`.

## Random and real documents

`scripts/difftest.py --formats pfm --neutral --classify` sorts every
random document that pfm and pandoc's markdown read differently into the
classes of `scripts/diffclass.py`, each checked (DESIGN.md,
"Validation"): pfm's base (commonmark_x's dialect, its AST conventions,
its extensions by name: "pfm against pandoc's markdown" above), the
entries above by number (6, 7, 14, 25, 33, 38, 46, 49, 50, 53, 58, 62, 63,
64, 66), and pfm's own extensions. The issues that had classes (#59, #64,
#65, #66, and `cell-ids`, #78) read as commonmark_x or as pandoc's
markdown now. What fits none is unexplained, and fails. On seeds 1 to 10
(3,000 documents each, 2026-12-18, the last sweep before the freeze;
the documents are spliced from the specs' inputs, so they changed with
the specs): 36, 28, 34, 31, 38, 40, 39, 43, 40 and 32 differ (a document
may be in more than one class):

| class | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| commonmark_x's dialect | 14 | 14 | 15 | 19 | 19 | 17 | 12 | 17 | 10 | 13 |
| its AST conventions | 2 | | 1 | | | 1 | | 2 | 1 | 1 |
| alerts | 3 | 2 | 3 | 5 | 8 | 6 | 6 | 10 | 8 | 2 |
| emoji | 2 | 4 | 1 | | 2 | 3 | 4 | 3 | 3 | 6 |
| 6 an HTML block after a line of text | | 2 | 1 | 1 | 1 | | 1 | 1 | 2 | |
| 33 a character of no width in a grid table | | | | | 1 | 1 | | | | |
| 38 raw TeX over a blank line | | | 1 | | 1 | | 1 | | | |
| 46 a title block's inlines | | | | | | | 1 | | | |
| 49 a note reference with no note | 1 | | | | | 1 | | 1 | | 1 |
| 50 a `*` in a citation's brackets | | | | 1 | | | | | | |
| 53 no lazy lines after a line block or raw TeX | 4 | | 2 | | | 1 | 2 | 1 | 4 | 3 |
| 58 citations in an inline link's text | 7 | 3 | 1 | 1 | 4 | 5 | 7 | 3 | 6 | 2 |
| 62 emphasis around a native span | | 1 | 4 | 2 | 1 | 7 | 1 | 8 | 2 | 1 |
| 63 a note inside a note | | | 1 | | | | | | | 1 |
| 64 a reference to a later example | 2 | 1 | 2 | 1 | 2 | | 1 | 1 | 3 | 1 |
| 67 raw TeX's arguments take a superscript's closer | 2 | 1 | 3 | 2 | 1 | | 2 | 2 | 2 | 2 |
| unexplained by the classifier | 1 | 1 | 1 | 1 | | 1 | 2 | | 1 | |

The nine the classifier leaves are read by hand, and explained: 73, 67
with a line ending after it (seed 1), 34 (an inline note after a
superscript's opener with no-break spaces, seed 7), and commonmark_x's
dialect where commonmark_x lacks the syntax to check it (a grid table
right after a reference definition is the paragraph's text, as a pipe
table is; an example list's item that ends a block quote's paragraph; a
setext heading over lines in an example item; an empty example item
whose next line is not its own; an example list that interrupts a
paragraph, with 64). The earlier sweeps (the same seeds) found six
reader faults, then two, then none against pandoc's markdown (DESIGN.md,
"The sweep before the freeze").

Before (2026-12-17, the third sweep before the freeze): 29, 29, 38, 29,
26, 35, 33, 37, 26 and 41 differed, two unexplained, read by hand.

Before (seeds 1 to 3, after #108 and #109): 31, 26 and 38 differed,
two unexplained, one difference: #110, matched since.

After example lists were made to round-trip (the documents of then):
17, 31 and 33 differed, one unexplained (that caption). Before the
freeze: 13, 28 and 32, none unexplained.

After the last faults (the documents of then): 30, 22 and 28 differed,
one unexplained (`\b\*{`, #101, matched since).

`scripts/difftest.py --formats pfm --against commonmark_x` holds pfm
against pandoc's commonmark_x on random documents of commonmark_x's
syntax (pfm with markdown's extensions that commonmark_x lacks off,
pandoc's identifiers kept: gen_expected.py's commonmark_x oracle; the
entries above that are commonmark_x's skipped by their patterns, and
pandoc's `#.` items, which pfm keeps; a note's reference in a note's
definition, 61; a heading whose text pandoc's markdown writer does not
write back, where the oracle's identifier is of other text). On seeds 1,
2 and 3: 0 of 3,000 differ each (2026-12-17, after the last faults, and
again before the freeze). On seeds 1 to 10 (the sweep before the
freeze): 2, 2 and 2 differ in the three sweeps; the first two sweeps'
were one entry 9 (the rule of three), one 61, and two reader faults,
fixed (attributes at an item's end; an unclosed div's blank lines); the
third's one 61 and one fault, fixed (reference definitions in a term).
The last sweep (2026-12-18): 2 differ, one 61 and one 72.

The private corpus (974 files, 2026-12-17, after the last faults, the
same before the freeze and in each of its three sweeps): 477 differ, none unexplained: the AST conventions in 357 (348 nothing
else), commonmark_x's dialect in 124 (97 nothing else), smart_x 14,
attributes 6, 58 in 2, 62 in 2, 53 1, emoji 1, 25 1. In the last sweep
(2026-12-18): the same, but 53 in 2 and the dialect alone in 96.

Before them (2026-12-16): 499 differ from pandoc's
markdown (70 before the change of base), none unexplained and none
sorted by hand (before it, 11 were): commonmark_x's AST conventions in
303 files (293 of them nothing else), commonmark_x's dialect in 202 (172
nothing else), smart_x 14, 53 7, attributes 6, emoji 1, 25 1.
Between `main`'s build and this one, 488 files read otherwise: 325 only
by the AST conventions, 63 in their inlines with the same block
structure, and 100 in their block structure (all of the dialect: a list,
heading, block quote, HTML comment or block that interrupts a paragraph,
a setext heading); those 100 are listed privately, to be rewritten so
that pfm and pandoc's markdown read them alike.

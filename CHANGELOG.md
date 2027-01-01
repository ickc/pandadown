# Changelog

pfm's versions: its reading and its writer's text. The crate's own
version (0.x) is not tied to them. How pfm changes after 1.0 is in
DESIGN.md, "pfm 1.0: what is promised": a 1.0.x release fixes a bug with
an entry here; a change of reading or of the writer's style is a spec
change, with an entry here and the pinned output's diff in its pull
request.

The crate's releases have entries of their own, `## pandadown VERSION`.

## pandadown, not released yet

- The cells that pipe tables' short rows are filled with are bounded for the
  whole document, not only for each table: many small tables, a wide header
  over short rows, took memory out of all proportion to their text.
  The same for YAML's aliases in the metadata blocks of files joined.
- The writer, with source_syntax and lines filled (`--wrap auto`), stopped with
  a panic at a reference such as `[x]` after two words.
- Linear time where it was not: the writer on a word of very many `{`, `#` or
  `.`, and raw TeX commands followed by `%` in a long text without a line
  ending.
- `to_html_piece` and `to_html_notes`: a document's HTML written a part at a
  time, for a page that replaces only what changed.
- `markdown_to_html_blocks_with`: `markdown_to_html_blocks` through a filter
  of one top-level block at a time.
- The command: `--source=LINE:PATH`, repeatable, names the files that
  standard input is joined from (for rebase_relative_paths, and pfm's
  metadata block at the top of each file).
- `pandoc/pandadown.lua` passes pandoc's input files' names on, so both
  work through pandoc too: a later file's metadata block, read before as
  text, is now metadata (pfm).

## pandadown 0.1.0 (2026-12-23)

The first release, on crates.io and on GitHub (the command for Linux, macOS
and Windows, x86_64 and ARM, and `pandadown.wasm`). On Linux, x86_64 and aarch64: a build for
glibc 2.28 or later, and a static one (musl, with the mimalloc allocator) for
any Linux. An alpha: the API and the command's
options may change in a new minor version.

- pandoc's `commonmark`, `commonmark_x` and `gfm` readers, with their
  extensions, and `pfm` 1.2 (below).
- Writers: pandoc's HTML, pandoc's JSON, markdown, TaskPaper.
- For editors: source spans, a source map of the top-level blocks, tables
  as cells that can be changed and written back.
- A Lua reader for pandoc (`pandoc/pandadown.lua`), and for JavaScript
  `js/pandadown.mjs`, which runs `pandadown.wasm`.

## pfm, not released yet

Reading is as in 1.2.

- **Fixed, in the writer (every format):** emphasis right beside a word,
  which ends or begins there in a no-break space, another space
  character, punctuation, or an inline written with punctuation (code, a
  link, math), did not read back. The word's character beside it is
  written as an entity now (`*a&nbsp;*&#98;`, `*a.*&#98;`,
  `` **`Vec`**&#115; ``). Nor did emphasis that ends or begins in a space:
  that is written `&#32;` (`*a&#32;* b`). Only text that did not read
  back changes. The same entity is tried last for emphasis within emphasis
  after a word, which takes both delimiters (`&#97;_**b* c* a*b* c_`).
- **Fixed, in the writer:** strikeout, a superscript, a subscript and (with
  smart) a quotation that begins or ends in a space did not read back. The
  space is written `&#32;`, as emphasis's is (`~~a&#32;~~ b`).
- **Fixed, in the writer:** in a tight list's item, a line block, a table
  or a definition list after a block quote or a list joined its paragraph
  (`- > a`, then `  | j`). So did some other pairs: rows after rows, an
  alert after a quote, raw TeX after raw TeX. A blank line parts them now,
  or, where that would make the list loose, a `>` line that ends the
  quote.
- **Fixed, in the writer (every format):** emphasis inside emphasis that
  opens inside a word (`o*b***b*o*`) reads back: `&#111;_b*b*o_`.
- **Fixed, in the writer (every format):** a tight list became loose where
  the writer put a blank line that was not needed: before an alert, a fenced
  div or a line of attributes after a paragraph or a list, between a table
  and its caption (pfm), and around any table (commonmark_x, gfm). There is
  none now where another item shows the list tight. In pfm a table's
  attributes may then be on a line before it. Only text that did not read
  back changes.
- **Fixed, in the writer (every format):** in such a list, what follows a
  quote that ends a list (`- - > a`, then `    >`, then `  p`) did not read
  back. The `>` line is written as far in as the quote is.
- **Fixed, in the writer (every format):** in a tight item, text with a `|`
  right after a table became a row of it. The `|` is escaped.
- **Fixed, in the writer:** a quotation right beside a word (with smart) did
  not read back. The word's character is written as an entity, as beside
  emphasis (`&#120;"a"`).
- **Fixed, in the writer (pfm):** `widths`, `row-heads`, `body-heads` or
  `short-caption` on the line before a table, where they are attributes like
  any other, were written in its caption, where they are the table's widths,
  heads or short caption. They are written on that line again.
- **In the writer:** a block of a tight item that only a blank line parts
  from the one before (`<li>x<table>` from pandoc's html reader) is written
  after one, so that the list reads back loose; it was written as part of
  that block. The closed list's entry 30; 29 is new too (strikeout in
  strikeout beside a word).
- **Fixed, in the writer (every format):** three or more empty items
  nested in each other were written `- - -`, which is a rule. The marker
  before the last two is alone on its line now.
- **Fixed, in the writer (pfm):** a caption that ends in a line break, then
  attributes (`: cap \{#i}`), was written with a space between, which makes
  a no-break space. It is written as it was.
- **Fixed, in the writer (pfm):** an author-in-text citation right after a
  word (`&#97;@a`) was written as text. The word's last character is
  written as an entity.
- **In the writer:** the closed list has four more entries, 31 to 34, and 30
  one more case. None is in the real documents it is checked with; what is
  written is as it was.

## pfm 1.2 (2026-12-22)

The writer as a formatter: its text is what a careful person would have
typed. Reading is as in 1.1. What the writer no longer does is write for
pandoc's markdown as well (Kolen, 2026-12-22; DESIGN.md, "pfm 1.0: what is
promised"): the round trip, f∘g∘f = f, is the promise, and how pandoc's
markdown reads the text only decides between two equally good ones.

**New, off by default: `source_syntax`** (DESIGN.md, "The source's
labels"), for a formatter: the labels of notes, reference links and
examples are kept, notes are defined where they were (after their block or
at the end), an inline note stays inline, and an identifier typed stays
though it is the automatic one. Without it nothing of this changes.

**What changes in text that pfm 1.1 has formatted:**

- **Escapes only where the text needs them.** A `*`, `_`, `[`, `` ` ``,
  `$`, `<`, `|` or `^` that pairs with nothing is as typed; a list's
  marker, a `#` or a `|` in a heading or a table's cell, where it starts
  no block, too; of `--` and `...` as text only the first character is
  escaped (`\--`, `\...`).
- **Raw HTML bare**, where it reads back: blocks without a `{=html}`
  fence, tags in a line without a `{=html}` code span. A fence that the
  source had goes too, as the AST keeps no trace of it. Raw TeX in a line
  likewise.
- **Attributes on any inline or block** right after it, or on a line
  before it (`x{.a}`, `{.a}` over a paragraph), where 1.1 wrote a span or
  a div with `wrapper="1"`; in values, only the characters that need it
  are entities.
- **Two bullet lists side by side** are apart by their bullets alone,
  without `[_]: #` between them.
- **A code block's language comes first**: `` ```python {.numberLines} ``
  where 1.1 wrote `` ```numberLines {.python} ``.
- **`***x***`** where 1.1 wrote `*__x__*`.
- **No-break spaces** that cannot be `\ ` are `&nbsp;`, not `&#xA0;`, and
  other Unicode spaces are themselves.
- **Headings' identifiers** that the reader makes from a text with links,
  images, citations, raw or spans in it are left out, as the others were.
- **Destinations and titles** have `<>` and escapes only where needed;
  an address with `&` is `<...>` again.
- **A line block's lines, notes and figures** follow the same rules as a
  paragraph's; a note in a wrapped block no longer takes its layout from
  it.

**Fixed:** a caption whose second line would end it; indented raw HTML
after a definition, a caption or a line block; a tag first in a pipe
table's cell or a heading (the CommonMark flavours broke the table); a
backslash in a code block's attributes; attributes on an inline
note.

**What the writer cannot write** is shorter: seven entries were what only
pandoc's markdown read otherwise, or read back now (1, 4, 5, 9, 17, 18 and
24, withdrawn).

**New in the library:** `metadata_block(input, &options)`, how many lines
the YAML metadata block at a text's top takes; for a formatter that keeps
it as typed.

**The counts:** the private corpus (974 files, formatted with
`--wrap=preserve`): all read back the same, none changes the second time;
lines given a backslash 984 → 31, raw HTML put in a fence 345 → 0; pandoc's
markdown reads 940 as it read the source (908 with 1.1), 20 nearer to pfm
and 14 otherwise. Random pfm documents, 1,000,000: 31 fail to read back
(106 with 1.1); random CommonMark ones: 5 (24).

## pfm 1.1 (2026-12-19)

pfm on pandoc 3.15, and two changes of reading (Kolen's calls).

### pandoc 3.15

The oracle is pandoc 3.15 (pandoc-types 1.24, commonmark 0.4,
commonmark-extensions 0.3); DESIGN.md, "pandoc 3.15".

- **The writer keeps metadata's order.** pandoc-types 1.24's maps keep
  their fields in order, and compare in order, so the writer writes the
  fields in the AST's order (the document's) rather than sorted, as
  pandoc 3.15's markdown writer does. Pinned output changed: the writer
  spec's "Metadata" example.
- **A title block's fields** are in pandoc's order: date, author, title.
- **raw_tex's command lists** are asked of pandoc 3.15, which knows more
  commands (`\clearpage`, `\strut`, `\bgroup`, `\path`...) and no
  longer reads `\and` as an inline command.

### Changes of reading

Kolen's calls of 2026-12-19 (DESIGN.md, "pandoc 3.15"):

- **raw_tex as TeX reads it, and as pandoc 3.15 does:** a command's brace
  groups end before one that does not close, and that one is text
  (`\foo{%x}`: the `%` comment hides the `}`, so `\foo` is raw TeX and
  `{%x}` text; `\frac{1}{2` is `\frac{1}` and `{2`). A control symbol is
  a command's argument even then (`\b\*{` is `\b\*` and `{`). pfm 1.0
  read such a command as text, or `\*` as an escape.
- **Backslash math's text as `$` math's** (tex_math_single_backslash and
  tex_math_double_backslash, both off by default): display math's text as
  written, as `$$` math's (`\[`, a line ending, `z`, a line ending, `\]`
  is `"\nz\n"`; pfm 1.0 trimmed it); inline math's still without the
  whitespace at its ends. pandoc 3.15 trims spaces, keeps one line ending
  at each end and adds a space after a final `\\`: DEVIATIONS.md, 71.

## pfm 1.0 (2026-12-19)

The first frozen pfm. The way in is [SPEC.md](SPEC.md).

**What it is.** pandoc's `commonmark_x` as pandoc 3.14 reads it (its
dialect, its AST, its attributes, alerts and emoji), plus the extensions
of pandoc's markdown that commonmark_x lacks (citations, inline notes,
raw TeX, grid tables, table captions, line blocks, example lists, native
divs and spans, title blocks and the rest), each specified as a
CommonMark extension, with markdown's defaults for them. Kept from
markdown: pandoc's heading identifiers, implicit figures (as
commonmark_x makes them), `\ ` as a no-break space (escaped_spaces) and a
backslash at a paragraph's, a heading's or a caption's end as a line
break (escaped_line_breaks). pfm's own: table_width_attributes,
grid_tables_x, table_captions_x, smart_x and escaped_spaces (on),
table_syntax (off). The switches: all 74 of markdown's extension names
are accepted, and markdown's dialect switches
(`pfm+blank_before_header+blank_before_blockquote-lists_without_preceding_blankline+all_symbols_escapable`)
read an old pandoc document's blocks as markdown does. Simple and
multiline tables are not read.

**The counts** (2026-12-19):

- spec examples: 500 in 44 spec files (`tests/data/pandoc/`), each
  pandoc 3.14's output or a named register entry (`gen_expected.py
  --check`);
- the register of deviations (DEVIATIONS.md): 70 entries, 18 withdrawn
  with the new base (numbers kept), 52 in force;
- CommonMark's 652 examples, 37 regressions and 23 extension specs read
  as pfm (918 cases): 8 differ from CommonMark's reading, each named
  (`tests/pfm_vs_commonmark.txt`);
- the writer's spec: 179 examples in 8 files, pinned byte for byte;
  what the writer cannot write, a closed list of 26 entries, 3
  withdrawn, 23 in force;
- the private corpus (996 files): `check_writer.py --real` 991 read
  back the same by pfm and pandoc (all 996 by pfm); against pandoc's
  markdown, 477 differ, all but one in a checked class (that one, with
  simple tables, entry 25, left for a 1.0.x look);
- random documents: pfm against pandoc's commonmark_x, 10 seeds × 3,000:
  2 differ (entry 61, #120); against pandoc's markdown (`--neutral
  --classify`), 10 seeds × 3,000: each difference in a checked class or
  read by hand, one filed (#119) (2026-12-18); the random pfm round trip
  8 of 100,000 fail, all on the closed list (5 entry 24, 2 entry 21, 1
  entry 26).

**The pull requests that made it** (ickc/pandadown):

- The spec made visible: #63 (CommonMark's specs read as pfm, one
  register of deviations), #67 (random and real differences classified),
  #76 (the writer's spec, pinned), #90 (the thin specs filled).
- The base: #77 (pfm on commonmark_x's base, Kolen, 2026-12-16).
- The reader: #94 (metadata at each file's top, note numbers in document
  order, task and plain items one list), #107 (example lists
  round-trip), #123 (`\ ` a no-break space, a final `\` a line break).
- The writer: #99 (the faults pinned in its spec, fixed or named), #100
  (the last faults: #96, #97, #98), #105 (the table model leaves alone a
  grid table whose reading dropped a cell).
- Both, from the sweeps: #106 (the last issues before the freeze), #112
  (the older faults), #117 (the sweep before pfm 1.0), #121 (the last
  rare issues).
- Conventions: #122 (indentation inside math).
- The freeze (this release): the writer writes a no-break space as `\ `
  where it reads back and is not fragile (Kolen, 2026-12-19); an empty
  task item's lists in a tight list kept apart by their bullets; SPEC.md,
  this file, and the promise in DESIGN.md.

Open at 1.0, for 1.0.x: #119, #120 (STATUS.md).

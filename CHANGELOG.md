# Changelog

pfm's versions: its reading and its writer's text. The crate's own
version (0.x) is not tied to them. How pfm changes after 1.0 is in
DESIGN.md, "pfm 1.0: what is promised": a 1.0.x release fixes a bug with
an entry here; a change of reading or of the writer's style is a spec
change, with an entry here and the pinned output's diff in its pull
request.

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

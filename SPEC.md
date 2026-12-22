# pfm 1.2

pfm (pandoc-flavored markdown) is pandoc's `commonmark_x` as pandoc 3.15
reads it, plus the extensions of pandoc's own markdown that commonmark_x
lacks (citations, raw TeX, grid tables, line blocks, example lists...),
each specified as a CommonMark extension. It keeps pandoc's heading
identifiers and implicit figures, and two of markdown's readings of a
backslash. Version 1.0 was frozen on 2026-12-19, and 1.1 (pandoc 3.15,
raw TeX as TeX reads it) followed the same day; 1.2 (2026-12-22) changes
the writer's text only
([CHANGELOG.md](CHANGELOG.md)).

This file is the way in: the documents below, in reading order. It
copies none of them.

## 1. The reading rule

[DESIGN.md, "Which reading wins"](DESIGN.md#which-reading-wins-pfm-on-commonmark_xs-base-kolen-2026-12-16):
CommonMark's spec and commonmark-hs's extension specs first; for syntax
they lack, pandoc's syntax read CommonMark's way; pandoc's markdown
exactly only where a question is still open; linear time over all. Where
both readers have the syntax, pfm builds commonmark_x's AST.

## 2. The base

- CommonMark's spec: [`tests/data/spec.txt`](tests/data/spec.txt), and
  commonmark-hs's regressions, [`tests/data/regression.md`](tests/data/regression.md).
- commonmark-hs's extension specs, for commonmark_x's extensions:
  [`tests/data/ext/`](tests/data/ext/).
- pfm's core, where pfm's reading of shared syntax differs from pandoc's
  markdown: [`tests/data/pandoc/core.md`](tests/data/pandoc/core.md).
- How CommonMark's own cases read as pfm, each difference named:
  [`tests/pfm_vs_commonmark.txt`](tests/pfm_vs_commonmark.txt).

## 3. The extensions

[`tests/data/pandoc/EXTENSIONS.md`](tests/data/pandoc/EXTENSIONS.md):
every extension name, its default in pfm and its kind (new syntax from
markdown, commonmark_x's, pfm's own, a dialect switch, out of scope).
Each has its spec file in [`tests/data/pandoc/`](tests/data/pandoc/),
named after it; the expected outputs are pandoc's, never written by
hand.

- markdown's syntax that commonmark_x lacks: `citations.md`,
  `inline_notes.md`, `table_captions.md`, `grid_tables.md`,
  `line_blocks.md`, `example_lists.md`, `raw_tex.md`, `latex_macros.md`,
  `native_divs.md`, `native_spans.md`, `pandoc_title_block.md`, then the
  ones off by default (`abbreviations.md`, `mark.md`,
  `short_subsuperscripts.md`, `tex_math_single_backslash.md`,
  `tex_math_double_backslash.md`, `old_dashes.md`, `ignore_line_breaks.md`,
  `mmd_title_block.md`, `mmd_header_identifiers.md`,
  `mmd_link_attributes.md`, `spaced_reference_links.md`).
- commonmark_x's, where pandoc's markdown reads them otherwise:
  `attributes.md` (where attributes meet pfm's own syntax),
  `bracketed_spans.md`, `fancy_lists.md`, `implicit_figures.md`,
  `pipe_tables.md`, `smart.md`, `superscript.md`, `task_lists.md`,
  `tex_math_dollars.md`, `autolink_bare_uris.md`, `ascii_identifiers.md`.
- pfm's own: `table_width_attributes.md`, `grid_tables_x.md`,
  `table_captions_x.md`, `smart_x.md`, `escaped_spaces.md`.
- markdown's dialect, as switches: `blank_before_header.md`,
  `blank_before_blockquote.md`, `lists_without_preceding_blankline.md`,
  `all_symbols_escapable.md`, `escaped_line_breaks.md`.

## 4. Where pfm reads otherwise than pandoc

[DEVIATIONS.md](DEVIATIONS.md): the register, each deviation once,
numbered, with what each reads, why, and its examples; checked against
the specs both ways (`tests/deviations.rs`).

## 5. The writer

- Its rules: [DESIGN.md, "The markdown writer"](DESIGN.md#the-markdown-writer)
  and ["The writer's style"](DESIGN.md#the-writers-style-2026-12-11).
- Its text, pinned byte for byte: [`tests/data/writer/`](tests/data/writer/)
  (["The writer's spec"](DESIGN.md#the-writers-spec-2026-12-16)).
- What it cannot write, a closed list:
  ["What the writer cannot write"](DESIGN.md#what-the-writer-cannot-write-2026-12-16),
  each entry pinned in `tests/data/writer/cannot.md`.

## 6. The conventions

Where pfm and pandoc's markdown build different ASTs for the same
syntax, and the normaliser that brings them to one form:
[DESIGN.md, "The AST conventions"](DESIGN.md#the-ast-conventions-2026-12-16)
and [`scripts/conventions.py`](scripts/conventions.py). The two readings
of a backslash kept from markdown:
["Backslashes kept from markdown"](DESIGN.md#backslashes-kept-from-markdown-kolen-2026-12-19).

## 7. The promise

[DESIGN.md, "pfm 1.0: what is promised"](DESIGN.md#pfm-10-what-is-promised-kolen-2026-12-19):
text pfm reads, written and read back, gives the same AST; what gates a
change; how pfm changes after 1.0.

# pfm's extensions

pfm is commonmark_x as pandoc 3.14 reads it, plus pandoc's markdown's
extensions that commonmark_x lacks (DESIGN.md, "Which reading wins";
Kolen, 2026-12-16). It has the names of `markdown`'s 74 extensions and
commonmark's `attributes`. Its defaults are markdown's, but where
commonmark_x decides: the dialect is commonmark_x's (blank_before_header,
blank_before_blockquote and all_symbols_escapable off,
lists_without_preceding_blankline on), but for two readings of a
backslash kept from markdown (Kolen, 2026-12-19): a backslash at a
paragraph's end is a line break (escaped_line_breaks) and `\ ` a
no-break space (escaped_spaces); and commonmark_x's attributes, alerts
and emoji are on. Simple and multiline tables are not read (off, and
refused on); pfm adds its own table_width_attributes, grid_tables_x,
table_captions_x, smart_x and escaped_spaces (on), and source_syntax and
table_syntax (off). Each extension
is of one kind:

- **new**: syntax commonmark_x lacks, from pandoc's markdown. It gets a
  full spec, `EXT.md` in this directory, whose expected outputs are
  `pandoc -f markdown`'s on inputs that read alike in both (or marked
  deviations).
- **cmx**: commonmark_x's, read as commonmark_x reads it (its spec is in
  `../ext/`). pandoc's markdown may read it otherwise: the note says how,
  and the difference is one of the AST conventions or the dialect
  (DESIGN.md, "The AST conventions"). A spec here, if any, takes `pandoc -f
  commonmark_x` for its expected outputs.
- **same**: CommonMark already does it. The entry says how; the expected
  outputs are commonmark_x's.
- **dialect**: a rule of pandoc's markdown that changes a CommonMark rule,
  kept as a switch with commonmark_x's behaviour as pfm's default.
  *applied*: on, pfm makes markdown's rule on top of CommonMark (so
  `pfm+blank_before_header+blank_before_blockquote-lists_without_preceding_blankline+all_symbols_escapable`
  reads an old pandoc document's blocks as markdown does); *inert*:
  accepted and does nothing, with the reason. Their specs take `pandoc -f
  markdown`.
- **out**: out of scope, with the reason. With it on, pfm reads as if it were
  off.
- **pfm**: pfm's own, not pandoc's.

markdown's four attribute names, header_attributes,
fenced_code_attributes, inline_code_attributes and link_attributes, stay:
with `attributes` off, they give markdown's narrow positions (headings,
fenced code, code spans, links and images); with it on (pfm's default),
attributes go on any inline and as a block attribute line, as commonmark_x
reads them (`attributes.md`, where they meet pfm's own syntax).

Within a kind, the order is the order of work.

| extension | default | kind | note |
|---|---|---|---|
| citations | + | new | `[@key, p. 3]`, `@key [p. 3]`, `[-@key]`; `Cite`; read (spec) |
| inline_notes | + | new | `^[note]`, with footnotes; read (spec) |
| table_captions | + | new | `Table: caption` or `: caption`, before or after a table; read (spec) |
| table_attributes | + | new | `{#id .class}` after a table caption; read (spec) |
| grid_tables | + | new | read (spec, with pandoc's widths) |
| table_width_attributes | + | pfm | widths, row header columns and bodies' head rows from the caption's attributes (`widths="1/3 * 0.25"`, `row-heads=1`, `body-heads=1`), not from how the table is drawn; read (spec) |
| grid_tables_x | + | pfm | the rest of the table AST in grid tables: bodies (lines of `=`), and `{...}` for the head, bodies, foot, rows and cells, and a cell's own alignment (`align=center`); read (spec) |
| table_captions_x | + | pfm | a short caption (`short-caption="..."`) and captions of several blocks (indented after a `:` caption); read (spec) |
| smart_x | + | pfm | with smart, an unmatched quote after a digit is a prime (`33"` `33″`, `5'11"`, `3.5'`), not `'` before a letter; off: smart's, as pandoc's markdown; read (spec) |
| table_syntax | - | pfm | each pipe or grid table's syntax as its last attribute, `table-syntax=pipe` or `table-syntax=grid`; the pfm writer keeps a `grid` table a grid table and never writes the attribute (DESIGN.md, "The source's table syntax"); tested (`tests/table_syntax.rs`) |
| source_syntax | - | pfm | the labels of notes, reference links and examples, where a note was defined, and an identifier typed, as attributes; the pfm writer writes them so again and never the attributes (DESIGN.md, "The source's labels"); tested (`tests/source_syntax.rs`) |
| escaped_spaces | + | pfm | `\ ` is a no-break space, in text (not in a destination, a title or an attribute), as pandoc's markdown and djot read it (Kolen, 2026-12-19); CommonMark's other escapes stay; off, a backslash and a space, as commonmark_x; read (spec) |
| line_blocks | + | new | lines that begin with a pipe and a space; read (spec) |
| example_lists | + | new | `(@)`, `(@label)`, and `(@label)` references; read (spec) |
| raw_tex | + | new | `RawInline`/`RawBlock "tex"`; math environments to display math in HTML; read (spec) |
| latex_macros | + | new | the AST of `-latex_macros`; HTML gives the definitions to MathJax (a deviation); read (spec) |
| native_divs | + | new | CommonMark's HTML blocks, matched `<div>` pairs folded into `Div`; read (spec) |
| native_spans | + | new | `<span>` tags as brackets around a `Span`; read (spec) |
| auto_identifiers | + | new | pandoc's own identifier recipe (not gfm's): leading non-letters dropped, `section` if empty; read (DESIGN: pandoc identifiers) |
| pandoc_title_block | + | new | `% title`, `% author`, `% date` at the top; read (spec) |
| abbreviations | - | new | PHP Markdown Extra's `*[HTML]: ...` definitions, which pandoc skips; read and dropped, and nothing else (smart reads no abbreviation list since 2026-12-16); read (spec) |
| mark | - | new | `==text==`; `Span` with class `mark`; read (spec) |
| short_subsuperscripts | - | new | `x^2`, `H~2` without a closing delimiter; read (spec) |
| tex_math_single_backslash | - | new | `\(...\)`, `\[...\]`; read (spec) |
| tex_math_double_backslash | - | new | `\\(...\\)`, `\\[...\\]`; read (spec) |
| old_dashes | - | new | with smart: `-` before a digit is an en dash, `--` an em dash; read (spec) |
| ignore_line_breaks | - | new | a newline within a paragraph is dropped; read (spec) |
| mmd_title_block | - | new | MultiMarkdown's `Key: value` block at the top; read (spec) |
| mmd_header_identifiers | - | new | `# Heading [id]`; read (spec) |
| mmd_link_attributes | - | new | `key=value` after a reference definition; read (spec) |
| spaced_reference_links | - | new | `[text] [ref]`, space between; read (spec) |
| definition_lists | + | cmx | markdown's is looser: lazy lines, compact and loose items; pfm reads commonmark_x's (a term is a paragraph's last line) |
| footnotes | + | cmx | |
| pipe_tables | + | cmx | markdown: long rows give relative widths, a `|` in code or math is the cell's, a header of empty cells is none; pfm: commonmark_x's (default widths unless table_width_attributes, every `|` not escaped splits) |
| fenced_divs | + | cmx | markdown: a `:::` inside fenced code, raw HTML or `$$` math in the div is that block's text, and a div does not interrupt a paragraph; pfm: commonmark_x's (the `:::` closes the div), but a raw TeX block, whose end is known, keeps it (spec `raw_tex.md`); any fence of three colons closes a div, where pfm, as commonmark-hs's spec, needs one at least as long as the opening (DEVIATIONS.md, 52) |
| bracketed_spans | + | cmx | markdown: classes `smallcaps`, `ul`, `underline` make `SmallCaps`, `Underline`; pfm: a `Span`, as commonmark_x (native_spans' `<span>` still makes them) |
| fancy_lists | + | cmx | markdown: `#.` items (pfm reads them, markdown's syntax commonmark_x lacks: spec `fancy_lists.md`); a capital letter followed by `.` needs two spaces; off, pfm reads CommonMark's lists, as commonmark_x |
| task_lists | + | cmx | markdown: the box read after parsing, in any list and in definitions; pfm: commonmark_x's (list items only), but task and plain items are one list, as GFM's spec (DEVIATIONS.md, 59) |
| attributes | + | cmx | commonmark_x's: on any inline (a wrapper span where the AST has no attributes) and as a block attribute line; where it meets pfm's own syntax: spec `attributes.md` |
| header_attributes | + | cmx | `attributes`, on headings; off with `attributes`, markdown's narrow position |
| fenced_code_attributes | + | cmx | `attributes`, on fenced code; off with `attributes`, markdown's narrow position |
| inline_code_attributes | + | cmx | `attributes`, on inline code; off with `attributes`, markdown's narrow position |
| link_attributes | + | cmx | `attributes`, on links and images; off with `attributes`, markdown's narrow position |
| implicit_figures | + | cmx | on in pfm (markdown's default, off in commonmark_x); markdown: `alt` and `latex-placement` attributes go to the figure; pfm: commonmark_x's figure (they stay on the image; spec) |
| implicit_header_references | + | cmx | |
| raw_attribute | + | cmx | |
| raw_html | + | cmx | |
| smart | + | cmx | markdown: a non-breaking space after `Mr.`, `p.` and pandoc's other abbreviations (pfm does not, as commonmark_x); no `'` opens right after emphasis, dashes greedy (`----` is `—-`): pfm follows commonmark-hs's spec (deviations, spec) |
| strikeout | + | cmx | |
| subscript | + | cmx | |
| superscript | + | cmx | markdown: no spaces inside (also subscript); pfm follows CommonMark's spec (spaces allowed; a deviation, spec), but not with short_subsuperscripts |
| tex_math_dollars | + | cmx | markdown: display math over lines is not interrupted by blocks and keeps its indentation; `$` math's text trimmed; pfm: commonmark_x's (math is inline, in its paragraph) |
| yaml_metadata_block | + | cmx | markdown: a block anywhere in the document, not only at the top; commonmark_x: at the top of the first file; pfm: at the top of each file, a later file's keys winning (Kolen, 2026-12-16; DEVIATIONS.md, 26) |
| alerts | + | cmx | on in pfm, as commonmark_x |
| ascii_identifiers | - | cmx | |
| autolink_bare_uris | - | cmx | markdown: the links have the class `uri` or `email`, as autolinks; a scheme or an email address only; pfm: commonmark_x's |
| east_asian_line_breaks | - | cmx | |
| emoji | + | cmx | on in pfm, as commonmark_x |
| gfm_auto_identifiers | - | cmx | |
| hard_line_breaks | - | cmx | |
| rebase_relative_paths | - | cmx | |
| wikilinks_title_after_pipe | - | cmx | |
| wikilinks_title_before_pipe | - | cmx | |
| backtick_code_blocks | + | same | |
| fenced_code_blocks | + | same | `~~~` fences |
| intraword_underscores | + | same | CommonMark's flanking rules |
| shortcut_reference_links | + | same | `[ref]` alone |
| space_in_atx_header | + | same | `#heading` is not a heading |
| startnum | + | same | an ordered list starts at its first number; off, at 1 |
| all_symbols_escapable | - | dialect | applied (spec): CommonMark escapes ASCII punctuation; on, also `\ ` (non-breaking space) and other non-alphanumerics, as markdown |
| blank_before_blockquote | - | dialect | applied (spec): on, a block quote cannot interrupt a paragraph |
| blank_before_header | - | dialect | applied (spec): on, an ATX heading cannot interrupt a paragraph |
| lists_without_preceding_blankline | + | dialect | applied (spec): off, a list cannot interrupt a paragraph but a list item's |
| escaped_line_breaks | + | dialect | applied (spec): a backslash at the end of a line is a line break (CommonMark's); on, at a paragraph's, a heading's or a table caption's end too, as markdown (Kolen, 2026-12-19: `![x](y.png) \` keeps an image out of a figure); off, a backslash there, as commonmark_x |
| angle_brackets_escapable | - | dialect | inert: CommonMark already escapes `<` and `>` |
| four_space_rule | - | dialect | inert: CommonMark's list indentation replaces it |
| markdown_in_html_blocks | + | out | decided in DESIGN: CommonMark's HTML blocks instead |
| markdown_attribute | - | out | needs markdown_in_html_blocks |
| literate_haskell | - | out | bird tracks and Haskell code: a format of its own |
| gutenberg | - | out | only pandoc's plain writer uses it |
| simple_tables | - | out | not read (decided 2026-10-02): pandoc's writer is their main source, and `pandoc -t markdown-simple_tables-multiline_tables` rewrites them as pipe or grid tables; a dashed line is a setext underline or a thematic break, as in CommonMark; `+simple_tables` is refused |
| multiline_tables | - | out | as simple_tables |

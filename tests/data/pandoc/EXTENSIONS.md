# pfm's extensions

pandoc 3.12's `markdown` has 74 extensions, 47 on by default; pfm has the
same names and defaults, but for tables: simple and multiline tables are
not read (off, and refused on), and pfm adds its own
table_width_attributes, grid_tables_x, table_captions_x and smart_x (on),
and table_syntax (off). Each one is of one kind:

- **new**: syntax CommonMark and commonmark_x lack. It gets a full spec,
  `EXT.md` in this directory.
- **cmx**: pandadown already reads it, for commonmark_x (its spec is in
  `../ext/`). pandoc's markdown may read it differently; that file records
  where (the differences pfm keeps, as deviations).
- **same**: CommonMark already does it. The entry says how, and checks it
  against `pandoc -f markdown`.
- **dialect**: a rule of pandoc's markdown that changes a CommonMark rule.
  *applied*: pfm makes it on top of CommonMark; *inert*: accepted and does
  nothing, with the reason.
- **out**: out of scope, with the reason. With it on, pfm reads as if it were
  off.
- **pfm**: pfm's own, not pandoc's.

commonmark's `attributes` is no pfm extension: pfm has markdown's four,
header_attributes, fenced_code_attributes, inline_code_attributes and
link_attributes (with bracketed_spans and fenced_divs), and attributes
anywhere else, attribute blocks too, are text (`core.md`, "Attributes").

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
| line_blocks | + | new | lines that begin with a pipe and a space; read (spec) |
| example_lists | + | new | `(@)`, `(@label)`, and `(@label)` references; read (spec) |
| raw_tex | + | new | `RawInline`/`RawBlock "tex"`; math environments to display math in HTML; read (spec) |
| latex_macros | + | new | the AST of `-latex_macros`; HTML gives the definitions to MathJax (a deviation); read (spec) |
| native_divs | + | new | CommonMark's HTML blocks, matched `<div>` pairs folded into `Div`; read (spec) |
| native_spans | + | new | `<span>` tags as brackets around a `Span`; read (spec) |
| auto_identifiers | + | new | pandoc's own identifier recipe (not gfm's): leading non-letters dropped, `section` if empty; read (DESIGN: pandoc identifiers) |
| pandoc_title_block | + | new | `% title`, `% author`, `% date` at the top; read (spec) |
| abbreviations | - | new | PHP Markdown Extra's `*[HTML]: ...` definitions, which pandoc skips; read (spec) |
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
| definition_lists | + | cmx | markdown's is looser: lazy lines, compact and loose items |
| footnotes | + | cmx | |
| pipe_tables | + | cmx | markdown: long rows give relative widths (pfm does, without table_width_attributes) |
| fenced_divs | + | cmx | markdown: a `:::` inside fenced code, raw HTML, raw TeX or `$$` math in the div is that block's text; pfm does (spec `core.md`); any fence of three colons closes a div, where pfm, as commonmark-hs's spec, needs one at least as long as the opening (DEVIATIONS.md, 52) |
| bracketed_spans | + | cmx | markdown: classes `smallcaps`, `ul`, `underline` make `SmallCaps`, `Underline`; pfm does |
| fancy_lists | + | cmx | markdown: `#.` items (read: spec `fancy_lists.md`); a capital letter followed by `.` needs two spaces; off, an ordered list's style and delimiter are the writer's (`DefaultStyle`, `DefaultDelim`), as markdown's (`#.` no marker and `1)` one: DEVIATIONS.md, 17) |
| task_lists | + | cmx | markdown: the box read after parsing, in any list; pfm does, but an escaped `\[` is text, as CommonMark (deviation) |
| header_attributes | + | cmx | commonmark_x's `attributes`, on headings |
| fenced_code_attributes | + | cmx | `attributes`, on fenced code |
| inline_code_attributes | + | cmx | `attributes`, on inline code |
| link_attributes | + | cmx | `attributes`, on links and images |
| implicit_figures | + | cmx | markdown: `alt` and `latex-placement` attributes; pfm does (spec) |
| implicit_header_references | + | cmx | |
| raw_attribute | + | cmx | |
| raw_html | + | cmx | |
| smart | + | cmx | markdown: a non-breaking space after `Mr.`, `p.` and pandoc's other abbreviations (pfm does); an unmatched `"` is `”` unless it could open (pfm does, as commonmark.js; commonmark-hs's spec says `“`); no `'` opens right after emphasis, dashes greedy (`----` is `—-`): pfm follows CommonMark's spec (deviations, spec) |
| strikeout | + | cmx | |
| subscript | + | cmx | |
| superscript | + | cmx | markdown: no spaces inside (also subscript); pfm follows CommonMark's spec (spaces allowed; a deviation, spec), but not with short_subsuperscripts |
| tex_math_dollars | + | cmx | markdown: display math over lines is not interrupted by blocks and keeps its indentation; pfm: a line beginning with `$$` is a fence (not interrupted; a `$$` mid-line is a deviation), indentation kept (spec) |
| yaml_metadata_block | + | cmx | markdown: a block anywhere in the document, not only at the top; pfm: at the top only (DEVIATIONS.md, 26) |
| alerts | - | cmx | |
| ascii_identifiers | - | cmx | |
| autolink_bare_uris | - | cmx | markdown: the links have the class `uri` or `email`, as autolinks (pfm does, spec); a scheme or an email address only, where pfm takes commonmark-hs's (`www.`...: DEVIATIONS.md, 47) |
| east_asian_line_breaks | - | cmx | |
| emoji | - | cmx | |
| gfm_auto_identifiers | - | cmx | |
| hard_line_breaks | - | cmx | |
| rebase_relative_paths | - | cmx | |
| wikilinks_title_after_pipe | - | cmx | |
| wikilinks_title_before_pipe | - | cmx | |
| backtick_code_blocks | + | same | |
| fenced_code_blocks | + | same | `~~~` fences |
| escaped_line_breaks | + | same | backslash at the end of a line |
| intraword_underscores | + | same | CommonMark's flanking rules |
| shortcut_reference_links | + | same | `[ref]` alone |
| space_in_atx_header | + | same | `#heading` is not a heading |
| startnum | + | same | an ordered list starts at its first number |
| all_symbols_escapable | + | dialect | applied (spec): CommonMark escapes ASCII punctuation; pandoc also `\ ` (non-breaking space) and other non-alphanumerics |
| blank_before_blockquote | + | dialect | applied (spec): a block quote cannot interrupt a paragraph |
| blank_before_header | + | dialect | applied (spec): an ATX heading cannot interrupt a paragraph |
| lists_without_preceding_blankline | - | dialect | applied (spec): when off, a list cannot interrupt a paragraph but a list item's |
| angle_brackets_escapable | - | dialect | inert: CommonMark already escapes `<` and `>` |
| four_space_rule | - | dialect | inert: CommonMark's list indentation replaces it |
| markdown_in_html_blocks | + | out | decided in DESIGN: CommonMark's HTML blocks instead |
| markdown_attribute | - | out | needs markdown_in_html_blocks |
| literate_haskell | - | out | bird tracks and Haskell code: a format of its own |
| gutenberg | - | out | only pandoc's plain writer uses it |
| simple_tables | - | out | not read (decided 2026-10-02): pandoc's writer is their main source, and `pandoc -t markdown-simple_tables-multiline_tables` rewrites them as pipe or grid tables; a dashed line is a setext underline or a thematic break, as in CommonMark; `+simple_tables` is refused |
| multiline_tables | - | out | as simple_tables |

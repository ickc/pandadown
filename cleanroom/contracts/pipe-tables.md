# Contract: pipe-tables

A pipe table's rows split into cells (CommonMark's formats and pfm), how
wide a row is in the source (pfm), and the table's column widths (pfm).
The block parser (kept) finds the header, the divider line and the rows;
`pipe_dividers` (kept) reads the divider line.

## What to write

`src/block.rs`:

```rust
pub(crate) fn pipe_cells(s: &str, md: bool) -> Option<Vec<String>>
fn row_columns(row: &str, n: usize, md: bool) -> usize
```

`src/convert.rs`:

```rust
fn pipe_widths(t: &crate::block::TableData, pfm: bool, columns: usize) -> Vec<ColWidth>
```

- `pipe_cells(s, md)`: `s` is one line of the table (the header line, or
  a row), without its line ending, after the block's indentation. The
  cells, in order, each without the spaces and tabs around it; None if
  the line is no row. `md` is true in pfm (markdown's reading of a cell).
  Each cell's text is later read as inlines, so keep its backslash
  escapes as they are (but `\|`, see below).
- `row_columns(row, n, md)`: how many display columns the row's first
  `n` cells take in the source, spaces around them included (a wide
  character counts two: `crate::widths::columns` measures a text). `row`
  may end with its line ending. Only pfm's widths use it.
- `pipe_widths(t, pfm, columns)`: one `ColWidth` per column. `t.aligns`
  are the columns, `t.dividers[k]` the length of the divider line's part
  for column `k` (its dashes and colons, without the spaces around),
  `t.widest` the largest `row_columns` of the header and the rows (with
  `n` the number of columns). `columns` is the reader's line length (72
  by default; `--columns`).

## What the callers rely on

- `pipe_cells` is asked of every line that could be a table row while a
  table is open, and of a paragraph's last line when a divider line
  follows it; the header's cell count must equal the divider's columns
  for a table to begin. Rows are cut or filled to the columns by the
  caller.
- Linear time per line, however many backticks, `$` or `<` it holds
  (`tests/pathological.rs`: "a pipe table row of backticks", "a pipe table
  row of backtick runs", "wide pipe table", "long pipe table"); no panic.

## The behaviour

MANUAL: "Extension: pipe_tables" (Tables). For CommonMark's formats, the
extension's spec `tests/data/ext/pipe_tables.md` (commonmark-extensions'
tests) states the cells; pfm's spec is `tests/data/pandoc/pipe_tables.md`.

Cells, both readings: cells are separated by `|`; a `|` at the line's
start or end only bounds a cell; `\|` is a `|` in the cell (the backslash
goes); a line with no `|` that separates or bounds cells is no row; a
last cell after the last `|` counts only if it is not blank.

Cells, markdown's reading (`md`) adds: a code span, `$` math (`$...$`
whose `$` is not followed by a space, or `$$...$$`) and an HTML tag are
read whole, so a `|` inside them does not end the cell; a run of
backticks opens a code span only where a run of the same length closes it
later on the line (as CommonMark reads code spans; a deliberate reading of
pfm's); a backslash before any ASCII punctuation keeps it in the cell as
written, so an escaped `` ` ``, `$` or `<` opens nothing.

```
$ printf '| a | b |\n|---|---|\n| `x|y` | $p|q$ |\n| <span title="|">c</span> | \\| d |\n' | "$PANDOC" -f markdown -t native
  row 1: [ Plain [ Code ( "" , [] , [] ) "x|y" ] ]  [ Plain [ Math InlineMath "p|q" ] ]
  row 2: [ Plain [ Span ( "" , [] , [ ( "title" , "|" ) ] ) [ Str "c" ] ] ]  [ Plain [ Str "|" , Space , Str "d" ] ]
```

Widths, pfm (pandoc's markdown; CommonMark's formats always give
`ColWidthDefault`): let `S` be the larger of the widest row's columns and
the sum of the dividers' lengths, and `n` the number of columns. If
`S + n + 1` is more than `columns`, column `k`'s width is
`ColWidth(dividers[k] / sum of dividers)`; else every column is
`ColWidthDefault`. Observed (the widths from `-t json`, with
`-f markdown`; pfm's spec reads `pfm-table_width_attributes`):

```
| a | b |⏎|:-|-:|⏎| 34 x's | 31 y's |⏎     default, default    (the row: 36 + 33 columns, + 3 = 72)
| a | b |⏎|:-|-:|⏎| 34 x's | 32 y's |⏎     0.5, 0.5            (73 > 72; dividers 2 and 2)
a | b⏎--|--⏎34 x's | 33 y's⏎              default, default    (35 + 34, + 3 = 72)
a | b⏎--|--⏎34 x's | 34 y's⏎              0.5, 0.5            (a line of 71 characters)
|a|b|⏎|36 dashes|33 dashes|⏎|c|d|⏎       default, default    (69 + 3 = 72)
|a|b|⏎|36 dashes|34 dashes|⏎|c|d|⏎       36/70, 34/70
|a|b|⏎|36 dashes|35 dashes|⏎|c|d|⏎       36/71, 35/71
| 中文 ×18 | b |⏎|---|---|⏎                0.5, 0.5            (the header: 74 + 3 + 3)
```

## How to check

- `cargo test --test conformance`: `pfm.pipe_tables` (the cases "Cells
  and widths" pin the rules above), the `ext.pipe_tables` suites, and
  `spec.gfm`; `cargo test --test roundtrip`.
- Fresh inputs: `printf '| `a|b` | c |\n|-|-|\n' | PANDOC="$PANDOC" scripts/parse-diff -b pandadown:pfm-table_width_attributes`,
  and with `-a pandoc:gfm -b pandadown:gfm`.

# Contract: table-layout

The HTML writer lays each part of a table (head, each body's head rows and
body rows, foot) on the table's columns before writing it: where each
cell goes, how far it spans, which cells are row headers, and the empty
cells that fill a short row.

## What to write

`src/html.rs`:

```rust
fn lay_rows<'a>(rows: &'a [Row], aligns: &[Alignment], rhc: usize) -> Vec<LaidRow<'a>>
```

with the types the writer reads (kept as they are):

```rust
struct LaidRow<'a> { attr: &'a Attr, cells: Vec<LaidCell<'a>> }
struct LaidCell<'a> {
    cell: Option<&'a Cell>, // None: an empty cell that fills a short row
    row_span: usize,        // as laid (written as rowspan when > 1)
    col_span: usize,        // as laid (written as colspan when > 1)
    align: Alignment,       // the alignment of the column it begins in
    head: bool,             // a row header cell (written as th)
}
```

- `rows` are one part's rows; `aligns` the table's columns (one per
  column, from its `ColSpec`s); `rhc` the part's row header columns (a
  body's `RowHeadColumns`, already at most the number of columns; 0 for
  heads and feet).
- One `LaidRow` per row, in order, with the row's `attr`.

## What the callers rely on

- `Writer::table` writes each `LaidRow` as a `<tr>`, each `LaidCell` as
  `<th>` or `<td>` with its spans and alignment (a cell's own alignment,
  if any, over the column's), and checks `LaidCell::is_empty` to leave
  out a head or foot of only empty cells.
- Any AST may come (`-f json`): spans of 0 or less, more cells than
  columns, no columns at all; no panic, and time linear in rows times
  columns.

## The behaviour

MANUAL: "Tables" (the HTML writer's output is the statement). Observed
with the writer alone: a table in pandoc's native form, then
`"$PANDOC" -f native -t html5`. This script makes the native table: its
arguments are the columns' alignments, the row header columns, and the
rows (`;` between rows, `,` between cells, a cell `TEXT` or
`TEXT:ROWSPAN:COLSPAN`):

```python
# tbl.py
import sys
aligns, rhc, rows = sys.argv[1].split(','), sys.argv[2], sys.argv[3]
def cell(c):
    t, rs, cs = (c.split(':') + ['1', '1'])[:3]
    return f'Cell ("",[],[]) AlignDefault (RowSpan {rs}) (ColSpan {cs}) [Plain [Str "{t}"]]'
rws = ', '.join('Row ("",[],[]) [' + ', '.join(cell(c) for c in r.split(',') if c) + ']' for r in rows.split(';'))
cols = ', '.join(f'(Align{a}, ColWidthDefault)' for a in aligns)
print(f'[Table ("",[],[]) (Caption Nothing []) [{cols}] (TableHead ("",[],[]) []) '
      f'[TableBody ("",[],[]) (RowHeadColumns {rhc}) [] [{rws}]] (TableFoot ("",[],[]) [])]')
```

`python3 tbl.py ALIGNS RHC ROWS | "$PANDOC" -f native -t html5`, the
rows shown:

```
Default,Default 0 'A:2:1,B;C'          <td rowspan="2">A</td><td>B</td> | <td>C</td>
Default,Default 0 'A:1:3'              <td colspan="2">A</td>
Default,Default 0 'A;B:5:1'            <td>A</td><td></td> | <td>B</td><td></td>
Left,Center,Right 0 'A'                <td style="text-align: left;">A</td><td style="text-align: center;"></td><td style="text-align: right;"></td>
Default,Default 0 'A,B,C,D'            <td>A</td><td>B</td>
Default,Default 1 'A,B;C,D'            <th>A</th><td>B</td> | <th>C</th><td>D</td>
Default,Default,Default 1 'A:1:2,B'    <th>A</th><td>B</td><td></td>
Left,Right 0 'A:1:2;B,C'               <td colspan="2" style="text-align: left;">A</td> | <td style="text-align: left;">B</td><td style="text-align: right;">C</td>
Default,Default,Default 0 'A:2:2,B;C'  <td colspan="2" rowspan="2">A</td><td>B</td> | <td>C</td>
```

So: a row's cells go, in order, into the next columns that no cell of
an earlier row still covers (a cell with a row span covers its columns in
the rows below); a cell spans at most its column span, and only over free
columns that follow without a gap; its row span is at most the rows left
in the part (a span below 1 counts as 1); a row with fewer cells than
free columns gets empty cells for the rest; cells past the last column
are dropped. With row header columns, the first `rhc` columns are laid
first, from the row's first cells, and those cells are row headers
(`th`); a cell laid there spans no further than column `rhc`. A cell's
alignment is that of the column it begins in.

## How to check

- `cargo test --test conformance`: `pfm.grid_tables`,
  `pfm.grid_tables_x`, `pfm.table_width_attributes` (cells with spans and
  row headers), and every table's HTML; `cargo test --test html_writer`
  (`writer_is_pandocs`, `tests/data/html_writer.txt`).
- Fresh ASTs: the script above for both writers
  (`target/release/pandadown -f json -t html` on
  `"$PANDOC" -f native -t json`'s output), or
  `PATH="$(dirname "$PANDOC"):$PATH" python scripts/check_html.py --json FILE...`.

# Contract: compact-tables

A grid table's cells are read as documents of their own, so a cell's
text is a `Para`. When the table is simple enough, pandoc makes those
`Plain`.

## What to write

`src/convert.rs`:

```rust
fn tighten_cells(t: &mut Table)
```

`Table` is panir's: `head.rows`, each body's `head` and `body` rows,
`foot.rows`; each `Row` has `cells`, each `Cell` its `content: Vec<Block>`.

## What the callers rely on

- Called once on each grid table, after its cells are converted and
  before the table is emitted. Nothing else changes: attributes, spans,
  alignments and the cells' other blocks stay.
- No panic; linear in the number of cells.

## The behaviour

MANUAL: "Extension: grid_tables". Pandoc's output shows the rule:

- If every cell of the table (head rows, each body's head rows and body
  rows, foot rows) is empty or holds exactly one block that is a `Para`
  or a `Plain`, every such `Para` becomes a `Plain` (same inlines).
- Otherwise (some cell has two blocks, or one block of another kind),
  nothing changes.

```
$ printf -- '+-----+-----+\n| a   | b   |\n+=====+=====+\n| c   |     |\n+-----+-----+\n' | "$PANDOC" -f markdown -t native
  cells: Plain [ Str "a" ] , Plain [ Str "b" ] , Plain [ Str "c" ] , (empty)
$ printf -- '+-----+-----+\n| a   | b   |\n+=====+=====+\n| c   | d   |\n|     |     |\n|     | e   |\n+-----+-----+\n' | "$PANDOC" -f markdown -t native
  cells: Para [ Str "a" ] , Para [ Str "b" ] , Para [ Str "c" ] , Para [ Str "d" ] Para [ Str "e" ]
$ printf -- '+-----+-----+\n| a   | - x |\n+-----+-----+\n' | "$PANDOC" -f markdown -t native
  cells: Para [ Str "a" ] , BulletList [ [ Plain [ Str "x" ] ] ]
```

## How to check

- `cargo test --test conformance`: `pfm.grid_tables`, `pfm.grid_tables_x`,
  `pfm.table_width_attributes` (46 cases fail without it); also
  `cargo test --test deviations` (`as_pandoc`).
- Fresh inputs: `printf -- '+---+\n| a |\n|   |\n| b |\n+---+\n' | PANDOC="$PANDOC" scripts/parse-diff -b pandadown:pfm-table_width_attributes`.

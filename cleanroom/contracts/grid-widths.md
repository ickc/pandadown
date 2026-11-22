# Contract: grid-widths

A grid table's column widths (pfm, when table_width_attributes is off or
gives none): each column's share of the line.

## What to write

`src/grid.rs`:

```rust
pub(crate) fn widths(t: &GridTable, columns: usize) -> Vec<f64>
```

- `t.cols[k].1` is column `k`'s width in the drawing: the number of
  display columns between the `+` (or `|`) that begin and end it, so the
  `-` of its border (a wide character counts two; `crate::widths` measures
  that elsewhere, already done here).
- `columns` is the reader's line length (`--columns`, 72 by default).
- One width per column, in order, each the `f64` written to the table's
  `ColSpec` as `ColWidth`.

## What the callers rely on

- `convert.rs` (`grid_table`) zips the widths with `t.cols`: the same
  length. Any `t` the grid parser makes (one column at least) and any
  `columns` (0 too) must work without panicking or dividing by zero.

## The behaviour

MANUAL: "Extension: grid_tables" (Tables) says the widths come from the
drawing; the exact values are pandoc's output. With `w` the columns'
widths, `n` their number, and `T = (w₁+1) + … + (wₙ+1) + n − 2`, column
`k`'s width is `(wₖ+1) / max(columns, T)`. Examples, as fractions
(`--columns=1` shows `T` alone):

```
$ printf -- '+---+-----+\n| a | b   |\n+---+-----+\n' | "$PANDOC" -f markdown -t json   ... widths [0.0555…, 0.0833…]   (4/72, 6/72)
  with --columns=14: [0.2857…, 0.4285…] (4/14, 6/14); --columns=10, 9, 5: [0.4, 0.6] (4/10, 6/10)
  '+---+\n| a |\n+---+\n'                                     --columns=1: [4/3]
  '+---+---+\n| a | b |\n+---+---+\n'                         --columns=1: [1/2, 1/2]
  '+---+---+---+\n| a | b | c |\n+---+---+---+\n'             --columns=1: [4/13, 4/13, 4/13]
  '+---+---+---+---+\n| a | b | c | d |\n+---+---+---+---+\n' --columns=1: [2/9, 2/9, 2/9, 2/9]
  '+--+---+\n|中| b |\n+--+---+\n'                            --columns=1: [3/7, 4/7]
  two columns of 40 and 44 dashes (wider than 72): [0.4767…, 0.5232…] (41/86, 45/86)
```

(Read the widths with
`python3 -c 'import json,sys; d=json.load(sys.stdin); print([c[1].get("c") for b in d["blocks"] if b["t"]=="Table" for c in b["c"][2]])'`.)

## How to check

- `cargo test --test conformance`: `pfm.grid_tables` (14 cases fail
  without it; its format is `pfm-table_width_attributes`, so pandoc's
  widths apply); `cargo test --test roundtrip`.
- Fresh inputs: `printf -- '+--+------+\n| a | b |\n+--+------+\n' | PANDOC="$PANDOC" scripts/parse-diff -a pandoc:markdown-latex_macros -b pandadown:pfm-table_width_attributes`,
  and the command's `--columns N` on both sides (pandadown takes
  `--columns N`, pandoc `--columns=N`; compare with `-t json`, as the native
  writer wraps at `--columns` too).

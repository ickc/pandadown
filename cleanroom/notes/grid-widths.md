# grid-widths: notes

The formula is the contract's, read off pandoc's output (`-t json`, the
`ColWidth`s); re-run on its examples (`--columns=1` shows the drawing's
total alone), the same. Further:

- `+-+⏎|a|⏎+-+⏎ --columns=1`: `[2.0]` (one column of width 1: total
  `2 + 1 − 2 = 1`, `2/1`): the total is not floored at the line length's
  minimum, and a share may pass 1.
- pandoc refuses `--columns=0` ("must be a number greater than 0"), and
  `++⏎||⏎++⏎` is no table; so a zero denominator happens only in
  pandadown (`columns` 0 and one column of width 0): it is then 1.

Checked with `scripts/parse-diff -t json -b pandadown:pfm-table_width_attributes`
on the CJK two-column table, the 40/44-dash table, three columns and the
one-dash table: the same. `pfm.grid_tables`' ASTs all pass.

compact-tables (site 8) was checked here too, the cells being visible
only with the widths right: `pfm.grid_tables` ASTs pass, including
the cases with a multi-paragraph cell and a list in a cell.

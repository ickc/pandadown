# compact-tables: notes

Command: `printf -- '...' | pandoc -f markdown-latex_macros -t native`, the
cells. The contract's three examples re-run: the same. Further:

- a cell holding a fenced code block, `+---+---+⏎| a | ```  |⏎|   | x    |⏎|   | ```  |⏎+---+---+`:
  `Para a`, `CodeBlock x` (a block of another kind: nothing changes);
- a cell holding `# h`: `Para a`, `Header`;
- an empty cell beside `a`: `Plain a`.

So: every cell of every part (head, each body's head and body rows,
foot) empty or one `Para`/`Plain`, then every `Para` becomes `Plain`;
else nothing. Checked through `pfm.grid_tables` (all ASTs pass once
grid-widths was written; its cases have multi-paragraph cells, lists and
code in cells) and `scripts/parse-diff -b pandadown:pfm-table_width_attributes`
on the cases above: the same.

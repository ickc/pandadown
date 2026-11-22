# pipe-tables: notes

Cells: `pipe-tables-cells.py FORMAT ROWS-FILE` (beside these notes) puts
each row of the file under `| h1 | h2 | h3 |⏎|---|---|---|` and prints
the cells pandoc reads (`-f markdown-latex_macros`, `-f gfm`); the rows
tried are `pipe-tables-rows.txt`. Findings:

Both readings: `|` separates; a `|` first (after the indentation) only
bounds; after the last `|` a non-blank text is a cell (`| a | b |   `:
two); `|| a |` gives `'', a`; `a | b`, `| a`, `a |` are rows; `abc` is
none.

CommonMark (gfm, commonmark_x): a `|` right after a backslash does not
separate, whatever is before the backslash (`a\\|b` is one cell
`a|b`); the cell's `\|` becomes `|`, in a code span too (`` `a\|b` `` is
`Code "a|b"`); code spans, math and HTML hold nothing (`` `a|b` `` splits).
`|` alone and `|  ` are no row (a paragraph); `| |` and `||` are rows of
one empty cell.

Markdown:
- escapes are read in order: `a\\|b` (two backslashes) splits after
  them; `a\|b` is one cell; `\` before any ASCII punctuation keeps both
  in the cell as written (`` `a\|b` `` is `Code "a\\|b"`, `$a\|b$` is
  `Math "a\\|b"`): the inline parser reads the escape later.
- a backtick run opens a code span when a later run of the same length
  closes it (`` ``a|b` `` splits: the run of two is text whole, a decided
  deviation, pandoc lets its second backtick open; `` ``a``b|c`` ``
  splits after `b`; `` \``a|b` `` is one cell, the escape leaving a run of
  one; `` `a|b\` `` one cell: no escape in code).
- `$`: `$$...$$` to the next unescaped `$$` (`$$ a|b$$` is one cell);
  without one, the first `$` is text (`$$a|b$` is one cell: `$` then
  `$a|b$`). `$...$`: not before a space (`$ a|b$` splits), closed by the
  next unescaped `$` only, which must have no space before it and no
  digit after it (`$a|b $`, `$a|b$1`, `$a| $b$` split; `$a\$|b$`,
  `$a|b$$`, `$1|2$`, `$a|$b$` hold).
- HTML: an open tag (`<a b='|'>`, `<a b=x|y>`), a closing tag
  (`</a|b>` is none: splits), a comment (`<!-- | -->`), a processing
  instruction (`<?x|y?>`) are whole; CDATA, declarations (`<!x|y>`) and
  autolinks (`<http://a|b>`) are not; an unclosed comment holds nothing.
- `[x|y](u)` splits (links are not read whole).
- `|` alone is a row (one empty cell); `|⏎|---|` is a one-column table.

Widths: the contract's eight cases (and a 3-column table with a code
span holding `|`, and a row with an extra cell) give the same
`ColWidth`s through `scripts/parse-diff -t json -b
pandadown:pfm-table_width_attributes`; a 2-column table whose row takes
39 columns gives relative widths at `--columns` 30 to 41 and default at
42 and 80, in both (39 + 2 + 1 = 42 is not more than 42).

Linearity: one pass over the row; a code span's end is a binary search
among the later runs of its length (runs found once per row), a `$`'s
by tables of the next unescaped `$` and `$$` (built once per row, right
to left; whether a `$` is escaped is the parity of the backslashes
before it), and a failed comment or PI search is remembered.

`scripts/parse-diff` on every row of `pipe-tables-rows.txt` in pfm, gfm
and commonmark_x: the same, but `` ``a|b` `` (the deviation) and
`$$ a|b$$` (pandoc's display math drops the leading space: the math
text's reading, backslash-math's site, then a stub).

## Pipe tables (extension)

`pipe_tables` (on in pfm) reads tables with `|` between cells, as
commonmark_x does (`../ext/pipe_tables.md`): the cells are split at every
`|` not escaped before anything in them is read, and the columns have
the default width. (pandoc's markdown gives relative widths to a table
wider than 72 columns, keeps a `|` in code, math or an HTML tag in its
cell, and reads a header of empty cells as none; pfm reads commonmark_x's,
an AST convention: DESIGN.md, "The AST conventions".) pfm's
table_width_attributes (on, `table_width_attributes.md`) gives widths
from a caption's attributes; these examples are read without it. The
expected outputs are `pandoc -f commonmark_x`'s.

<!-- format: pfm-table_width_attributes -->

```````````````````````````````` example checked
| a | b |
|---|:--|
| x | y |
.
<table>
<thead>
<tr>
<th>a</th>
<th style="text-align: left;">b</th>
</tr>
</thead>
<tbody>
<tr>
<td>x</td>
<td style="text-align: left;">y</td>
</tr>
</tbody>
</table>
````````````````````````````````

A row wider than the line has no widths of its own:

```````````````````````````````` example checked
| a | b |
|---|:-----|
| a long cell, longer than the line, which is seventy-two columns wide | y |
.
<table>
<thead>
<tr>
<th>a</th>
<th style="text-align: left;">b</th>
</tr>
</thead>
<tbody>
<tr>
<td>a long cell, longer than the line, which is seventy-two columns wide</td>
<td style="text-align: left;">y</td>
</tr>
</tbody>
</table>
````````````````````````````````

A `|` in a code span or in `$` math ends a cell, as any `|` not escaped;
here the rows have more cells than the divider line, so there is no
table. A header of empty cells is a header:

```````````````````````````````` example checked
| $a|b$ | `c|d` | e |
|---|---|---|
| z | 2 | 3 |

|     |        |
| --- | ------ |
| a | b |
.
<p>| <span class="math inline">\(a|b\)</span> | <code>c|d</code> | e |
|—|—|—|
| z | 2 | 3 |</p>
<table>
<tbody>
<tr>
<td>a</td>
<td>b</td>
</tr>
</tbody>
</table>
````````````````````````````````

A `\|` is a `|` in the cell's text, in a code span too:

```````````````````````````````` example checked
| a | b |
|---|---|
| `\|` | `x\|y` |
.
<table>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td><code>|</code></td>
<td><code>x|y</code></td>
</tr>
</tbody>
</table>
````````````````````````````````

A backslash takes the punctuation after it, so an escaped `$` opens
nothing, and the pipe after it ends the cell:

```````````````````````````````` example checked
| a | b |
|---|---|
| \$a | b$ |
.
<table>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>$a</td>
<td>b$</td>
</tr>
</tbody>
</table>
````````````````````````````````

A run of backticks opens a code span or is text, whole, in its cell:

```````````````````````````````` example checked
| a | b |
|---|---|
| ``x | y` |
.
<table>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>``x</td>
<td>y`</td>
</tr>
</tbody>
</table>
````````````````````````````````

```````````````````````````````` example checked
| a | b |
|---|---|
| `x|y` | $p|q$ |
| <span title="|">c</span> | \| d |
.
<table>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>`x</td>
<td>y`</td>
</tr>
<tr>
<td>&lt;span title=“</td>
<td>“&gt;c</span></td>
</tr>
</tbody>
</table>
````````````````````````````````

```````````````````````````````` example checked
| a | b |
|--|----|
| `code | with a pipe` that is long enough to make the row wider than 72 | x |
.
<table>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>`code</td>
<td>with a pipe` that is long enough to make the row wider than 72</td>
</tr>
</tbody>
</table>
````````````````````````````````

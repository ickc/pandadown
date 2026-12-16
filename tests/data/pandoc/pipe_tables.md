## Pipe tables (extension)

`pipe_tables` (on in pfm) reads tables with `|` between cells, as
commonmark_x does. Where markdown reads them differently, pfm follows
markdown: when a row is wider than 72 columns (pandoc's `--columns`, with
a column for each `|`), the columns get relative widths, each divider's
length (dashes and colons) over all of them. That is without
table_width_attributes, which pfm has on (see `table_width_attributes.md`):
these examples are read as `pfm-table_width_attributes`. The expected
outputs are `pandoc -f markdown-latex_macros`'s.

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

```````````````````````````````` example checked
| a | b |
|---|:-----|
| a long cell, longer than the line, which is seventy-two columns wide | y |
.
<table>
<colgroup>
<col style="width: 33%" />
<col style="width: 66%" />
</colgroup>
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

Wide characters count two columns:

```````````````````````````````` example checked
| 中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中 | b |
|--|--|
| x | y |
.
<table>
<colgroup>
<col style="width: 50%" />
<col style="width: 50%" />
</colgroup>
<thead>
<tr>
<th>中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>x</td>
<td>y</td>
</tr>
</tbody>
</table>
````````````````````````````````

A `|` in a code span, in `$` math or in an HTML tag does not end a cell,
and a header of empty cells is none, as in markdown:

```````````````````````````````` example checked
| $a|b$ | `c|d` | e |
|---|---|---|
| <span title="x|y">z</span> | 2 | 3 |

|     |        |
| --- | ------ |
| a | b |
.
<table>
<thead>
<tr>
<th><span class="math inline">\(a|b\)</span></th>
<th><code>c|d</code></th>
<th>e</th>
</tr>
</thead>
<tbody>
<tr>
<td><span title="x|y">z</span></td>
<td>2</td>
<td>3</td>
</tr>
</tbody>
</table>
<table>
<tbody>
<tr>
<td>a</td>
<td>b</td>
</tr>
</tbody>
</table>
````````````````````````````````

So a `\|` in a code span is the code's, backslash and all, as in
markdown (commonmark_x's pipe tables take the backslash out of the
cell's text before reading it, code too):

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
<td><code>\|</code></td>
<td><code>x\|y</code></td>
</tr>
</tbody>
</table>
````````````````````````````````

A backslash takes the punctuation after it, so an escaped `$` or backtick
opens nothing, and the pipe after it ends the cell:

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

A run of backticks opens a code span or is text, whole, as CommonMark's
code spans (`../spec.txt`); in pandoc's markdown the later backticks of a
run that opens nothing may open a shorter span, which would hold the
pipe here: a deviation.

```````````````````````````````` example deviation 36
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
.
| a | b |
|---|---|
| \`\`x | y\` |
````````````````````````````````

### Cells and widths

A code span, `$` math or an HTML tag holds a `|`. A table whose widest
row is wider than the line length (72 columns) has relative widths, from
the divider line's dashes; East Asian wide characters count two columns.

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
<td><code>x|y</code></td>
<td><span class="math inline">\(p|q\)</span></td>
</tr>
<tr>
<td><span title="|">c</span></td>
<td>| d</td>
</tr>
</tbody>
</table>
````````````````````````````````

```````````````````````````````` example checked
| a | b |
|:-|-:|
| 1234567890123456789012345678901234 | 1234567890123456789012345678901 |
.
<table>
<thead>
<tr>
<th style="text-align: left;">a</th>
<th style="text-align: right;">b</th>
</tr>
</thead>
<tbody>
<tr>
<td style="text-align: left;">1234567890123456789012345678901234</td>
<td style="text-align: right;">1234567890123456789012345678901</td>
</tr>
</tbody>
</table>
````````````````````````````````

```````````````````````````````` example checked
| a | b |
|:-|-:|
| 1234567890123456789012345678901234 | 12345678901234567890123456789012 |
.
<table>
<colgroup>
<col style="width: 50%" />
<col style="width: 50%" />
</colgroup>
<thead>
<tr>
<th style="text-align: left;">a</th>
<th style="text-align: right;">b</th>
</tr>
</thead>
<tbody>
<tr>
<td style="text-align: left;">1234567890123456789012345678901234</td>
<td style="text-align: right;">12345678901234567890123456789012</td>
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
<colgroup>
<col style="width: 33%" />
<col style="width: 66%" />
</colgroup>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td><code>code | with a pipe</code> that is long enough to make the row wider than 72</td>
<td>x</td>
</tr>
</tbody>
</table>
````````````````````````````````

```````````````````````````````` example checked
| 中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文 | b |
|---|---|
.
<table>
<colgroup>
<col style="width: 50%" />
<col style="width: 50%" />
</colgroup>
<thead>
<tr>
<th>中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文中文</th>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
````````````````````````````````

## Table captions (extension)

With `table_captions` (on in pfm), a paragraph that begins with `:`
(not followed by punctuation) or `Table:` is the caption of the table
right before or after it, blank lines between or not. pandoc reads left
to right: a caption after a table is that table's, unless the table has
one before it. With `table_attributes` (on), attributes at the end of the
caption are the table's. The expected outputs are `pandoc -f
markdown-latex_macros`'s.

```````````````````````````````` example checked
| a | b |
|---|---|
| 1 | 2 |

: The *caption* {#tbl-x .c k=v}
.
<table id="tbl-x" class="c" data-k="v">
<caption>The <em>caption</em></caption>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>1</td>
<td>2</td>
</tr>
</tbody>
</table>
````````````````````````````````

```````````````````````````````` example
Table: Before the table

| a |
|---|
| 1 |
: not this one
.
<table>
<caption>Before the table</caption>
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
<tr>
<td>1</td>
</tr>
</tbody>
</table>
<p>: not this one</p>
````````````````````````````````

```````````````````````````````` example
| a |
|---|

: one

| b |
|---|

: two
.
<table>
<caption>one</caption>
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<table>
<caption>two</caption>
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
````````````````````````````````

A `:` followed by punctuation does not begin a caption:

```````````````````````````````` example
| a |
|---|

:: not a caption
.
<table>
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<p>:: not a caption</p>
````````````````````````````````

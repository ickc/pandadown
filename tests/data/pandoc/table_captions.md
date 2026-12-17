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

The caption's marker is `:` or `Table:` (also `table:`) and then a space or none for `Table:`; the paragraph is read as inlines, and may take several lines; a caption may follow the table at once, with no blank line, or after one:

```````````````````````````````` example checked
| a |
|---|
| 1 |
Table: first *caption*
over two lines

| b |
|---|

table:second {#t2}
.
<table>
<caption>first <em>caption</em>
over two lines</caption>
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
<table id="t2">
<caption>second</caption>
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
````````````````````````````````

A caption may come before the table, after a blank line:

```````````````````````````````` example
: before

| a |
|---|
| 1 |
.
<table>
<caption>before</caption>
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
````````````````````````````````

After a paragraph and a blank line, a caption before a table is the
table's, not a definition of the paragraph: pandoc's markdown reads a
definition list of one term with one definition, after a blank line,
that is one paragraph right before a table so:

```````````````````````````````` example
Some text.

: before

| a |
|---|
| 1 |
.
<p>Some text.</p>
<table>
<caption>before</caption>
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
````````````````````````````````

With no blank line before the `:`, or a second definition, or a definition
of more blocks, it is a definition list, and the table has no caption:

```````````````````````````````` example
Some text.
: a definition

| a |
|---|

Some text.

: one

: two

| b |
|---|
.
<dl>
<dt>Some text.</dt>
<dd>
a definition
</dd>
</dl>
<table>
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<dl>
<dt>Some text.</dt>
<dd>
<p>one</p>
</dd>
<dd>
<p>two</p>
</dd>
</dl>
<table>
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
````````````````````````````````

The marker may be indented one to three spaces, before or after the table:

```````````````````````````````` example
 : before

| a |
|---|

| b |
|---|

   : after
.
<table>
<caption>before</caption>
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<table>
<caption>after</caption>
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
````````````````````````````````

A marker alone makes no caption, and a marker indented four spaces is code:

```````````````````````````````` example
| a |
|---|

:

| b |
|---|

    : code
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
<table>
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<pre><code>: code</code></pre>
````````````````````````````````

A marker alone with text on the next line is a caption of that text:

```````````````````````````````` example
| a |
|---|

:
after
more

| b |
|---|
.
<table>
<caption>after
more</caption>
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<table>
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
````````````````````````````````

```````````````````````````````` example
:
before

| a |
|---|
.
<table>
<caption>before</caption>
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
````````````````````````````````

Attributes at the end of a line end the caption there, its first line
too (`table_attributes`): the lines after are a paragraph after the
table, and such a caption before a table is no caption (a paragraph):

```````````````````````````````` example checked
| a |
|---|

: {#t}
text

| b |
|---|

: cap {#u}
more
.
<table id="t">
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<p>text</p>
<table id="u">
<caption>cap</caption>
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<p>more</p>
````````````````````````````````

A caption may be in a block quote or a list item with its table:

```````````````````````````````` example checked
> | a |
> |---|
> | 1 |
>
> : in a quote

- | b |
  |---|

  : in an item
.
<blockquote>
<table>
<caption>in a quote</caption>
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
</blockquote>
<ul>
<li><table>
<caption>in an item</caption>
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table></li>
</ul>
````````````````````````````````

Last in an item, right before the next item, too (pandoc's markdown
reads a paragraph there, unless the caption ends in attributes:
DEVIATIONS.md, 66):

```````````````````````````````` example deviation 66
- | b |
  |---|

  : cap
- ```
  c
  ```
.
<ul>
<li><table>
<caption>cap</caption>
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table></li>
<li><pre><code>c</code></pre></li>
</ul>
.
- | b |
  |---|

  : cap {}
- ```
  c
  ```
````````````````````````````````

Off (`-table_captions`), the paragraph is text, or a definition list's (commonmark_x):

```````````````````````````````` example checked oracle=commonmark_x format=pfm-table_captions
| a |
|---|
| 1 |

Table: not a caption
.
<table>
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
<p>Table: not a caption</p>
````````````````````````````````

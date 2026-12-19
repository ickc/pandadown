## Escaped spaces (extension)

With `escaped_spaces` (pfm's own, on: Kolen, 2026-12-19), a backslash
before a space is a no-break space, as pandoc's markdown reads it (there
by all_symbols_escapable) and as djot does: `i.e.\ the`, `5\ kg`,
`p.\ 33`. CommonMark reads a backslash and a space, and nobody who
types `\ ` means that. Only the space is escaped: CommonMark's other
escapes stay as they are (all_symbols_escapable, off, escapes the rest
of markdown's). A backslash and a space is typed `\\ `, an escaped
backslash. The expected outputs are `pandoc -f markdown`'s, but where an
example names commonmark_x.

```````````````````````````````` example checked
i.e.\ the and 5\ kg, a\ \ \ b, \\ and \\\ 
.
<p>i.e. the and 5 kg, a   b, \ and \ </p>
````````````````````````````````

An escaped space is text wherever text is: first in a paragraph, in
emphasis, in a link's text, in a heading (whose identifier has a hyphen
for it), in a superscript, in a citation's suffix, after raw TeX:

```````````````````````````````` example checked
\ a and *b\ c* and [d\ e](/u) and ^f\ g^ [@k, p.\ 33] \x\ y

# h\ i
.
<p> a and <em>b c</em> and <a href="/u">d e</a> and <sup>f g</sup> <span class="citation" data-cites="k">[@k, p.\ 33]</span>  y</p>
<h1 id="h-i">h i</h1>
````````````````````````````````

Before a line ending, it is a no-break space and the line ending is a
soft break (or a hard one, with two more spaces); at the end of a
paragraph or a heading it stays, though the spaces at a block's end go:
it is text, not the spaces trimmed there (pandoc's markdown reads it so;
djot makes a backslash of it at a block's end):

```````````````````````````````` example checked
a\ 
b\   
c

d\ 

# e\ 
.
<p>a 
b <br />
c</p>
<p>d </p>
<h1 id="e">e </h1>
````````````````````````````````

A tab is expanded to spaces before the text is read (`--tab-stop`, as
the `pandoc` command does), so a backslash before a tab escapes the
first of its spaces:

```````````````````````````````` example checked
a\	b
.
<p>a  b</p>
````````````````````````````````

In a pipe table's cell, an escaped space at the cell's end goes with the
cell's spaces (the cell is trimmed before its text is read), as pandoc's
markdown reads it; elsewhere in a cell it is a no-break space:

```````````````````````````````` example checked
| a\ b | c\ |
|---|---|
| \ d | e |
.
<table>
<thead>
<tr>
<th>a b</th>
<th>c\</th>
</tr>
</thead>
<tbody>
<tr>
<td> d</td>
<td>e</td>
</tr>
</tbody>
</table>
````````````````````````````````

Nothing is escaped in a code span or in math, as before:

```````````````````````````````` example
`a\ b` and $c\ d$
.
<p><code>a\ b</code> and <span class="math inline">\(c\ d\)</span></p>
````````````````````````````````

Text only: a link's destination and title, and an attribute's value,
read `\ ` as CommonMark does, a backslash and a space (pandoc's markdown
reads a space there, which is no use in either). So does pfm with the
extension off:

```````````````````````````````` example oracle=commonmark_x
[a](<b\ c> "d\ e") and [f]{title="g\ h"}
.
<p><a href="b\ c" title="d\ e">a</a> and <span title="g\ h">f</span></p>
````````````````````````````````

```````````````````````````````` example oracle=commonmark_x format=pfm-escaped_spaces
i.e.\ the and 5\ kg
.
<p>i.e.\ the and 5\ kg</p>
````````````````````````````````

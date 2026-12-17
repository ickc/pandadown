## abbreviations

With `abbreviations` (off in pfm), PHP Markdown Extra's abbreviation definitions (`*[HTML]: Hyper Text`) are read and dropped, as pandoc does: no output format uses them, and the abbreviation's text is not marked anywhere. Off, a definition is text, with the `*` an emphasis opener that closes nothing. Since 2026-12-16 (pfm on commonmark_x's base) this is all the extension does: smart no longer reads an abbreviation list.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

A definition is a line that begins with `*[`, a label, `]:` and the text, up to the line's end. The text may be empty, and a space after the colon is not needed. The label's text is not read as Markdown, and nothing of the definition is left in the document:

```````````````````````````````` example
*[HTML]: Hyper Text

text HTML

*[a]: b
c
.
<p>text HTML</p>
<p>c</p>
````````````````````````````````

The text of a definition is not read as Markdown, and an empty label or text is still a definition:

```````````````````````````````` example checked
*[a b]: *c* `d`

*[]: x

*[e]:

*[f]:g

*[h]:	i

text
.
<p>text</p>
````````````````````````````````

A definition is a line at the start of a paragraph: the lines after it are a paragraph, and several definitions in a row are all dropped:

```````````````````````````````` example checked
*[a]: b
*[c]: d
text
more text
.
<p>text
more text</p>
````````````````````````````````

A definition line later in a paragraph is text, as is one that follows other text on its line:

```````````````````````````````` example
text
*[a]: b

a *[b]: c
.
<p>text
*[a]: b</p>
<p>a *[b]: c</p>
````````````````````````````````

A definition may be the first line of a paragraph in a block quote or a list item, which then holds no paragraph for it:

```````````````````````````````` example
> *[a]: b
> text

- *[c]: d
- e
.
<blockquote>
<p>text</p>
</blockquote>
<ul>
<li></li>
<li>e</li>
</ul>
````````````````````````````````

The label's brackets balance (an escaped one does not count), and the label may go over lines; a definition's `*` is not indented, even by one space (the line is then text, and so are the lines after it):

```````````````````````````````` example checked
*[a[b]c]: d

*[a\]]: e

*[f
g]: h

*[i]: j
 *[k]: l
m

 *[n]: o
.
<p>*[k]: l
m</p>
<p>*[n]: o</p>
````````````````````````````````

A definition after a blank line in a list item is a block of its own, as a link reference definition is, so the list is loose (pandoc's markdown keeps it tight; DEVIATIONS.md, 55):

```````````````````````````````` example deviation 55
- x
- y

  *[a]: b
.
<ul>
<li><p>x</p></li>
<li><p>y</p></li>
</ul>
.
- x

- y
````````````````````````````````

What is not a definition stays text: an escaped `*`, a missing `]:`, a `*` that closes (emphasis), two `*`, and a line indented four spaces (code):

```````````````````````````````` example
\*[a]: b

*[a] b

*[a]*: b

**[a]: b

    *[a]: b
.
<p>*[a]: b</p>
<p>*[a] b</p>
<p><em>[a]</em>: b</p>
<p>**[a]: b</p>
<pre><code>*[a]: b</code></pre>
````````````````````````````````

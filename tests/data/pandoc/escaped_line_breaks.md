## Escaped line breaks (extension)

A backslash at the end of a line is a hard line break, in CommonMark
already. With `escaped_line_breaks` (on in pfm: Kolen, 2026-12-19), a
backslash at the end of a paragraph, a heading or a table's caption is a
line break too, as pandoc's markdown reads it; CommonMark (and
commonmark_x) reads a backslash there. Its use is pandoc's way of
keeping an image alone in its paragraph from becoming a figure,
`![a](a.png) \`; and nobody who ends a paragraph with a backslash means
a visible one, which is typed `\\`. The expected outputs are `pandoc -f
markdown`'s, but where an example names commonmark_x.

```````````````````````````````` example checked
![a](a.png) \

b\

c\\

d\\\
.
<p><img src="a.png" alt="a" /><br />
</p>
<p>b<br />
</p>
<p>c\</p>
<p>d\<br />
</p>
````````````````````````````````

At the end of a heading (ATX or setext), of a list item's paragraph, a
block quote's, a note's or a div's, and of the document:

```````````````````````````````` example checked
# a\

b\
===

- c\
- d\

> e\

::: f
g\
:::

h[^1]

[^1]: i\

j\
.
<h1 id="a">a<br />
</h1>
<h1 id="b">b<br />
</h1>
<ul>
<li>c<br />
</li>
<li>d<br />
</li>
</ul>
<blockquote>
<p>e<br />
</p>
</blockquote>
<div class="f">
<p>g<br />
</p>
</div>
<p>h<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<p>j<br />
</p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>i<br />
<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

Spaces before the backslash go, as before a hard line break:

```````````````````````````````` example checked
a \
.
<p>a<br />
</p>
````````````````````````````````

A table's caption ends in a break too:

```````````````````````````````` example checked
| a |
|---|

: b\
.
<table>
<caption>b<br />
</caption>
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
````````````````````````````````

Not at the end of a line block's line, a definition's term or a metadata
value of one line, where pandoc's markdown reads a backslash too (a
value over lines is blocks, and its paragraph's backslash a break):

```````````````````````````````` example checked
---
title: a\
abstract: |
  b\
---

| c\
| d

e\
:   f
.
<div class="line-block">c\<br />
d</div>
<dl>
<dt>e\</dt>
<dd>
f
</dd>
</dl>
````````````````````````````````

Off, a backslash at a block's end is a backslash, as commonmark_x reads
it:

```````````````````````````````` example oracle=commonmark_x format=pfm-escaped_line_breaks
# a\

b\

c\
d
.
<h1 id="a">a\</h1>
<p>b\</p>
<p>c<br />
d</p>
````````````````````````````````

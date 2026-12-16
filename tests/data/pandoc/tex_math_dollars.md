## TeX math with dollars (extension)

`tex_math_dollars` (on in pfm) reads `$...$` as inline math and
`$$...$$` as display math, as commonmark_x does: the math is an inline
of its paragraph, so blocks are read first and a line in it that starts
a block starts it (a line `=` makes a heading of the lines above). Its
text is as written, not trimmed. (pandoc's markdown reads the math
first, wherever its `$$` is, keeps it from blocks, and trims its text;
pfm reads commonmark_x's: DESIGN.md, "The AST conventions".) The
expected outputs are `pandoc -f commonmark_x`'s.

```````````````````````````````` example checked
text

$$
x + y
=
- 1
# 2
> 3
$$
.
<p>text</p>
<h1 id="x-y">$$
x + y</h1>
<ul>
<li>1</li>
</ul>
<h1 id="section">2</h1>
<blockquote>
<p>3
$$</p>
</blockquote>
````````````````````````````````

```````````````````````````````` example checked
a
$$
  x &= y \\
    &= z
$$
.
<p>a
<span class="math display">\[
x &amp;= y \\
&amp;= z
\]</span></p>
````````````````````````````````

A blank line ends the paragraph, and the math with it:

```````````````````````````````` example checked
$$
x

y
$$
.
<p>$$
x</p>
<p>y
$$</p>
````````````````````````````````

A `$$` that does not begin its line is read the same:

```````````````````````````````` example checked
Hence $$
x
=
y$$
.
<h1 id="hence-x">Hence $$
x</h1>
<p>y$$</p>
````````````````````````````````

`$` math's text keeps its spaces, but may not begin with one (as
commonmark-hs's math extension says):

```````````````````````````````` example checked
$ a$ and $a $ and $$ b $$
.
<p>$ a$ and $a $ and <span class="math display">\[ b \]</span></p>
````````````````````````````````

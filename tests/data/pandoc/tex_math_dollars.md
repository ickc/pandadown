## TeX math with dollars (extension)

`tex_math_dollars` (on in pfm) reads `$...$` as inline math and
`$$...$$` as display math, as commonmark_x does. A line that begins
with `$$` and leaves it open is a fence, as for code: until the line that
closes it, nothing starts a block there (CommonMark reads blocks first,
so a line `=` would make a heading of the math above it; pandoc's
markdown reads the math first, wherever its `$$` is). As in pandoc's
markdown, its lines keep their indentation, and its text is trimmed of
spaces and line endings at both ends (as pandoc 3.12.1 trims math). The expected outputs are `pandoc -f
markdown-latex_macros`'s.

```````````````````````````````` example checked
text

$$
\begin{pmatrix}x\\y\end{pmatrix}
=
- 1
# 2
> 3
$$
.
<p>text</p>
<p><span class="math display">\[\begin{pmatrix}x\\y\end{pmatrix}
=
- 1
# 2
&gt; 3\]</span></p>
````````````````````````````````

```````````````````````````````` example checked
a
$$
  x &= y \\
    &= z
$$
.
<p>a
<span class="math display">\[x &amp;= y \\
    &amp;= z\]</span></p>
````````````````````````````````

A blank line still ends the paragraph:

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

A `$$` that does not begin its line opens no fence, so blocks start in
the math as in any paragraph; pandoc's markdown reads display math
there: a deviation.

```````````````````````````````` example deviation native 43
Hence $$
x
=
y$$
.
<h1 id="hence-x">Hence $$
x</h1>
<p>y$$</p>
.
[ Header
    1
    ( "hence-x" , [] , [] )
    [ Str "Hence" , Space , Str "$$" , SoftBreak , Str "x" ]
, Para [ Str "y$$" ]
]
````````````````````````````````

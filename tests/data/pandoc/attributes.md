## Attributes (extension)

`attributes` (on in pfm) is commonmark_x's (`../ext/attributes.md`):
attributes in CommonMark's attributes syntax after any inline, a span
around one that has none of its own (`wrapper="1"`), and on a line of
their own before a block, a div around one that has none. pandoc's
markdown reads them only where its four extensions put them
(header_attributes, fenced_code_attributes, inline_code_attributes,
link_attributes), which give pfm that narrow reading with `attributes`
off. This spec says how they meet pfm's syntax that commonmark_x lacks,
by the reading rule (DESIGN.md, "Which reading wins"): each of pfm's
inlines and blocks takes them as commonmark_x's take them, and a table's
caption keeps its own.

The expected outputs are `pandoc -f commonmark_x`'s where commonmark_x
has the syntax; elsewhere no pandoc reader has both, so an example's third
section is input that pandoc's markdown reads as pfm reads the first
(`example deviation attributes`, as DEVIATIONS.md says of syntax with no
pandoc reading).

### Inlines

After a citation, a span around it (a citation in a bracketed span is
the span's text):

```````````````````````````````` example deviation attributes oracle=markdown
[@a]{.c} and @a{.d}
.
<p><span class="c"><span class="citation" data-cites="a">@a</span></span> and <span class="d" data-wrapper="1"><span class="citation" data-cites="a">@a</span></span></p>
.
[@a]{.c} and [@a]{.d wrapper="1"}
````````````````````````````````

After raw TeX, a span around it, once the command has taken its
arguments (a `{...}` right after the command is its argument):

```````````````````````````````` example deviation attributes oracle=markdown
\textbf{a}{.c} and \foo{.c}
.
<p><span class="c" data-wrapper="1"></span> and </p>
.
[\textbf{a}]{.c wrapper="1"} and \foo{.c}
````````````````````````````````

After a `<span>` (native_spans), the span's own attributes, as after a
bracketed span:

```````````````````````````````` example deviation attributes oracle=markdown
<span>a</span>{.c} and <span class="x">b</span>{#i}
.
<p><span class="c">a</span> and <span id="i" class="x">b</span></p>
.
<span class="c">a</span> and <span id="i" class="x">b</span>
````````````````````````````````

After math, a raw inline, a note's reference, emphasis or subscript, as
in commonmark_x; groups follow each other:

```````````````````````````````` example checked
$x${.c} and `y`{=html}{#r} and a[^1]{.n} and *e*{.c}{#i} and H~2~{.s}O

[^1]: note
.
<p><span class="c" data-wrapper="1"><span class="math inline">\(x\)</span></span> and <span id="r" data-wrapper="1">y</span> and a<span class="n" data-wrapper="1"><a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></span> and <span id="i" class="c" data-wrapper="1"><em>e</em></span> and H<span class="s" data-wrapper="1"><sub>2</sub></span>O</p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>note<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

`^[...]{...}` is no inline note but a bracketed span after a `^`, as in
pandoc's markdown (a bracketed span is read before an inline note):

```````````````````````````````` example checked oracle=markdown
b^[c]{.d}
.
<p>b^<span class="d">c</span></p>
````````````````````````````````

In a title block, the title's inlines take them as any:

```````````````````````````````` example deviation attributes oracle=markdown
% A title{.c}
% Author

text
.
<p>text</p>
.
% A [title]{.c wrapper="1"}
% Author

text
````````````````````````````````

### Blocks

A line of attributes before a block of pfm's own (a line block, a raw
TeX block) makes a div around it, as before a block quote in
commonmark_x:

```````````````````````````````` example deviation attributes oracle=markdown
{.c}
| a line
| block

{#e}
\begin{center}
a
\end{center}
.
<div class="line-block" class="c">a line<br />
block</div>
.
::: {.c wrapper="1"}
| a line
| block
:::

::: {#e wrapper="1"}
\begin{center}
a
\end{center}
:::
````````````````````````````````

Before a grid table, they are the table's, as before a pipe table in
commonmark_x:

```````````````````````````````` example deviation native attributes
{.c}
+---+
| a |
+---+
.
<table class="c">
<tbody>
<tr>
<td>a</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [ "c" ] , [] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidthDefault ) ]
    (TableHead ( "" , [] , [] ) [])
    [ TableBody
        ( "" , [] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "a" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

```````````````````````````````` example checked
{.c}
| a |
|---|
| 1 |
.
<table class="c">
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

Attributes at an item's or a definition's end, with no block after them
there, go on to the next block, the next item's first too, as
commonmark_x reads them:

```````````````````````````````` example checked oracle=commonmark_x
- {.x}
- # a

b
: {.y}
: c
.
<ul>
<li></li>
<li><h1 id="a" class="x">a</h1></li>
</ul>
<dl>
<dt>b</dt>
<dd>

</dd>
<dd>
c
</dd>
</dl>
````````````````````````````````

### Tables' captions

A caption's attributes are the table's (table_attributes), at the end of
its text, on a line of their own after it (lazy too: no attribute line
for the next block), or on its first line alone (no attribute line for a
block in the caption):

```````````````````````````````` example checked oracle=markdown
| a |
|---|
| 1 |

: caption {#t .c}

| b |
|---|
| 2 |

: {#u}

| c |
|---|
| 3 |

: a caption
over lines
{#v}

# Next
.
<table id="t" class="c">
<caption>caption</caption>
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
<table id="u">
<thead>
<tr>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>2</td>
</tr>
</tbody>
</table>
<table id="v">
<caption>a caption
over lines</caption>
<thead>
<tr>
<th>c</th>
</tr>
</thead>
<tbody>
<tr>
<td>3</td>
</tr>
</tbody>
</table>
<h1 id="next">Next</h1>
````````````````````````````````

### Headings

A heading's attributes give its identifier; else it is pandoc's own
(auto_identifiers), here as before an attribute line:

```````````````````````````````` example checked
# A b {.c}

{#x}
# C

{.d}
# E f
.
<h1 class="c" id="a-b">A b</h1>
<h1 id="x">C</h1>
<h1 class="d" id="e-f">E f</h1>
````````````````````````````````

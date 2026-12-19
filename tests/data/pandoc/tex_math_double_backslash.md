## tex_math_double_backslash

`tex_math_double_backslash` (off in pfm) reads `\(...\)` as inline math and `\[...\]` as display math.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
a \\(x\\) b \\[y\\] c \(z\)
.
<p>a <span class="math inline">\(x\)</span> b <span class="math display">\[y\]</span> c (z)</p>
````````````````````````````````

The closer right after the opener is no math; one space between them is.

```````````````````````````````` example
a \\(\\) b \\[\\] c \\( \\) d
.
<p>a \(\) b \[\] c <span class="math inline">\(\)</span> d</p>
````````````````````````````````

It reads as `tex_math_single_backslash.md` does, with a backslash more: the opener `\\(` or `\\[` and the closer `\\)` or `\\]`. Inline math's text is trimmed and display math's kept as written, as there; either may span lines, and is read inside emphasis, links, list items and block quotes. What the math holds is kept as written, double backslashes too:

```````````````````````````````` example deviation native 71
\\( x \\) and \\[  y  \\] and a\\(b\\)c and \\(\\alpha\\)

a \\(x
y\\) b

\\[
z
\\]

*\\(x\\)* and [\\(x\\)](/u)

- \\(x\\)

> \\[y\\]
.
<p><span class="math inline">\(x\)</span> and <span class="math display">\[  y  \]</span> and a<span class="math inline">\(b\)</span>c and <span class="math inline">\(\\alpha\)</span></p>
<p>a <span class="math inline">\(x
y\)</span> b</p>
<p><span class="math display">\[
z
\]</span></p>
<p><em><span class="math inline">\(x\)</span></em> and <a href="/u"><span class="math inline">\(x\)</span></a></p>
<ul>
<li><span class="math inline">\(x\)</span></li>
</ul>
<blockquote>
<p><span class="math display">\[y\]</span></p>
</blockquote>
.
[ Para
    [ Math InlineMath "x"
    , Space
    , Str "and"
    , Space
    , Math DisplayMath "  y  "
    , Space
    , Str "and"
    , Space
    , Str "a"
    , Math InlineMath "b"
    , Str "c"
    , Space
    , Str "and"
    , Space
    , Math InlineMath "\\\\alpha"
    ]
, Para
    [ Str "a"
    , Space
    , Math InlineMath "x\ny"
    , Space
    , Str "b"
    ]
, Para [ Math DisplayMath "\nz\n" ]
, Para
    [ Emph [ Math InlineMath "x" ]
    , Space
    , Str "and"
    , Space
    , Link
        ( "" , [] , [] ) [ Math InlineMath "x" ] ( "/u" , "" )
    ]
, BulletList [ [ Plain [ Math InlineMath "x" ] ] ]
, BlockQuote [ Para [ Math DisplayMath "y" ] ]
]
````````````````````````````````

Braces and a `%` comment hide a closer, as in the single-backslash form, and a doubled backslash before the closer is part of the math:

```````````````````````````````` example deviation native 71
\\(a { \\) } \\) b and \\(a % \\)
c\\) and \\(a \\\\) b\\)
.
<p><span class="math inline">\(a { \\) }\)</span> b and <span class="math inline">\(a % \\)
c\)</span> and <span class="math inline">\(a \\\)</span> b\)</p>
.
[ Para
    [ Math InlineMath "a { \\\\) }"
    , Space
    , Str "b"
    , Space
    , Str "and"
    , Space
    , Math InlineMath "a % \\\\)\nc"
    , Space
    , Str "and"
    , Space
    , Math InlineMath "a \\\\"
    , Space
    , Str "b\\)"
    ]
]
````````````````````````````````

No closer in the paragraph, no math; a closer of the other form does not close it. Nor is there math in a code span or in `$` math. The single-backslash form is not math here, but the escaped brackets of CommonMark:

```````````````````````````````` example checked
\\(x and \\[y

\\(x\) and \(x\)

`\\(x\\)` and $\\(x\\)$
.
<p>\(x and \[y</p>
<p>\(x) and (x)</p>
<p><code>\\(x\\)</code> and <span class="math inline">\(\\(x\\)\)</span></p>
````````````````````````````````

Off (pfm's default), the first backslash escapes the second and the bracket is text:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
\\(x\\) and \\[y\\]
.
<p>\(x\) and \[y\]</p>
````````````````````````````````

## tex_math_single_backslash

`tex_math_single_backslash` (off in pfm) reads `\(...\)` as inline math and `\[...\]` as display math, as pandoc 3.12.1 does: a backslash takes the next character with it, a `{...}` group (balanced, or no math) and a `%` comment (to the end of its line) may hold the closer, a digit may follow (only `$5` is no math), and the closer right after the opener is no math.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
a \(x\) b \[y\] c \\(z\\) \(a\)5 \(\text{\)}\)
.
<p>a <span class="math inline">\(x\)</span> b <span class="math display">\[y\]</span> c \(z\) <span class="math inline">\(a\)</span>5 <span class="math inline">\(\text{\)}\)</span></p>
````````````````````````````````

```````````````````````````````` example checked
a \(x % \)
y\) b \(c { \) } \) d \(e { \) f \[g \\] h\] i \( j \ \)
.
<p>a <span class="math inline">\(x % \)
y\)</span> b <span class="math inline">\(c { \) }\)</span> d (e { ) f <span class="math display">\[g \\] h\]</span> i <span class="math inline">\(j \ \)</span></p>
````````````````````````````````

The closer right after the opener is no math; one space between them is.

```````````````````````````````` example
a \(\) b \[\] c \( \) d \(\)\) e
.
<p>a () b [] c <span class="math inline">\(\)</span> d ()) e</p>
````````````````````````````````

Inline math's text is the text between without the spaces and line endings at its ends, which `$` math cannot have either; display math's is kept as written, as `$$` math's is (pfm 1.1; pfm 1.0 trimmed it, and pandoc keeps one line ending at each end). Either may span lines, and it is read in emphasis, a link's text, a list item and a block quote, where it is any inline. Math may follow a word, a `$` or another math:

```````````````````````````````` example deviation native 71
\( x \) and \[  y  \] and a\(b\)c and $5 \(a\) and \(x\)\(y\)

a \(x
y\) b

\[
z
\]

*\(x\)* and **\[y\]** and [\(x\)](/u)

- \(x\)

> \[y\]
.
<p><span class="math inline">\(x\)</span> and <span class="math display">\[  y  \]</span> and a<span class="math inline">\(b\)</span>c and $5 <span class="math inline">\(a\)</span> and <span class="math inline">\(x\)</span><span class="math inline">\(y\)</span></p>
<p>a <span class="math inline">\(x
y\)</span> b</p>
<p><span class="math display">\[
z
\]</span></p>
<p><em><span class="math inline">\(x\)</span></em> and <strong><span class="math display">\[y\]</span></strong> and <a href="/u"><span class="math inline">\(x\)</span></a></p>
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
    , Str "$5"
    , Space
    , Math InlineMath "a"
    , Space
    , Str "and"
    , Space
    , Math InlineMath "x"
    , Math InlineMath "y"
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
    , Strong [ Math DisplayMath "y" ]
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

The first `\)` closes the math (or the first `\]`, for a display one), unless the backslash that begins it is itself taken by one before it, or it is in `{...}` or after a `%` comment. So a math cannot hold an inner `\(`, and a `\)` after it is text:

```````````````````````````````` example deviation native 71
\(a\(b\)c\) and \(a\\\) b\) and \(a { \) } \)
.
<p><span class="math inline">\(a\(b\)</span>c) and <span class="math inline">\(a\\\)</span> b) and <span class="math inline">\(a { \) }\)</span></p>
.
[ Para
    [ Math InlineMath "a\\(b"
    , Str "c)"
    , Space
    , Str "and"
    , Space
    , Math InlineMath "a\\\\"
    , Space
    , Str "b)"
    , Space
    , Str "and"
    , Space
    , Math InlineMath "a { \\) }"
    ]
]
````````````````````````````````

No closer in the paragraph, no math: the opener is then a `(` or a `[`, as CommonMark's escape. Neither is math in a code span, in `$` math, or where the backslash is itself escaped:

```````````````````````````````` example checked
\(x and [y

\(a\) \(b

`\(x\)` and $\(x\)$ and \\(x\\)
.
<p>(x and [y</p>
<p><span class="math inline">\(a\)</span> (b</p>
<p><code>\(x\)</code> and <span class="math inline">\(\(x\)\)</span> and \(x\)</p>
````````````````````````````````

Off (pfm's default), the backslash escapes the bracket:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
\(x\) and \[y\]
.
<p>(x) and [y]</p>
````````````````````````````````

## Raw TeX (extension)

The `raw_tex` extension (on in pfm) keeps LaTeX commands and environments
as raw TeX: `RawInline (Format "tex")` in text, `RawBlock (Format "tex")`
on lines of their own. pandoc's LaTeX writer passes them on; its HTML
writer, with MathJax, shows a math environment (`align`, `equation`...)
as display math and `\ref` and `\eqref` as inline math, and drops the
rest; pfm's also gives MathJax the macro definitions (`latex_macros.md`).

These examples follow pandoc's MANUAL ("Raw TeX"). The expected outputs
are `pandoc -f markdown-latex_macros`'s: pfm keeps macro definitions as
raw TeX and expands nothing (DESIGN.md, latex_macros).

### Commands in text

A command is `\` and letters (any letters, not only ASCII). The spaces
after it are part of it:

```````````````````````````````` example
a \foo b and \é c and \foo
d
.
<p>a b and c and 
d</p>
````````````````````````````````

Then come optional arguments in brackets, which may have spaces (and a
line ending) around them, and brace groups, right after each other:

```````````````````````````````` example
a \foo [o]{x}{y} {z} and \foo* b and \bar[1][2]
[3]{x} c
.
<p>a  {z} and b and [1][2]
[3]{x} c</p>
````````````````````````````````

Brace groups nest, and `\` escapes the next character; brackets and
emphasis inside a group are part of the raw TeX:

```````````````````````````````` example
a \foo{\}} b \foo{[} *c \foo{*} d*
.
<p>a  b  <em>c  d</em></p>
````````````````````````````````

A `%` in a brace group starts a comment to the end of the line, as in TeX,
so this group does not close. A group that does not close, or an optional
argument that does not close, is not raw TeX:

```````````````````````````````` example deviation native 71
a \foo{%x} b \foo{x c
.
<p>a \foo{%x} b \foo{x c</p>
.
[ Para
    [ Str "a"
    , Space
    , Str "\\foo{%x}"
    , Space
    , Str "b"
    , Space
    , Str "\\foo{x"
    , Space
    , Str "c"
    ]
]
````````````````````````````````

```````````````````````````````` example
a \foo[x c
.
<p>a [x c</p>
````````````````````````````````

pandoc's LaTeX reader knows how many groups many commands take: `\emph`
takes one, a font size none. Others take all the groups that follow
(`src/tex_commands.rs`, generated from pandoc):

```````````````````````````````` example
a \emph{x}{y} \small{z} \textbf{u}{v} \foo{w}{t} b
.
<p>a {y} {z} {v}  b</p>
````````````````````````````````

After a command it does not know, a number with a unit is a dimension:

```````````````````````````````` example
a \hspace 3pt b \foo=-1.5cm c \foo1 d
.
<p>a  b  c  d</p>
````````````````````````````````

`\verb` takes what is between two copies of the character after it:

```````````````````````````````` example
a \verb|x y| b
.
<p>a  b</p>
````````````````````````````````

A citation may follow raw TeX:

```````````````````````````````` example
a \foo@bar b
.
<p>a <span class="citation" data-cites="bar">@bar</span> b</p>
````````````````````````````````

Raw TeX is not read in code, and an escaped backslash is a backslash:

```````````````````````````````` example
`\foo{x}` and \\foo{x}
.
<p><code>\foo{x}</code> and \foo{x}</p>
````````````````````````````````

### Commands with arguments of their own

biblatex's commands for several citations (`\cites`, `\textcites`,
`\autocites`...) take up to two notes in parentheses, then citations,
each up to two options and a brace group, with whitespace between; one
citation at least, or the command is text:

```````````````````````````````` example checked
a \cites(see)[p. 1]{x}[q]{y} b \textcites{x} {y} c \cites(z) d
.
<p>a  b  c \cites(z) d</p>
````````````````````````````````

`\texorpdfstring` takes two arguments, siunitx's `\SI` and `\qty` an
optional argument before each of their two, `\SIrange` and `\qtyrange`
three; without their first, they are text:

```````````````````````````````` example
a \texorpdfstring {b} {c} d \SI[x]{3}[y]{m} e \SIrange{1}{2}{m} f \SI 1 g
.
<p>a  d  e  f \SI 1 g</p>
````````````````````````````````

### Environments in text

`\begin{name}` takes everything up to its `\end{name}`, where the
same environment may nest (an example under Blocks). A math environment
is shown as display math:

```````````````````````````````` example
a \begin{align}
x &= y
\end{align}
b
.
<p>a <span class="math display">\[\begin{align}
x &amp;= y
\end{align}\]</span>
b</p>
````````````````````````````````

`\end` alone, and `\begin` without its end, are text:

```````````````````````````````` example
a \end{x} b \begin{y} c
.
<p>a \end{x} b \begin{y} c</p>
````````````````````````````````

`\ref` and `\eqref` are shown as inline math, for MathJax:

```````````````````````````````` example
see \eqref{eq:1} and \ref{fig:a}.
.
<p>see <span class="math inline">\(\eqref{eq:1}\)</span> and <span class="math inline">\(\ref{fig:a}\)</span>.</p>
````````````````````````````````

### Blocks

A line that begins with a command, with no indentation, and has nothing
but commands, none of which pandoc's LaTeX reader reads as text, is a raw
block. Lines like it that follow are part of the same block:

```````````````````````````````` example
\FloatBarrier
\newcommand{\R}{\mathbb{R}} \newcommand\C{\mathbb{C}}

\appendix

text
.
<p>text</p>
````````````````````````````````

A command that pandoc reads as text (`\label`, `\noindent`,
`\textbf`...) starts a paragraph, as does any text after the commands:

```````````````````````````````` example
\label{x}

\noindent text

\FloatBarrier \label{y}
.
<p>text</p>
````````````````````````````````

A macro definition is a raw block, with its arguments and groups in any
order, over as many lines as its groups take. (Its HTML is pfm's, for
MathJax: `latex_macros.md`.)

```````````````````````````````` example deviation html 35
\newcommand{\vect}[2][x]{
  \begin{pmatrix}#1 \\ #2\end{pmatrix}
}
\def\foo#1{x #1}
\renewcommand\emph{\textit}
.
<span class="math inline">\(\newcommand{\vect}[2][x]{
  \begin{pmatrix}#1 \\ #2\end{pmatrix}
}
\def\foo#1{x #1}
\renewcommand\emph{\textit}\)</span>
.
```{=html}
<span class="math inline">\(\newcommand{\vect}[2][x]{
  \begin{pmatrix}#1 \\ #2\end{pmatrix}
}
\def\foo#1{x #1}
\renewcommand\emph{\textit}\)</span>
```
````````````````````````````````

An environment that is not math, on lines of its own, is a raw block, and
it may contain blank lines:

```````````````````````````````` example
\begin{figure}
x

\begin{figure}y\end{figure}
\end{figure}

z
.
<p>z</p>
````````````````````````````````

A math environment on its own lines is a paragraph:

```````````````````````````````` example
\begin{equation}
x = y
\end{equation}
.
<p><span class="math display">\[\begin{equation}
x = y
\end{equation}\]</span></p>
````````````````````````````````

In a container, the block begins at the container's content:

```````````````````````````````` example
> \FloatBarrier
> text

- \FloatBarrier
  text
.
<blockquote>
<p>text</p>
</blockquote>
<ul>
<li>text</li>
</ul>
````````````````````````````````

A raw block does not interrupt a paragraph, and an indented command is
text in a paragraph (four spaces: code):

```````````````````````````````` example
text
\FloatBarrier

  \FloatBarrier

    \FloatBarrier
.
<p>text
</p>
<pre><code>\FloatBarrier</code></pre>
````````````````````````````````

### Deviations

pandoc splits a paragraph at an environment that is not math, or at a
command it knows as a block (`\section`, `\item`), wherever it is; it
also ends a raw block after such a command, with text after it on the
line. pfm reads blocks first, as CommonMark does: there, these are raw TeX
in text. pandoc reads them so as raw inlines (raw_attribute):

```````````````````````````````` example deviation 37
a \begin{figure}x\end{figure} b
.
<p>a  b</p>
.
a `\begin{figure}x\end{figure}`{=tex} b
````````````````````````````````

```````````````````````````````` example deviation 37
\section{A} text
.
<p> text</p>
.
`\section{A}`{=tex} text
````````````````````````````````

pandoc reads a brace group in text over a blank line, so a paragraph goes
on; pfm ends a paragraph at a blank line first, and the group does not
close:

```````````````````````````````` example deviation 38
a \foo{x

y} b
.
<p>a \foo{x</p>
<p>y} b</p>
.
a \\foo{x

y} b
````````````````````````````````

Raw TeX is read before delimiters, as a code span is, so its arguments
take a `^` or `~` that would close a superscript or subscript; pandoc's
markdown reads the superscript first (one without spaces), and the raw
TeX in it ends at its closer (DEVIATIONS.md, 67):

```````````````````````````````` example deviation 67
a ^b\x[c^d]e
.
<p>a ^be</p>
.
a \^b`\x[c^d]`{=tex}e
````````````````````````````````

A command whose arguments are missing is read by pfm's two rules alone
(DEVIATIONS.md, 68): a command of `BRACED_ARG` (`\cite`, `\footnote`,
`\url`...) is text without a brace group on its line, and any other
command is raw TeX, with the options and groups right after it. pandoc's markdown
follows what its LaTeX reader knows of each command: `\section` and
`\href` with no argument are text, and `\cite` takes a group on the next
line:

```````````````````````````````` example deviation 68
\section

text
.
<p>text</p>
.
```{=tex}
\section
```

text
````````````````````````````````

```````````````````````````````` example deviation 68
a \cite
{x} b
.
<p>a \cite
{x} b</p>
.
a \\cite
{x} b
````````````````````````````````

A command's optional arguments may follow a line ending, but not a blank
line (a paragraph's end in TeX):

```````````````````````````````` example checked
\bigskip

[x]: /u
.

````````````````````````````````

In a block quote, they may follow on the next quoted line (after its
`>`), as at the top level:

```````````````````````````````` example
> \foo
> [a]

> > \foo
> > [b]
.
<blockquote>

</blockquote>
<blockquote>
<blockquote>

</blockquote>
</blockquote>
````````````````````````````````

Where they take the line ending after them, and a line of text follows,
the raw TeX is the start of a paragraph, not a block:

```````````````````````````````` example
\foo[a]
b

> \foo
> [a]
> \bar
.
<p>b</p>
<blockquote>

</blockquote>
````````````````````````````````

A command's `*` takes the whitespace after it, a line ending too; in an
optional argument, a brace that does not close is a character:

```````````````````````````````` example
a \foo*
b \qux[1{2] c
.
<p>a b c</p>
````````````````````````````````

A command that takes one argument takes it without braces too, after
spaces and a line ending: the next command or a
control symbol (`\*`; `\\` with the spaces after it), one letter or digit,
the first of a word (`\v is` is `\v i` then `s`), or a symbol that is not
one of TeX's special characters (`#$%&~_^{}`):

```````````````````````````````` example checked
a \v is b, \emph \alpha c
.
<p>a s b, c</p>
````````````````````````````````

```````````````````````````````` example checked
a \b* x \b
y \b\* z \b- w \b\\ v \b~ u
.
<p>a    z  w v ~ u</p>
````````````````````````````````

A control symbol taken so has arguments of its own. An accent's (`\'`,
`\"`, `` \` ``, `\^`, `\~`, `\=`, `\.`, and `\|`) is one, as `\b`'s, or
none; `\(` and `\[` take math to `\)` or `\]`; `\\` takes the whitespace
and options after it, `\ ` the whitespace; TeX's own symbols (`\-`, `\/`,
`\@`, `\$`, `\#`, `\_`, `\,`, `\&`, `\%`, `\{`, `\}`) take none:

```````````````````````````````` example
a \b\'e x \b\'{e} y \b\' {e} z \b\'{ w \b\'\'{e} v
.
<p>a  x  y  z { w  v</p>
````````````````````````````````

```````````````````````````````` example
a \b\(y\) x \b\[y\] w \b\\[1pt] y \b\,{z} v \b\&{u} t
.
<p>a  x  w y {z} v {u} t</p>
````````````````````````````````

Any other control symbol (`\*`, `\!`, `\;`, `\:`, `\+`, `\?`, a digit...)
is read as a command pandoc does not know: options, then brace groups
right after it. A group that does not close fails it, and with it the
command it is the argument of: an accent then takes no argument, a
command that needs one is no raw TeX:

```````````````````````````````` example
a \b\*{y} x \b\![o]{y}{z} w \b\* {y} v
.
<p>a  x  w  {y} v</p>
````````````````````````````````

```````````````````````````````` example deviation native 71
a \b\*{ x \emph\;{ y \emph\'{ z
.
<p>a *{ x \emph;{ y { z</p>
.
[ Para
    [ Str "a"
    , Space
    , RawInline (Format "tex") "\\b"
    , Str "*{"
    , Space
    , Str "x"
    , Space
    , Str "\\emph;{"
    , Space
    , Str "y"
    , Space
    , RawInline (Format "tex") "\\emph\\'"
    , Str "{"
    , Space
    , Str "z"
    ]
]
````````````````````````````````

Most of pandoc's commands read no optional argument, so a `[` after one
is its argument without braces (`\emph[`, an accent's `\b[`); those that
read options (`\footnote`, `\includegraphics`, the citation commands)
take them, as a command pandoc does not know does (`src/tex_commands.rs`,
`NO_OPTIONS`):

```````````````````````````````` example checked
a \emph[x] y \b[z] w \footnote[1]{n} v \foo[t] u
.
<p>a x] y z] w  v u</p>
````````````````````````````````

### Math environments in HTML

```````````````````````````````` example
\begin{align}
a &= b
\end{align}
.
<p><span class="math display">\[\begin{align}
a &amp;= b
\end{align}\]</span></p>
````````````````````````````````

```````````````````````````````` example checked
\begin{align*}
a
\end{align*}

\begin{tabular}{c}
x
\end{tabular}
.
<p><span class="math display">\[\begin{align*}
a
\end{align*}\]</span></p>
````````````````````````````````

```````````````````````````````` example
\begin{CD}a\end{CD}

\begin{prooftree}a\end{prooftree}

\begin{subarray}{c}a\end{subarray}
.
<span class="math display">\[\begin{CD}a\end{CD}\]</span>
<span class="math display">\[\begin{prooftree}a\end{prooftree}\]</span>
<span class="math display">\[\begin{subarray}{c}a\end{subarray}\]</span>
````````````````````````````````

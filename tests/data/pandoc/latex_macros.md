## LaTeX macros (extension)

With `latex_macros` (on in pandoc's markdown), pandoc expands the macros
that `\newcommand` and the like define, in math and raw TeX, and drops
the definitions. pfm expands nothing: its AST is that of
`markdown-latex_macros`, the definitions kept as raw TeX (DESIGN.md:
math is left to its renderer). Its HTML gives MathJax the definitions, in
inline math that shows nothing, so that the math that uses them renders;
pandoc's HTML of the unexpanded AST drops them. A deviation, on purpose:
these examples' HTML is pandoc's for the third section.

```````````````````````````````` example deviation html 35
\newcommand{\R}{\mathbb{R}}

$x \in \R$
.
<span class="math inline">\(\newcommand{\R}{\mathbb{R}}\)</span>
<p><span class="math inline">\(x \in \R\)</span></p>
.
```{=html}
<span class="math inline">\(\newcommand{\R}{\mathbb{R}}\)</span>
```

$x \in \R$
````````````````````````````````

A definition in text, too:

```````````````````````````````` example deviation html 35
Let \def\N{\mathbb{N}} $n \in \N$.
.
<p>Let <span class="math inline">\(\def\N{\mathbb{N}}\)</span> <span class="math inline">\(n \in \N\)</span>.</p>
.
Let `<span class="math inline">\(\def\N{\mathbb{N}}\)</span>`{=html} $n \in \N$.
````````````````````````````````

Every definition command is kept so, whatever its form: `\renewcommand`, `\providecommand`, `\def`, `\newcommand\Q{...}` without braces round the name, `\newenvironment`, with parameters (`#1`) and a body over lines. The definition is raw TeX in the AST, one block or inline, and shown to MathJax in a math span (written as HTML, as `<` is):

```````````````````````````````` example deviation html 35
\renewcommand{\R}{\mathbb{R}}

\providecommand{\Z}{\mathbb{Z}}

\def\N{\mathbb{N}}

\newcommand\Q{\mathbb{Q}}

\newenvironment{foo}{<b>}{</b>}

\newcommand{\a}{
  b}

\newcommand{\f}[1]{#1}
.
<span class="math inline">\(\renewcommand{\R}{\mathbb{R}}\)</span>
<span class="math inline">\(\providecommand{\Z}{\mathbb{Z}}\)</span>
<span class="math inline">\(\def\N{\mathbb{N}}\)</span>
<span class="math inline">\(\newcommand\Q{\mathbb{Q}}\)</span>
<span class="math inline">\(\newenvironment{foo}{&lt;b&gt;}{&lt;/b&gt;}\)</span>
<span class="math inline">\(\newcommand{\a}{
  b}\)</span>
<span class="math inline">\(\newcommand{\f}[1]{#1}\)</span>
.
```{=html}
<span class="math inline">\(\renewcommand{\R}{\mathbb{R}}\)</span>
```

```{=html}
<span class="math inline">\(\providecommand{\Z}{\mathbb{Z}}\)</span>
```

```{=html}
<span class="math inline">\(\def\N{\mathbb{N}}\)</span>
```

```{=html}
<span class="math inline">\(\newcommand\Q{\mathbb{Q}}\)</span>
```

```{=html}
<span class="math inline">\(\newenvironment{foo}{&lt;b&gt;}{&lt;/b&gt;}\)</span>
```

```{=html}
<span class="math inline">\(\newcommand{\a}{
  b}\)</span>
```

```{=html}
<span class="math inline">\(\newcommand{\f}[1]{#1}\)</span>
```
````````````````````````````````

Definitions on lines that follow each other are one raw block, and one in a block quote or a list item is raw TeX there. Nothing is expanded in math, which keeps its text:

```````````````````````````````` example deviation html 35
\newcommand{\a}{b}
\newcommand{\c}{d}

> \newcommand{\q}{b}

- \def\l{b}

$$x \in \R$$ and $\a$
.
<span class="math inline">\(\newcommand{\a}{b}
\newcommand{\c}{d}\)</span>
<blockquote>
<span class="math inline">\(\newcommand{\q}{b}\)</span>
</blockquote>
<ul>
<li><span class="math inline">\(\def\l{b}\)</span></li>
</ul>
<p><span class="math display">\[x \in \R\]</span> and <span class="math inline">\(\a\)</span></p>
.
```{=html}
<span class="math inline">\(\newcommand{\a}{b}
\newcommand{\c}{d}\)</span>
```

> ```{=html}
> <span class="math inline">\(\newcommand{\q}{b}\)</span>
> ```

-   ```{=html}
    <span class="math inline">\(\def\l{b}\)</span>
    ```

$$x \in \R$$ and $\a$
````````````````````````````````

In a code span a definition is code, and in text it is raw TeX, shown to MathJax like the others. Nothing is expanded: with `latex_macros` (pandoc's markdown has it on), pandoc would expand the macros in math and drop the definitions, which pfm does not do (DESIGN.md, math):

```````````````````````````````` example deviation html 35
`\newcommand{\a}{b}` and \newcommand{\a}{b}
.
<p><code>\newcommand{\a}{b}</code> and <span class="math inline">\(\newcommand{\a}{b}\)</span></p>
.
`\newcommand{\a}{b}` and `<span class="math inline">\(\newcommand{\a}{b}\)</span>`{=html}
````````````````````````````````

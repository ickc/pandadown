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

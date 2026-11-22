# Contract: math-environments

Which raw TeX the HTML writer gives to MathJax as display math: a math
environment. (The markdown writer asks it too, to write such raw TeX.)

## What to write

`src/html.rs`:

```rust
pub(crate) fn mathjax_environment(s: &str) -> bool
```

`s` is a raw inline's or raw block's text whose format is `tex` or
`latex`. True if pandoc's HTML writer (with MathJax) shows it as display
math.

## What the callers rely on

- `html.rs` (`raw_kind`) asks it of every raw TeX inline and block it
  writes: true makes `<span class="math display">\[...\]</span>`; else
  `\ref`/`\eqref` and definitions are inline math and the rest is
  dropped (that is kept code). `markdown.rs` asks it when writing raw TeX.
- Any AST may come (the HTML writer reads pandoc's JSON): any text, no
  panic, linear in its length.

## The behaviour

MANUAL: "Math rendering in HTML" and "Extension: raw_tex" say that raw
TeX math environments are passed to MathJax; which environments is
pandoc's to show. Observed with the HTML writer alone
(`echo '[ BLOCK ]' | "$PANDOC" -f native -t html5 --math-method=mathjax`):

```
RawBlock (Format "tex") "\\begin{align}x\\end{align}"       <span class="math display">\[\begin{align}x\end{align}\]</span>
RawBlock (Format "latex") "\\begin{align}x\\end{align}"     the same
Para [RawInline (Format "tex") "\\begin{pmatrix}a\\end{pmatrix}"]
                                                         <p><span class="math display">\[\begin{pmatrix}a\end{pmatrix}\]</span></p>
RawBlock (Format "tex") "\\begin{align}x"                   display math (no \end needed)
RawBlock (Format "tex") "\\begin{align}x\\end{gather}"      display math (the end is not looked at)
RawBlock (Format "tex") " \\begin{align}x\\end{align}"      nothing (it must begin the text)
RawBlock (Format "tex") "\\begin {align}x\\end{align}"      nothing
RawBlock (Format "tex") "\\begin{Align}x\\end{Align}"       nothing (names are case-sensitive)
RawBlock (Format "tex") "\\begin{tabular}x\\end{tabular}"   nothing (not math)
```

So: true exactly when `s` begins with `\begin{NAME}` and NAME is one of
pandoc's math environments. Which names those are is for you to
establish: take candidates from public lists (the math environments of
LaTeX and of the amsmath, amssymb and mathtools packages, MathJax's
documentation of the environments it supports, starred forms too) and
ask pandoc about each with the command above; keep those it shows as
display math, and record the candidates you tried. The spec examples name
`align`, `align*`, `CD`, `prooftree` and `subarray` among them, and
`tabular` as not.

## How to check

- `cargo test --test conformance`: `pfm.raw_tex` (the cases "Math
  environments in HTML", and the math environments of "Environments in
  text" and "Blocks"); `cargo test --test roundtrip`.
- Every candidate name, both ways, through both writers:
  `echo '[RawBlock (Format "tex") "\\begin{NAME}x\\end{NAME}"]' | "$PANDOC" -f native -t json > a.json`,
  then compare `"$PANDOC" -f json -t html5 --math-method=mathjax a.json`
  with `target/release/pandadown -f json -t html a.json`;
  `PATH="$(dirname "$PANDOC"):$PATH" python scripts/check_html.py --json a.json ...`
  does that for many files.

# Contract: raw-tex

pfm's `raw_tex`: where raw TeX begins and ends, in text (`RawInline
(Format "tex")`) and on lines of its own (`RawBlock (Format "tex")`), and
whether raw TeX is only macro definitions. This is the largest site; its
spec is the largest too.

## What to write

`src/tex.rs` (the whole module; its doc comment and its unit test stay):

```rust
pub(crate) fn command<'s>(s: &'s str, i: usize, budget: &mut usize) -> Option<(&'s str, usize)>
pub(crate) fn block(s: &str, i: usize, budget: &mut usize) -> Option<usize>
pub(crate) fn only_definitions(s: &str) -> bool
```

- `command`: `s[i]` is a backslash followed by a letter, in a paragraph's
  (or heading's, cell's...) text. If raw TeX begins there: the command's
  name (callers ignore it today) and the offset just past the raw TeX
  (the command, the spaces after it, its arguments, or a whole
  environment). None if it is no raw TeX (then the backslash is read as
  usual).
- `block`: `s` is the whole document, `i` the start of a line's content
  (after container markers; the line is not indented and begins with a
  backslash). If a raw TeX block begins there: the offset just past the
  line ending of its last line. The block parser makes every line that
  begins before that offset part of the block, and asks again at the next
  line, so lines of raw TeX that follow join the same block.
- `only_definitions`: whether a raw TeX text is macro definitions only
  (the HTML writer then gives it to MathJax as inline math, which shows
  nothing; `latex_macros.md`).
- `budget`: see `contracts/README.md` (a paragraph's inline text shares
  one; the document's block starts share another).

`src/tex_commands.rs` (kept; generated from pandoc, and being remade by
another rewrite from public candidates asked of pandoc) holds what pandoc's
LaTeX reader knows of commands, as sorted lists of names: `ZERO_ARGS`
(commands that take no brace group), `ONE_ARG` (one brace group; other
known commands take every group that follows), `NO_OPTIONS` (commands
with groups that take no optional argument: a `[` after them is their
argument), `INLINE` (commands that, alone on a line, are a paragraph, not
a raw block), `MACRO_DEFS` (commands that define macros) and
`INLINE_ENVS` (environments that are inline, math, and not a raw block).
Use them; their names and meanings may change with that rewrite, which
will say so.

## What the callers rely on

- `src/inline.rs` asks `command` at a backslash followed by a letter
  (when raw_tex is on), after backslash math. `src/block.rs` asks `block`
  at a line that could begin one, and does not let it interrupt a
  paragraph. `src/html.rs` asks `only_definitions` of every raw TeX inline
  and block it writes.
- Linear time, shared budgets spent as described, no panic on any input:
  `tests/pathological.rs` has "unclosed TeX groups", "unclosed TeX
  options", "unclosed environments", "unclosed TeX blocks", "unclosed
  environment blocks", "dashed lines" and more, in pfm.

## The behaviour

MANUAL: "Extension: raw_tex" (Raw HTML/TeX) and "Extension:
latex_macros". The spec `tests/data/pandoc/raw_tex.md` states pfm's
reading section by section, with examples whose outputs are
`pandoc -f markdown-latex_macros`'s: commands in text (the spaces after a
command, optional arguments and brace groups, nesting, escapes and `%`
comments in groups, unclosed groups and options, how many groups a command
takes, dimensions after unknown commands, `\verb`, a citation after raw
TeX, code and escaped backslashes), environments in text (nesting,
`\end` alone, math environments as display math in HTML, `\ref` and
`\eqref`), blocks (what may begin and continue one, commands pandoc reads
as text, macro definitions over lines, non-math environments with blank
lines, math environments as paragraphs, containers, not interrupting a
paragraph), and the recorded deviations (pandoc splits a paragraph at a
block-level command or a non-math environment, a brace group over a blank
line, options after a blank line). `tests/data/pandoc/latex_macros.md`
covers definitions. Read both specs whole: they are the statement of this
site.

A few of its rules, observed
(`printf '...' | "$PANDOC" -f markdown-latex_macros -t native`; `%` is
written `%%` for `printf`):

```
a \foo  b⏎                 [ Para [ Str "a" , Space , RawInline (Format "tex") "\\foo " , Str "b" ] ]
\emph{x}{y}⏎               [ Para [ RawInline (Format "tex") "\\emph{x}" , Str "{y}" ] ]
a \foo{x}{y}⏎              [ Para [ Str "a" , Space , RawInline (Format "tex") "\\foo{x}{y}" ] ]
\foo[a]{b} c⏎              [ Para [ RawInline (Format "tex") "\\foo[a]{b}" , Space , Str "c" ] ]
a \foo{a %}⏎b} c⏎          [ Para [ Str "a" , Space , RawInline (Format "tex") "\\foo{a %}\nb}" , Space , Str "c" ] ]
a \foo{x⏎                  [ Para [ Str "a" , Space , Str "\\foo{x" ] ]
a \hspace 3pt x⏎           [ Para [ Str "a" , Space , RawInline (Format "tex") "\\hspace 3pt" , Space , Str "x" ] ]
a \v is⏎                   [ Para [ Str "a" , Space , RawInline (Format "tex") "\\v i" , Str "s" ] ]
a \verb|a b| c⏎            [ Para [ Str "a" , Space , RawInline (Format "tex") "\\verb|a b|" , Space , Str "c" ] ]
\newcommand{\a}{b}⏎        [ RawBlock (Format "tex") "\\newcommand{\\a}{b}" ]
\section{A}⏎               [ RawBlock (Format "tex") "\\section{A}" ]
\noindent x⏎               [ Para [ RawInline (Format "tex") "\\noindent " , Str "x" ] ]
a \begin{foo}x\end{foo}⏎   [ Plain [ Str "a" ] , RawBlock (Format "tex") "\\begin{foo}x\\end{foo}" ]
                           (a recorded deviation: pfm keeps it a RawInline in the
                            paragraph; raw_tex.md, "Deviations")
```

`only_definitions` is pfm's own (pandoc's HTML drops raw TeX; pfm's gives
macro definitions to MathJax, a recorded deviation: `latex_macros.md`,
whose examples' HTML is pfm's): true for raw TeX that is one or more
commands of `MACRO_DEFS`, each with what it takes as raw TeX (its
arguments and groups, over lines), with only spaces and line endings
around and between them; false for anything else, such as text that does
not begin with a command (`é`) or that has text besides (`x
\newcommand{\a}{b}`). The unit test `tex::tests::only_definitions_of_text`
holds those three.

## How to check

- `cargo test --test conformance`: `pfm.raw_tex` (about 60 cases fail
  without it), `pfm.latex_macros`, `pfm.core`;
  `cargo test --lib only_definitions_of_text`;
  `cargo test --test roundtrip`.
- `cargo test --release --test pathological -- --ignored --test-threads=1`.
- Fresh inputs: `printf '\\foo[a]\n{b} c\n\n\\begin{x}\n\ny\n\\end{x}\n' | PANDOC="$PANDOC" scripts/parse-diff`;
  `PATH="$(dirname "$PANDOC"):$PATH" python scripts/difftest.py --formats pfm -n 2000`
  (random documents; the differences it reports are explained in its
  docstring and DESIGN.md's deviations).

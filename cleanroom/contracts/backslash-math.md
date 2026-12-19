# Contract: backslash-math

pfm's backslash math (`\(...\)` and `\[...\]` with
tex_math_single_backslash; `\\(...\\)` and `\\[...\\]` with
tex_math_double_backslash, both off by default) and the text pfm keeps
for any math (`$` math too).

## What to write

`src/tex_math.rs` (the whole module):

```rust
pub(crate) struct BackslashMath { /* yours */ }

impl BackslashMath {
    pub(crate) fn new(len: usize) -> BackslashMath
    pub(crate) fn at<'s>(&mut self, s: &'s str, pos: usize, single: bool, double: bool)
        -> Option<(MathType, &'s str, usize)>
}

fn inline_text(t: &str) -> &str
```

- `BackslashMath::new(len)`: made once per inline text (a paragraph's,
  a heading's, a cell's...), `len` being the text's length in bytes. Keep
  in it whatever you need across the calls for the same text.
- `at(s, pos, single, double)`: `s` is the whole inline text (the same at
  every call on one `BackslashMath`), `s[pos]` a backslash; calls come in
  increasing `pos`. If math begins at `pos` with a form that is on: its
  type (`InlineMath` for the parentheses, `DisplayMath` for the
  brackets), its text (display math's as written between opener and
  closer; inline math's as `inline_text` gives it), and the offset just
  past the closer. None otherwise (the backslash is then read as usual).
- `inline_text(t)`: the text pfm keeps for inline math whose raw text
  between opener and closer is `t`; a part of `t`.

## What the callers rely on

- `Parser::backslash_math` (`src/inline.rs`, kept) asks `at` at every
  backslash when either extension is on, before anything else is tried
  there, and on a result pushes the math and moves past it.
- Linear time over the whole text, whatever the number of backslashes,
  openers without closers, unclosed `{` or `%` without a line ending
  (`tests/pathological.rs`: "backslash math openers", "backslash math,
  comments without a newline", "backslash math, unclosed groups"); no
  panic.

## The behaviour

MANUAL: "Extension: tex_math_single_backslash", "Extension:
tex_math_double_backslash", "Extension: tex_math_dollars". The specs
`tests/data/pandoc/tex_math_single_backslash.md`,
`tex_math_double_backslash.md` and `tex_math_dollars.md` show it.
Observed (`printf '...' | "$PANDOC" -f markdown+tex_math_single_backslash-latex_macros -t native`):

```
a \(x\) b \[y\]⏎       [ Str "a" , Space , Math InlineMath "x" , Space , Str "b" , Space , Math DisplayMath "y" ]
\(\)⏎                  [ Str "()" ]                          (nothing between: no math)
\( \)⏎                 [ Math InlineMath "" ]
\(a{\)}b\)⏎            [ Math InlineMath "a{\\)}b" ]          (a brace group holds a closer)
\(a % \)⏎b\)⏎          [ Math InlineMath "a % \\)\nb" ]       (a % comment holds one, to its line's end)
\(a % \)⏎              [ Str "(a" , Space , Str "%" , Space , Str ")" ]   (a comment with no line ending after it)
\(a{b\)⏎               [ Str "(a{b)" ]                       (an unclosed group)
\(a\\)b\)⏎             [ Math InlineMath "a\\\\)b" ]          (a backslash takes the next character)
\(a}b\)⏎               [ Math InlineMath "a}b" ]
\( a \)⏎               [ Math InlineMath "a" ]
\(a\ \)⏎               [ Math InlineMath "a\\ " ]            (the space after a final backslash stays)
\(a\⏎\)⏎               [ Math InlineMath "a\\\n" ]
x\(a\)y⏎               [ Str "x" , Math InlineMath "a" , Str "y" ]
```

With `+tex_math_double_backslash` instead:

```
\\(x\\) \\[y\\]⏎       [ Math InlineMath "x" , Space , Math DisplayMath "y" ]
\\(\\)⏎                [ Str "\\(\\)" ]
\\(a{\\)}\\)⏎          [ Math InlineMath "a{\\\\)}" ]
```

`$` math's text in pfm (`-f markdown-latex_macros`):

```
$$ a $$⏎               [ Math DisplayMath "a" ]
$$⏎ a⏎$$⏎              [ Math DisplayMath "a" ]
$$<tab> a <tab>$$⏎     [ Math DisplayMath "a" ]
$$ a\  $$⏎             [ Math DisplayMath "a\\ " ]
$$a\⏎$$⏎               [ Math DisplayMath "a\\\n" ]
$$NBSP a NBSP$$⏎       [ Math DisplayMath "\160a\160" ]   (a no-break space is not trimmed)
```

So pandoc 3.14 trimmed both kinds this way: without the spaces, tabs and
line endings at both ends, except that the first of them after a final
backslash stays. pfm keeps that for inline math (`inline_text`), whose
`$` form cannot have whitespace at its ends either. Display math's text is
kept as written since pfm 1.1 (Kolen, 2026-12-19), as commonmark_x keeps
`$$` math's; pandoc 3.15 trims spaces, keeps one line ending at each end
and adds a space after a final `\\` (DEVIATIONS.md, 71). The `$` lines
above are pandoc 3.14's markdown; pfm reads `$` math as commonmark_x
since 2026-12-16.

A difference that is not this site's, and stays (DESIGN.md, "Backslash
math", and "Which reading wins"): a `]` inside `[...]` closes the
bracket before the math in pandoc (`a [\(b] c\) d` is no math), while pfm
reads the math first, as CommonMark reads code spans.

## How to check

- `cargo test --test conformance`: `pfm.tex_math_single_backslash`,
  `pfm.tex_math_double_backslash`, `pfm.tex_math_dollars`, `pfm.core`.
- `cargo test --release --test pathological -- --ignored --test-threads=1`.
- Fresh inputs: `printf '\\(a{\\)} %% \\)\nb\\)\n' | PANDOC="$PANDOC" scripts/parse-diff -a pandoc:markdown+tex_math_single_backslash-latex_macros -b pandadown:pfm+tex_math_single_backslash`.
  A differential fuzz is worth it here: random strings over
  `\ ( ) [ ] { } % a space` and line endings, the math nodes compared
  (DESIGN.md, "Backslash math", describes the one run in 2026-10).

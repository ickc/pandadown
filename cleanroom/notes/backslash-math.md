# backslash-math: notes

Command: `pandoc -f markdown+tex_math_single_backslash-latex_macros -t json`
(and `+tex_math_double_backslash`, and both). The contract's examples
re-run: the same. Further:

| input | math |
|---|---|
| `\(a{%}⏎b\)}\)` | `a{%}⏎b\)}`: a comment inside a group hides its `}` |
| `\(a{b%}\)⏎}\)` | `a{b%}\)⏎}` |
| `\(a\{b\)`, `\(a\}b\)`, `\(a{\}b}\)` | `a\{b`, `a\}b`, `a{\}b}`: escaped braces count for nothing |
| `\(a{{b}\)}\)` | `a{{b}\)}`: groups nest |
| `\(a\%b\)c\)` | `a\%b`: an escaped `%` is no comment |
| `\[a\)b\]`, `\(a\]b\)`, `\(a\[b\)` | the other closers are text |
| `\\(a\\)`, single only | no math (`Str "\(a\)"`); with both on, `InlineMath "a"`: the doubled form first |
| `\( a\)`, `\(a \)`, `\(⇥a⇥\)`, `\(a⏎\)`, `\(⏎a\)` | `a` |

Math text (`$$` and backslash math):

| content | text |
|---|---|
| ` a\\  ` | `a\\ `: one space after a final backslash, even an escaped one |
| ` a\⇥ ` | `a\ ` (tabs are spaces by then) |
| ` \ a ` | `\ a` |
| `a\⏎  ` | `a\⏎` |
| ` \ ` | `\ ` |

So `math_text`: trim spaces, tabs and line endings at the start; at the
end too, but if what is left ends with a backslash and something was
trimmed, the first trimmed character stays.

The scan from after the opener: at each position, the closer (at brace
depth 0) closes; else `\` takes the next byte; `{` and `}` change the
depth (`}` at 0 is text); `%` skips to after its line's end, and with
none there is no math; nothing between opener and closer is no math.
Linearity: the last occurrence of each closer is found once per text
(an opener after it fails at once: "backslash math openers"); every
byte a scan reads is charged to a budget of twice the text plus 4 KB,
shared by the text's scans (closed math is read once, at most the text;
the rest is for failures: "unclosed groups", "comments without a
newline").

Differential fuzz, `backslash-math-fuzz.py SEED single|double|both N
[nodollar] [nonl] [brackets]` (beside these notes: random paragraphs of
`\ ( ) { } % a b`, spaces, line endings, `\(`, `\)`, `\[`, `\]`,
`\\(`, `\\)`, `$`, compared as the list of math texts, raw_tex off on
both sides): seeds 1-6, 3,000-4,000 paragraphs each, in all three
modes: no difference without `$`. With `$`: differences, all `$` math
that pandoc reads and pfm's kept dollar scanner does not (`$}$`: a `}`
at depth 0 ends pfm's scan; `$a\ $`: pfm reads no math before an escaped
space): not this site's. With bare `[` `]`: the known difference the
contract names (a `]` closes a bracket before the math in pandoc).

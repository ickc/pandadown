# title-block: notes

Command: `printf '...' | pandoc -f markdown-latex_macros -s -t json`, the
metadata (a script prints `title`, `author`, `date` compactly). The
contract's examples re-run: the same. Further:

| input (⏎ a line ending) | pandoc |
|---|---|
| `%T`, `%  T  ⏎%A` | title `T`, author `[A]`: no space needed after `%` |
| `% T⏎   ⏎% A` | title only; body `% A`: a blank line ends the block |
| `% T⏎  ⏎⏎x`, `% T⏎% A⏎⏎⏎⏎x` | the body is `x`: blank lines after the block are skipped |
| `% T⏎  goes⏎  on` | title `T~goes~on` (soft breaks) |
| `% T⏎% A⏎% D⏎  more⏎% E` | date `D~more`; body `% E` |
| `% T⏎  % x` | title `T~% x` |
| `⏎% T` | no title block |
| `% T\⏎% A\⏎% D\` | `T\`, `[A\]`, `D\`: a final backslash is text |
| `% *A; B*` (title) | one `Emph`: the title is not split |
| `% T⏎% ;`, `% A;;B`, `% A;` | `[∅, ∅]`, `[A, ∅, B]`, `[A, ∅]` |
| `% T⏎% ⏎  B`, `% T⏎%⏎  B⏎  C` | `[B]`, `[B, C]`: leading space and line endings of the field skipped |
| `% T⏎% A;⏎  B` | `[A, B]`: after a `;`, spaces and a line ending are skipped |
| `% T⏎% A⏎  ;B` | `[A, ∅, B]` |
| `% T⏎% A ; B` | `[A, B]` |
| `% T⏎% *A; B*`, `` `a;b` ``, `"A; B"`, `$a;b$`, `<!-- a;b -->`, `<span>a;b</span>`, `A [x;y](u)` | one author each: a `;` inside an inline does not separate |
| `% T⏎% *A⏎  B*`, `` `a⏎  b` ``, `A [x⏎  y](u)` | one author: nor does a line ending inside one |
| `% T⏎% A  ⏎  B` | `[A|B]`: a hard break (two spaces) joins |
| `% T⏎% A^[n;m]; B`, `A[^1]; B` | `[A<Note>, B]` |
| `% T⏎% A &amp; B; C` | `[A & B, C]` |
| `% T⏎% A\; B`, `A&semi; B`, `A&#59; B` | `[A; B]`: one author |
| `% T⏎% A\⏎  B` | `[A|, B]`: a backslash hard break, then a new author |

So pandoc reads the author field as inlines and separates authors where
a `;` or a line ending begins an inline at the top level, which the
contract's "separated by `;` or line endings" understates. Written: the
field (its `%` line and continuations joined by their line endings,
trimmed, a final unescaped backslash escaped) is parsed once; its
top-level inlines are split at each `;` in a `Str` and at each
`SoftBreak` (spaces, and line endings after a `;`, skipped at an
author's start; spaces at its end dropped). An empty title or date is
none; an empty author field is one empty author. Up to three `%`
fields; continuation lines begin with a space and are not blank; then
blank lines are skipped.

Not matched (rare, and left for simplicity): an escaped or entity `;`
at the top level separates here (`A\; B` gives `[A, B]`), since the
parser's `Str` no longer shows how the `;` was written; and a backslash
hard break before a line ending does not end the author (`[A|B]`).

YAML wins (kept code, `src/lib.rs`): `meta.entry(k).or_insert(v)` made
`meta.insert(k, v)`; checked: `% T⏎% A⏎⏎---⏎title: Y⏎---` gives title `Y`,
author `A`, as pandoc; with mmd_title_block too.

`scripts/parse-diff -s` on all the inputs above: the same but the
escaped-`;` case and the inline note (whose number pandadown gives in
note-numbers, then a stub). The known failures `pfm.pandoc_title_block:7`
and `:8` pass and are off the list.

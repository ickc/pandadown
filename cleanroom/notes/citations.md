# citations: notes

Command: `pandoc -f markdown-latex_macros -t json | python3 cites.py` (the
contract's script). The contract's examples re-run: the same. Further:

Keys: `@{}` is a key `""` (text `@`); `@{a}}` is `a`, then `}`; `@{a\}b}`
is `a\` (no escape in braces); `@a*b` is `a`; `@**` is `*`; `@a:/b` is
`a:/b`; `@a.-b`, `@a..b` are `a`; `@a__b`, `@a_` keep the `_`; `@@a` is
`a`; `@a@b` two (after a citation the `@` is not after a word: the
parser's check); `-@{x}y` is `S:x`, text `@x`; `-@a [p. 3]` text
`@a [p. 3]`.

Brackets:

| input | pandoc |
|---|---|
| `[pre  @a  suf ; @b]` | prefix `pre`, suffix `[Space, suf]`: a suffix's leading whitespace is one `Space`, its end trimmed |
| `[@a⏎p. 3]` | suffix `[Space, "p. 3"]`: a line ending first is a `Space` too |
| `[ @a ]`, `[ -@a, x ]` | prefix `[]`; suffix `, x` (no space first: none) |
| `[@a x;y]` | no citation in brackets (`y` has no key): a `;` in a word separates |
| `[@a "x; y"; @b]`, `[@a [x; y]; @b]` | suffixes `"x; y"` (a quotation), ` [x; y]` (text brackets, whole) |
| `[@a x\; y; @b]`, `[@a x&#59; y; @b]` | suffix ` x; y`: an escaped or entity `;` does not separate |
| `[@a, `x;y` z]` | one citation (code) |

After an author-in-text key: `@a [ p. 3 ]` gives the suffix
`[Space, "p. 3"]`; `@a [; @b]` an empty suffix and `b`; `@a []`, `@a [ ]`
an empty suffix (the brackets are the citation's: text `@a []`);
`@a [p. 3; no key]`, `@a [p. 3 @b; x]`, `@a [p; @b;]`: the brackets are not
its (a part after `;` without a key).

So: the contents (keys already bare citations) are split at each `;` in
a top-level `Str`, outside brackets that are text; every part needs a
top-level key (its first `Cite`): the inlines before are the prefix
(trimmed), after it the suffix (end trimmed, leading whitespace one
`Space`); `AuthorInText` becomes `NormalCitation`, `SuppressAuthor`
stays. For an author-in-text key's brackets (when that fails), the first
part, whatever it holds, is the suffix (same trimming) and every later
part a citation. `text` is the source as words (`builder::text_pieces`).

Not matched (left for simplicity; the parser's `Str` no longer shows how
a `;` was written): an escaped `\;` or an entity `&#59;` in brackets
separates in pfm. A braced key is read at most 1,024 bytes (linear time
with many unclosed `@{`); pandoc has no bound.

Checked: the battery `citations-battery.md` (beside these notes: the
contract's keys, characters before `@`, brackets, and all of the above)
through both, compared with `cites.py` and as native ASTs without note
numbers: the same, but one emphasis pandoc's markdown makes across a
line (`a _@k ...⏎_@k`), the emphasis rules' (kept), not this site's.

Since 2026-12-17 (#91, #92): a `;` written `\;` or as an entity reaches
the split as `cite::TEXT_SEMICOLON` and separates nothing, as pandoc's;
a braced key has no bound, each `{`'s closing `}` found once per text
(`cite::brace_ends`), which keeps many unclosed `@{` linear.

# abbreviations: notes

Command: `printf '%s\n' TEXT | pandoc -f markdown-latex_macros -t json`.
The contract's examples re-run: the same. Further:

| TEXT | pandoc |
|---|---|
| `_Mr. x`, `-Mr. x` | joined (`Str "_Mr.\160x"`): `_`, `-` are no letter |
| `éMr. x`, `٣Mr. x`, `.Mr. x` | not joined: a letter, a digit (any script), a period before it |
| `Mr. Mr.x y` | `Str "Mr.\160Mr.x"`, `Space`, `y` |
| `[Mr. x](u)`, `![Mr. x](u)`, `[Mr. x]{.c}`, `~~Mr. x~~`, `<span>`, `**vs. x**` | joined inside |
| `a^[Mr. x]` | joined in the note's paragraph |
| `Mr. <b>`, `Mr. $x$`, `Mr. "q"`, `Mr. [x](u)` | `Str "Mr.\160"` then the inline |
| `Mr. &amp;`, `Mr. ...`, `Mr. ‐x` | one `Str` (`Mr.\160&`, `Mr.\160…`) |
| `Mr. ^[n]` | `Str "Mr.\160"`, `Note` (pfm: no; the contract's known difference) |
| `x Mr. ` (a trailing space) | `Str "Mr.\160"`: pfm's parser has dropped the space already; not matched |

So: a `Str` whose trailing run of letters, digits (Haskell's isAlphaNum,
`scan::is_alnum`, added for this and shared with the identifier and
example-label sites) and periods is exactly one of `ABBREVIATIONS`,
followed by a `Space` not followed by a `Cite` or `Note`: the space
becomes U+00A0 at the `Str`'s end, and a following `Str` joins it, again
and again. Nested lists of inlines first (emphasis of every kind,
quotations, links, images, spans, an inline note's paragraphs).

Cost: a text with no match is only scanned (no move, no copy); with
matches, one pass in place (read at `r`, kept at `w`), `truncate` at the
end; each `Str`'s trailing run is read twice at most.

`scripts/parse-diff` on all the above: the same, but `[Mr. x]{.c}` and
`a^[Mr. x]`, whose spans and notes were then stubs.

# example-markers: notes

Command: `printf '...' | pandoc -f markdown-latex_macros -t native`.
The contract's examples re-run: the same. Further, `@LABEL) x`:

| LABEL | marker? |
|---|---|
| `①`, `ⅻ`, `²`, `٣`, `ａ`, `aʼb` (U+02BC, Lm) | yes: numbers of any kind, letters of any kind |
| `क्ष` (with a virama, Mn) | no: marks are not label characters |
| `Ⓐ` (So), `a·b`, `a U+200B b` | no |
| `_`, `-`, `_-a`, `a_-b`, `a__b` | no: a `_` or `-` must be followed by a letter or digit |
| `_1` | yes |

So a label is Haskell's isAlphaNum (categories L and N) characters, each
`_` or `-` allowed only right before one of them; the label's end is
where that stops. The marker is `(@label)`, `@label)` or `@label.`
(`(@a. x` is none), the label possibly empty; what follows it is the
block parser's to check.

`example_label_end` decodes one character at a time from at most four
bytes (never the rest of the text: linear).

Checked with `scripts/parse-diff` on the contract's inputs and the ones
above: the same, but where pandoc reads a citation (`@a.b) z`, `(@a)x`,
`@क्ष) x`...): citations were then a stub. The two known failures
`pfm.example_lists:6` and `:8` pass and are off the list.

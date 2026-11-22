# inline-notes: notes

Command: `printf '...\n' | pandoc -f markdown-latex_macros -t native`.
The contract's examples re-run: the same. Further:

| input | pandoc |
|---|---|
| `a^[n](b c d` | all text: a `(` after `]` makes no note even when no link follows |
| `a^[n] (u)` | a note, then `(u)`: only right after `]` |
| `a^[n][zz]`, `a^[n][]` (undefined) | all text: a `[` after `]` makes no note either |
| `a^[n][r]` (defined), `a^[n](<b c>)`, `a^[n]()` | `a^` and a link |
| `a^[r]` (`[r]` defined) | a note: the shortcut reference is not looked at |
| `a^[n]{}`, `a^[n]{ }` | `a^` and a span; `^[a]{bad`: a note, then `{bad` |
| `^[^1]` (`[^1]` defined) | `Note [Str "^1"]`: inside, `^1` is text |
| `a^[n]^`, `a^[n] b^` | the note, then `^` as text: its `^` pairs with nothing |
| `a^[n]^[m]` | two notes |
| `*a ^[b* c] d*` | `Emph [a, Note [b*, c], d]`: emphasis crosses neither bracket |
| `a ^[b [c] d` | text |
| `^^^[n]`, `a^^[n]`, `x^a^[n]` | pandoc reads superscripts first (`Superscript []`...); pfm the note: the spec's decided deviation (`H^2^[n]`) |

Written: at a run of `^` followed by `[`, the run's last `^` belongs to
the possible note; the `^`s before it are read first as a run of their
own (so `H^2^^[n]`'s first closes `^2`). The note's `^` is pushed as it
would be read without inline notes (a one-`^` delimiter run with
superscript, else a `Str "^"` token), then a bracket that remembers that
token and delimiter. At its `]`: if `(`, `[` or attributes (with
bracketed_spans, `parse_attributes`) follow, it is no note and nothing
changes (the `^` may pair, `^[link](/foo)^`). Else it is a note: the
`^`'s token becomes `Skip`, its delimiter leaves the stack, and the
bracket's `prev_delim` is set below it, so that the emphasis inside the
note is matched above what was below the `^`. O(1) per `^` and `]`.

`scripts/parse-diff` on all the above and the contract's: the same but
the deviation and the citations (then a stub). The known failure
`pfm.implicit_figures:5` (an image in an inline note) passes and is off
the list.

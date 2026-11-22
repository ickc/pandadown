# line-blocks: notes

Command: `printf '...' | pandoc -f markdown-latex_macros -t json` (JSON,
not native squeezed: spaces inside code matter). The contract's examples
re-run: the same. Further:

| input | pandoc |
|---|---|
| `\|   *b*` | `Str "\160\160", Emph [b]`: indentation is no-break spaces in the text, read with it |
| `\|\t\ta` | six no-break spaces (tabs expanded first: `\|` + 7 spaces, one is the marker's) |
| `\| *a⏎  b*` | `Emph [a, Space, b]`: a continuation is read with its line |
| `\| *a⏎\| b*` | `Str "*a"`, `Str "b*"`: each `\|` line alone |
| `` \| `a⏎ b` `` / `` ⏎  b` `` / `` ⏎   b` `` | `Code "a b"`, `"a  b"`, `"a   b"` |
| `` \| `a ⏎   b` `` | `Code "a    b"`: the trailing space stays too |
| `\| <!-- x⏎     y -->` | `RawInline "<!-- x     y -->"` |
| `\| a\⏎ b` | `Str "a\160b"`; `\| a\⏎   b`: `Str "a\160", Space, Str "b"` (an escaped space) |
| `\| a\`, `\| a\\` | `Str "a\\"` (one backslash) both: a final backslash is a backslash |
| `\| x \⏎\| y\` | `[x, Space, Str "\\"]`, `[Str "y\\"]` |
| `\|    `, `\|`, `\|  ⏎\| a` | an empty line `[]` |
| `\| U+00A0` | `[Str "\160"]`: a typed no-break space is text |
| `\| a⏎  ⏎` | `[[a]]` |

So: after `|` one space is the marker's; the line's further leading
spaces become as many U+00A0 before its text (none for a line of
spaces, which is empty); a continuation line is appended with only the
line ending removed (its spaces and the previous line's trailing spaces
stay); spaces at the end go; an unescaped backslash at the end is
escaped (pandadown's inline parser would make it a hard break, pandoc's
reads it as text); the text is read as inlines from the `|` line's
number.

Not matched (not this site's): `|   ⏎  b` is, in pandoc, an empty line
block line and a paragraph `b`; pandadown's block parser (kept) takes
`  b` as the empty line's continuation, so the line is `[b]` here.

`scripts/parse-diff` on all the inputs above and the contract's: the
same, but that one. `pfm.line_blocks` passes but case 3 (a pipe table
then, another site's stub).

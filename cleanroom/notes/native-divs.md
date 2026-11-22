# native-divs: notes

Command: `printf '...' | pandoc -f markdown-latex_macros -t native`.
The contract's examples re-run: the same. Further:

| input | pandoc |
|---|---|
| `<div>⏎⏎para⏎<div>⏎⏎x⏎⏎</div>⏎</div>` | `Div [Plain para, Div [Para x]]`: only the last block before `</div>` is made a `Para` (the inner `Plain`, before `<div>`, stays) |
| `<div>⏎⏎para⏎<p>x</p>⏎⏎</div>` | `Div [Plain para, ...]` |
| `<div>⏎⏎para⏎` | `Div [Para para]` (closed at the end) |
| `  <div class="x">  ⏎⏎z⏎⏎   </div>   ` | `Div ("",[x],[]) [Para z]`: spaces around the tags |
| `<div⏎class="x">⏎⏎z⏎⏎</div>` | a div: a line ending inside the tag |
| `<div>⏎⏎> q⏎</div>`, `<div>⏎⏎- a⏎</div>` | divs around the quote, the list |

So one stack of open divs (attributes and blocks so far): an HTML block
that is one opening `div` tag (whitespace around it trimmed;
`scan_open_tag` reaches its end; not `/>`; `html_open_tag`'s name `div`)
opens one, unless the nesting cap is reached (`depth` + divs open ≥
`MAX_NESTING`); one that is a closing `</div>` (any case, spaces before
`>`) closes the innermost, its last block made `Para` if it is a
`Plain`; with none open it stays raw. Blocks go to the innermost open
div, or out at once when none is (the top level streams). `finish`
closes what is left, innermost first.

Checked with `scripts/parse-diff` on all the inputs above and the
contract's: the same, but `<div>⏎⏎<span>⏎⏎x⏎⏎</div>` (pfm reads `<span>`
as an HTML block, CommonMark's rule 7: the block parser's) and `<div/>`
(a decided deviation). `cargo test --test robustness`: passes.

# meta-strings: notes

Command: `printf -- '---\nk: VALUE\n---\n' | pandoc -f markdown-latex_macros -s -t json`,
the value of `k` (and `-f commonmark_x`). The contract's examples re-run:
the same. Further:

| VALUE | pandoc |
|---|---|
| `""`, `"  "` | `MetaInlines []` |
| `"\n"` | `MetaBlocks []` |
| `"x\n  "`, `"x\n\t"`, `"x\n \n"` | `MetaBlocks [Para x]`: a final line ending, then spaces or tabs |
| `" \n x"` | `MetaInlines [x]`: leading spaces and line endings dropped |
| `"- a\n\n  b\n- c\n  - d"` | `a, LineBreak, "bc", LineBreak, "-", Space, d`: an item's blocks with `LineBreak`s, items run together (`b` and `c` meld) |
| `"t\n:   d1\n:   d2\n\nu\n:   e\n\n    e2"` | `"t:", Space, "d1d2u:", Space, e, LineBreak, e2`: term, `:`, a space, definitions run together, items too |
| `"\| a \| b \|\n\|---\|---\|\n\| c \| *d*\n\ne"` | `"ab", LineBreak, c, Emph d, LineBreak, e`: cells run together, rows apart |
| `"```\nc\n```\ny"` | `Code "c", LineBreak, y` |
| `"> a\n>\n> b"` | `a, LineBreak, b` |
| `"# h\nx"` | `h, LineBreak, x` |
| `"![c](i.png)"` | `[Image]` (a figure's content) |

So: the contract's rule, as written; joining through `builder::Inlines`
(pandoc's `<>`), which melds the `Str`s that meet.

Checked with `scripts/parse-diff -s` (pfm and commonmark_x) on all the
above plus lists of strings and maps: the same, but where the two
parsers read the unterminated text differently, which is the parser's
(the contract says so): `- c⏎  - d` without a final line ending (pandoc:
two blocks in the item; pandadown: one paragraph), `| a⏎| b` (pandoc:
the second line text), `x\` (pandoc: a backslash; pandadown: a hard
break), a fenced code block whose closing fence ends the text (pandoc:
inline code). Pipe tables differed only because that site was then a
stub.

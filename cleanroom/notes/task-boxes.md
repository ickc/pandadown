# task-boxes: notes

Command: `printf '...' | pandoc -f markdown-latex_macros -t native`.
The contract's examples re-run: the same. Further:

| input | pandoc's first block |
|---|---|
| `- [ ]⏎  b` | `Str "[", Space, Str "]", SoftBreak, Str "b"`: no box before a soft break |
| `- [ ]\⏎  b`, `- [x]\⏎  b` | no box before a line break |
| `- [ ]b` | `Str "[", Space, Str "]b"` |
| `- [ ] ` | `Str "☐"` (the trailing space is gone already) |
| `- [x]*e*` | `Str "[x]", Emph` |
| `- [x] [ ] a` | `☒, Space, Str "[", Space, Str "]", ...`: only the first |
| `- [ ] [x]` | `☐, Space, Str "[x]"` |
| `- [ ] a⏎⏎- b` | `Para [☐, Space, a]`: a `Para` too |
| `- [ ]{.c} a` | a span: not a box (the inline parser's reading) |
| `- [x](/u) a`, `- [x][y]` | links: not a box |

So: the first block, `Plain` or `Para`, beginning with `Str "["`,
`Space`, `Str "]"` (☐) or with `Str "[x]"`/`Str "[X]"` (☒), followed by
a `Space` or by nothing, has those inlines replaced by one `Str` of the
box. All of the above and the contract's cases are the same in
`scripts/parse-diff`; `pfm.task_lists` passes whole.

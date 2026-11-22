# unique-identifiers: notes

Command: `printf '...' | pandoc -f markdown-latex_macros -t json` (and
`+ascii_identifiers`), the headings' identifiers in order. The
contract's examples re-run: the same. Further:

| input | pandoc |
|---|---|
| `# a⏎⏎# a {#a-1}⏎⏎# a` | `a, a-1, a-2` |
| `# a-1⏎⏎# a⏎⏎# a` | `a-1, a, a-2` (an automatic `a-1` counts too) |
| `# x {#a-1}⏎⏎# a⏎⏎# a⏎⏎# a` | `a-1, a, a-2, a-3` |
| `# x {#section}⏎⏎# 1` | `section, section-1` |
| `# x {#ä}⏎⏎# Ä`, +ascii | `ä, a` (the explicit one is compared as written) |
| `# x {#a}⏎⏎# Ä`, +ascii | `a, a-1` |

So a set of the identifiers given; an empty base is `section`; a base
taken gets the first `-N` not taken. Each base keeps the next suffix to
try: since nothing is ever freed, every suffix below it stays taken, and
thousands of alike headings cost one step each (`pathological`'s "alike
headings"). The `ascii` argument needs nothing: both recipes hand over
an ASCII base already.

Checked with `scripts/parse-diff` on the identifier battery (see
pandoc-identifiers.md), the same once explicit attributes could be read
(they need pfm-attributes, then a stub).

# compact-lists: notes

The rule is the contract's (from `tests/data/pandoc/core.md`'s prose);
the experiments confirmed it through `scripts/parse-diff` (pandoc
`-f markdown-latex_macros` against pandadown), each the same:

- `- a⏎- b⏎⏎x⏎` (one `Para`, the last block: made `Plain`)
- `- a⏎⏎- b⏎`, `- a⏎- b⏎⏎  c⏎- d⏎`, `- a⏎⏎  b⏎- c⏎` (loose: every `Plain` a `Para`)
- `- a⏎  - b⏎- c⏎` (the sublist is decided on its own)
- `- a⏎⏎  ```⏎  x⏎  ```⏎- b⏎` (a fence after a paragraph makes it a `Para`: loose)
- `1. a⏎2. b⏎⏎⏎# h⏎`; `- a⏎-⏎- b⏎⏎` (an empty item); `-⏎` (one empty item)
- `- a⏎  ```⏎  x⏎  ```⏎⏎` (`Para a` before the fence; no `Plain` to change)

(`- a⏎- b⏎  <div>⏎⏎` differed only in the `<div>`, the native-divs site's,
then a stub.)

Linear: one count, then at most one pass over the items' blocks.

## Figures (found with implicit-figures)

`- ![c](a.png)⏎⏎- b⏎` is, in pandoc, `[Figure], [Plain b]`: the image's
paragraph is a figure before the list is made tight, so it is no `Para`
for the rule, and `b` (the only one, the last) becomes `Plain`. With
`-implicit_figures` the list is loose (`Para`, `Para b`). Also
`- a⏎⏎- ![c](a.png)⏎` gives `[Para a], [Figure]`, and
`- ![c](a.png)⏎⏎  ![d](b.png)⏎- y` two figures and `Plain y`.

pandadown makes figures after the lists, so `tighten_items` was given one
argument, `figures` (implicit_figures on), passed by its caller in
`Converter::list`: with it, a paragraph that is an image alone with a
description is not counted (and not made `Plain` when last). This is the
one change to a stub's signature. Checked with `scripts/parse-diff`, with
and without `implicit_figures`, on the cases above: the same.

# note-numbers: notes

Command: `printf '...' | pandoc -f markdown-latex_macros -t json | python3 cites.py`
(the citations contract's script). The contract's examples re-run: the
same (all through pandadown too). Further, the numbers in order:

| input | pandoc |
|---|---|
| `[see^[n] @a] @z` | a2 z3: a note in a prefix counts |
| `[@a^[n]] @z` | a2 z3: in a suffix too |
| `[@a, x @b; @c, y @d] @z` | a2 c3 (b2 d3) z4: one count for the `Cite`, each citation takes the count after its own prefix and suffix |
| `@a [x^[n]] @z`, `-@a [x^[n]] @z` | a1 z2: an author-in-text citation takes the count before its brackets, and what they count is forgotten |
| `@a [x^[n]; @b] @z`, `@a [x; @b^[n]] @z` | a1 b2 z2 |
| `@a [x; @b, y @c] @z`, `@a [@b, y @c] @z` | a1 b2 c2 z2 |
| `@a [x @b] @z` | a1 b1 z2 |
| `[x @a](u) @b [y @c](v) @d` | a1 b1 c2 d2: an inline link's count is forgotten after it |
| `[x ^[n @a] @b](u) @c`, `[x ^[n]](u) @c` | a1 b2 c1; c1: notes in it too |
| `[![i @a](p.png) @b](u) @c` | a1 b2 c1 |
| `[x @a](u "t") @b`, `*[x @a](u)* @b` | a1 b1 |
| `![c @a](i.png) @b` (not alone) | a1 b2: an image's count goes on |
| `![c @a](i.png)⏎⏎@b` (a figure) | a1 a1 b2: caption and image share |
| `[@a, x [y @b](u)] @z` | a1 b2 z2 (the link in the suffix forgets) |
| `x[^1] y[^1] @c⏎⏎[^1]: @a` | each reference a note: a1 a2 c3 |
| `[@a] ^[x ^[y @b] @c] @d` | a1 b3 c4 d5: pandoc numbers notes in notes; pfm does not (the contract's accepted difference) |

So, written: a count, from the metadata (its keys in the map's order)
to the body. A note outside notes adds one, and every citation inside it
(nested notes too) takes its number. A `Cite` outside notes adds one;
then each citation's prefix and suffix are counted, and it takes the
count after them; but an author-in-text `Cite` (its text begins with
`@`) gives its first citation the count before its brackets, and the
count after it is what it was before them. An inline link's text is
counted, then the count is put back. A figure's caption is counted, its
image's description counted again from the same start. A forward
reference to an example (hash `-n`) counts as a citation and becomes
`Str "n"`, melded with the `Str`s around it (`builder::Inlines`).

Inline or reference link: pandoc's AST does not tell them apart, so the
inline parser (kept code, changed: `Bracket::inline_link`, set where an
inline destination is read) marks an inline link, in pfm with
citations, with an attribute whose key is U+FDD1 (no syntax makes one);
the note numbers take it off every link they meet. Every pfm reading
with citations goes through `NoteNumbers::blocks` (`convert_each`), the
writer's read-backs too, so the mark never shows.

`scripts`-style comparison (both sides through `cites.py`) on the
contract's examples and all of the above: the same, but `@a [^[n] @b]`
(pfm's parser takes `[^` for a footnote's and reads no brackets after the
key: the parser's, kept). The known failure `pfm.citations:42` passes
and is off the list.

Since 2026-12-17 (Kolen, 2026-12-16; DEVIATIONS.md, 58): pfm counts in
document order, an inline link's text as a reference link's, so the mark
and `Bracket::inline_link` are gone; `pfm.citations` shows pandoc's
reading as a deviation.

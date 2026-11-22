# implicit-figures: notes

Commands: `printf '...' | pandoc -f markdown-latex_macros -t native`, and
`-f commonmark_x+implicit_figures`. The contract's examples re-run: the
same. Further (markdown):

| input | pandoc |
|---|---|
| `![](a.png){alt=x}` | no figure: the description in brackets must be non-empty |
| `![c](a.png){alt=""}` | a figure, the image's description empty |
| `![c](a.png){#i .k alt=x alt=y latex-placement=h latex-placement=t}` | `Figure ("i",[],[latex-placement=h])`, image `("",[k],[])` described `x`: the first of each, all removed |
| `![c](a.png){alt="*e*"}` | description `Str "*e*"`: the text as words, not parsed |
| a pipe table cell `![c](a.png)` | no figure (markdown and commonmark_x) |
| a grid table cell `![c](a.png)` | a figure |
| `![c](a.png)⏎<div>⏎</div>` | a figure (the `Plain` before HTML) |
| `- ![c](a.png)⏎  - x` | a figure, then the sublist |
| `::: d⏎![c](a.png)⏎:::` | a figure in the div |
| `<span>![c](a.png)</span>` | no figure |
| commonmark_x: `- ![c](a.png)⏎- b` | no figure (`Plain`); `- ![c](a.png)⏎⏎- b`: a figure |
| commonmark_x: `![c](a.png)⏎<div>` | a figure (a `Para` there) |

So: `Para` (both readings) or `Plain` (markdown) whose inlines are one
`Image` with a non-empty description becomes `Figure (id) (Caption
Nothing [Plain description]) [Plain [Image]]`, the image without its
identifier; markdown also takes the first `alt` attribute as the image's
description (`builder::text_pieces`) and the first `latex-placement` as
the figure's only attribute, dropping every `alt` and `latex-placement`
from the image. The walk goes through block quotes, divs, list items
and definitions, but not into tables (grid cells are converted, and
given to this function, on their own; pipe cells are inlines) nor into
any inline (so not into notes: a note's blocks get their own call; an
inline note's text is no paragraph, which is what the known failure
`pfm.implicit_figures:5` needs).

The list tightness interplay is in compact-lists.md (one argument added).

Checked with `scripts/parse-diff` (pfm, pfm-implicit_figures and
commonmark_x+implicit_figures) on all the above: the same, but where the
`<div>` needed native-divs, then a stub.

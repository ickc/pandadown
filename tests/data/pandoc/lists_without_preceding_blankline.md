## Lists without preceding blank line (extension)

Without `lists_without_preceding_blankline` (off in pfm), a list does not
interrupt a paragraph, except a list item's: there a sublist (or the next
item) may start right after the text. With it, as in CommonMark, a list
may interrupt any paragraph. The examples here are read with it on; the
same input without it is in `core.md`. The expected outputs are `pandoc
-f markdown-latex_macros+lists_without_preceding_blankline`'s.

```````````````````````````````` example checked
text
- a list
.
<p>text</p>
<ul>
<li>a list</li>
</ul>
````````````````````````````````

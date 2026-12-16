## Blank before header (extension)

With `blank_before_header` (off in pfm, as commonmark_x reads; on, pandoc's
markdown's dialect: Kolen, 2026-12-16), an ATX heading does not
interrupt a paragraph: the line is part of the paragraph. (CommonMark lets
a heading interrupt one.) The expected outputs are `pandoc -f
markdown-latex_macros`'s.

```````````````````````````````` example checked
text
# not a heading

> a
# not a heading either

- a
  # nor this
.
<p>text
# not a heading</p>
<blockquote>
<p>a
# not a heading either</p>
</blockquote>
<ul>
<li>a
# nor this</li>
</ul>
````````````````````````````````

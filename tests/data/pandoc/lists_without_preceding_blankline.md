## Lists without preceding blank line (extension)

With `lists_without_preceding_blankline` (on in pfm, as commonmark_x
reads: Kolen, 2026-12-16), a list may interrupt any paragraph, as in
CommonMark. Without it (pandoc's markdown's dialect), a list does not
interrupt a paragraph, except a list item's: there a sublist (or the next
item) may start right after the text. The expected outputs are `pandoc
-f markdown-latex_macros+lists_without_preceding_blankline`'s, which
commonmark_x's agree with.

```````````````````````````````` example checked
text
- a list
.
<p>text</p>
<ul>
<li>a list</li>
</ul>
````````````````````````````````

A list ends a definition's paragraph too, at any indentation below the
definition's content (pandoc's markdown and commonmark_x alike):

```````````````````````````````` example checked
a
: b
1. c
.
<dl>
<dt>a</dt>
<dd>
b
</dd>
</dl>
<ol type="1">
<li>c</li>
</ol>
````````````````````````````````

```````````````````````````````` example checked
a
  ~ b
   3. c
.
<dl>
<dt>a</dt>
<dd>
b
</dd>
</dl>
<ol start="3" type="1">
<li>c</li>
</ol>
````````````````````````````````

```````````````````````````````` example checked
a
  ~ b
- c
.
<dl>
<dt>a</dt>
<dd>
b
</dd>
</dl>
<ul>
<li>c</li>
</ul>
````````````````````````````````

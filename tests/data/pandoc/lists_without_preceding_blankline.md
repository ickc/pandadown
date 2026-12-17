## Lists without preceding blank line (extension)

With `lists_without_preceding_blankline` (on in pfm, as commonmark_x
reads: Kolen, 2026-12-16), a list may interrupt any paragraph, as in
CommonMark. Without it (pandoc's markdown's dialect), a list does not
interrupt a paragraph, except a list item's: there a sublist (or the next
item) may start right after the text. The expected outputs are `pandoc
-f markdown-latex_macros+lists_without_preceding_blankline`'s, which
commonmark_x's agree with; with the extension off (marked `format=` in the
examples), `pandoc -f markdown-lists_without_preceding_blankline`'s.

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

### Off (pandoc's markdown's dialect)

With the extension off (`pfm-lists_without_preceding_blankline`), a bullet
or an ordered list (of any number, and any marker) is not read right after
a line of a paragraph: the line is part of the paragraph.

```````````````````````````````` example checked format=pfm-lists_without_preceding_blankline
text
- not a list

text
1. nor this

text
2. nor this

text
* nor this
+ nor this
.
<p>text
- not a list</p>
<p>text
1. nor this</p>
<p>text
2. nor this</p>
<p>text
* nor this
+ nor this</p>
````````````````````````````````

Nor does a `#` item (fancy_lists), of any delimiter (pandoc's markdown, with blank_before_header off as in pfm, ends the paragraph at a line that begins with `#`: DEVIATIONS.md, 57):

```````````````````````````````` example deviation 57 format=pfm-lists_without_preceding_blankline
text
#. not this
#) nor this
(#) nor this
.
<p>text
#. not this
#) nor this
(#) nor this</p>
.
text
\#. not this
\#) nor this
(#) nor this
````````````````````````````````

After a blank line, or a block that is not a paragraph (a heading, a fenced code block), the list starts as usual:

```````````````````````````````` example checked format=pfm-lists_without_preceding_blankline
text

- a list

# heading
- another

```
code
```
1. and another
.
<p>text</p>
<ul>
<li>a list</li>
</ul>
<h1 id="heading">heading</h1>
<ul>
<li>another</li>
</ul>
<pre><code>code</code></pre>
<ol type="1">
<li>and another</li>
</ol>
````````````````````````````````

Right after the text of a list item, a sublist (bullet or ordered) starts, and the next item does, as in CommonMark; but a list does not interrupt the paragraph of a block quote:

```````````````````````````````` example checked format=pfm-lists_without_preceding_blankline
- a
  - sub
  1. ordered sub
- b
  text
  - c
  - d

> quote
> - not a list
.
<ul>
<li>a
<ul>
<li>sub</li>
</ul>
<ol type="1">
<li>ordered sub</li>
</ol></li>
<li>b
text
<ul>
<li>c</li>
<li>d</li>
</ul></li>
</ul>
<blockquote>
<p>quote
- not a list</p>
</blockquote>
````````````````````````````````

A line after a list item's text that is not a marker goes on with the item; a marker then starts the next item, as before:

```````````````````````````````` example checked format=pfm-lists_without_preceding_blankline
- a
b
- c
.
<ul>
<li>a
b</li>
<li>c</li>
</ul>
````````````````````````````````

A list with up to three spaces of indentation does not interrupt a paragraph either; a lone `-` under text is a setext underline, as in CommonMark:

```````````````````````````````` example checked format=pfm-lists_without_preceding_blankline
text
   - indented

other
-
.
<p>text
- indented</p>
<h2 id="other">other</h2>
````````````````````````````````

With the extension on (pfm's default, as commonmark_x), a bullet list and an ordered list that starts at 1 start a list after a line of text, in a block quote too:

```````````````````````````````` example checked
text
- a list

text
1. another

> quote
> - a list
.
<p>text</p>
<ul>
<li>a list</li>
</ul>
<p>text</p>
<ol type="1">
<li>another</li>
</ol>
<blockquote>
<p>quote</p>
<ul>
<li>a list</li>
</ul>
</blockquote>
````````````````````````````````

CommonMark's own rule stays: an ordered list that starts at another number does not interrupt a paragraph (pandoc's markdown, with the extension on, makes it a list; commonmark_x does not, and neither does pfm):

```````````````````````````````` example checked oracle=commonmark_x
text
2. not a list
.
<p>text
2. not a list</p>
````````````````````````````````

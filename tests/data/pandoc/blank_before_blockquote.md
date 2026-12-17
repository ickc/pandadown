## Blank before blockquote (extension)

With `blank_before_blockquote` (off in pfm, as commonmark_x reads; on, pandoc's
markdown's dialect: Kolen, 2026-12-16), a block quote does not
interrupt a paragraph, nor a list item's: the `>` line is part of the
paragraph. Everything else about block quotes is CommonMark's. The expected outputs are
`pandoc -f markdown-latex_macros`'s (with the extension on).

```````````````````````````````` example checked
text
> not a quote

- a
  > nor this
.
<p>text
&gt; not a quote</p>
<ul>
<li>a
&gt; nor this</li>
</ul>
````````````````````````````````

After a blank line, a block quote starts as usual, and so does one in a list item that has it for its first line:

```````````````````````````````` example checked
text

> a quote

- > in an item
- b

  > after a blank line
.
<p>text</p>
<blockquote>
<p>a quote</p>
</blockquote>
<ul>
<li><blockquote>
<p>in an item</p>
</blockquote></li>
<li><p>b</p>
<blockquote>
<p>after a blank line</p>
</blockquote></li>
</ul>
````````````````````````````````

Only a paragraph is not interrupted. A block quote starts right after a heading, a fenced code block or a thematic break, or after another block quote that a blank line has ended:

```````````````````````````````` example checked
# h
> a

```
c
```
> b

---
> c
.
<h1 id="h">h</h1>
<blockquote>
<p>a</p>
</blockquote>
<pre><code>c</code></pre>
<blockquote>
<p>b</p>
</blockquote>
<hr />
<blockquote>
<p>c</p>
</blockquote>
````````````````````````````````

This holds inside a block quote: a `>` after the quote's paragraph is its text, and after a blank line (`>` alone) it is a quote in the quote:

```````````````````````````````` example checked
> a
> > not nested

> b
>
> > nested
.
<blockquote>
<p>a
&gt; not nested</p>
</blockquote>
<blockquote>
<p>b</p>
<blockquote>
<p>nested</p>
</blockquote>
</blockquote>
````````````````````````````````

A line without the marker still continues the paragraph of a block quote (laziness), and a `>` that goes on with a quote's paragraph, as before the paragraph's other lines, is its marker:

```````````````````````````````` example checked
> a
b
> c
.
<blockquote>
<p>a
b
c</p>
</blockquote>
````````````````````````````````

The line that is not a quote is the paragraph's, whatever the indentation of the `>` (up to three spaces, more would be code) and whether a space follows it or not:

```````````````````````````````` example checked
text
   > indented
>no space
.
<p>text
&gt; indented
&gt;no space</p>
````````````````````````````````

Off (pfm's default, as commonmark_x), a block quote interrupts a paragraph and a list item's, as CommonMark's:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
text
> a quote

- a
  > in the item
.
<p>text</p>
<blockquote>
<p>a quote</p>
</blockquote>
<ul>
<li>a
<blockquote>
<p>in the item</p>
</blockquote></li>
</ul>
````````````````````````````````

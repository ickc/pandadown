## Blank before header (extension)

With `blank_before_header` (off in pfm, as commonmark_x reads; on, pandoc's
markdown's dialect: Kolen, 2026-12-16), an ATX heading does not
interrupt a paragraph: the line is part of the paragraph. (CommonMark lets
a heading interrupt one.) Only the ATX heading is concerned: it has to
follow a blank line, the start of the document, of a block quote or of a
list item, or a block that is not a paragraph. The expected outputs are `pandoc -f
markdown-latex_macros`'s (with the extension on).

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

After a blank line a heading is a heading, in a block quote, a list item or at the top. Headings may follow each other, and follow a block that is not a paragraph (a fenced code block here) without a blank line:

```````````````````````````````` example checked
text

# heading

# one
# two

```
code
```
# three

> a
>
> # in a quote

- c

  # in an item
.
<p>text</p>
<h1 id="heading">heading</h1>
<h1 id="one">one</h1>
<h1 id="two">two</h1>
<pre><code>code</code></pre>
<h1 id="three">three</h1>
<blockquote>
<p>a</p>
<h1 id="in-a-quote">in a quote</h1>
</blockquote>
<ul>
<li><p>c</p>
<h1 id="in-an-item">in an item</h1></li>
</ul>
````````````````````````````````

A heading's marker is read as before (CommonMark's: a space after the `#`s, up to three spaces of indentation), but a line that is no heading is a paragraph's whatever it looks like: closing `#`s, indentation, and a heading after a hard line break are text:

```````````````````````````````` example checked
text
## closed ##
 # indented
#no space
a\
# after a break
.
<p>text
## closed ##
# indented
#no space
a<br />
# after a break</p>
````````````````````````````````

The setext underline is not an ATX heading: it still makes the paragraph's line a heading:

```````````````````````````````` example checked
text
---

# real heading
.
<h2 id="text">text</h2>
<h1 id="real-heading">real heading</h1>
````````````````````````````````

A blank line ends the paragraph, so a heading after the line that was no heading is one:

```````````````````````````````` example checked
a
# b

# c
.
<p>a
# b</p>
<h1 id="c">c</h1>
````````````````````````````````

Off (pfm's default, as commonmark_x), a heading interrupts a paragraph, a block quote's and a list item's, as CommonMark's:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
text
# a heading

> a
# a heading

- a
  # in the item
.
<p>text</p>
<h1 id="a-heading">a heading</h1>
<blockquote>
<p>a</p>
</blockquote>
<h1 id="a-heading-1">a heading</h1>
<ul>
<li>a
<h1 id="in-the-item">in the item</h1></li>
</ul>
````````````````````````````````

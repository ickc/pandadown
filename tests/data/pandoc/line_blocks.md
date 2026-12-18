## Line blocks (extension)

With `line_blocks` (on in pfm), lines that begin with `|` and a space
are a `LineBlock`: each a line of its own, with the spaces after `| `
kept (as non-breaking spaces). A line that begins with a space goes on
the line before it, even a line of only spaces; `|` alone is an empty
line. A line block does not
interrupt a paragraph, and a pipe table's header comes first. These
examples exercise the rules of pandoc's MANUAL ("Line blocks"); the expected outputs are
`pandoc -f markdown-latex_macros`'s.

```````````````````````````````` example checked
| A heron stood in the shallows
| Still as a post in the rain.
|    The fish did not notice
|        Until it was late
| And the heron flew off again

| 14 Quay Lane
| Harbourtown, ZZ 00123
.
<div class="line-block">A heron stood in the shallows<br />
Still as a post in the rain.<br />
   The fish did not notice<br />
       Until it was late<br />
And the heron flew off again</div>
<div class="line-block">14 Quay Lane<br />
Harbourtown, ZZ 00123</div>
````````````````````````````````

```````````````````````````````` example checked
| The Honourable Society of Amateur Lighthouse Keepers Limited,
  Northern Branch.
| 14 Quay Lane
|
| *Harbourtown*, ZZ 00123
.
<div class="line-block">The Honourable Society of Amateur Lighthouse Keepers Limited, Northern Branch.<br />
14 Quay Lane<br />
<br />
<em>Harbourtown</em>, ZZ 00123</div>
````````````````````````````````

```````````````````````````````` example checked
| a | b |
|---|---|

| a | b |

text
| not a line block
.
<table>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
</tbody>
</table>
<div class="line-block">a | b |</div>
<p>text
| not a line block</p>
````````````````````````````````

A line begins with `|` and a space: `|a` is text, and so is a `|` after other text. A line may hold any inlines (they are read as in a paragraph, the line breaks being the block's); a pipe at the end of the line is text, and no table is made of the lines:

```````````````````````````````` example checked
|a
|b

| *a* `b` [c](/u) $d$ \* &amp; <b>x</b>
| ![i](/i) and a pipe |

text
| not a line
.
<p>|a
|b</p>
<div class="line-block"><em>a</em> <code>b</code> <a href="/u">c</a> <span class="math inline">\(d\)</span> * &amp; <b>x</b><br />
<img src="/i" alt="i" /> and a pipe |</div>
<p>text
| not a line</p>
````````````````````````````````

The spaces after `| ` are kept, as no-break spaces, and so is a tab (as the spaces to the next tab stop): indentation is part of the line. A line that begins with a space (or a tab) goes on the line before it, joined with one space, however it is indented; a `|` there is text:

```````````````````````````````` example checked
|  indented
|    more
|	tab

| a
 b
  c
	d
   | e
.
<div class="line-block"> indented<br />
   more<br />
  tab</div>
<div class="line-block">a b c d | e</div>
````````````````````````````````

`|` alone is an empty line, first, last or between; hard line breaks are not needed and a line ending the way a hard break does keeps its characters:

```````````````````````````````` example checked
|
| a
|
| b  
| c\
|
.
<div class="line-block"><br />
a<br />
<br />
b<br />
c\<br />
</div>
````````````````````````````````

A line of only spaces or tabs begins with a space, so it goes on the line before, adding nothing; only an empty line (in a block quote, one with nothing after `>` and its space) ends the block:

```````````````````````````````` example checked
| a
 
| b
	
  c

> | d
>  
> | e
.
<div class="line-block">a<br />
b c</div>
<blockquote>
<div class="line-block">d<br />
e</div>
</blockquote>
````````````````````````````````

Nothing goes on an empty line (`|` alone, or with spaces): a line that begins with a space after one ends the block, and begins a paragraph:

```````````````````````````````` example checked
| a
|
  c
| d
.
<div class="line-block">a<br />
</div>
<p>c
| d</p>
````````````````````````````````

A line block ends at a blank line, or at a line that does not begin with `|` or a space: a paragraph's text, a heading or a list. It does not take the line after it as a lazy line, in a block quote or a list item either (DEVIATIONS.md, 53). Two blocks with a blank line between are two blocks:

```````````````````````````````` example checked
| a
text

| b
# h

| c
- d

| e

| f

> | g
> | h

- | i
  | j
.
<div class="line-block">a</div>
<p>text</p>
<div class="line-block">b</div>
<h1 id="h">h</h1>
<div class="line-block">c</div>
<ul>
<li>d</li>
</ul>
<div class="line-block">e</div>
<div class="line-block">f</div>
<blockquote>
<div class="line-block">g<br />
h</div>
</blockquote>
<ul>
<li><div class="line-block">i<br />
j</div></li>
</ul>
````````````````````````````````

In a definition list, a line followed by a definition (after blank lines
too) is the list's next term, not a line block, as pandoc's markdown
reads it; so for a raw TeX block:

```````````````````````````````` example
term
: one

| two
: three

\four

: five
.
<dl>
<dt>term</dt>
<dd>
one
</dd>
<dt>| two</dt>
<dd>
three
</dd>
<dt></dt>
<dd>
<p>five</p>
</dd>
</dl>
````````````````````````````````

Off, the lines are a paragraph's (the `|` and the line endings kept):

```````````````````````````````` example checked oracle=commonmark_x format=pfm-line_blocks
| a
| b
.
<p>| a
| b</p>
````````````````````````````````

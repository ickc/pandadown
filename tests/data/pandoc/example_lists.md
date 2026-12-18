## Example lists (extension)

With `example_lists` (on in pfm), `@` as a list's number (`(@)`, `@.`,
`@)`) makes an example list: its items are numbered one after another
through the whole document, across lists. An example may have a label,
`(@ice)`, letters and digits with `_` or `-` between; `@ice` in text
is then the example's number. A label from earlier in the document is
never a citation; one from later is, unless nothing in brackets follows
it (as pandoc reads them). In a citation's brackets, a label is a
citation's key, from earlier or later. These examples exercise the rules
of pandoc's MANUAL ("Numbered example lists"); the expected outputs are
`pandoc -f markdown-latex_macros`'s.

```````````````````````````````` example checked
(@)  Water boils at a lower heat up a mountain.
(@)  Salt water freezes below zero.

Both are about pressure or solutes.

(@)  Ice floats on water.
.
<ol class="example" type="1">
<li>Water boils at a lower heat up a mountain.</li>
<li>Salt water freezes below zero.</li>
</ol>
<p>Both are about pressure or solutes.</p>
<ol start="3" class="example" type="1">
<li>Ice floats on water.</li>
</ol>
````````````````````````````````

```````````````````````````````` example
(@ice)  Ice is lighter than water.

As (@ice) shows, ...
.
<ol class="example" type="1">
<li>Ice is lighter than water.</li>
</ol>
<p>As (1) shows, …</p>
````````````````````````````````

A reference before its label, read as the number, counts for no
citation's note number: here `@later [page 3]` is the first citation
(pandoc's markdown, which read the reference as a citation first,
counts it: DEVIATIONS.md, 64).

```````````````````````````````` example deviation 64
See @later and @later [page 3].

(@first) one
@later. two
.
<p>See 2 and <span class="citation" data-cites="later">@later [page 3]</span>.</p>
<ol class="example" type="1">
<li>one</li>
</ol>
<ol start="2" class="example" type="1">
<li>two</li>
</ol>
.
See 2 and @later [page 3].

(@first) one
@later. two
````````````````````````````````

```````````````````````````````` example deviation 64
See (@a) and [@b].

(@a) x
.
<p>See (1) and <span class="citation" data-cites="b">[@b]</span>.</p>
<ol class="example" type="1">
<li>x</li>
</ol>
.
See (1) and [@b].

(@a) x
````````````````````````````````

In brackets, a label is a citation's key:

```````````````````````````````` example
(@a) x

See [@a] and [see @a, page 3] and @a [@b].
.
<ol class="example" type="1">
<li>x</li>
</ol>
<p>See <span class="citation" data-cites="a">[@a]</span> and <span class="citation" data-cites="a">[see @a, page 3]</span> and 1 <span class="citation" data-cites="b">[@b]</span>.</p>
````````````````````````````````

```````````````````````````````` example
See [@a] and [see @a, page 3].

(@a) x
.
<p>See <span class="citation" data-cites="a">[@a]</span> and <span class="citation" data-cites="a">[see @a, page 3]</span>.</p>
<ol class="example" type="1">
<li>x</li>
</ol>
````````````````````````````````

Where no citation can be, after a word or right after emphasis, a
reference is the number, its label from before or later; `-@a` is `-`
and the number after its label, and before it the number alone (a
citation first, its `-` dropped, then the number), as pandoc's markdown
reads them (#109):

```````````````````````````````` example
See -@a, x@a and *y*@a.

(@a) x

See -@a, x@a and *y*@a.
.
<p>See 1, x1 and <em>y</em>1.</p>
<ol class="example" type="1">
<li>x</li>
</ol>
<p>See -1, x1 and <em>y</em>1.</p>
````````````````````````````````

An item `#` (`(#)`, `#.`, `#)`, the list's delimiter) goes on an example
list and takes no number, and a label used again takes its number again
(the list then starts at it):

```````````````````````````````` example checked
(@x) a
(#) b
(@) c

Text.

(@x) d
(@) e

Text.

(@) f
.
<ol class="example" type="1">
<li>a</li>
<li>b</li>
<li>c</li>
</ol>
<p>Text.</p>
<ol class="example" type="1">
<li>d</li>
<li>e</li>
</ol>
<p>Text.</p>
<ol start="4" class="example" type="1">
<li>f</li>
</ol>
````````````````````````````````

Different delimiters make different lists, and a decimal list is another
list:

```````````````````````````````` example checked
@x. one
@y) two
1. three
.
<ol class="example" type="1">
<li>one</li>
</ol>
<ol start="2" class="example" type="1">
<li>two</li>
</ol>
<ol type="1">
<li>three</li>
</ol>
````````````````````````````````

A citation's key that begins as an example's marker (`@a.b`, first on a
line, with no space after the `.`) is no marker, and no label for a
list after it:

```````````````````````````````` example
@a.b x

1. y
.
<p><span class="citation" data-cites="a.b">@a.b</span> x</p>
<ol type="1">
<li>y</li>
</ol>
````````````````````````````````

### An item's later lines

An example item's later lines are its own from the fourth column of its
container, whatever the width of its marker or its indentation (as
pandoc's markdown reads them; other lists' items go by where their text
begins, as CommonMark's). So a paragraph after a blank line, or a list
right after the text, indented four spaces under `(@a)` or `@later.`, is
the item's:

```````````````````````````````` example
(@a) x

    y
.
<ol class="example" type="1">
<li><p>x</p>
<p>y</p></li>
</ol>
````````````````````````````````

```````````````````````````````` example
@later. two
    - x
.
<ol class="example" type="1">
<li>two
<ul>
<li>x</li>
</ul></li>
</ol>
````````````````````````````````

```````````````````````````````` example
  (@a) x

    y

        z
.
<ol class="example" type="1">
<li><p>x</p>
<p>y</p>
<pre><code>z</code></pre></li>
</ol>
````````````````````````````````

And under `@.`, three spaces are not enough:

```````````````````````````````` example
@. x

   y
.
<ol class="example" type="1">
<li>x</li>
</ol>
<p>y</p>
````````````````````````````````

### Labels

A label may begin with `_` or `-` (followed by a letter or digit), but
may not end with one or have two together.

```````````````````````````````` example checked
@_a) x
@-a) y
.
<ol class="example" type="1">
<li>x</li>
<li>y</li>
</ol>
````````````````````````````````

```````````````````````````````` example
@a-) y
@a--b) z
@-) w
.
<p><span class="citation" data-cites="a">@a</span>-) y
<span class="citation" data-cites="a">@a</span>–b) z
@-) w</p>
````````````````````````````````

```````````````````````````````` example checked
(@é) x
(@中2) y

See (@é) and (@中2).
.
<ol class="example" type="1">
<li>x</li>
<li>y</li>
</ol>
<p>See (1) and (2).</p>
````````````````````````````````

A citation's key that goes on past a label (`@a:b`, `@a/b`, `@a.b`, with
a label `a`) is a citation, where one can be; a label only when it is
the whole key (`@a.` ends the sentence), or where no citation can be:

```````````````````````````````` example
(@a) x

@a:b @a/b @a.b @a. x@a:b -@a:b
.
<ol class="example" type="1">
<li>x</li>
</ol>
<p><span class="citation" data-cites="a:b">@a:b</span> <span class="citation" data-cites="a/b">@a/b</span> <span class="citation" data-cites="a.b">@a.b</span> 1. x1:b <span class="citation" data-cites="a:b">@a:b</span></p>
````````````````````````````````

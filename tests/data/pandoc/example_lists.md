## Example lists (extension)

With `example_lists` (on in pfm), `@` as a list's number (`(@)`, `@.`,
`@)`) makes an example list: its items are numbered one after another
through the whole document, across lists. An example may have a label,
`(@ice)`, letters and digits with `_` or `-` between; `@ice` in text
is then the example's number. A label from earlier in the document is
never a citation; one from later is, unless nothing in brackets follows
it (as pandoc reads them). These examples exercise the rules of pandoc's
MANUAL ("Numbered example lists"); the expected outputs are `pandoc -f
markdown-latex_macros`'s.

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

```````````````````````````````` example checked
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

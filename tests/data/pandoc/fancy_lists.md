## Fancy lists: `#` markers (extension)

<!-- oracle: markdown -->

commonmark_x's fancy_lists (`../ext/fancy_lists.md`) gives ordered lists
letters, roman numerals and parentheses. pandoc's markdown adds one
marker, which pfm reads too: `#`, an item numbered by the writer, as
`#.`, `#)` or `(#)`. A list that begins with one has no style of its own
(pandoc's `DefaultStyle`) and starts at 1; it goes on with `#` or with a
number:

```````````````````````````````` example checked
#. one
#. two
5. three

#) a

(#) b
.
<ol>
<li>one</li>
<li>two</li>
<li>three</li>
</ol>
<ol>
<li>a</li>
</ol>
<ol>
<li>b</li>
</ol>
````````````````````````````````

A `#` item goes on any ordered list of its delimiter, whatever the
list's style (after a capital letter and a period, with two spaces, as
that list's own markers):

```````````````````````````````` example checked
a. x
#. y

A.  x
#.  y

(@) e
(#) f
.
<ol type="a">
<li>x</li>
<li>y</li>
</ol>
<ol type="A">
<li>x</li>
<li>y</li>
</ol>
<ol class="example" type="1">
<li>e</li>
<li>f</li>
</ol>
````````````````````````````````

Another delimiter, or a letter after `#`, starts a new list, as between
any two lists:

```````````````````````````````` example checked
#. a
#) b
a) c
.
<ol>
<li>a</li>
</ol>
<ol>
<li>b</li>
</ol>
<ol type="a">
<li>c</li>
</ol>
````````````````````````````````

It interrupts a paragraph, as a list that starts at 1 does (CommonMark's
rule, with lists_without_preceding_blankline, pfm's default), and starts
a sublist under a list item's paragraph. `#` and then a space is a
heading:

```````````````````````````````` example checked
text
#. no list

- item
  #. sub
  #. list

# . a heading
.
<p>text</p>
<ol>
<li>no list</li>
</ol>
<ul>
<li>item
<ol>
<li>sub</li>
<li>list</li>
</ol></li>
</ul>
<h1 id="a-heading">. a heading</h1>
````````````````````````````````

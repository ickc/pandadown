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

A `#` item takes the style and the number of the list it goes on (a list that is numbered from 3 goes on at 4; a roman or a lettered list goes on as one); a list that begins with `#` and goes on with numbers is one list that has no style:

```````````````````````````````` example checked
3. a
#. b
#. c

ii. d
#. e

(a) f
(#) g

#. h
2. i
3. j
.
<ol start="3" type="1">
<li>a</li>
<li>b</li>
<li>c</li>
</ol>
<ol start="2" type="i">
<li>d</li>
<li>e</li>
</ol>
<ol type="a">
<li>f</li>
<li>g</li>
</ol>
<ol>
<li>h</li>
<li>i</li>
<li>j</li>
</ol>
````````````````````````````````

A list that begins with `i.` (or `I.`) is roman, whatever follows it, as `i.` alone is: a `#` after it goes on as roman:

```````````````````````````````` example checked
i. d
#. e

I.  f
#.  g
.
<ol type="i">
<li>d</li>
<li>e</li>
</ol>
<ol type="I">
<li>f</li>
<li>g</li>
</ol>
````````````````````````````````

The marker needs a space (or a tab) after it, and an item may be empty; `##.` and a `#.` after text are text, and a `#.` indented four spaces is code:

```````````````````````````````` example checked
#.a

x #. a

##. b

#.
#.	c

text

    #. d
.
<p>#.a</p>
<p>x #. a</p>
<p>##. b</p>
<ol>
<li></li>
<li>c</li>
</ol>
<p>text</p>
<pre><code>#. d</code></pre>
````````````````````````````````

A `#.` with no space after it, on the line after an item, is no item: it is the item's text, a lazy line (pandoc's markdown, with blank_before_header off as in pfm, ends the paragraph at a line that begins with `#`: DEVIATIONS.md, 57):

```````````````````````````````` example deviation 57
#. a
#.b
.
<ol>
<li>a
#.b</li>
</ol>
.
#. a
\#.b
````````````````````````````````

An item's content is read as a list item's (CommonMark's rules, the marker's width giving the indentation): a nested list, a second paragraph, a list of another kind after it; a block quote holds a list:

```````````````````````````````` example checked
#. a
   #. b
   #. c
#. d

#. e

   f

#. g
- h

> #. i
> #. j
.
<ol>
<li><p>a</p>
<ol>
<li>b</li>
<li>c</li>
</ol></li>
<li><p>d</p></li>
<li><p>e</p>
<p>f</p></li>
<li><p>g</p></li>
</ol>
<ul>
<li>h</li>
</ul>
<blockquote>
<ol>
<li>i</li>
<li>j</li>
</ol>
</blockquote>
````````````````````````````````

Lists of different delimiters are different lists, and so are `(#)` and `#)`, a `#.` list and one that begins with a capital letter and a period (`I. a` is text, with one space; the capital needs two); a heading's `#` is not a marker:

```````````````````````````````` example checked
(#) a
(#) b
#) c

#. d
(#) e

I. f
#. g

# h
#. i
.
<ol>
<li>a</li>
<li>b</li>
</ol>
<ol>
<li>c</li>
</ol>
<ol>
<li>d</li>
</ol>
<ol>
<li>e</li>
</ol>
<p>I. f</p>
<ol>
<li>g</li>
</ol>
<h1 id="h">h</h1>
<ol>
<li>i</li>
</ol>
````````````````````````````````

Off (`-fancy_lists`), pfm reads CommonMark's lists, as commonmark_x: `#.` is text, and letters and parentheses make no list:

```````````````````````````````` example checked oracle=commonmark_x format=pfm-fancy_lists
#. a
#. b

a. c
b. d

(1) e
.
<p>#. a
#. b</p>
<p>a. c
b. d</p>
<p>(1) e</p>
````````````````````````````````

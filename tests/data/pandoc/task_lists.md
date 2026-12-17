## Task lists (extension)

`task_lists` (on in pfm) reads a bullet or ordered list item that begins
with `[ ]`, `[x]` or `[X]` and a space as a task, as commonmark_x does
(`../ext/task_lists.md`): a box (☐, ☒) instead. (pandoc's markdown reads
the box from the item's text after parsing, in any list and in a
definition: commonmark_x's dialect against it.) The expected outputs are
`pandoc -f commonmark_x`'s.

Task items and plain items are one list, as GFM's spec has it (a task
list item is a list item) and cmark-gfm reads it; pandoc's commonmark_x
starts a new list where a task item meets a plain one, and its markdown
keeps one list (DEVIATIONS.md, 59):

```````````````````````````````` example deviation 59 oracle=markdown
- [ ] a
- [x] b
- c
- [ ] d
.
<ul>
<li><label><input type="checkbox" />a</label></li>
<li><label><input type="checkbox" checked="" />b</label></li>
<li>c</li>
<li><label><input type="checkbox" />d</label></li>
</ul>
.
- [ ] a
- [x] b
- c
- [ ] d
````````````````````````````````

```````````````````````````````` example
1. [X] d
2. [ ]
3. [ ]e
.
<ol type="1">
<li>[X] d</li>
<li>[ ]</li>
<li>[ ]e</li>
</ol>
````````````````````````````````

An escaped bracket is text, as everywhere in CommonMark: no box.

```````````````````````````````` example
- \[ ] a
.
<ul>
<li>[ ] a</li>
</ul>
````````````````````````````````

### Boxes in ordered lists too

```````````````````````````````` example deviation 59 oracle=markdown
- [ ] a
- [x] b
- [X] c
- [y] d
.
<ul>
<li><label><input type="checkbox" />a</label></li>
<li><label><input type="checkbox" checked="" />b</label></li>
<li><label><input type="checkbox" checked="" />c</label></li>
<li>[y] d</li>
</ul>
.
- [ ] a
- [x] b
- [X] c
- [y] d
````````````````````````````````

```````````````````````````````` example
1. [ ] a
2. [x]b
.
<ol type="1">
<li>[ ] a</li>
<li>[x]b</li>
</ol>
````````````````````````````````

```````````````````````````````` example checked
- [ ]
.
<ul class="task-list">
<li><label><input type="checkbox" /></label></li>
</ul>
````````````````````````````````

```````````````````````````````` example checked
- [ ] a

- [x] b
.
<ul class="task-list">
<li><p><label><input type="checkbox" />a</label></p></li>
<li><p><label><input type="checkbox" checked="" />b</label></p></li>
</ul>
````````````````````````````````

### After the box

A box is followed by a space or a line ending:

```````````````````````````````` example checked
- [ ]
  text
- [x]

  para
.
<ul class="task-list">
<li><label><input type="checkbox" />text</label></li>
<li><label><input type="checkbox" checked="" />para</label></li>
</ul>
````````````````````````````````

### In a definition

A definition takes no box:

```````````````````````````````` example
term
:   [x] d

term 2

:   [ ] e
.
<dl>
<dt>term</dt>
<dd>
[x] d
</dd>
<dt>term 2</dt>
<dd>
<p>[ ] e</p>
</dd>
</dl>
````````````````````````````````

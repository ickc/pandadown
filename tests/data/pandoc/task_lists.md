## Task lists (extension)

`task_lists` (on in pfm) reads a bullet or ordered list item that begins
with `[ ]`, `[x]` or `[X]` and a space as a task, as commonmark_x does
(`../ext/task_lists.md`): a box (☐, ☒) instead, in a list of task items.
(pandoc's markdown reads the box from the item's text after parsing, in
any list and in a definition, and task items and others make one list:
commonmark_x's dialect against it.) The expected outputs are `pandoc -f
commonmark_x`'s.

```````````````````````````````` example checked
- [ ] a
- [x] b
- c

1. [X] d
2. [ ]
3. [ ]e
.
<ul class="task-list">
<li><label><input type="checkbox" />a</label></li>
<li><label><input type="checkbox" checked="" />b</label></li>
</ul>
<ul>
<li>c</li>
</ul>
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

```````````````````````````````` example checked
- [ ] a
- [x] b
- [X] c
- [y] d
.
<ul class="task-list">
<li><label><input type="checkbox" />a</label></li>
<li><label><input type="checkbox" checked="" />b</label></li>
<li><label><input type="checkbox" checked="" />c</label></li>
</ul>
<ul>
<li>[y] d</li>
</ul>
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

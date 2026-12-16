## Task lists (extension)

`task_lists` (on in pfm) shows a list item that begins with `[ ]`,
`[x]` or `[X]` as a task, with a box (☐, ☒) instead. Where markdown
reads it differently from commonmark_x, pfm follows markdown: the box is
read from the item's text after parsing, in any list, ordered too, and
task items and others make one list. The expected outputs are `pandoc -f
markdown-latex_macros`'s.

```````````````````````````````` example checked
- [ ] a
- [x] b
- c

1. [X] d
2. [ ]
3. [ ]e
.
<ul>
<li><label><input type="checkbox" />a</label></li>
<li><label><input type="checkbox" checked="" />b</label></li>
<li>c</li>
</ul>
<ol type="1">
<li><label><input type="checkbox" checked="" />d</label></li>
<li><label><input type="checkbox" /></label></li>
<li>[ ]e</li>
</ol>
````````````````````````````````

An escaped bracket is text, as everywhere in CommonMark: no box.
pandoc's markdown reads the box from the parsed text, where the escape is
gone, and shows one: a deviation.

```````````````````````````````` example deviation native 42
- \[ ] a
.
<ul>
<li>[ ] a</li>
</ul>
.
[ BulletList [ [ Plain [ Str "[" , Space , Str "]" , Space , Str "a" ] ] ] ]
````````````````````````````````

### Boxes in any list

```````````````````````````````` example checked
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
````````````````````````````````

```````````````````````````````` example
1. [ ] a
2. [x]b
.
<ol type="1">
<li><label><input type="checkbox" />a</label></li>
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

A box is followed by a space or by the end of the item's first
paragraph. A line ending after it is no box (commonmark_x's: a box, and
the next line goes on its text), and a box alone in its paragraph stays
there, whatever paragraph follows:

```````````````````````````````` example checked
- [ ]
  text
- [x]

  para
.
<ul>
<li><p>[ ]
text</p></li>
<li><p><label><input type="checkbox" checked="" /></label></p>
<p>para</p></li>
</ul>
````````````````````````````````

### In a definition

A definition takes a box as a list item does:

```````````````````````````````` example
term
:   [x] d

term 2

:   [ ] e
.
<dl>
<dt>term</dt>
<dd>
☒ d
</dd>
<dt>term 2</dt>
<dd>
<p>☐ e</p>
</dd>
</dl>
````````````````````````````````

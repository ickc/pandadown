## ignore_line_breaks

With `ignore_line_breaks` (off in pfm), a line ending in a paragraph is nothing (for languages written without spaces); a hard line break stays.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
a
b  
c
中
文
.
<p>ab<br />
c中文</p>
````````````````````````````````

It is the soft line break that is dropped, wherever it is within a paragraph's inlines: in emphasis, a link's text, an image's description (code spans and math keep it, as text), in a block quote and in a list item:

```````````````````````````````` example
a *b
c* d [e
f](/u) ![g
h](/i)

`j
k` and $l
m$

> n
> o

- p
  q
.
<p>a <em>bc</em> d <a href="/u">ef</a> <img src="/i" alt="gh" /></p>
<p><code>j k</code> and <span class="math inline">\(l
m\)</span></p>
<blockquote>
<p>no</p>
</blockquote>
<ul>
<li>pq</li>
</ul>
````````````````````````````````

A hard line break stays, written with two spaces or a backslash before the line ending; a heading is one line, and a raw HTML `<br>` is raw HTML:

```````````````````````````````` example checked
a\
b  
c
# d
e<br>
f
.
<p>a<br />
b<br />
c</p>
<h1 id="d">d</h1>
<p>e<br>f</p>
````````````````````````````````

Off (pfm's default), a line ending is a soft line break, which HTML shows as a line ending:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
a
b
.
<p>a
b</p>
````````````````````````````````

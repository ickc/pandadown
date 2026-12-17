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

Only the line ending is dropped: a space before it (one: two are a hard break) or the next line's indentation stays, as one space:

```````````````````````````````` example
a 
b
c
  d
中 
文

> e
>  f
.
<p>a bc d中 文</p>
<blockquote>
<p>e f</p>
</blockquote>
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

Only the line endings inside a paragraph's text are dropped: the ones that end a block, a heading's, a table's row and a code block's lines are as always, and so are those inside code (an indented or a fenced block, code spans keep theirs as spaces):

```````````````````````````````` example checked
# a
b

| c | d |
|---|---|
| e | f |

```
g
h
```

> i
> j
.
<h1 id="a">a</h1>
<p>b</p>
<table>
<thead>
<tr>
<th>c</th>
<th>d</th>
</tr>
</thead>
<tbody>
<tr>
<td>e</td>
<td>f</td>
</tr>
</tbody>
</table>
<pre><code>g
h</code></pre>
<blockquote>
<p>ij</p>
</blockquote>
````````````````````````````````

Off (pfm's default), a line ending is a soft line break, which HTML shows as a line ending:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
a
b
.
<p>a
b</p>
````````````````````````````````

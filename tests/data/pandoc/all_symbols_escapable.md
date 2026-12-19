## All symbols escapable (extension)

The `all_symbols_escapable` extension (off in pfm, as commonmark_x
reads; on, pandoc's markdown's dialect: Kolen, 2026-12-16) lets a backslash escape
any character that is not a letter, a digit or a line ending; CommonMark
escapes only ASCII punctuation. A backslash before a space is a
non-breaking space. The expected outputs are `pandoc -f markdown`'s.

```````````````````````````````` example checked
a\—b and \«c\» and \£5
.
<p>a—b and «c» and £5</p>
````````````````````````````````

```````````````````````````````` example checked
i.e.\ the and 5\ kg
.
<p>i.e. the and 5 kg</p>
````````````````````````````````

Before a digit, the backslash is text (before a letter, with raw_tex, it
starts a TeX command):

```````````````````````````````` example
\1 and \2
.
<p>\1 and \2</p>
````````````````````````````````

Before a line ending, it is a hard line break, as in CommonMark:

```````````````````````````````` example
a\
b
.
<p>a<br />
b</p>
````````````````````````````````

An escaped space is a no-break space wherever text is: in emphasis, in the text of a link and in an image's description, in a heading (and so in its identifier, which has none of it), and twice in a row:

```````````````````````````````` example checked
**a\ b** and [c\ d](/u) and ![e\ f](/i.png) a\ \ b

# g\ h
.
<p><strong>a b</strong> and <a href="/u">c d</a> and <img src="/i.png" alt="e f" /> a  b</p>
<h1 id="g-h">g h</h1>
````````````````````````````````

An escaped space at the end of a paragraph or a heading stays, though the spaces at a block's end go; and a link's destination and title escape as text does:

```````````````````````````````` example checked
a\ 

# b\ 

[c](/u\—v "t\—w") and [d]

[d]: /x\—y "z\—"
.
<p>a </p>
<h1 id="b">b </h1>
<p><a href="/u—v" title="t—w">c</a> and <a href="/x—y" title="z—">d</a></p>
````````````````````````````````

A backslash stays a backslash in a code span, an indented or a fenced code block and in math, where nothing is escaped, and in the attribute of raw HTML; in the text between raw HTML's tags it escapes:

```````````````````````````````` example checked
`a\—b` and $a\—b$ and <span title="x\—y">z\—w</span>

    a\—b

~~~
a\—b
~~~
.
<p><code>a\—b</code> and <span class="math inline">\(a\—b\)</span> and <span title="x\—y">z—w</span></p>
<pre><code>a\—b</code></pre>
<pre><code>a\—b</code></pre>
````````````````````````````````

A backslash escapes what is escapable, once: `\\` is a backslash, and what follows it is read on its own. ASCII punctuation is escapable, as in CommonMark, and so are the other punctuation and symbols of Unicode:

```````````````````````````````` example checked
x\\\—y \* \# \< \> \[ \~ \^ \| \¿ \§ \© \… \“ \’ \😀
.
<p>x\—y * # &lt; &gt; [ ~ ^ | ¿ § © … “ ’ 😀</p>
````````````````````````````````

A backslash before the end of a paragraph is a line break, as pandoc's markdown reads it (escaped_line_breaks, on in pfm: `escaped_line_breaks.md`):

```````````````````````````````` example checked
a\

b
.
<p>a<br />
</p>
<p>b</p>
````````````````````````````````

Off (pfm's default, as commonmark_x), a backslash before anything but ASCII punctuation is text, but before a space, which is a no-break space all the same (escaped_spaces, `escaped_spaces.md`):

```````````````````````````````` example checked oracle=commonmark_x format=pfm
a\—b and \«c\» and \£5, \* is escaped
.
<p>a\—b and \«c\» and \£5, * is escaped</p>
````````````````````````````````

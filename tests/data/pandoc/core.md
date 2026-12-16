## pfm's core

Where pandoc's markdown reads differently from CommonMark outside any
extension, pfm follows markdown when the difference is in what the AST
holds rather than in the syntax: the classes of an autolink, the spaces
around a link's text, the indentation of a paragraph's lines, and the
final line ending of raw HTML. And which blocks may interrupt a
paragraph, and which paragraphs are `Plain`. The expected outputs are `pandoc -f
markdown`'s.

### Autolinks

An autolink has the class `uri`, or `email` for an email address:

```````````````````````````````` example checked
<http://example.com/a> and <me@example.com> and <mailto:me@example.com>
.
<p><a href="http://example.com/a" class="uri">http://example.com/a</a> and <a href="mailto:me@example.com" class="email">me@example.com</a> and <a href="mailto:me@example.com" class="uri">mailto:me@example.com</a></p>
````````````````````````````````

### Link text

The text of a link or an image does not begin or end with a space or a
line break. A span's keeps its spaces (since pandoc 3.12.1):

```````````````````````````````` example checked
[ a ](/u) and ![ b ](/i.png) and [ c ]{.x} and [
d
][r]

[r]: /r
.
<p><a href="/u">a</a> and <img src="/i.png" alt="b" /> and <span class="x"> c </span> and <a href="/r">d</a></p>
````````````````````````````````

A line ending at either end of a span's text stays, as spaces do. A
deviation: pandoc 3.12.1 reads a span's text on its own, so a line ending
just before its `]` meets the end of that text and gives nothing (a space
after spaces), while one just after its `[` stays (DESIGN.md, "Upstream
issues" 2):

```````````````````````````````` example deviation 31
[a
]{.x} and [b 
]{.x} and [
c]{.x}
.
<p><span class="x">a
</span> and <span class="x">b
</span> and <span class="x">
c</span></p>
.
[a
 ]{.x} and [b
 ]{.x} and [
c]{.x}
````````````````````````````````

An image alone in a paragraph is a figure, and its caption is its trimmed
description:

```````````````````````````````` example checked
![ a figure ](/i.png)
.
<figure>
<img src="/i.png" alt="a figure" />
<figcaption aria-hidden="true">a figure</figcaption>
</figure>
````````````````````````````````

### Attributes

An empty `{}` is attributes too, wherever attributes may be, as in
pandoc's markdown (commonmark_x reads no empty one). A `.class` starts with a letter, then
letters, digits and `-_:.`; `class="a b"` is two classes; a value may
be in single quotes; a heading's attributes may be all its text:

```````````````````````````````` example checked
# h {}

## {#e .c}

`c`{} [a](b){} ![i](x){ } [s]{}

[u]{class="a b" id="1a"} [v]{.44-1} [w]{#_x .c1.d} [x]{k='v w'}

``` {}
code
```
.
<h1 id="h">h</h1>
<h2 class="c" id="e"></h2>
<p><code>c</code> <a href="b">a</a> <img src="x" alt="i" /> <span>s</span></p>
<p><span id="1a" class="a b">u</span> [v]{.44-1} <span id="_x" class="c1.d">w</span> <span data-k="v w">x</span></p>
<pre><code>code</code></pre>
````````````````````````````````

Attributes go where markdown's four extensions put them (after a
heading, a fenced code block's opening fence, a code span, a link or an
image: header_attributes, fenced_code_attributes, inline_code_attributes
and link_attributes) and on spans and divs. commonmark_x's `attributes`
(`../ext/attributes.md`) also takes them after any other inline, after a
code span and a space, and as a line of their own before a block (an
attribute block); in pfm those are text, as in pandoc's markdown:

```````````````````````````````` example checked
{#foo .special}
bar

*hi*{.underline} `hi` {.c}
.
<p>{#foo .special}
bar</p>
<p><em>hi</em>{.underline} <code>hi</code> {.c}</p>
````````````````````````````````

A value is pandoc's: in quotes, a backslash escapes any character but a
letter, a digit or a line ending, entities are read, and a line ending is
a space (not a blank line); bare, it goes to whitespace or `}`, with
backslash escapes, and may be empty. A key is a letter, then letters,
digits and `-_:.`; `-` is the class `unnumbered`:

```````````````````````````````` example checked
[a]{k="x \"y\" \\ \$ \q &amp;"} [b]{k=x"y\}z} [c]{k= .c}
[d]{k='x
y'} [f]{é=1} [h]{_k=2} [g]{- .c}

```{k="x\"y"}
code
```
.
<p><span data-k="x &quot;y&quot; \ $ \q &amp;">a</span> <span data-k="x&quot;y}z">b</span> <span class="c" data-k="">c</span>
<span data-k="x y">d</span> <span data-é="1">f</span> [h]{_k=2} <span class="unnumbered c">g</span></p>
<pre data-k="x&quot;y"><code>code</code></pre>
````````````````````````````````

As CommonMark's attributes spec says (`../ext/attributes.md`), groups
may follow each other, attributes are separated by whitespace, and a bare
value reads entities too. pandoc's markdown reads one group, needs no
whitespace between attributes, and reads no entity in a bare value: a
deviation.

```````````````````````````````` example deviation 29
[t]{}{.x} [b]{k=z&amp;} [e]{.c#i}
.
<p><span class="x">t</span> <span data-k="z&amp;">b</span> [e]{.c#i}</p>
.
[t]{.x} [b]{k="z&"} [e]\{.c#i}
````````````````````````````````

A heading's attributes come after a space, at the end of its text, before
a closing sequence of `#` if there is one, as CommonMark's attributes
spec says (`../ext/attributes.md`). pandoc's markdown needs no space
before them unless an inline would take the `{`, and reads none before a
closing sequence: a deviation.

```````````````````````````````` example deviation 30
# a{#x}

# b`c`{.d}

# e {#y} ##

g{#w}
===
.
<h1 id="ax">a{#x}</h1>
<h1 id="bc">b<code class="d">c</code></h1>
<h1 id="y">e</h1>
<h1 id="gw">g{#w}</h1>
.
# a\{#x}

# b`c`{.d}

# e {#y}

g\{#w}
===
````````````````````````````````

A heading's identifier takes a note's reference as its text (pandoc's
markdown makes it before it reads notes), not an inline note's:

```````````````````````````````` example checked
# A[^Ref] b^[c]

[^Ref]: x
.
<h1 id="aref-b">A<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> b<a href="#fn2" class="footnote-ref" id="fnref2" role="doc-noteref"><sup>2</sup></a></h1>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>x<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn2"><p>c<a href="#fnref2" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

A line of a non-breaking space is a paragraph (CommonMark's blank lines
are spaces and tabs only), and a non-breaking space is text wherever it is
(a table's header, a line block's line, a caption's ends):

```````````````````````````````` example
a

 

b

|   |
|---|
| x |

:  c 

| a
|  
| b
.
<p>a</p>
<p> </p>
<p>b</p>
<table>
<caption> c </caption>
<thead>
<tr>
<th> </th>
</tr>
</thead>
<tbody>
<tr>
<td>x</td>
</tr>
</tbody>
</table>
<div class="line-block">a<br />
 <br />
b</div>
````````````````````````````````

### A backslash at the end

A backslash ending a paragraph or a heading is a hard line break in
pandoc's markdown (CommonMark: a backslash), but not in a line block:

```````````````````````````````` example checked
# h\

d\

> e\

| f\
.
<h1 id="h">h<br />
</h1>
<p>d<br />
</p>
<blockquote>
<p>e<br />
</p>
</blockquote>
<div class="line-block">f\</div>
````````````````````````````````

### Code spans

pandoc's markdown drops all the spaces at a code span's ends (CommonMark,
one at each end when both have one), and reads line endings in it as
spaces, raw code (`{=format}`) too:

```````````````````````````````` example checked
` \x `{=tex} `  c  ` ` d` `a
b`{=tex}
.
<p> <code>c</code> <code>d</code> </p>
````````````````````````````````

### Fenced code's language

pandoc's markdown lowercases a fenced code block's language, names `c++`
`cpp` and `objective-c` `objectivec`, and puts it before the classes of
its attributes:

```````````````````````````````` example checked
```C++
x
```

```Python {.a}
y
```

``` objective-c
z
```
.
<pre class="c++"><code>x</code></pre>
<pre class="python a"><code>y</code></pre>
<pre class="objectivec"><code>z</code></pre>
````````````````````````````````

### Raw blocks

A fenced raw block's text has no line ending at its end in pandoc's
markdown (as a code block's), where commonmark_x keeps one:

```````````````````````````````` example checked
```{=html}
<!-- a -->
```
.
<!-- a -->
````````````````````````````````

### Entities

An entity's character is part of the word in pandoc's markdown, a space
too (commonmark_x: a space is a `Space`):

```````````````````````````````` example checked
a&#32;b &#32;c e&amp;f
.
<p>a b  c e&amp;f</p>
````````````````````````````````

### After emphasis

Right after emphasis closes, pandoc's markdown is as right after a word:
`@` starts no citation (a single quote may open a quotation there, as
CommonMark's smart spec says: `smart.md`):

```````````````````````````````` example checked
*e*@f
.
<p><em>e</em>@f</p>
````````````````````````````````

A run that could close emphasis but has none open to close is as any
`*` (pandoc's markdown reads the emphasis first):

```````````````````````````````` example checked
*a* b*@key
.
<p><em>a</em> b*<span class="citation" data-cites="key">@key</span></p>
````````````````````````````````

### Link destinations

pandoc's markdown percent-encodes whitespace and ``<>|"{}[]^` `` in a
link's destination (after entities and escapes are read),
in links, images, reference definitions and autolinks; other characters,
`%` and non-ASCII ones included, stay as they are:

```````````````````````````````` example checked
[a](<my file.pdf>) [b](x\|y&lt;) ![c](<a b.png>) [d]

[d]: <p q{}.pdf>
.
<p><a href="my%20file.pdf">a</a> <a href="x%7Cy%3C">b</a> <img src="a%20b.png" alt="c" /> <a href="p%20q%7B%7D.pdf">d</a></p>
````````````````````````````````

#### Deviation: spaces without angle brackets

pandoc's markdown also reads a destination with spaces that is not in
`<...>`; pfm keeps CommonMark's syntax (DESIGN.md, open question 8), so
it is text, and `<my file.pdf>` is the way to write it:

```````````````````````````````` example deviation 27
[a](my file.pdf)
.
<p>[a](my file.pdf)</p>
.
\[a\](my file.pdf)
````````````````````````````````

A title that goes over lines is one line: each line ending, with the
spaces and tabs around it, is a space (CommonMark keeps the line ending):

```````````````````````````````` example checked
[a](/u "one
  two") and [b]

[b]: /v 'three  
four'
.
<p><a href="/u" title="one two">a</a> and <a href="/v" title="three four">b</a></p>
````````````````````````````````

### Indentation

A paragraph's lines after the first keep their indentation where it is
text that is kept as it is: code, raw TeX, math. Elsewhere it goes, as in
CommonMark:

```````````````````````````````` example checked
a `b
   c` \foo{d
   e} f
   g
.
<p>a <code>b    c</code>  f
g</p>
````````````````````````````````

### Raw HTML

A raw HTML block's text does not end with its line ending:

```````````````````````````````` example checked
<!-- a comment -->

text
.
<!-- a comment -->
<p>text</p>
````````````````````````````````

In a paragraph, pandoc's markdown ends the paragraph at one of its block
tags (HTML's, DocBook's and EPUB's: `p`, `note`, `title`...), anywhere
in it, and begins a block at a tag that may be either (`noscript`,
`video`, `del`...) first in it; CommonMark reads both as raw HTML in the
paragraph, when they start no HTML block. Raw HTML in a code span, with
a raw attribute, is raw HTML in the paragraph in both (the pfm writer
writes such tags so):

```````````````````````````````` example
`<noscript>`{=html}b`</noscript>`{=html} c

x `<P>`{=html}b`</P>`{=html} `<note>`{=html}c`<note/>`{=html} `<video>`{=html}
.
<p><noscript>b</noscript> c</p>
<p>x <P>b</P> <note>c<note/> <video></p>
````````````````````````````````

### Interrupting a paragraph

In pandoc's markdown, fewer blocks may interrupt a paragraph than in
CommonMark: not a list (but a sublist in a list item: the extension
lists_without_preceding_blankline), not a block quote or an ATX heading
(blank_before_blockquote, blank_before_header), and not a thematic break
or a fenced div, nor an HTML comment, processing instruction, declaration
or CDATA (they are raw HTML in the paragraph). Fenced code and other HTML
may:

```````````````````````````````` example checked
text
- not a list
***
::: not a div
> not a quote
```
code
```

- a
  - a sublist
- and an item
.
<p>text
- not a list
***
::: not a div
&gt; not a quote</p>
<pre><code>code</code></pre>
<ul>
<li>a
<ul>
<li>a sublist</li>
</ul></li>
<li>and an item</li>
</ul>
````````````````````````````````

A paragraph of reference definitions only is none to pandoc's markdown
(each is a block of its own), so any block may come after it; and the
blocks that do not interrupt a paragraph do not interrupt a lazy one
either (a line block):

```````````````````````````````` example checked
[a]: /u
- list

[b]: /v
***

- item
| not a line block
.
<ul>
<li>list</li>
</ul>
<hr />
<ul>
<li>item
| not a line block</li>
</ul>
````````````````````````````````

In a list, a list item ends a paragraph, a lazy one in a block quote too;
and a paragraph a list ends there, in a div in the item too, is `Plain`:

```````````````````````````````` example checked
1.  a

    > q
lazy
1.  b

- c

  ::: d
  x
  - y
  :::
.
<ol type="1">
<li><p>a</p>
<blockquote>
<p>q
lazy</p>
</blockquote></li>
<li><p>b</p></li>
</ol>
<ul>
<li><p>c</p>
<div class="d">
x
<ul>
<li>y</li>
</ul>
</div></li>
</ul>
````````````````````````````````

Nor does a footnote's definition: after a line of text, `[^1]:` is the
note's reference and a colon. A note's own text ends at a line that begins
with a note's marker, so definitions follow each other with no blank
line between:

```````````````````````````````` example checked
text
[^1]: is a reference.

[^1]: one
[^2]: two

and[^2]
.
<p>text
<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a>: is a reference.</p>
<p>and<a href="#fn2" class="footnote-ref" id="fnref2" role="doc-noteref"><sup>2</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>one<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn2"><p>two<a href="#fnref2" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

Under a list item's paragraph a sublist may begin with the first marker
of any style (`a.`, `i.`, `A.`, `(a)`), not only `1.` or a bullet:

```````````````````````````````` example checked
1.  In:
    a.  each
    b.  for
2.  The
.
<ol type="1">
<li>In:
<ol type="a">
<li>each</li>
<li>for</li>
</ol></li>
<li>The</li>
</ol>
````````````````````````````````

### A div's closing fence in code

commonmark_x closes a fenced div at a closing fence wherever it comes
(`../ext/fenced_divs.md`; containers come first, as a block quote ends
where its `>` stop). In pandoc's markdown, and in pfm, a block that
keeps its lines as they are until its own end holds a `:::` line too:
fenced code, a raw block, an HTML block that only its own end closes
(a comment, `<pre>`, `<script>`...), raw TeX, `$$` math. So a div can show
a div's syntax:

```````````````````````````````` example checked
::: note
```markdown
::: {.panel}
text
:::
```
:::

after
.
<div class="note">
<pre class="markdown"><code>::: {.panel}
text
:::</code></pre>
</div>
<p>after</p>
````````````````````````````````

```````````````````````````````` example checked
::: a
<!--
:::
-->
$$
:::
$$
:::
.
<div class="a">
<!--
:::
-->
<p><span class="math display">\[:::\]</span></p>
</div>
````````````````````````````````

Only if that block's end comes: if the fence is never closed, the `:::`
closes the div (and the code block with it, which CommonMark ends with
its container; pandoc's markdown reads no code block then, a deviation):

```````````````````````````````` example deviation 32
::: a
```
:::

after
.
<div class="a">
<pre><code></code></pre>
</div>
<p>after</p>
.
::: a
```
```
:::

after
````````````````````````````````

### Plain and Para; tight and loose lists

pandoc's markdown makes a paragraph a `Para` when a blank line, fenced
code or the end of the document follows it, and else `Plain` (in a list
item followed by a sublist, or before HTML that ends it). Then each list is
made tight or loose as a whole: if only the last
item's last block is a `Para`, it is `Plain`; else if any item has a
`Para`, every `Plain` in the items is a `Para`. CommonMark decides per
list, from blank lines between items or their blocks:

```````````````````````````````` example checked
- a
    - b

- c
.
<ul>
<li>a
<ul>
<li>b</li>
</ul></li>
<li>c</li>
</ul>
````````````````````````````````

```````````````````````````````` example checked
- a
- b

- c

text
<div>
.
<ul>
<li><p>a</p></li>
<li><p>b</p></li>
<li><p>c</p></li>
</ul>
text
<div>

</div>
````````````````````````````````

A definition's paragraph is decided the same way, each by what follows
it: `Plain` when another definition follows with no blank line between,
`Para` before a blank line or the end (with no blank line after the term,
all are `Plain`):

```````````````````````````````` example checked
T

: d1,
:   d2

x
.
<dl>
<dt>T</dt>
<dd>
d1,
</dd>
<dd>
<p>d2</p>
</dd>
</dl>
<p>x</p>
````````````````````````````````

pandoc reads a list item's text again on its own, so a hard line break at
its very end stays there when no blank line follows (and the backslash of
a backslash break is not text):

```````````````````````````````` example checked
- a  
- b\
- c
.
<ul>
<li>a<br />
</li>
<li>b<br />
</li>
<li>c</li>
</ul>
````````````````````````````````

### Metadata values

pandoc's markdown reads a metadata string that ends without a line ending
(any but a `|` or `>` block scalar) as markdown without a final line
ending, so a last line that would start a list item, a heading, a
thematic break or a definition (blocks whose line needs its ending) is
text; a block quote is not. Nor is a value a document: no title block in
it.

```````````````````````````````` example
---
a: 1. Unpacking the blowup
b: "- x"
c: "# h"
d: "% t"
e: "> q"
f: "1. x\n2. y"
g: |
  1. z
---

text
.
<p>text</p>
````````````````````````````````

Values are YAML 1.2's core schema (pandoc 3.13): `yes`, `no`, `on`, `off`,
`y` and `n` are strings; `.5`, `5.`, `.inf` and `.nan` numbers (NaN is
null); a key is its text as written. A core tag (`!!null`, `!!bool`,
`!!int`, `!!float`) applies to a quoted scalar too; any other makes a
string.

```````````````````````````````` example
---
a: [yes, no, on, off, y, n, Yes, true, False, TRUE]
b: [.5, -.5e-1, 5., +.inf, -.Inf, .nan, 0o17, 0x1F, 017, 1_000, 0b1]
c: [!!bool 'true', !!int '07', !!float 1, !!null '', !local true, ! 1]
yes: 1
1.0: 2
~: 3
0x1F: 4
'null': 5
---

text
.
<p>text</p>
````````````````````````````````

### Identifiers made unique

An automatic identifier already taken, by an earlier heading's or by an
explicit one given earlier, gets `-1`, `-2`... (the first number not
taken); an explicit identifier is taken where it comes, so a later
explicit one may repeat an automatic one. A heading whose text gives no
identifier is `section`, made unique the same way.

```````````````````````````````` example checked
# A

# A

# A {#a-1}

# A
.
<h1 id="a">A</h1>
<h1 id="a-1">A</h1>
<h1 id="a-1">A</h1>
<h1 id="a-2">A</h1>
````````````````````````````````

```````````````````````````````` example checked
# x {#x-1}

# x

# x
.
<h1 id="x-1">x</h1>
<h1 id="x">x</h1>
<h1 id="x-2">x</h1>
````````````````````````````````

```````````````````````````````` example checked
# 1. Intro

# !!!

## !!!

# section
.
<h1 id="intro">1. Intro</h1>
<h1 id="section">!!!</h1>
<h2 id="section-1">!!!</h2>
<h1 id="section-2">section</h1>
````````````````````````````````

### Metadata strings

A metadata string that ends with a line ending (a YAML block scalar) is
read as blocks; any other is read as inlines, its blocks run together
with line breaks between them. A string that is a list item or a
heading in markdown is read so.

```````````````````````````````` example
---
a: "one line"
b: |
  two

  paras
c:
  - "- item"
  - "# h"
d: "*e*\n\nf"
---

t
.
<p>t</p>
````````````````````````````````

### Note numbers and metadata

Citations and notes in the metadata are counted before the body's.

```````````````````````````````` example
---
title: x [@k2] ^[m]
---

a[^1] [@k]

[^1]: n
.
<p>a<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> <span class="citation" data-cites="k">[@k]</span></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>n<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

### Link destinations, percent-encoded

```````````````````````````````` example checked
[a](<b c>) [d](e"f) [g](h|i) [j](é{k})
.
<p><a href="b%20c">a</a> <a href="e%22f">d</a> <a href="h%7Ci">g</a> <a href="é%7Bk%7D">j</a></p>
````````````````````````````````

### Attribute values

```````````````````````````````` example checked
# H {#id .c k="v a" k2='x y' k3=bare -}
.
<h1 class="c unnumbered" data-k="v a" data-k2="x y" data-k3="bare" id="id">H</h1>
````````````````````````````````

```````````````````````````````` example
[t]{k="a\"b &amp; c" .1x}
.
<p>[t]{k=“a"b &amp; c” .1x}</p>
````````````````````````````````

```````````````````````````````` example
[t]{1k=v}
.
<p>[t]{1k=v}</p>
````````````````````````````````

```````````````````````````````` example checked
[t]{k="a
b"}
.
<p><span data-k="a b">t</span></p>
````````````````````````````````

```````````````````````````````` example checked
[t]{k=}
.
<p><span data-k="">t</span></p>
````````````````````````````````

```````````````````````````````` example checked
[t]{k=a\ b}
.
<p><span data-k="a b">t</span></p>
````````````````````````````````

### CommonMark's syntax

Where pandoc's markdown has a syntax of its own for what CommonMark also
reads, pfm reads CommonMark's (DEVIATIONS.md, 23): emphasis by
CommonMark's flanking rules (`**Time: **` opens no strong emphasis), an
ATX heading indented by up to three spaces, and a setext underline that
is no lazy line (so `---` after a block quote's line is text, as a
thematic break may not interrupt the paragraph). pandoc reads them so as:

```````````````````````````````` example deviation 23
**Time: **overnight

 # Heading

> foo
---
.
<p>**Time: **overnight</p>
<h1 id="heading">Heading</h1>
<blockquote>
<p>foo
—</p>
</blockquote>
.
\*\*Time: \*\*overnight

# Heading

> foo
> —
````````````````````````````````

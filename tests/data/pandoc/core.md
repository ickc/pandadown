## pfm's core

pfm's core is commonmark_x as pandoc 3.14 reads it (DESIGN.md, "Which
reading wins"; Kolen, 2026-12-16): CommonMark's blocks and inlines, which
blocks interrupt a paragraph, escapes, and the AST commonmark_x builds
where pandoc's markdown has the same syntax. The examples here show where
pandoc's markdown reads otherwise; each such difference is one of the AST
conventions (DESIGN.md, "The AST conventions") or commonmark_x's dialect,
which markdown's four dialect extensions switch back (`blank_before_header.md`
and the others). The expected outputs are `pandoc -f commonmark_x`'s,
with pandoc's own heading identifiers (auto_identifiers, which pfm keeps:
see "Identifiers"); an example with markdown's syntax in it names
`pandoc -f markdown` as its oracle.

### Autolinks

An autolink has no class (pandoc's markdown gives it `uri`, or `email`
for an email address):

```````````````````````````````` example checked
<http://example.com/a> and <me@example.com> and <mailto:me@example.com>
.
<p><a href="http://example.com/a">http://example.com/a</a> and <a href="mailto:me@example.com">me@example.com</a> and <a href="mailto:me@example.com">mailto:me@example.com</a></p>
````````````````````````````````

### Link text

The text of a link, an image or a span keeps its spaces and line endings
at its ends (pandoc's markdown trims a link's and an image's):

```````````````````````````````` example checked
[ a ](/u) and ![ b ](/i.png) and [ c ]{.x} and [
d
][r]

[r]: /r
.
<p><a href="/u"> a </a> and <img src="/i.png" alt=" b " /> and <span class="x"> c </span> and <a href="/r">
d
</a></p>
````````````````````````````````

```````````````````````````````` example checked
[a
]{.x} and [b 
]{.x} and [
c]{.x}
.
<p><span class="x">a
</span> and <span class="x">b
</span> and <span class="x">
c</span></p>
````````````````````````````````

An image alone in a paragraph is a figure (implicit_figures, on in pfm),
whose caption is its description as written:

```````````````````````````````` example checked
![ a figure ](/i.png)
.
<figure>
<img src="/i.png" alt=" a figure " />
<figcaption aria-hidden="true"> a figure </figcaption>
</figure>
````````````````````````````````

### Attributes

Attributes are commonmark_x's (`attributes`, on in pfm), in CommonMark's
attributes syntax (`../ext/attributes.md`): an empty `{}` is none, a
value is bare or in double quotes, groups may follow each other, and a
class or a key may start with any character an identifier may. (pandoc's
markdown reads `{}`, single quotes, and one group.)

```````````````````````````````` example checked
# h {}

## {#e .c}

`c`{} [a](b){} ![i](x){ } [s]{}

[u]{class="a b" id="1a"} [v]{.44-1} [w]{#_x .c1.d} [x]{k='v w'}

``` {}
code
```
.
<h1 id="h">h {}</h1>
<h2 id="section"></h2>
<p><code>c</code>{} <a href="b">a</a>{} <img src="x" alt="i" />{ } [s]{}</p>
<p><span id="1a" class="a b">u</span> <span class="44-1">v</span> [w]{#_x .c1.d} [x]{k=‘v w’}</p>
<pre class="{}"><code>code</code></pre>
````````````````````````````````

They go after any inline (a span around one that has no attributes of
its own) and on a line of their own before a block, as in commonmark_x:

```````````````````````````````` example checked
{#foo .special}
bar

*hi*{.underline} `hi` {.c}
.
<p id="foo" class="special">bar</p>
<p><u data-wrapper="1"><em>hi</em></u> <code>hi</code><span class="c" data-wrapper="1"> </span></p>
````````````````````````````````

```````````````````````````````` example checked
[a]{k="x \"y\" \\ \$ &amp;"} [b]{k=x"y\}z} [c]{k= .c}
[d]{k='x
y'} [f]{é=1} [h]{_k=2} [g]{- .c}

```{k="x\"y"}
code
```
.
<p>[a]{k=“x "y" \ $ &amp;”} [b]{k=x“y}z} [c]{k= .c}
[d]{k=‘x
y’} [f]{é=1} <span data-_k="2">h</span> [g]{- .c}</p>
<pre class="{k=&quot;x&quot;y&quot;}"><code>code</code></pre>
````````````````````````````````

```````````````````````````````` example checked
[t]{}{.x} [b]{k=z&amp;} [e]{.c#i}
.
<p>[t]{<span class="x" data-wrapper="1">}</span> <span data-k="z&amp;">b</span> [e]{.c#i}</p>
````````````````````````````````

A heading's attributes come after a space, at the end of its text,
before a closing sequence of `#` if there is one; with no space they are
an inline's:

```````````````````````````````` example checked
# a{#x}

# b`c`{.d}

# e {#y} ##

g{#w}
===
.
<h1 id="a"><span id="x" data-wrapper="1">a</span></h1>
<h1 id="bc">b<code class="d">c</code></h1>
<h1 id="y">e</h1>
<h1 id="g"><span id="w" data-wrapper="1">g</span></h1>
````````````````````````````````

```````````````````````````````` example checked
# H {#id .c k="v a" k2='x y' k3=bare -}
.
<h1 id="h-id-.c-kv-a-k2x-y-k3bare--">H {#id .c k=“v a” k2=‘x y’ k3=bare -}</h1>
````````````````````````````````

```````````````````````````````` example checked
[t]{k="a\"b &amp; c" .1x}
.
<p>[t]{k=“a"b &amp; c” .1x}</p>
````````````````````````````````

```````````````````````````````` example checked
[t]{1k=v}
.
<p>[t]{1k=v}</p>
````````````````````````````````

```````````````````````````````` example checked
[t]{k="a
b"}
.
<p><span data-k="a
b">t</span></p>
````````````````````````````````

```````````````````````````````` example checked
[t]{k=}
.
<p>[t]{k=}</p>
````````````````````````````````

```````````````````````````````` example checked format=pfm-escaped_spaces
[t]{k=a\ b}
.
<p>[t]{k=a\ b}</p>
````````````````````````````````

Where they meet pfm's own syntax (citations, captions, raw TeX...):
`attributes.md`.

### Identifiers

Headings' identifiers are pandoc's (auto_identifiers, kept from
markdown: DESIGN.md, "Defaults kept from markdown"), not commonmark_x's
gfm_auto_identifiers. A heading's identifier takes a note's reference as
its text, not an inline note's:

```````````````````````````````` example checked oracle=markdown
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

An emoji is its character in the identifier, as pandoc's markdown has
it (a symbol, so dropped), not its name, as commonmark_x's gfm
identifiers have it (with ascii_identifiers, its name: as pandoc's
markdown, `ascii_identifiers.md`):

```````````````````````````````` example checked oracle=markdown
# Gems :gem: x

:zero: header
=====
.
<h1 id="gems-x">Gems <span class="emoji" data-emoji="gem">💎</span> x</h1>
<h1 id="header"><span class="emoji" data-emoji="zero">0️⃣</span> header</h1>
````````````````````````````````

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

### Non-breaking spaces

A line of a non-breaking space is a paragraph (CommonMark's blank lines
are spaces and tabs only), and a non-breaking space is text wherever it is
(a table's header, a line block's line, a caption's ends):

```````````````````````````````` example checked oracle=markdown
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

A backslash at the end of a paragraph or a heading is a line break, as
pandoc's markdown reads it (escaped_line_breaks, on: Kolen, 2026-12-19;
`escaped_line_breaks.md`). Off, it is a backslash, as commonmark_x reads
it:

```````````````````````````````` example checked format=pfm-escaped_line_breaks
# h\

d\

> e\
.
<h1 id="h">h\</h1>
<p>d\</p>
<blockquote>
<p>e\</p>
</blockquote>
````````````````````````````````

### Code spans

A code span loses one space at each end when both have one, and its
line endings are spaces (pandoc's markdown drops all the spaces at its
ends); raw code (`{=format}`) too:

```````````````````````````````` example checked
` \x `{=tex} `  c  ` ` d` `a
b`{=tex}
.
<p> <code> c </code> <code> d</code> </p>
````````````````````````````````

### Fenced code's language

A fenced code block's language is as written, after the classes of its
attributes (pandoc's markdown lowercases it, renames `c++` and
`objective-c`, and puts it first):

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
<pre class="C++"><code>x</code></pre>
<pre class="a Python"><code>y</code></pre>
<pre class="objective-c"><code>z</code></pre>
````````````````````````````````

### Raw blocks

A fenced raw block's text keeps its final line ending (pandoc's markdown
drops it):

```````````````````````````````` example checked
```{=html}
<!-- a -->
```
.
<!-- a -->
````````````````````````````````

### Entities

An entity is its character, and a space is a `Space` (pandoc's markdown
makes the character part of the word):

```````````````````````````````` example checked
a&#32;b &#32;c e&amp;f
.
<p>a b c e&amp;f</p>
````````````````````````````````

### After emphasis

Right after emphasis closes, as right after a word, `@` starts no
citation; a run that could close emphasis but has none open to close is
as any `*`:

```````````````````````````````` example checked oracle=markdown
*e*@f
.
<p><em>e</em>@f</p>
````````````````````````````````

```````````````````````````````` example checked oracle=markdown
*a* b*@key
.
<p><em>a</em> b*<span class="citation" data-cites="key">@key</span></p>
````````````````````````````````

### Link destinations

A link's destination is as written (pandoc's markdown percent-encodes
whitespace and ``<>|"{}[]^` ``), and one with spaces needs angle
brackets:

```````````````````````````````` example checked
[a](<my file.pdf>) [b](x\|y&lt;) ![c](<a b.png>) [d]

[d]: <p q{}.pdf>
.
<p><a href="my file.pdf">a</a> <a href="x|y&lt;">b</a> <img src="a b.png" alt="c" /> <a href="p q{}.pdf">d</a></p>
````````````````````````````````

```````````````````````````````` example checked
[a](my file.pdf)
.
<p>[a](my file.pdf)</p>
````````````````````````````````

```````````````````````````````` example checked
[a](<b c>) [d](e"f) [g](h|i) [j](é{k})
.
<p><a href="b c">a</a> <a href="e&quot;f">d</a> <a href="h|i">g</a> <a href="é{k}">j</a></p>
````````````````````````````````

A title that goes over lines keeps its line endings (pandoc's markdown
makes each a space):

```````````````````````````````` example checked
[a](/u "one
  two") and [b]

[b]: /v 'three  
four'
.
<p><a href="/u" title="one
two">a</a> and <a href="/v" title="three  
four">b</a></p>
````````````````````````````````

### Indentation

A paragraph's lines lose their indentation, code spans' too:

```````````````````````````````` example checked
a `b
   c` f
   g
.
<p>a <code>b c</code> f
g</p>
````````````````````````````````

### Raw HTML

A raw HTML block's text ends with its line ending (pandoc's markdown
drops it), and HTML blocks are CommonMark's:

```````````````````````````````` example checked
<!-- a comment -->

text
.
<!-- a comment -->

<p>text</p>
````````````````````````````````

```````````````````````````````` example checked
`<noscript>`{=html}b`</noscript>`{=html} c

x `<P>`{=html}b`</P>`{=html} `<note>`{=html}c`<note/>`{=html} `<video>`{=html}
.
<p><noscript>b</noscript> c</p>
<p>x <P>b</P> <note>c<note/> <video></p>
````````````````````````````````

### Interrupting a paragraph

The blocks that may interrupt a paragraph are commonmark_x's: a list
(one that starts at 1), a thematic break, a block quote, an ATX heading,
fenced code, a fenced div, an HTML block of the first six kinds, a
footnote's definition. pandoc's markdown lets fewer (its dialect
extensions turn some back on: `blank_before_header.md`,
`blank_before_blockquote.md`, `lists_without_preceding_blankline.md`).
pfm's own blocks that commonmark_x lacks (a line block, raw TeX, a grid
table) do not interrupt one, as in markdown:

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
<p>text</p>
<ul>
<li>not a list</li>
</ul>
<hr />
<p>::: not a div</p>
<blockquote>
<p>not a quote</p>
</blockquote>
<pre><code>code</code></pre>
<ul>
<li>a
<ul>
<li>a sublist</li>
</ul></li>
<li>and an item</li>
</ul>
````````````````````````````````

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
<p>x</p>
<ul>
<li>y</li>
</ul>
</div></li>
</ul>
````````````````````````````````

```````````````````````````````` example checked
text
[^1]: is a reference.

[^1]: one
[^2]: two

and[^2]
.
<p>text</p>
<p>and<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>two<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

Under a list item's paragraph a sublist starts as any list may interrupt
a paragraph (pandoc's markdown starts one at any first marker):

```````````````````````````````` example checked
1.  In:
    a.  each
    b.  for
2.  The
.
<ol type="1">
<li>In:
a. each
b. for</li>
<li>The</li>
</ol>
````````````````````````````````

### A div's closing fence

A fenced div closes at its closing fence wherever the fence comes, in a
fenced code block, HTML or math too, as in commonmark_x
(`../ext/fenced_divs.md`); pandoc's markdown keeps it in those blocks.
(A raw TeX block, pfm's, keeps it: `raw_tex.md`.)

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
text</code></pre>
</div>
<pre><code>:::

after
</code></pre>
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

</div>
<p>–&gt;
<span class="math display">\[
:::
\]</span>
:::</p>
````````````````````````````````

```````````````````````````````` example checked
::: a
```
:::

after
.
<div class="a">
<pre><code></code></pre>
</div>
<p>after</p>
````````````````````````````````

A fenced div's lines, blank ones too, are its own, as a fenced code
block's: an item that ends with a div, closed or not, leaves its list
tight, as in commonmark_x:

```````````````````````````````` example checked oracle=commonmark_x
- t
  ::: d
  :::
- u
.
<ul>
<li>t
<div class="d">

</div></li>
<li>u</li>
</ul>
````````````````````````````````

```````````````````````````````` example checked oracle=commonmark_x
- t
  ::: d
  x

- u
.
<ul>
<li>t
<div class="d">
<p>x</p>
</div></li>
<li>u</li>
</ul>
````````````````````````````````

### A term that looks like a reference definition

A setext heading's underline after lines that are only reference
definitions leaves them a paragraph's lines; when a definition then
makes them a term, they are its text, and define nothing, as in
commonmark_x:

```````````````````````````````` example checked oracle=commonmark_x
[o]: /u
=
: d

[o]
.
<dl>
<dt>[o]: /u
=</dt>
<dd>
d
</dd>
</dl>
<p>[o]</p>
````````````````````````````````

### Plain and Para; tight and loose lists

A tight list's paragraphs are `Plain` and a loose list's `Para`, as
CommonMark decides tightness, per list; elsewhere a paragraph is a
`Para` (pandoc's markdown decides by what follows each paragraph, then
for a list as a whole):

```````````````````````````````` example checked
- a
    - b

- c
.
<ul>
<li><p>a</p>
<ul>
<li>b</li>
</ul></li>
<li><p>c</p></li>
</ul>
````````````````````````````````

```````````````````````````````` example checked
- a
- b

- c

text
.
<ul>
<li><p>a</p></li>
<li><p>b</p></li>
<li><p>c</p></li>
</ul>
<p>text</p>
````````````````````````````````

```````````````````````````````` example checked
T

: d1,
:   d2

x
.
<dl>
<dt>T</dt>
<dd>
<p>d1,</p>
</dd>
<dd>
<p>d2</p>
</dd>
</dl>
<p>x</p>
````````````````````````````````

```````````````````````````````` example checked format=pfm-escaped_line_breaks
- a  
- b\
- c
.
<ul>
<li>a</li>
<li>b\</li>
<li>c</li>
</ul>
````````````````````````````````

### Metadata values

A metadata string is read as commonmark_x reads it: with no line ending
at its end (any but a `|` or `>` block scalar), as inlines when it is one
paragraph. Nor is a value a document: no title block in it.

```````````````````````````````` example checked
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

```````````````````````````````` example checked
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

A metadata string that ends with a line ending (a YAML block scalar) is
read as blocks; any other is read as inlines, its blocks run together
with line breaks between them.

```````````````````````````````` example checked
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

Citations and notes in the metadata are counted before the body's:

```````````````````````````````` example checked oracle=markdown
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

### CommonMark's syntax

Where pandoc's markdown has a syntax of its own for what CommonMark also
reads, pfm reads CommonMark's: emphasis by CommonMark's flanking rules
(`**Time: **` opens no strong emphasis), an ATX heading indented by up
to three spaces, and a setext underline that is no lazy line:

```````````````````````````````` example checked
**Time: **overnight

 # Heading

> foo
---
.
<p>**Time: **overnight</p>
<h1 id="heading">Heading</h1>
<blockquote>
<p>foo</p>
</blockquote>
<hr />
````````````````````````````````

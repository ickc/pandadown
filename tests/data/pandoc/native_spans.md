## Native spans (extension)

The `native_spans` extension (on in pfm) reads `<span ...>` and its
`</span>` as a `Span` around the inlines between, with the tag's
attributes: `id`, `class` (split into classes) and the others in order.
Unmatched tags are raw HTML. The expected outputs are `pandoc -f
markdown-latex_macros`'s.

```````````````````````````````` example
a <span class="x y" id="i" data-k="v" title="t&amp;u">b *c*</span> d
.
<p>a <span id="i" class="x y" data-k="v" title="t&amp;u">b <em>c</em></span> d</p>
````````````````````````````````

The tag's name may be in capitals, and an attribute's value need not be
quoted:

```````````````````````````````` example
<SPAN class=x>a</SPAN> and <span>b</span>
.
<p><span class="x">a</span> and <span>b</span></p>
````````````````````````````````

Spans nest, and the text is kept as it is, spaces too:

```````````````````````````````` example
a <span> b <span>c</span> d </span> e
.
<p>a <span> b <span>c</span> d </span> e</p>
````````````````````````````````

A `<span>` without its `</span>`, and a `</span>` without its
`<span>`, are raw HTML:

```````````````````````````````` example
a <span class="x">b and c</span> d </span> e
.
<p>a <span class="x">b and c</span> d </span> e</p>
````````````````````````````````

### Spans as brackets

A span is read as a link's brackets are: emphasis does not cross its
tags, so here neither `*` matches the other:

```````````````````````````````` example checked
*a <span>b* c</span>
.
<p>*a <span>b* c</span></p>
````````````````````````````````

A link's brackets come first: a `<span>` in a link's text that closes
after the link is raw HTML, and so is a `</span>` inside brackets that
close after it:

```````````````````````````````` example checked
[a <span>b](/u) c</span>
.
<p><a href="/u">a <span>b</a> c</span></p>
````````````````````````````````

```````````````````````````````` example checked
<span>[a</span>]
.
<p><span>[a</span>]</p>
````````````````````````````````

### Small caps and underline

As in pandoc's markdown, the classes `smallcaps`, `ul` and `underline`
and the style `font-variant: small-caps` make `SmallCaps` and
`Underline` (the first class outermost); what attributes remain make a
span around them. (A bracketed span, commonmark_x's syntax, stays a
`Span`: `bracketed_spans.md`.)

```````````````````````````````` example
<span class="smallcaps">a</span> <span class="underline" id="i">b</span> <span style="font-variant: small-caps;">c</span> <span class="smallcaps underline">d</span>
.
<p><span class="smallcaps">a</span> <span id="i"><u>b</u></span> <span class="smallcaps">c</span> <span class="smallcaps"><u>d</u></span></p>
````````````````````````````````

### Emphasis around a span

Emphasis pairs by CommonMark's delimiter rules, the span a unit as a
link is: an opener before a span closes at a closer after it, the nearest
first; pandoc's markdown closes it at the first `*` after the span, one
that opens other emphasis too (DEVIATIONS.md, 62):

```````````````````````````````` example deviation 62
*a <span>b* c</span> *d*
.
<p>*a <span>b* c</span> <em>d</em></p>
.
\*a <span>b* c</span> *d*
````````````````````````````````

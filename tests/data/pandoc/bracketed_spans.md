## Bracketed spans (extension)

`bracketed_spans` (on in pfm) reads `[text]{attributes}` as a `Span`, as
commonmark_x does, whatever its classes. (pandoc's markdown makes the
classes `smallcaps`, `ul` and `underline`, and the style `font-variant:
small-caps`, into `SmallCaps` and `Underline`; pfm keeps commonmark_x's
`Span`, an AST convention: DESIGN.md, "The AST conventions". native_spans'
`<span>`, markdown's syntax, still makes them.) The expected outputs are
`pandoc -f commonmark_x`'s.

```````````````````````````````` example checked
[a]{.smallcaps} [b]{.ul .x} [c]{.smallcaps .underline} [d]{style="font-variant: small-caps"} [e]{#i .underline}
.
<p><span class="smallcaps">a</span> <span class="ul x">b</span> <span class="smallcaps"><u>c</u></span> <span style="font-variant: small-caps">d</span> <u id="i">e</u></p>
````````````````````````````````

### Classes that are inlines in markdown

```````````````````````````````` example checked
[a]{.smallcaps} [b]{.ul .x} [c]{.underline #i} [e]{style="font-variant: small-caps;"}
.
<p><span class="smallcaps">a</span> <span class="ul x">b</span> <u id="i">c</u> <span style="font-variant: small-caps;">e</span></p>
````````````````````````````````

### The attributes

The braces hold commonmark_x's attributes: an identifier `#id`, classes `.class` and `key=value` pairs, in any order, separated by spaces (a line ending is one), with spaces allowed inside the braces. A value is a word or is in double quotes; a key that is not `data-`something goes to the `Span` as it is. Several attribute sets in a row are one:

```````````````````````````````` example
[a]{#i .c k=v k2="v 2" .d} and [b]{ .x } and [c]{.x }
[d]{.x
.y} and [e]{.x}{.y} and [f]{width=10%}
.
<p><span id="i" class="c d" data-k="v" data-k2="v 2">a</span> and <span class="x">b</span> and <span class="x">c</span>
<span class="x y">d</span> and <span class="x y">e</span> and <span width="10%">f</span></p>
````````````````````````````````

### What is not a span

the attributes have to be well formed, and an escaped `{` is not their start; otherwise the brackets and braces are text (`[a]` may be a link, if a reference is defined for it). `{}` is no attributes, and a line that ends the paragraph before the `}` is one too. (A `{...}` after a space is the attributes of an empty span, which `attributes.md` has.)

```````````````````````````````` example
[a]{.x} and [b]{} and [c]{.} and [d]{k=} and [e]{# i} and [f]{.x.y}

[h]\{.x} and [i]{.x

[j]{.x

}
.
<p><span class="x">a</span> and [b]{} and [c]{.} and [d]{k=} and [e]{# i} and [f]{.x.y}</p>
<p>[h]{.x} and [i]{.x</p>
<p>[j]{.x</p>
<p>}</p>
````````````````````````````````

### The content

The content is the inlines between the brackets: none, a space, emphasis, code, another span or a link; brackets inside balance as in links:

```````````````````````````````` example
[]{.x} and [ ]{.x} and [*a*]{.x} and [`c`]{.x} and [**a** b]{#i}

[a [b]{.y} c]{.x} and [a [b](/u) c]{.x}
.
<p><span class="x"></span> and <span class="x"> </span> and <span class="x"><em>a</em></span> and <span class="x"><code>c</code></span> and <span id="i"><strong>a</strong> b</span></p>
<p><span class="x">a <span class="y">b</span> c</span> and <span class="x">a <a href="/u">b</a> c</span></p>
````````````````````````````````

### Spans, links and references

A span is where a link would be, if no link is: `[a]{.x}` is a span even when a reference `[a]` is defined (which is a link without the braces); the attributes after a link, `[a](/u){.x}`, `[a][r]{.x}`, are the link's, and an image's (a figure's, for an image alone):

```````````````````````````````` example
[a]: /u

[a]{.x} and [a] and [a][] and [a]{#i}

[a](/u){.x} and [a][a]{.x} and [b]{.x}[c]{.y}

![a](/i.png){.x}
.
<p><span class="x">a</span> and <a href="/u">a</a> and <a href="/u">a</a> and <span id="i">a</span></p>
<p><a href="/u" class="x">a</a> and <a href="/u" class="x">a</a> and <span class="x">b</span><span class="y">c</span></p>
<figure>
<img src="/i.png" class="x" alt="a" />
<figcaption aria-hidden="true">a</figcaption>
</figure>
````````````````````````````````

An `!` before a span is text: `![a]{.x}` is no image (an image needs a destination or a reference), so the `!` stays, then the span, even when a reference `[a]` is defined:

```````````````````````````````` example
x ![a]{.x} and y![a b]{#i}

![b]{.y}

[b]: /u
.
<p>x !<span class="x">a</span> and y!<span id="i">a b</span></p>
<p>!<span class="y">b</span></p>
````````````````````````````````

A span is read where text is: at the start of a line, of a list item and of a block quote, in a heading and in a table's cell:

```````````````````````````````` example
[a]{.x} at the line
[b]{.y}

- [c]{.x}

> [d]{.x}

# [e]{.x}

| [f]{.x} |
|---|
| [g]{.y} |
.
<p><span class="x">a</span> at the line
<span class="y">b</span></p>
<ul>
<li><span class="x">c</span></li>
</ul>
<blockquote>
<p><span class="x">d</span></p>
</blockquote>
<h1 id="e"><span class="x">e</span></h1>
<table>
<thead>
<tr>
<th><span class="x">f</span></th>
</tr>
</thead>
<tbody>
<tr>
<td><span class="y">g</span></td>
</tr>
</tbody>
</table>
````````````````````````````````

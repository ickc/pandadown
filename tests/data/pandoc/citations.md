## Citations (extension)

The `citations` extension (on in pfm) reads pandoc's citation syntax,
`[see @marsh88, p. 12; @okafor03]` and `@marsh88 [p. 12]`, as a `Cite`. A
`Cite` holds a list of citations (key, prefix, suffix, mode, note number)
and, as its content, the citation's source text, split into words (`Str`,
`Space`, `SoftBreak`). The HTML writer shows that text in
`<span class="citation" data-cites="KEYS">`; a processor such as citeproc
replaces it with a formatted citation.

These examples follow pandoc's MANUAL ("Citation syntax") and
`test/markdown-citations.txt`. The expected outputs are `pandoc -f
markdown`'s.

### Citation keys

A key is `@` and an identifier. It starts with a letter, a digit, `_` or
`*` (`@*` is nocite's wildcard). It continues with letters, digits and `_`,
and with any of `:.#$%&-+?<>~/` that is followed by a letter, digit or `_`
(internal punctuation). A `:` or `/` followed by `/` also continues it, so
that a URL is a key.

```````````````````````````````` example
@marsh88 and @1999 and @_x and @*
.
<p><span class="citation" data-cites="marsh88">@marsh88</span> and <span class="citation" data-cites="1999">@1999</span> and <span class="citation" data-cites="_x">@_x</span> and <span class="citation" data-cites="*">@*</span></p>
````````````````````````````````

Final punctuation is not internal, so it is not part of the key:

```````````````````````````````` example
@Foo_bar.baz. and @a's book
.
<p><span class="citation" data-cites="Foo_bar.baz">@Foo_bar.baz</span>. and <span class="citation" data-cites="a">@a</span>’s book</p>
````````````````````````````````

Two punctuation characters in a row end the key:

```````````````````````````````` example
@Foo_bar--baz
.
<p><span class="citation" data-cites="Foo_bar">@Foo_bar</span>–baz</p>
````````````````````````````````

```````````````````````````````` example
@a:b/c and @http://example.com/x
.
<p><span class="citation" data-cites="a:b/c">@a:b/c</span> and <span class="citation" data-cites="http://example.com/x">@http://example.com/x</span></p>
````````````````````````````````

Non-ASCII letters are letters:

```````````````````````````````` example
@ключ5 and @über
.
<p><span class="citation" data-cites="ключ5">@ключ5</span> and <span class="citation" data-cites="über">@über</span></p>
````````````````````````````````

Any other key goes in braces, which are not part of it (nor of an
author-in-text citation's text). The braces may nest, and the key may not
contain whitespace:

```````````````````````````````` example
@{Foo_bar.baz.} and [@{https://example.com/bib?name=foobar&date=2000}, page 33]
.
<p><span class="citation" data-cites="Foo_bar.baz.">@Foo_bar.baz.</span> and <span class="citation" data-cites="https://example.com/bib?name=foobar&amp;date=2000">[@{https://example.com/bib?name=foobar&amp;date=2000}, page 33]</span></p>
````````````````````````````````

```````````````````````````````` example
@{a{b}c} and @{a b}
.
<p><span class="citation" data-cites="a{b}c">@a{b}c</span> and @{a b}</p>
````````````````````````````````

The `@` may not follow a word character, so an email address is not a
citation:

```````````````````````````````` example
foo@bar.com and x@a and é@a
.
<p>foo@bar.com and x@a and é@a</p>
````````````````````````````````

Other characters before it are fine:

```````````````````````````````` example
See (@a), <@a> and "@a".
.
<p>See (<span class="citation" data-cites="a">@a</span>), &lt;<span class="citation" data-cites="a">@a</span>&gt; and “<span class="citation" data-cites="a">@a</span>”.</p>
````````````````````````````````

A backslash escapes the `@`:

```````````````````````````````` example
\@a
.
<p>@a</p>
````````````````````````````````

### Bracketed citations

A citation in brackets is a normal citation. Several are separated by
semicolons:

```````````````````````````````` example
Wrens nest low [@marsh88; @okafor2001; @okafor2003].
.
<p>Wrens nest low <span class="citation" data-cites="marsh88 okafor2001 okafor2003">[@marsh88; @okafor2001; @okafor2003]</span>.</p>
````````````````````````````````

```````````````````````````````` example
[@a;@b] [ @a ]
.
<p><span class="citation" data-cites="a b">[@a;@b]</span> <span class="citation" data-cites="a">[ @a ]</span></p>
````````````````````````````````

Each citation may have a prefix (the inlines before the key) and a suffix
(the inlines after it, up to the next `;` or the closing bracket). The
reader does not split a locator off the suffix: that is citeproc's work.

```````````````````````````````` example
Wrens nest low [see @marsh88, pages 12-14 and *elsewhere*; @okafor03, chapter 4].
.
<p>Wrens nest low <span class="citation" data-cites="marsh88 okafor03">[see @marsh88, pages 12-14 and *elsewhere*; @okafor03, chapter 4]</span>.</p>
````````````````````````````````

```````````````````````````````` example
A group of them [see @marsh88 chapter 2; also @ключ5 page 10-12].
.
<p>A group of them <span class="citation" data-cites="marsh88 ключ5">[see @marsh88 chapter 2; also @ключ5 page 10-12]</span>.</p>
````````````````````````````````

The prefix and suffix are inlines, with markup. A `;` inside a code span
does not separate citations:

```````````````````````````````` example
With markup in it [*compare* @marsh88 page **7**] and [@b, `p;q` r].
.
<p>With markup in it <span class="citation" data-cites="marsh88">[*compare* @marsh88 page **7**]</span> and <span class="citation" data-cites="b">[@b, `p;q` r]</span>.</p>
````````````````````````````````

Nor does a `;` written `\;` or as an entity: it is text, and the key
after it is a citation nested in the suffix:

```````````````````````````````` example
[@a, x\; and @b] [@c, y&#59; and @d]
.
<p><span class="citation" data-cites="a">[@a, x\; and @b]</span> <span class="citation" data-cites="c">[@c, y&amp;#59; and @d]</span></p>
````````````````````````````````

Curly braces force a locator, or keep a suffix from being one:

```````````````````````````````` example
[@lee{iv, B, F-K}, then a suffix]
[@lee, {pages ix, xii-xiv, (ii)-(iv)} and more after]
[@lee{}, 12 pages on]
.
<p><span class="citation" data-cites="lee">[@lee{iv, B, F-K}, then a suffix]</span>
<span class="citation" data-cites="lee">[@lee, {pages ix, xii-xiv, (ii)-(iv)} and more after]</span>
<span class="citation" data-cites="lee">[@lee{}, 12 pages on]</span></p>
````````````````````````````````

A minus sign before the `@` suppresses the author:

```````````````````````````````` example
Okafor argues [-@okafor03] and [-@lee page 8].
.
<p>Okafor argues <span class="citation" data-cites="okafor03">[-@okafor03]</span> and <span class="citation" data-cites="lee">[-@lee page 8]</span>.</p>
````````````````````````````````

A citation may span lines:

```````````````````````````````` example
[see
@a, page 3;
@b]
.
<p><span class="citation" data-cites="a b">[see
@a, page 3;
@b]</span></p>
````````````````````````````````

A key in the suffix is a citation of its own, nested in the suffix; only
the first key in each item is the item's:

```````````````````````````````` example
[@a @b] [@a and @b]
.
<p><span class="citation" data-cites="a">[@a @b]</span> <span class="citation" data-cites="a">[@a and @b]</span></p>
````````````````````````````````

Every item needs a key; with an empty item, the brackets are not a
citation (the key in them still is):

```````````````````````````````` example
[@a; ] [see] [@a;; @b]
.
<p>[<span class="citation" data-cites="a">@a</span>; ] [see] [<span class="citation" data-cites="a">@a</span>;; <span class="citation" data-cites="b">@b</span>]</p>
````````````````````````````````

Dollar math in the brackets is read whole, as a code span is: a bracket
in it neither opens nor closes:

```````````````````````````````` example
[see @a, $[0, 1)$] and @b [$]$]
.
<p><span class="citation" data-cites="a">[see @a, $[0, 1)$]</span> and <span class="citation" data-cites="b">@b [$]$]</span></p>
````````````````````````````````

A key inside emphasis in the prefix is not the item's key:

```````````````````````````````` example
[see *@a*]
.
<p>[see <em><span class="citation" data-cites="a">@a</span></em>]</p>
````````````````````````````````

### Links and spans win

Brackets followed by a link destination, a reference, or attributes (with
bracketed_spans) are a link or a span, not a citation; the key in them is
an author-in-text citation:

```````````````````````````````` example deviation 58
[@a](/u) [@a]{.x}
.
<p><a href="/u"><span class="citation" data-cites="a">@a</span></a> <span class="x"><span class="citation" data-cites="a">@a</span></span></p>
.
[@a][r] [@a]{.x}

[r]: /u
````````````````````````````````

```````````````````````````````` example
[@a][r]

[r]: /v
.
<p><a href="/v"><span class="citation" data-cites="a">@a</span></a></p>
````````````````````````````````

A citation is a link's text, or an image's description:

```````````````````````````````` example deviation 58
[see [@a]](/u) [link @a](/u)
.
<p><a href="/u">see <span class="citation" data-cites="a">[@a]</span></a> <a href="/u">link <span class="citation" data-cites="a">@a</span></a></p>
.
[see [@a]][r] [link @a][r]

[r]: /u
````````````````````````````````

The brackets of a citation are like a link's: emphasis does not cross them.
(Without citations, CommonMark reads this as emphasis; pandoc's markdown
does not.)

```````````````````````````````` example checked
*foo [@a* bar]
.
<p>*foo <span class="citation" data-cites="a">[@a* bar]</span></p>
````````````````````````````````

```````````````````````````````` example
*foo [@a] bar*
.
<p><em>foo <span class="citation" data-cites="a">[@a]</span> bar</em></p>
````````````````````````````````

An escaped bracket does not close a citation:

```````````````````````````````` example
[@a\]]
.
<p><span class="citation" data-cites="a">[@a\]]</span></p>
````````````````````````````````

A code span in the brackets is skipped when the brackets are matched,
and code spans after them are read as usual:

```````````````````````````````` example
[a [`b`](/u) c] `d` and [see `x`; @a] `e`
.
<p>[a <a href="/u"><code>b</code></a> c] <code>d</code> and [see <code>x</code>; <span class="citation" data-cites="a">@a</span>] <code>e</code></p>
````````````````````````````````

### Author-in-text citations

A key outside brackets is an author-in-text citation:

```````````````````````````````` example
@okafor03 disagrees.
.
<p><span class="citation" data-cites="okafor03">@okafor03</span> disagrees.</p>
````````````````````````````````

Brackets after it, on the same line or the next, give it a suffix, and
may add more citations:

```````````````````````````````` example
@marsh88 [page 12] argues otherwise.

@marsh88 [page 12, and a suffix] argues otherwise.

@marsh88 [-@lee page 12; compare @ключ5] argues otherwise.
.
<p><span class="citation" data-cites="marsh88">@marsh88 [page 12]</span> argues otherwise.</p>
<p><span class="citation" data-cites="marsh88">@marsh88 [page 12, and a suffix]</span> argues otherwise.</p>
<p><span class="citation" data-cites="marsh88 lee ключ5">@marsh88 [-@lee page 12; compare @ключ5]</span> argues otherwise.</p>
````````````````````````````````

```````````````````````````````` example
@a
[page 3]
.
<p><span class="citation" data-cites="a">@a
[page 3]</span></p>
````````````````````````````````

```````````````````````````````` example
@a [@b]
.
<p><span class="citation" data-cites="a b">@a [@b]</span></p>
````````````````````````````````

Unless the brackets are a link (or a footnote reference): then the
citation is the key alone.

```````````````````````````````` example
@a [page 3](/u) and @a [foo]

[foo]: /u
.
<p><span class="citation" data-cites="a">@a</span> <a href="/u">page 3</a> and <span class="citation" data-cites="a">@a</span> <a href="/u">foo</a></p>
````````````````````````````````

```````````````````````````````` example
@a [^1]

[^1]: A note.
.
<p><span class="citation" data-cites="a">@a</span> <a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>A note.<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

### Where citations are

Citations are inlines, anywhere inlines are:

```````````````````````````````` example
# Of @a {#h}

- @b

> [@c]
.
<h1 id="h">Of <span class="citation" data-cites="a">@a</span></h1>
<ul>
<li><span class="citation" data-cites="b">@b</span></li>
</ul>
<blockquote>
<p><span class="citation" data-cites="c">[@c]</span></p>
</blockquote>
````````````````````````````````

In an inline note in a citation's brackets too: the note's text is read
as any note's, so `[@2]` there is a citation in brackets, not a bracket
and a key:

```````````````````````````````` example
[^[[@2]] @r]
.
<p><span class="citation" data-cites="r">[^[[@2]] @r]</span></p>
````````````````````````````````

Not in code:

```````````````````````````````` example
`@a` and

    [@b]
.
<p><code>@a</code> and</p>
<pre><code>[@b]</code></pre>
````````````````````````````````

### Note numbers

Each citation has a note number (`citationNoteNum`), for note styles. A
counter starts at 0. Outside notes, every citation and every note adds 1,
in document order, and takes the new value; inside a note, a citation
takes the note's number. A bracketed citation takes its number after its
suffix, so a key nested in the suffix shares it.

```````````````````````````````` example
@a [@b] and [see @c @d].[^1] Then ^[An inline note, @e.] @f.

[^1]: In @g note [@h].
.
<p><span class="citation" data-cites="a b">@a [@b]</span> and <span class="citation" data-cites="c">[see @c @d]</span>.<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> Then <a href="#fn2" class="footnote-ref" id="fnref2" role="doc-noteref"><sup>2</sup></a> <span class="citation" data-cites="f">@f</span>.</p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>In <span class="citation" data-cites="g">@g</span> note <span class="citation" data-cites="h">[@h]</span>.<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn2"><p>An inline note, <span class="citation" data-cites="e">@e</span>.<a href="#fnref2" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

Citations and notes in the metadata come first (pandoc reads the
metadata block first):

```````````````````````````````` example checked
---
nocite: |
  @a
---

[@b] and @c
.
<p><span class="citation" data-cites="b">[@b]</span> and <span class="citation" data-cites="c">@c</span></p>
````````````````````````````````

A note referenced twice is numbered at each reference:

```````````````````````````````` example
x[^1] y[^1] @c

[^1]: @a
.
<p>x<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> y<a href="#fn2" class="footnote-ref" id="fnref2" role="doc-noteref"><sup>2</sup></a> <span class="citation" data-cites="c">@c</span></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p><span class="citation" data-cites="a">@a</span><a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn2"><p><span class="citation" data-cites="a">@a</span><a href="#fnref2" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

### With link reference definitions

A definition whose label is a key: CommonMark reads it as a definition,
before any inline.

```````````````````````````````` example deviation 28
[@a]

[@a]: /u
.
<p><span class="citation" data-cites="a">[@a]</span></p>
.
[@a]
````````````````````````````````

A `*` or `_` right before a citation stops it only if it closes emphasis
(pandoc's markdown counts that as after a word); with nothing to close,
the citation stands. And brackets on the next line that are a reference
link are the link's, after a space (pandoc's markdown reads them for the
citation first, then finds the link, and puts a space for the line
ending):

```````````````````````````````` example
x*@a

*b*@c

@d
[e]

[e]: /u
.
<p>x*<span class="citation" data-cites="a">@a</span></p>
<p><em>b</em>@c</p>
<p><span class="citation" data-cites="d">@d</span> <a href="/u">e</a></p>
````````````````````````````````

A `*` in a link's text, a bracketed span's or a native span's closes no
emphasis opened outside it, so a `*` after it may close that emphasis
(and stop a citation), and a `*` in the text opens nothing that a `*`
after it closes:

```````````````````````````````` example
[*a](u)*@e
.
<p><a href="u">*a</a>*<span class="citation" data-cites="e">@e</span></p>
````````````````````````````````

With a native span, as pfm pairs emphasis around it (DEVIATIONS.md, 62:
pandoc's markdown closes the emphasis at the span's `*`):

```````````````````````````````` example deviation 62
*<span>*</span>*@e
.
<p><em><span>*</span></em>@e</p>
.
*<span>\*</span>*@e
````````````````````````````````

### Note numbers after links, spans and images

Citations and notes are counted in document order, in a link's text
too: after a reference link, a span or an image that is not alone in its
paragraph, the count goes on.

```````````````````````````````` example
[y @c]{.s} @d

<span>@e</span> @f

[x @g][r] @h

![i @i](p.png) @j

[r]: u
.
<p><span class="s">y <span class="citation" data-cites="c">@c</span></span> <span class="citation" data-cites="d">@d</span></p>
<p><span><span class="citation" data-cites="e">@e</span></span> <span class="citation" data-cites="f">@f</span></p>
<p><a href="u">x <span class="citation" data-cites="g">@g</span></a> <span class="citation" data-cites="h">@h</span></p>
<p><img src="p.png" alt="i @i" /> <span class="citation" data-cites="j">@j</span></p>
````````````````````````````````

So after an inline link: its citations count, and the count goes on
(pandoc's markdown forgets, after an inline link, what was counted in
its text, so that `@b` below would be 1; a reference link it counts as
here: DEVIATIONS.md, 58):

```````````````````````````````` example deviation 58
[x @a](u) @b
.
<p><a href="u">x <span class="citation" data-cites="a">@a</span></a> <span class="citation" data-cites="b">@b</span></p>
.
[x @a][r] @b

[r]: u
````````````````````````````````

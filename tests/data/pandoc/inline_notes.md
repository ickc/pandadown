## Inline notes (extension)

The `inline_notes` extension (on in pfm) reads `^[` and `]` around
inlines as a footnote written in place: a `Note` holding one paragraph.
There is no label and no definition. The HTML writer numbers it with the
other notes and puts its text in the notes section at the end.

These examples exercise the rules of pandoc's MANUAL ("Footnotes"). The expected outputs
are `pandoc -f markdown`'s.

```````````````````````````````` example
The river rose overnight.^[By two metres, the ferryman's
log says, though the gauge at the bridge was
broken.]
.
<p>The river rose overnight.<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>By two metres, the ferryman’s
log says, though the gauge at the bridge was
broken.<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

The note's contents are inlines, read as any others:

```````````````````````````````` example
a^[note with *emphasis*, `code` and $x$] c
.
<p>a<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> c</p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>note with <em>emphasis</em>, <code>code</code> and <span class="math inline">\(x\)</span><a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

The note ends at the `]` that matches its `[`. Brackets inside it are
balanced, as for a link's text:

```````````````````````````````` example
^[a [b] c] d]
.
<p><a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> d]</p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>a [b] c<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

Code spans, as everywhere, come first: a `]` in one is not a bracket.

```````````````````````````````` example
^[a `]` b] c]
.
<p><a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> c]</p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>a <code>]</code> b<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

Emphasis does not cross the note's brackets:

```````````````````````````````` example checked
*a ^[b* c] d*
.
<p><em>a <a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> d</em></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>b* c<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

A note may span lines, but not paragraphs:

```````````````````````````````` example
^[a
b]

^[c

d]
.
<p><a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<p>^[c</p>
<p>d]</p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>a
b<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

Without its `]`, it is text:

```````````````````````````````` example
a ^[b c

\^[d] and ^\[e]
.
<p>a ^[b c</p>
<p>^[d] and ^[e]</p>
````````````````````````````````

A note may be empty:

```````````````````````````````` example
a^[]
.
<p>a<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p><a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

### Links, notes and other brackets

A note may hold links, and a link's text may hold a note:

```````````````````````````````` example
x ^[a [b](/u) c] y [d ^[e] f](/v)
.
<p>x <a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> y <a href="/v">d <a href="#fn2" class="footnote-ref" id="fnref2" role="doc-noteref"><sup>2</sup></a> f</a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>a <a href="/u">b</a> c<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn2"><p>e<a href="#fnref2" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

Notes may nest; each is numbered where its `^[` is:

```````````````````````````````` example
a ^[b ^[c] d] e
.
<p>a <a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> e</p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>b <a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> d<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

The brackets are not a note when what follows them would make them a link
or a span: `(`, `[`, or attributes. Then the `^` is what it would be
without the note (here, with superscript, it closes at the second `^`):

```````````````````````````````` example
^[link](/foo)^ and ^[a]{.c}
.
<p><sup><a href="/foo">link</a></sup> and ^<span class="c">a</span></p>
````````````````````````````````

```````````````````````````````` example
^[a][b] and ^[a][]

[a]: /u
.
<p>^[a][b] and ^<a href="/u">a</a></p>
````````````````````````````````

A note comes before a reference link and a footnote reference:

```````````````````````````````` example checked
^[a] and ^[^1]

[a]: /u
[^1]: x
.
<p><a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> and <a href="#fn2" class="footnote-ref" id="fnref2" role="doc-noteref"><sup>2</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>a<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn2"><p>^1<a href="#fnref2" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

### In a note

An inline note in a note's definition is a note in the note (pandoc's
markdown reads a definition's text apart); the note's reference to itself
is text:

```````````````````````````````` example
x[^1]

[^1]: a ^[b]

    [^1]
.
<p>x<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>a <a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<p>[^1]<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

A reference to another note there is its text too, as pandoc's markdown
reads it (commonmark_x reads an empty `Str`: DEVIATIONS.md, 61):

```````````````````````````````` example deviation 61
x[^1]

[^1]: a [^2]

    [^1]

[^2]: c
.
<p>x<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>a [^2]</p>
<p>[^1]<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
.
x[^1]

[^1]: a \[^2]

    [^1]

[^2]: c
````````````````````````````````

### Citations

A citation in a note takes the note's number (`citationNoteNum`), and a
note counts as citations do, in document order, with notes by label:

```````````````````````````````` example
^[see @a] [@b] ^[x [@c]] [^1] and ^[n @d] @e

[^1]: y [@f]
.
<p><a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> <span class="citation" data-cites="b">[@b]</span> <a href="#fn2" class="footnote-ref" id="fnref2" role="doc-noteref"><sup>2</sup></a> <a href="#fn3" class="footnote-ref" id="fnref3" role="doc-noteref"><sup>3</sup></a> and <a href="#fn4" class="footnote-ref" id="fnref4" role="doc-noteref"><sup>4</sup></a> <span class="citation" data-cites="e">@e</span></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>see <span class="citation" data-cites="a">@a</span><a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn2"><p>x <span class="citation" data-cites="c">[@c]</span><a href="#fnref2" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn3"><p>y <span class="citation" data-cites="f">[@f]</span><a href="#fnref3" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn4"><p>n <span class="citation" data-cites="d">@d</span><a href="#fnref4" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

### Smart quotes

Quotes do not cross the note's brackets (an unmatched `"` is an opening
quote, as CommonMark's spec says: `smart.md`):

```````````````````````````````` example checked
"a ^[b "c] d"
.
<p>“a <a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a> d”</p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>b “c<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

### Deviation: superscript first

pandoc reads a superscript from its first `^`, so a `^` that closes one is
not a note's: `H^2^[n]` is `H`, a superscript `2`, then `[n]`. pfm reads
emphasis by CommonMark's delimiter rules, after the brackets: the `^[` is
a note, and the first `^` is left unmatched. pandoc reads it so with the
first `^` escaped:

```````````````````````````````` example deviation 34
H^2^[n]
.
<p>H^2<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>n<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
.
H\^2^[n]
````````````````````````````````

### After a superscript

```````````````````````````````` example checked
H^2^^[n]
.
<p>H<sup>2</sup><a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>n<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

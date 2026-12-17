## spaced_reference_links

With `spaced_reference_links` (off in pfm), a reference link's label may come after spaces, or a line ending, after its text.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
[a] [r] and [a]  [r] and [a]
[r]

[r]: /u
.
<p><a href="/u">a</a> and <a href="/u">a</a> and <a href="/u">a</a></p>
````````````````````````````````

The space may be a tab, or a line ending with indentation after it; the label is matched as for any reference (case-insensitively, spaces collapsed), and it works for an image and inside emphasis:

```````````````````````````````` example
[a]	[r] and [a]
  [R] and ![i] [r] and *[a] [r]*

[r]: /u
.
<p><a href="/u">a</a> and <a href="/u">a</a> and <img src="/u" alt="i" /> and <em><a href="/u">a</a></em></p>
````````````````````````````````

An empty label after the space is a collapsed reference, to the first brackets' own label; when the second label is defined too, it is the one that is used (and `[a]` need not be):

```````````````````````````````` example
[a] [] and [b] [c] and [d] [e]

[a]: /x
[c]: /y
[d]: /z
[e]: /w
.
<p><a href="/x">a</a> and <a href="/y">b</a> and <a href="/w">d</a></p>
````````````````````````````````

The label has to be defined: a spaced `[nodef]` leaves both brackets as text, even when the first one is defined and would be a link on its own. A defined label with no brackets before it, an inline link, or an escaped bracket do not make one:

```````````````````````````````` example
[a] [nodef] and [a](/u) [r] and [a] \[r]

[a]: /x
[r]: /u
.
<p>[a] [nodef] and <a href="/u">a</a> <a href="/u">r</a> and <a href="/x">a</a> [r]</p>
````````````````````````````````

Brackets after the space that are a citation or a note's reference are no label: the first brackets are a shortcut reference on their own, then the citation or the note:

```````````````````````````````` example
[a] [@c] and [a] [see @c] and [a] [^1]

[a]: /x
[^1]: n
.
<p><a href="/x">a</a> <span class="citation" data-cites="c">[@c]</span> and <a href="/x">a</a> <span class="citation" data-cites="c">[see @c]</span> and <a href="/x">a</a> <a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>n<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

A link's text holds no link, with the space as without it (CommonMark's precedence: the inner brackets are a link first, so the outer ones are text; pandoc's markdown makes the outer brackets the link, DEVIATIONS.md, 56):

```````````````````````````````` example deviation 56
[a [b] c] [r]

[b]: /y
[r]: /u
.
<p>[a <a href="/y">b</a> c] <a href="/u">r</a></p>
.
\[a [b](/y) c\] [r](/u)
````````````````````````````````

Off (pfm's default, as commonmark_x), the space ends the first reference: `[a]` is a shortcut link if defined, and `[r]` another:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
[a] [r]

[a]: /x
[r]: /u
.
<p><a href="/x">a</a> <a href="/u">r</a></p>
````````````````````````````````

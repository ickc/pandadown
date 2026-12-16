## Implicit figures (extension)

`implicit_figures` (on in pfm) makes an image alone in a paragraph a
figure, its description the caption, as commonmark_x does. Where markdown
reads it differently, pfm follows markdown: an `alt` attribute is the
image's description (the caption stays), and `latex-placement` is the
figure's attribute. The expected outputs are `pandoc -f
markdown-latex_macros`'s.

```````````````````````````````` example checked
![The caption](i.png){#fig .c alt="The description" latex-placement=h width=3}
.
<figure id="fig">
<img src="i.png" class="c" alt="The description" data-latex-placement="h" width="3" />
<figcaption>The caption</figcaption>
</figure>
````````````````````````````````

An image alone in a tight list's item, or a definition's, is a figure too
(pandoc's markdown makes the figure before the item's paragraph becomes
`Plain`):

```````````````````````````````` example
- ![a](a.png)
- b

term
:   ![c](c.png)
.
<ul>
<li><img src="a.png" alt="a" /></li>
<li>b</li>
</ul>
<dl>
<dt>term</dt>
<dd>
<img src="c.png" alt="c" />
</dd>
</dl>
````````````````````````````````

### Attributes of a figure's image

```````````````````````````````` example checked
![cap](a.png){alt="other" latex-placement=htbp #fig .c k=v}
.
<figure id="fig">
<img src="a.png" class="c" alt="other" data-latex-placement="htbp" data-k="v" />
<figcaption>cap</figcaption>
</figure>
````````````````````````````````

```````````````````````````````` example
- ![cap](a.png)
- b
.
<ul>
<li><img src="a.png" alt="cap" /></li>
<li>b</li>
</ul>
````````````````````````````````

### In notes

An image alone in a note's definition is a figure; in an inline note it
is not (its text is inlines):

```````````````````````````````` example checked oracle=markdown
a^[![c](i.png)]

b[^1]

[^1]: ![d](j.png)
.
<p>a<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></p>
<p>b<a href="#fn2" class="footnote-ref" id="fnref2" role="doc-noteref"><sup>2</sup></a></p>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p><img src="i.png" alt="c" /><a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
<li id="fn2"><figure>
<img src="j.png" alt="d" />
<figcaption aria-hidden="true">d</figcaption>
</figure>
<a href="#fnref2" class="footnote-back" role="doc-backlink">↩︎</a></li>
</ol>
</section>
````````````````````````````````

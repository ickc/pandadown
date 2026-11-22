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
<figure id="fig" data-latex-placement="h">
<img src="i.png" class="c" width="3" alt="The description" />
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
<li><figure>
<img src="a.png" alt="a" />
<figcaption aria-hidden="true">a</figcaption>
</figure></li>
<li>b</li>
</ul>
<dl>
<dt>term</dt>
<dd>
<figure>
<img src="c.png" alt="c" />
<figcaption aria-hidden="true">c</figcaption>
</figure>
</dd>
</dl>
````````````````````````````````

### Attributes of a figure's image

```````````````````````````````` example checked
![cap](a.png){alt="other" latex-placement=htbp #fig .c k=v}
.
<figure id="fig" data-latex-placement="htbp">
<img src="a.png" class="c" data-k="v" alt="other" />
<figcaption>cap</figcaption>
</figure>
````````````````````````````````

```````````````````````````````` example
- ![cap](a.png)
- b
.
<ul>
<li><figure>
<img src="a.png" alt="cap" />
<figcaption aria-hidden="true">cap</figcaption>
</figure></li>
<li>b</li>
</ul>
````````````````````````````````

### In notes

An image alone in a note's definition is a figure; in an inline note it
is not (its text is inlines):

```````````````````````````````` example checked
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

## Bracketed spans (extension)

`bracketed_spans` (on in pfm) reads `[text]{attributes}` as a `Span`, as
commonmark_x does. Where markdown reads it differently, pfm follows
markdown: the classes `smallcaps`, `ul` and `underline`, and the style
`font-variant: small-caps`, make `SmallCaps` and `Underline` (the first
class outermost), and a span is left only for the attributes that remain.
The expected outputs are `pandoc -f markdown-latex_macros`'s.

```````````````````````````````` example checked
[a]{.smallcaps} [b]{.ul .x} [c]{.smallcaps .underline} [d]{style="font-variant: small-caps"} [e]{#i .underline}
.
<p><span class="smallcaps">a</span> <span class="x"><u>b</u></span> <span class="smallcaps"><u>c</u></span> <span class="smallcaps">d</span> <span id="i"><u>e</u></span></p>
````````````````````````````````

### Classes that are inlines

```````````````````````````````` example checked
[a]{.smallcaps} [b]{.ul .x} [c]{.underline #i} <span class="smallcaps underline">d</span> [e]{style="font-variant: small-caps;"} [f]{.x .smallcaps}
.
<p><span class="smallcaps">a</span> <span class="x"><u>b</u></span> <span id="i"><u>c</u></span> <span class="smallcaps"><u>d</u></span> <span class="smallcaps">e</span> <span class="x"><span class="smallcaps">f</span></span></p>
````````````````````````````````

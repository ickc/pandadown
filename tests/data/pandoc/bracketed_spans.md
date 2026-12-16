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

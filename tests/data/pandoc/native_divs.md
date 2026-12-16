## Native divs (extension)

The `native_divs` extension (on in pfm) reads an HTML block that is only
`<div ...>` and a later one that is only `</div>`, among the same
blocks, as a `Div` around the blocks between, with the tag's attributes.
CommonMark's rules for HTML blocks decide what the blocks are: a `<div>`
tag starts an HTML block that goes on to a blank line, so the tags must
have blank lines around them. A `<div>` that does not close is closed at
the end of the blocks it is in, as pandoc does. The expected outputs are
`pandoc -f markdown-latex_macros`'s.

```````````````````````````````` example checked
<div class="x" id="d" data-k="v">

text

</div>
.
<div id="d" class="x" data-k="v">
<p>text</p>
</div>
````````````````````````````````

```````````````````````````````` example checked
<DIV id="a">

<div>

- b

</div>

</DIV>
.
<div id="a">
<div>
<ul>
<li>b</li>
</ul>
</div>
</div>
````````````````````````````````

```````````````````````````````` example checked
> <div class="q">
>
> x
>
> </div>
.
<blockquote>
<div class="q">
<p>x</p>
</div>
</blockquote>
````````````````````````````````

```````````````````````````````` example checked
<div class="x">

text
.
<div class="x">
<p>text</p>
</div>
````````````````````````````````

```````````````````````````````` example checked
text

</div>
.
<p>text</p>
</div>
````````````````````````````````

A paragraph that `</div>` interrupts is still a paragraph (`Para`), as
pandoc's markdown reads it:

```````````````````````````````` example checked
<div>

text
</div>
.
<div>
<p>text</p>
</div>
````````````````````````````````

### Deviation: markdown next to the tags

pandoc reads markdown right after a `<div>` tag, or right before
`</div>`; pfm keeps CommonMark's HTML block, which goes on to a blank
line (DESIGN.md: markdown_in_html_blocks is out of scope). pandoc reads
the raw block so when it is written with raw_attribute:

```````````````````````````````` example deviation 24
<div class="x">
**a**
</div>
.
<div class="x">
**a**
</div>
.
```{=html}
<div class="x">
**a**
</div>
```
````````````````````````````````

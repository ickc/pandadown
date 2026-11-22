## Blank before blockquote (extension)

With `blank_before_blockquote` (on in pfm), a block quote does not
interrupt a paragraph, nor a list item's. The expected outputs are
`pandoc -f markdown-latex_macros`'s.

```````````````````````````````` example checked
text
> not a quote

- a
  > nor this
.
<p>text
&gt; not a quote</p>
<ul>
<li>a
&gt; nor this</li>
</ul>
````````````````````````````````

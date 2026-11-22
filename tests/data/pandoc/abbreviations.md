## abbreviations

With `abbreviations` (off in pfm), PHP Markdown Extra's abbreviation definitions (`*[HTML]: ...`) at the start of a paragraph are read and dropped, as pandoc does (no output format uses them).
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
*[HTML]: Hyper Text

text HTML

*[a]: b
c
.
<p>text HTML</p>
<p>c</p>
````````````````````````````````

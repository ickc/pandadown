## mmd_header_identifiers

With `mmd_header_identifiers` (off in pfm), a heading that ends with `[label]` has the label as its identifier: lowercase, without spaces.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example checked
# Head [myid]
## Two [x Y] ##

Three [z]
-----
.
<h1 id="myid">Head</h1>
<h2 id="xy">Two</h2>
<h2 id="z">Three</h2>
````````````````````````````````

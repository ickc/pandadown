## mmd_link_attributes

With `mmd_link_attributes` (off in pfm), `key=value` pairs after a reference definition are the link's attributes.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
[a][r] ![i][r]

[r]: /u "t" width=10 height="20" class=x
.
<p><a href="/u" class="x" width="10" height="20" title="t">a</a> <img src="/u" title="t" class="x" width="10" height="20" alt="i" /></p>
````````````````````````````````

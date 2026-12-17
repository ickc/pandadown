## mmd_link_attributes

With `mmd_link_attributes` (off in pfm), `key=value` pairs after a reference definition are the link's attributes.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
[a][r] ![i][r]

[r]: /u "t" width=10 height="20" class=x
.
<p><a href="/u" class="x" width="10" height="20" title="t">a</a> <img src="/u" title="t" class="x" width="10" height="20" alt="i" /></p>
````````````````````````````````

Every kind of reference takes them (full `[a][r]`, collapsed `[r][]` and shortcut `[r]`), and a definition without a title takes them too; a title may be in any of its three forms before them. A key that is not a known attribute becomes `data-` in HTML:

```````````````````````````````` example checked
[r]: /u width=10 height=20

[a][r] and [r][] and [r]

[s]: /s 'single' k=v

[s]

[t]: /t (paren) k=v

[t]
.
<p><a href="/u" width="10" height="20">a</a> and <a href="/u" width="10" height="20">r</a> and <a href="/u" width="10" height="20">r</a></p>
<p><a href="/s" data-k="v" title="single">s</a></p>
<p><a href="/t" data-k="v" title="paren">t</a></p>
````````````````````````````````

A value is a word, or in double or single quotes with spaces inside; it may be empty. A key repeated takes the last value, and `class` accumulates:

```````````````````````````````` example checked
[r]: /u k="a b" k2='c d' k3= k4=x k4=y class="a b" class=c id=i

[r]
.
<p><a href="/u" id="i" class="a b c" data-k="a b" data-k2="c d" data-k3="" data-k4="y">r</a></p>
````````````````````````````````

The lines after a definition that hold only `key=value` pairs, indented or not, are the definition's too; a line that begins with pairs and goes on with other text makes the whole no definition, as one word more on its first line does:

```````````````````````````````` example checked
[r]: /u k=v
 l=w
m=n

[s]: /x
    o=p

[t]: /y
k=v more

[r] [s] [t]
.
<p>[t]: /y
k=v more</p>
<p><a href="/u" data-k="v" data-l="w" data-m="n">r</a> <a href="/x" data-o="p">s</a> [t]</p>
````````````````````````````````

What is not `key=value` ends the definition's reading: one word more on the line, or a space round the `=`, and the line is not a definition, so it is text:

```````````````````````````````` example checked
[r]: /u k=v extra

[s]: /u "t" a=b c = d

[r] [s]
.
<p>[r]: /u k=v extra</p>
<p>[s]: /u “t” a=b c = d</p>
<p>[r] [s]</p>
````````````````````````````````

Off (pfm's default), a definition with `key=value` after its destination is not a definition:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
[r]: /u "t" k=v

[r]
.
<p>[r]: /u “t” k=v</p>
<p>[r]</p>
````````````````````````````````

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

The label is the last `[...]` of the heading's text, after the text or touching it. Its characters are kept, lower-cased, but for spaces: any character may be in it, so that a label like `Id.X-y_z:1` or `ü` is an identifier as written. It goes with a closing run of `#` or trailing spaces, in a heading of any container; an identifier of its own (`{#other}`) wins over it:

```````````````````````````````` example checked
# Head [Id.X-y_z:1]

# Head [ü] ##

# Head[touching]  

- # In an item [item]

# Head [own] {#other}
.
<h1 id="id.x-y_z:1">Head</h1>
<h1 id="ü">Head</h1>
<h1 id="touching">Head</h1>
<ul>
<li><h1 id="item">In an item</h1></li>
</ul>
<h1 id="other">Head</h1>
````````````````````````````````

Only the last bracket counts, and only a plain one at the end: a link, brackets that are followed by text, and a reference link before it are not a label (the identifier is the usual one); a reference link as the first of two brackets stays a link:

```````````````````````````````` example checked
# Head [id](/u)

# Head [id]x

# Head [a] [last]

# [a] Head [b]

[a]: /u
.
<h1 id="head-id">Head <a href="/u">id</a></h1>
<h1 id="head-idx">Head [id]x</h1>
<h1 id="last">Head <a href="/u">a</a></h1>
<h1 id="b"><a href="/u">a</a> Head</h1>
````````````````````````````````

An escaped bracket is no label's, but a label may hold one; brackets right after another `]` are a reference's, not a label; an empty label is taken off and leaves the usual identifier; a label alone is an empty heading's; and attributes of the heading's own (`{.c}`) win over the label, which is taken off all the same:

```````````````````````````````` example checked
# Head \[id]

# Head [a\]]

# Head [a][b]

# Head [ ]

# [only]

# Head [x] {.c}
.
<h1 id="head-id">Head [id]</h1>
<h1 id="a\]">Head</h1>
<h1 id="head-ab">Head [a][b]</h1>
<h1 id="head">Head</h1>
<h1 id="only"></h1>
<h1 class="c" id="head-1">Head</h1>
````````````````````````````````

Two headings with the same label have the same identifier, as the labels are the author's: they are not made unique. An implicit reference to a heading (`[Head]`) goes to its label's identifier:

```````````````````````````````` example checked
# Head [id]

# Head [id]

## Other [o]

[Other]
.
<h1 id="id">Head</h1>
<h1 id="id">Head</h1>
<h2 id="o">Other</h2>
<p><a href="#o">Other</a></p>
````````````````````````````````

Off (pfm's default), `[id]` is part of the heading's text and the identifier is made from it:

```````````````````````````````` example checked oracle=markdown format=pfm
# Head [myid]
.
<h1 id="head-myid">Head [myid]</h1>
````````````````````````````````

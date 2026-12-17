## spaced_reference_links

With `spaced_reference_links` (off in pfm), a reference link's label may come after spaces, or a line ending, after its text.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
[a] [r] and [a]  [r] and [a]
[r]

[r]: /u
.
<p><a href="/u">a</a> and <a href="/u">a</a> and <a href="/u">a</a></p>
````````````````````````````````

The space may be a tab, or a line ending with indentation after it; the label is matched as for any reference (case-insensitively, spaces collapsed), and it works for an image and inside emphasis:

```````````````````````````````` example
[a]	[r] and [a]
  [R] and ![i] [r] and *[a] [r]*

[r]: /u
.
<p><a href="/u">a</a> and <a href="/u">a</a> and <img src="/u" alt="i" /> and <em><a href="/u">a</a></em></p>
````````````````````````````````

An empty label after the space is a collapsed reference, to the first brackets' own label; when the second label is defined too, it is the one that is used (and `[a]` need not be):

```````````````````````````````` example
[a] [] and [b] [c] and [d] [e]

[a]: /x
[c]: /y
[d]: /z
[e]: /w
.
<p><a href="/x">a</a> and <a href="/y">b</a> and <a href="/w">d</a></p>
````````````````````````````````

The label has to be defined: a spaced `[nodef]` leaves both brackets as text, even when the first one is defined and would be a link on its own. A defined label with no brackets before it, an inline link, or an escaped bracket do not make one:

```````````````````````````````` example
[a] [nodef] and [a](/u) [r] and [a] \[r]

[a]: /x
[r]: /u
.
<p>[a] [nodef] and <a href="/u">a</a> <a href="/u">r</a> and <a href="/x">a</a> [r]</p>
````````````````````````````````

Off (pfm's default, as commonmark_x), the space ends the first reference: `[a]` is a shortcut link if defined, and `[r]` another:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
[a] [r]

[a]: /x
[r]: /u
.
<p><a href="/x">a</a> <a href="/u">r</a></p>
````````````````````````````````

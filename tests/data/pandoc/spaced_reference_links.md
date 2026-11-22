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

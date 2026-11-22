## tex_math_double_backslash

`tex_math_double_backslash` (off in pfm) reads `\(...\)` as inline math and `\[...\]` as display math.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
a \\(x\\) b \\[y\\] c \(z\)
.
<p>a <span class="math inline">\(x\)</span> b <span class="math display">\[y\]</span> c (z)</p>
````````````````````````````````

The closer right after the opener is no math; one space between them is.

```````````````````````````````` example
a \\(\\) b \\[\\] c \\( \\) d
.
<p>a \(\) b \[\] c <span class="math inline">\(\)</span> d</p>
````````````````````````````````

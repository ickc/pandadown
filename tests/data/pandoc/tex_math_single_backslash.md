## tex_math_single_backslash

`tex_math_single_backslash` (off in pfm) reads `\(...\)` as inline math and `\[...\]` as display math, as pandoc 3.12.1 does: a backslash takes the next character with it, a `{...}` group (balanced, or no math) and a `%` comment (to the end of its line) may hold the closer, a digit may follow (only `$5` is no math), and the closer right after the opener is no math.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
a \(x\) b \[y\] c \\(z\\) \(a\)5 \(\text{\)}\)
.
<p>a <span class="math inline">\(x\)</span> b <span class="math display">\[y\]</span> c \(z\) <span class="math inline">\(a\)</span>5 <span class="math inline">\(\text{\)}\)</span></p>
````````````````````````````````

```````````````````````````````` example checked
a \(x % \)
y\) b \(c { \) } \) d \(e { \) f \[g \\] h\] i \( j \ \)
.
<p>a <span class="math inline">\(x % \)
y\)</span> b <span class="math inline">\(c { \) }\)</span> d (e { ) f <span class="math display">\[g \\] h\]</span> i <span class="math inline">\(j \ \)</span></p>
````````````````````````````````

The closer right after the opener is no math; one space between them is.

```````````````````````````````` example
a \(\) b \[\] c \( \) d \(\)\) e
.
<p>a () b [] c <span class="math inline">\(\)</span> d ()) e</p>
````````````````````````````````

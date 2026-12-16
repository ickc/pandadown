## mark

`mark` (off in pfm) reads `==text==` as a span of class `mark`, by the rules of emphasis delimiters (in twos, flanking). A deviation: pandoc does not close a mark across a `==` with spaces around it, which pfm reads by CommonMark's rules.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
a ==b *c*== d ==e= f== x==y==
.
<p>a <mark>b <em>c</em></mark> d <mark>e= f</mark> x<mark>y</mark></p>
````````````````````````````````

```````````````````````````````` example
==*a*== and a === b ===
.
<p><mark><em>a</em></mark> and a === b ===</p>
````````````````````````````````

A `==` with spaces on both sides neither opens nor closes, so it is text
inside a mark (DEVIATIONS.md, 45); pandoc reads it so as a span of class
`mark`:

```````````````````````````````` example deviation 45
==a == b==
.
<p><mark>a == b</mark></p>
.
[a == b]{.mark}
````````````````````````````````

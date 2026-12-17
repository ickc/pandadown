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

A mark is `==` that opens and `==` that closes, by the rules of emphasis: the opener is not followed by a space, the closer not preceded by one, and it may start and end inside a word. It holds inlines, over a line ending too, and sits in any inline, a heading and a list:

```````````````````````````````` example checked
a==b== and ==a==b and ==a
b== and ==a=b==

# ==c==

- ==d== ~~e~~ ^f^ [==g==](/u) ![==h==](/i)
.
<p>a<mark>b</mark> and <mark>a</mark>b and <mark>a
b</mark> and <mark>a=b</mark></p>
<h1 id="c"><mark>c</mark></h1>
<ul>
<li><mark>d</mark> <del>e</del> <sup>f</sup> <a href="/u"><mark>g</mark></a> <img src="/i" alt="h" /></li>
</ul>
````````````````````````````````

It nests with emphasis and spans, in either order:

```````````````````````````````` example checked
==*a*== and *==a==* and **==a==** and ==**a**== and ==[a]{.x}== and [==a==]{.y}
.
<p><mark><em>a</em></mark> and <em><mark>a</mark></em> and <strong><mark>a</mark></strong> and <mark><strong>a</strong></mark> and <mark><span class="x">a</span></mark> and <span class="y"><mark>a</mark></span></p>
````````````````````````````````

What is not a mark: a single `=`; a longer run, whose extra `=` stay text; a `==` with a space on both sides, or nothing; one that is escaped; or in code or in math:

```````````````````````````````` example checked
=a= and ===a== and ==a=== and == and ==== and \==a== and `==a==` and $==a==$
.
<p>=a= and =<mark>a</mark> and <mark>a</mark>= and == and ==== and ==a== and <code>==a==</code> and <span class="math inline">\(==a==\)</span></p>
````````````````````````````````

A closer is the first `==` that can close; one after it is text:

```````````````````````````````` example checked
==a==b== and ==a== b==
.
<p><mark>a</mark>b== and <mark>a</mark> b==</p>
````````````````````````````````

Marks nest as emphasis does, by the delimiter rules (a deviation, as in `==a == b==` above), and an overlap with emphasis is read as the rules read it; pandoc reads no mark in these:

```````````````````````````````` example deviation 45
====a====
.
<p><mark><mark>a</mark></mark></p>
.
[[a]{.mark}]{.mark}
````````````````````````````````

```````````````````````````````` example deviation 45
==a ==b== c==
.
<p><mark>a <mark>b</mark> c</mark></p>
.
[a [b]{.mark} c]{.mark}
````````````````````````````````

```````````````````````````````` example deviation 45
==a*b==c*
.
<p><mark>a*b</mark>c*</p>
.
[a\*b]{.mark}c\*
````````````````````````````````

Off (pfm's default), `==` is text:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
==a== and ==b c==
.
<p>==a== and ==b c==</p>
````````````````````````````````

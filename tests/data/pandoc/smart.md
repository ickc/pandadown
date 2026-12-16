## smart

pfm's smart is commonmark_x's (`../ext/smart.md`) wherever that spec
says how to read something (dashes, quotes that pair), and pandoc's markdown's
where it is silent (the non-breaking space after an abbreviation,
below). The
expected outputs are `pandoc -f markdown-latex_macros`'s.

### Dashes

Two hyphens are an en dash, three an em dash. A longer run splits into
dashes of one kind where it can, else em dashes first and as few en
dashes as possible (`----` two en dashes, `-------` an em dash and two en
dashes), as CommonMark's spec has it. pandoc's markdown reads a run
greedily instead, `---` then `--` then a hyphen left over (`----` is
`—-`): a deviation.

```````````````````````````````` example deviation 39
a--b a---b a----b a-----b a------b a-------b
.
<p>a–b a—b a––b a—–b a——b a—––b</p>
.
a–b a—b a––b a—–b a——b a—––b
````````````````````````````````

### Quotes

Quotes pair by CommonMark's delimiter rules. An unmatched `"` is a
closing quote unless it could open one, as commonmark.js (CommonMark's
reference implementation) and pandoc's markdown read it; commonmark-hs's
spec says an opening quote (`../ext/smart.md`), but its example is one
that could open (DESIGN, "Upstream issues"). With smart_x (on in pfm),
one after a digit is a prime instead (`smart_x.md`).

```````````````````````````````` example
a" b and "c
.
<p>a” b and “c</p>
````````````````````````````````

pandoc's markdown opens no single quote right after emphasis closes (as
right after a word); by the delimiter rules, as in commonmark.js, one may
open there: a deviation.

```````````````````````````````` example deviation native 40
*c*'d'
.
<p><em>c</em>‘d’</p>
.
[ Para [ Emph [ Str "c" ] , Quoted SingleQuote [ Str "d" ] ] ]
````````````````````````````````

### Abbreviations

As in pandoc's markdown, the space after one of pandoc's abbreviations
(`Mr.`, `p.`, `No.`...) is a non-breaking space, unless a citation or a
note follows. An escaped period ends no abbreviation, so `No\. The`
keeps its space: that is how a writer keeps one.

```````````````````````````````` example
Mr. Smith, No. 5, No\. The end.
.
<p>Mr. Smith, No. 5, No. The end.</p>
````````````````````````````````

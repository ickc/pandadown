## short_subsuperscripts

`short_subsuperscripts` (off in pfm): a `^` or `~` that closes nothing, before letters and digits, makes them a superscript or subscript, as MultiMarkdown's. With it, a superscript or subscript between two delimiters holds no spaces, as in pandoc's markdown (`superscript.md`): else `x^2 y^3` would be one superscript.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example checked
x^2 H~2~O a^bc^ x^2.5 e^-1 y~i,j
.
<p>x<sup>2</sup> H<sub>2</sub>O a<sup>bc</sup> x<sup>2</sup>.5 e^-1 y<sub>i</sub>,j</p>
````````````````````````````````

The short form is the letters and digits (of any script) that follow the `^` or `~`, up to the first other character: a space, punctuation or `_` ends it. It needs at least one, so `^` or `~` before anything else is text, and it starts anywhere, at the start of a word or after a space:

```````````````````````````````` example checked
x^2 y^3 and x^ab cd and 10^th and x^é x^日 x^αβ1

x^a_b and x^a.b and x^(2) and x^-2 and x^*a*

^1 and x ^4 and a~1 and H~2O and ~1
.
<p>x<sup>2</sup> y<sup>3</sup> and x<sup>ab</sup> cd and 10<sup>th</sup> and x<sup>é</sup> x<sup>日</sup> x<sup>αβ1</sup></p>
<p>x<sup>a</sup>_b and x<sup>a</sup>.b and x^(2) and x^-2 and x^<em>a</em></p>
<p><sup>1</sup> and x <sup>4</sup> and a<sub>1</sub> and H<sub>2O</sub> and <sub>1</sub></p>
````````````````````````````````

A closing delimiter makes the long form, as in `superscript.md`, with no space inside; the next one is a new start:

```````````````````````````````` example checked
x^2^ and x^2^3 and x^ab^c^d and x~1~2 and a~~1~~ and a^b c^ d
.
<p>x<sup>2</sup> and x<sup>2</sup>3 and x<sup>ab</sup>c<sup>d</sup> and x<sub>1</sub>2 and a<del>1</del> and a<sup>b</sup> c^ d</p>
````````````````````````````````

An escaped delimiter is text, and so is one in a code span or in math; the short form is read in a link's text, and in a line ending a paragraph, and an image's description is plain text:

```````````````````````````````` example checked
x\^a and x^\^a and `x^2` and $x^2$ and [x^2](/u) and ![x^2](/i)
x^1
y^2
.
<p>x^a and x^^a and <code>x^2</code> and <span class="math inline">\(x^2\)</span> and <a href="/u">x<sup>2</sup></a> and <img src="/i" alt="x2" />
x<sup>1</sup>
y<sup>2</sup></p>
````````````````````````````````

Off (pfm's default, with superscript and subscript), a `^` or `~` that closes nothing is text:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
x^2 and H~2O
.
<p>x^2 and H~2O</p>
````````````````````````````````

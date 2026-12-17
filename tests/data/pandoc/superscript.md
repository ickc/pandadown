## superscript

`superscript` and `subscript` (on in pfm) read `^text^` and `~text~` as
commonmark_x does (`../ext/superscript.md`, `../ext/subscript.md`):
spaces and formatting may be inside, but not at either end. (pandoc's
markdown allows no spaces, nor line endings, between the delimiters:
commonmark_x's dialect against it. pandoc's markdown can write a space
there only as a non-breaking space, `^a\ b^`, so the pfm writer writes
`^a b^`, which pandoc's markdown reads as text.) The expected outputs are
`pandoc -f commonmark_x`'s.

```````````````````````````````` example checked
2^10^ H~2~O ~~g h~~ a^ b^ c~d ~
.
<p>2<sup>10</sup> H<sub>2</sub>O <del>g h</del> a^ b^ c~d ~</p>
````````````````````````````````

```````````````````````````````` example
a^b c^ d~e *f*~ g^h
i^
.
<p>a<sup>b c</sup> d<sub>e <em>f</em></sub> g<sup>h
i</sup></p>
````````````````````````````````

A delimiter that is followed by a space (or a line ending) does not open, and one that follows a space does not close; the text may hold both, and runs over a line ending, but not over a blank line (the paragraph ends). The text may begin and end inside a word:

```````````````````````````````` example
a^ b^ and a^b ^ and ^ a^ and ^^ and a^1^st and 1^st^

a^b
c^ d

a^b

c^ d
.
<p>a^ b^ and a<sup>b ^ and ^ a</sup> and ^^ and a<sup>1</sup>st and 1<sup>st</sup></p>
<p>a<sup>b
c</sup> d</p>
<p>a^b</p>
<p>c^ d</p>
````````````````````````````````

The text may hold any inline, and may be held by one; a superscript in a superscript, and one with a subscript, nest; with `~~` the rule of strikeout (two tildes) applies, as in `a~~b~`:

```````````````````````````````` example
a^*b*^ and *a^b^* and a^b *c*^ d and x^`c`^ and x^$m$^ and x^[l](/u)^ and x^![i](/i)^

a^^b^^ and x^a~b~^ and x~a^b^~ and a~~b~ and a~b~~

H~2~O and a~b c~ d and ~ a~ b~
.
<p>a<sup><em>b</em></sup> and <em>a<sup>b</sup></em> and a<sup>b <em>c</em></sup> d and x<sup><code>c</code></sup> and x<sup><span class="math inline">\(m\)</span></sup> and x<sup><a href="/u">l</a></sup> and x<sup><img src="/i" alt="i" /></sup></p>
<p>a<sup><sup>b</sup></sup> and x<sup>a<sub>b</sub></sup> and x<sub>a<sup>b</sup></sub> and a<del>b~ and a~b</del></p>
<p>H<sub>2</sub>O and a<sub>b c</sub> d and ~ a~ b~</p>
````````````````````````````````

A backslash makes a delimiter text, and so does a code span or math (above); an escape inside is the character; attributes may follow, as on any inline (`attributes.md`):

```````````````````````````````` example
a^b\^c^ and a\^b^ and x^a^{.c} and ^b^{#i}
.
<p>a<sup>b^c</sup> and a^b^ and x<span class="c" data-wrapper="1"><sup>a</sup></span> and <span id="i" data-wrapper="1"><sup>b</sup></span></p>
````````````````````````````````

Off (`-superscript`), `^` is text:

```````````````````````````````` example checked oracle=commonmark_x format=pfm-superscript
a^b^ and H~2~O
.
<p>a^b^ and H<sub>2</sub>O</p>
````````````````````````````````

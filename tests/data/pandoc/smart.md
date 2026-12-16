## smart

pfm's smart is commonmark_x's (`../ext/smart.md`). The expected outputs
are `pandoc -f commonmark_x`'s.

### Dashes

Two hyphens are an en dash, three an em dash. A longer run splits into
dashes of one kind where it can, else em dashes first and as few en
dashes as possible (`----` two en dashes, `-------` an em dash and two en
dashes). (pandoc's markdown reads a run greedily, `----` is `—-`: an AST
convention against it, DESIGN.md, "The AST conventions".)

```````````````````````````````` example checked
a--b a---b a----b a-----b a------b a-------b
.
<p>a–b a—b a––b a—–b a——b a—––b</p>
````````````````````````````````

### Quotes

Quotes pair by CommonMark's delimiter rules; an unmatched `"` is an
opening quote, as commonmark-hs's spec says. With smart_x (on in pfm),
one after a digit is a prime instead (`smart_x.md`).

```````````````````````````````` example checked
a" b and "c
.
<p>a“ b and “c</p>
````````````````````````````````

A single quote may open right after emphasis closes (pandoc's markdown
opens none there, as right after a word):

```````````````````````````````` example checked
*c*'d'
.
<p><em>c</em>‘d’</p>
````````````````````````````````

### Abbreviations

The space after `Mr.`, `p.` and the like is a space (pandoc's markdown
makes it a non-breaking space after its list of abbreviations; an AST
convention):

```````````````````````````````` example checked
Mr. Smith, No. 5, No\\. The end.
.
<p>Mr. Smith, No. 5, No\. The end.</p>
````````````````````````````````

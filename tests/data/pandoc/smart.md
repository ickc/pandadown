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

### Quotes pair and nest

A `"` or a `'` that opens is followed by non-space and one that closes is preceded by non-space, by CommonMark's delimiter rules, wherever the text is: over a line ending, in emphasis and its text, in a link's text, a heading, a list item and an image's description. A quote is left alone in a code span, in math, escaped, and or in a link's title:

```````````````````````````````` example checked
"a" and 'b' and "a 'b' c" and 'a "b" c' and "'a'" and '"a"'

"a
b" and *"c"* and "*d*" and [a "b"](/u "it's") and ![a "b"](/i)

# "e"

- 'f'

`"g"` and $"h"$ and \"i\" and \'j\'
.
<p>“a” and ‘b’ and “a ‘b’ c” and ‘a “b” c’ and “‘a’” and ‘“a”’</p>
<p>“a
b” and <em>“c”</em> and “<em>d</em>” and <a href="/u" title="it&#39;s">a “b”</a> and <img src="/i" alt="a “b”" /></p>
<h1 id="e">“e”</h1>
<ul>
<li>‘f’</li>
</ul>
<p><code>"g"</code> and <span class="math inline">\(&quot;h&quot;\)</span> and "i" and 'j'</p>
````````````````````````````````

### Apostrophes

A `'` that closes nothing is an apostrophe (a right single quote), after a letter, at the start of a word or alone, and the ones that pair are quotes:

```````````````````````````````` example checked
don't and it's and 'tis and rock 'n' roll and '90s and y'all and 5 o'clock and 'em

' and '' and 'a and a' and 'a' and a'b
.
<p>don’t and it’s and ’tis and rock ‘n’ roll and ’90s and y’all and 5 o’clock and ’em</p>
<p>’ and ’’ and ‘a and a’ and ‘a’ and a’b</p>
````````````````````````````````

### Unpaired double quotes

A `"` that pairs with no other is an opening quote (a left double quote), whatever is before it; so `a" b` is not a closing quote (commonmark-hs's smart spec):

```````````````````````````````` example checked
"a" "b" "c

"

a" and ""a"" and """a"""
.
<p>“a” “b” “c</p>
<p>“</p>
<p>a“ and ““a”” and “““a”””</p>
````````````````````````````````

Quotes that touch punctuation pair as with a letter:

```````````````````````````````` example checked
(“a”) and "(a)" and ("a") and ["a"] and "a".  "a," and "a"? and “a” ‘b’ "c"
.
<p>(“a”) and “(a)” and (“a”) and [“a”] and “a”. “a,” and “a”? and “a” ‘b’ “c”</p>
````````````````````````````````

### Ellipses

Three dots are an ellipsis (a run of four is an ellipsis and a dot); two, and three with spaces between, are not; one in an ellipsis may be followed by a quote:

```````````````````````````````` example checked
wait... and .... and . . . and .. and a ... b

"..." and ..."
.
<p>wait… and …. and . . . and .. and a … b</p>
<p>“…” and …“</p>
````````````````````````````````

### Smart punctuation next to other syntax

Dashes and quotes meet: `"a"--"b"` is two quotes and an en dash; an escaped dot ends an ellipsis:

```````````````````````````````` example checked
a--b and "a"--"b" and a... "b" and \... and .\..
.
<p>a–b and “a”–“b” and a… “b” and ... and ...</p>
````````````````````````````````

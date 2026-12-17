## smart_x (pfm's own)

With `smart_x` (on in pfm, with smart), a quote that pairs with no other
right after a digit is a prime: `"` a double prime `″` (inches, seconds of
arc), `'` a prime `′` (feet, minutes of arc), but not a `'` before a
letter (`70's`, an apostrophe). Quotes that pair are quotes, and a run of
two (`28''`) stays as smart reads it. Off, they are smart's (an unmatched `"` opens, `33“`; an unmatched `'` is `’`), as commonmark_x reads them; the pfm writer writes `″` and `′` as they are, so pandoc reads its output the same either way. As WordPress's
`wptexturize` does. The expected outputs are `pandoc -f
markdown-latex_macros`'s.

```````````````````````````````` example deviation smart_x
a 33" TV, 5'11", a 3.5' beam, 1/2" and 5.25"x
.
<p>a 33″ TV, 5′11″, a 3.5′ beam, 1/2″ and 5.25″x</p>
.
a 33″ TV, 5′11″, a 3.5′ beam, 1/2″ and 5.25″x
````````````````````````````````

```````````````````````````````` example
the 70's, "911" and '7', 28'' x
.
<p>the 70’s, “911” and ‘7’, 28’’ x</p>
````````````````````````````````

The prime is where a quote that pairs with none follows a digit, with a `-`, a letter or the end after it, in any inline; a `'` before a letter is an apostrophe, and the rest of the quotes are smart's:

```````````````````````````````` example deviation smart_x
12"-14", 3'-4', a5" and the 5'.
.
<p>12″-14″, 3′-4′, a5″ and the 5′.</p>
.
12″-14″, 3′-4′, a5″ and the 5′.
````````````````````````````````

```````````````````````````````` example deviation smart_x
[5"](/u) and *5"* and 6' **7"** and 5'a and 5"a
.
<p><a href="/u">5″</a> and <em>5″</em> and 6′ <strong>7″</strong> and 5’a and 5″a</p>
.
[5″](/u) and *5″* and 6′ **7″** and 5’a and 5″a
````````````````````````````````

Where a quote pairs, or no digit comes before it, it is smart's, as commonmark_x reads it (an unmatched `"` opens a quote, and is no prime after a space). Nothing is a prime in code and math, or escaped:

```````````````````````````````` example checked oracle=commonmark_x
"a 5" b" and the "5" and 'a 5' b'

5 " and 5 ' and "5 and '5 and 5\" and 5\' and `5"` and $5"$
.
<p>“a 5” b“ and the “5” and ‘a 5’ b’</p>
<p>5 “ and 5 ’ and “5 and ’5 and 5" and 5' and <code>5"</code> and <span class="math inline">\(5&quot;\)</span></p>
````````````````````````````````

Off (`-smart_x`, with smart), the quotes are smart's, as commonmark_x reads them: an unmatched `"` opens a quote, whatever is before it (`33“`), and an unmatched `'` is an apostrophe:

```````````````````````````````` example checked oracle=commonmark_x format=pfm-smart_x
a 33" TV, 5'11" and 3.5'
.
<p>a 33“ TV, 5’11“ and 3.5’</p>
````````````````````````````````

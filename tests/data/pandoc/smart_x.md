## smart_x (pfm's own)

With `smart_x` (on in pfm, with smart), a quote that pairs with no other
right after a digit is a prime: `"` a double prime `″` (inches, seconds of
arc), `'` a prime `′` (feet, minutes of arc), but not a `'` before a
letter (`70's`, an apostrophe). Quotes that pair are quotes, and a run of
two (`28''`) stays as smart reads it. Off, they are smart's (`”`, `’`),
as in pandoc's markdown, so pandoc reads the pfm writer's output (which
writes `″` and `′` as they are) the same either way. As WordPress's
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

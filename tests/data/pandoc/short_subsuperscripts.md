## short_subsuperscripts

`short_subsuperscripts` (off in pfm): a `^` or `~` that closes nothing, before letters and digits, makes them a superscript or subscript, as MultiMarkdown's. With it, a superscript or subscript between two delimiters holds no spaces, as in pandoc's markdown (`superscript.md`): else `x^2 y^3` would be one superscript.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example checked
x^2 H~2~O a^bc^ x^2.5 e^-1 y~i,j
.
<p>x<sup>2</sup> H<sub>2</sub>O a<sup>bc</sup> x<sup>2</sup>.5 e^-1 y<sub>i</sub>,j</p>
````````````````````````````````

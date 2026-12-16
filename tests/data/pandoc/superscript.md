## superscript

`superscript` and `subscript` (on in pfm) read `^text^` and `~text~` as
commonmark_x does (`../ext/superscript.md`, `../ext/subscript.md`):
spaces and formatting may be inside, but not at either end. pandoc's
markdown allows no spaces (nor line endings) between the delimiters: a
deviation. pandoc's markdown can write a space there only as a
non-breaking space (`^a\ b^`), so the pfm writer writes `^a b^`, which
pandoc reads as text. The expected outputs are `pandoc -f
markdown-latex_macros`'s (with the extension on, for one that is off in
pfm).

```````````````````````````````` example checked
2^10^ H~2~O ~~g h~~ a^ b^ c~d ~
.
<p>2<sup>10</sup> H<sub>2</sub>O <del>g h</del> a^ b^ c~d ~</p>
````````````````````````````````

```````````````````````````````` example deviation native 41
a^b c^ d~e *f*~ g^h
i^
.
<p>a<sup>b c</sup> d<sub>e <em>f</em></sub> g<sup>h
i</sup></p>
.
[ Para
    [ Str "a"
    , Superscript [ Str "b" , Space , Str "c" ]
    , Space
    , Str "d"
    , Subscript [ Str "e" , Space , Emph [ Str "f" ] ]
    , Space
    , Str "g"
    , Superscript [ Str "h" , SoftBreak , Str "i" ]
    ]
]
````````````````````````````````

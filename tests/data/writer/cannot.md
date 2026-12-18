## What the writer cannot write

An example for each entry of DESIGN.md's "What the writer cannot write",
numbered as there (`cannot=N`): the input, the text written, and what it
reads back to. `pandoc` marks an entry where pandadown reads the text
back as it was and pandoc's markdown does not. The format is
`tests/writer_spec.rs`'s; `--wrap=preserve`.

### 1. An inline HTML tag over several lines

pandoc reads `a`, then the `<script` line and the rest as a raw HTML
block:

```````````````````````````````` example flavours=pfm cannot=1 pandoc
a <script
src="x"></script> b
. pfm
a <script
src="x">`</script>`{=html} b
````````````````````````````````

### 2. Withdrawn: example references and example lists

A reference before its list counts for no note number (DEVIATIONS.md,
64), so the citations after it keep theirs when it is written as its
number; and each example list is written so that the count reaches its
start ("Example lists" in `pfm.md`). Both read back as they were
(2026-12-17):

```````````````````````````````` example flavours=pfm
See (@a) and [@k].

(@a) One.
. pfm
See (1) and [@k].

(@) One.
````````````````````````````````

```````````````````````````````` example flavours=pfm
(@) e
(#) f

@x. one
. pfm
(@) e
(#) f

@. one
````````````````````````````````

### 3. Table widths, with table_width_attributes off

```````````````````````````````` example flavours=pfm-table_width_attributes cannot=3
+---------------+---------------+--------------------+
| Tool          | Weight        | Uses               |
+===============+===============+====================+
| Hammer        | 0.8 kg        | - driving nails    |
|               |               | - pulling nails    |
+---------------+---------------+--------------------+
. pfm-table_width_attributes
+--------+--------+-----------------+
| Tool   | Weight | Uses            |
+========+========+=================+
| Hammer | 0.8 kg | - driving nails |
|        |        | - pulling nails |
+--------+--------+-----------------+
. reads back
[{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidth","c":0.125}],[{"t":"AlignDefault"},{"t":"ColWidth","c":0.125}],[{"t":"AlignDefault"},{"t":"ColWidth","c":0.25}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Para","c":[{"t":"Str","c":"Tool"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Para","c":[{"t":"Str","c":"Weight"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Para","c":[{"t":"Str","c":"Uses"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Para","c":[{"t":"Str","c":"Hammer"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Para","c":[{"t":"Str","c":"0.8"},{"t":"Space"},{"t":"Str","c":"kg"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Str","c":"driving"},{"t":"Space"},{"t":"Str","c":"nails"}]}],[{"t":"Plain","c":[{"t":"Str","c":"pulling"},{"t":"Space"},{"t":"Str","c":"nails"}]}]]}]]]]]]],[["",[],[]],[]]]}]
````````````````````````````````

### 4. A space in a superscript or subscript

pandoc reads text:

```````````````````````````````` example flavours=pfm cannot=4 pandoc
^a b^ and ~c d~
. pfm
^a b^ and ~c d~
````````````````````````````````

### 5. A quotation in single quotes right after emphasis

pandoc reads an apostrophe and a closing quote:

```````````````````````````````` example flavours=pfm cannot=5 pandoc
*c*'d'
. pfm
*c*'d'
````````````````````````````````

### 6. Math with a `%` before its closer

```````````````````````````````` example json flavours=pfm,commonmark_x cannot=6
[{"t":"Para","c":[{"t":"Math","c":[{"t":"InlineMath"},"\\sim 120%"]}]}]
. pfm
$\sim 120%$
. reads back
[{"t":"Para","c":[{"t":"Str","c":"$"},{"t":"RawInline","c":["tex","\\sim "]},{"t":"Str","c":"120%$"}]}]
. written again
\$\sim 120%\$
. commonmark_x
$\sim 120%$
. reads back
[{"t":"Para","c":[{"t":"Str","c":"$\\sim"},{"t":"Space"},{"t":"Str","c":"120%$"}]}]
. written again
\$\sim 120%\$
````````````````````````````````

### 7. Two code spans side by side

```````````````````````````````` example json cannot=7
[{"t":"Para","c":[{"t":"Code","c":[["",[],[]],"a"]},{"t":"Code","c":[["",[],[]],"b"]}]}]
. pfm commonmark_x
`a``b`
. reads back
[{"t":"Para","c":[{"t":"Code","c":[["",[],[]],"a``b"]}]}]
. written again
```a``b```
````````````````````````````````

### 8. Withdrawn: an image alone in a tight list's item

pfm makes a figure only from a paragraph, as commonmark_x does
(2026-12-16), so the item's `Plain` reads back as it was:

```````````````````````````````` example json flavours=pfm
[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Image","c":[["",[],[]],[{"t":"Str","c":"a"}],["b.png",""]]}]}]]}]
. pfm
- ![a](b.png)
````````````````````````````````

### 9. A heading over several lines

pandoc reads a paragraph `a`, and `b` as a heading:

```````````````````````````````` example flavours=pfm cannot=9 pandoc
a
b
===
. pfm
a
b
===
````````````````````````````````

### 10. Withdrawn: raw TeX over several lines first in a paragraph

A raw code span keeps its line endings, as commonmark_x's does
(2026-12-16), so the text reads back as it was:

```````````````````````````````` example flavours=pfm
\begin{x}
a
\end{x} b
. pfm
`\begin{x}
a
\end{x}`{=tex} b
````````````````````````````````

### 11. Display math that ends in a backslash

```````````````````````````````` example json flavours=pfm,commonmark_x cannot=11
[{"t":"Para","c":[{"t":"Math","c":[{"t":"DisplayMath"},"a\\"]}]}]
. pfm commonmark_x
$$a\$$
. reads back
[{"t":"Para","c":[{"t":"Str","c":"$"},{"t":"Math","c":[{"t":"InlineMath"},"a\\$"]}]}]
. written again
\$$a\$$
````````````````````````````````

### 12. Emphasis inside emphasis that opens mid-word

```````````````````````````````` example flavours=commonmark_x,gfm,commonmark cannot=12
o*b***b*o*
. commonmark_x
o*b*b*o*
. reads back
[{"t":"Para","c":[{"t":"Str","c":"o"},{"t":"Emph","c":[{"t":"Str","c":"b"}]},{"t":"Str","c":"b"},{"t":"Emph","c":[{"t":"Str","c":"o"}]}]}]
````````````````````````````````

### 13. A paragraph that is one soft break

```````````````````````````````` example json flavours=commonmark_x,gfm,commonmark cannot=13
[{"t":"Para","c":[{"t":"SoftBreak"}]}]
. commonmark_x
[_]: #
{.empty}

. reads back
[{"t":"Para","c":[]}]
. written again
[_]: #
{.empty}
. gfm commonmark


. reads back
[]
. written again
````````````````````````````````

### 14. A heading that begins with a line ending

```````````````````````````````` example json cannot=14
[{"t":"Header","c":[2,["a",[],[]],[{"t":"SoftBreak"},{"t":"Str","c":"a"}]]}]
. pfm gfm

a
---
. reads back
[{"t":"Header","c":[2,["a",[],[]],[{"t":"Str","c":"a"}]]}]
. written again
## a
. commonmark_x

a {#a}
---
. reads back
[{"t":"Header","c":[2,["a",[],[]],[{"t":"Str","c":"a"}]]}]
. written again
## a
. commonmark

a
---
. reads back
[{"t":"Header","c":[2,["",[],[]],[{"t":"Str","c":"a"}]]}]
. written again
## a
````````````````````````````````

### 15. An AST that no reader of the flavour makes

A `Str` with a space, which no flavour reads (`&#32;` is a `Space`),
`Underline` and a line block, which pfm reads (`<span
class="underline">` and `|` lines) and the CommonMark flavours do not:

```````````````````````````````` example json cannot=15
[{"t":"Para","c":[{"t":"Str","c":"a b"},{"t":"Space"},{"t":"Underline","c":[{"t":"Str","c":"u"}]}]},{"t":"LineBlock","c":[[{"t":"Str","c":"c"}],[{"t":"Str","c":"d"}]]}]
. pfm
a&#32;b <span class="underline">u</span>

| c
| d
. reads back
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Space"},{"t":"Str","c":"b"},{"t":"Space"},{"t":"Underline","c":[{"t":"Str","c":"u"}]}]},{"t":"LineBlock","c":[[{"t":"Str","c":"c"}],[{"t":"Str","c":"d"}]]}]
. written again
a b <span class="underline">u</span>

| c
| d
. commonmark_x
a b [u]{.underline}

c\
d
. reads back
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Space"},{"t":"Str","c":"b"},{"t":"Space"},{"t":"Span","c":[["",["underline"],[]],[{"t":"Str","c":"u"}]]}]},{"t":"Para","c":[{"t":"Str","c":"c"},{"t":"LineBreak"},{"t":"Str","c":"d"}]}]
. gfm commonmark
a b [u]{.underline}

c\
d
. reads back
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Space"},{"t":"Str","c":"b"},{"t":"Space"},{"t":"Str","c":"[u]{.underline}"}]},{"t":"Para","c":[{"t":"Str","c":"c"},{"t":"LineBreak"},{"t":"Str","c":"d"}]}]
. written again
a b \[u]{.underline}

c\
d
````````````````````````````````

### 19. A note's reference in a note's definition, in commonmark_x

commonmark_x reads it as an empty `Str`, which no text but such a
reference writes; the writer writes nothing for it:

```````````````````````````````` example flavours=commonmark_x cannot=19
x[^1] y[^2]

[^1]: a [^2] b

[^2]: c
. commonmark_x
x[^1] y[^2]

[^1]: a  b

[^2]: c
. reads back
[{"t":"Para","c":[{"t":"Str","c":"x"},{"t":"Note","c":[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Space"},{"t":"Str","c":"b"}]}]},{"t":"Space"},{"t":"Str","c":"y"},{"t":"Note","c":[{"t":"Para","c":[{"t":"Str","c":"c"}]}]}]}]
. written again
x[^1] y[^2]

[^1]: a b

[^2]: c
````````````````````````````````

### 20. A table's caption that begins with a line ending

```````````````````````````````` example json flavours=pfm cannot=20
[{"t":"Table","c":[["",[],[]],[null,[{"t":"Plain","c":[{"t":"SoftBreak"},{"t":"Str","c":"cap"}]}]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]]]]],[[["",[],[]],0,[],[]]],[["",[],[]],[]]]}]
. pfm
+---+
| a |
+===+

: cap
. reads back
[{"t":"Table","c":[["",[],[]],[null,[{"t":"Plain","c":[{"t":"Str","c":"cap"}]}]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]]]]],[[["",[],[]],0,[],[]]],[["",[],[]],[]]]}]
. written again
| a |
|---|

: cap
````````````````````````````````

### 21. A table with a head and no body that no pipe table holds

```````````````````````````````` example flavours=pfm cannot=21
+-----+---+---+
+=============+=======+==========+
. pfm
+-+-+-+
|     |
+=====+
. reads back
[{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}],[{"t":"AlignDefault"},{"t":"ColWidthDefault"}],[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[]],[[["",[],[]],0,[],[]]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,3,[]]]]]]]}]
. written again
+--+--+--+
|  |  |  |
+==+==+==+
|        |
+========+
````````````````````````````````

### 22. A subscript that ends a subscript, before punctuation

```````````````````````````````` example json flavours=pfm,commonmark_x cannot=22
[{"t":"Para","c":[{"t":"Subscript","c":[{"t":"Subscript","c":[{"t":"Str","c":"a"}]},{"t":"Space"},{"t":"Subscript","c":[{"t":"Str","c":"b"}]}]},{"t":"Str","c":"."}]}]
. pfm commonmark_x
~~a~ ~b~~\.
. reads back
[{"t":"Para","c":[{"t":"Subscript","c":[{"t":"Subscript","c":[{"t":"Str","c":"a"}]},{"t":"Space"},{"t":"Str","c":"~b"}]},{"t":"Str","c":"~."}]}]
. written again
~~a~ \~b~\~\.
````````````````````````````````

### 23. An author-in-text citation right before a bracketed one

```````````````````````````````` example flavours=pfm cannot=23
[@a]: /u
@c[@a]
. pfm
@c[@a]
. reads back
[{"t":"Para","c":[{"t":"Cite","c":[[{"citationId":"c","citationPrefix":[],"citationSuffix":[],"citationMode":{"t":"AuthorInText"},"citationNoteNum":1,"citationHash":0},{"citationId":"a","citationPrefix":[],"citationSuffix":[],"citationMode":{"t":"NormalCitation"},"citationNoteNum":1,"citationHash":0}],[{"t":"Str","c":"@c"},{"t":"Space"},{"t":"Str","c":"[@a]"}]]}]}]
. written again
@c [@a]
````````````````````````````````

### 24. A paragraph that is empty or begins with a line ending

```````````````````````````````` example flavours=pfm,commonmark_x cannot=24
[o]: /u
{.d}
. pfm
. reads back
[]
. commonmark_x
[_]: #
{.empty}
````````````````````````````````

```````````````````````````````` example flavours=pfm cannot=24
[o]: /u
{.d}
text
. pfm

text
. reads back
[{"t":"Para","c":[{"t":"Str","c":"text"}]}]
. written again
text
````````````````````````````````

### 25. A note's examples between two examples of one top-level block

```````````````````````````````` example flavours=pfm cannot=25
- (@) a

  [^1]: (@) n

- (@) b

T[^1].
. pfm
- (@) a
- (@2) b

T[^1].

[^1]: (@2) n
. reads back
[{"t":"BulletList","c":[[{"t":"OrderedList","c":[[1,{"t":"Example"},{"t":"TwoParens"}],[[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]]}],[{"t":"OrderedList","c":[[2,{"t":"Example"},{"t":"TwoParens"}],[[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]]]}]]},{"t":"Para","c":[{"t":"Str","c":"T"},{"t":"Note","c":[{"t":"OrderedList","c":[[2,{"t":"Example"},{"t":"TwoParens"}],[[{"t":"Plain","c":[{"t":"Str","c":"n"}]}]]]}]},{"t":"Str","c":"."}]}]
````````````````````````````````

### 26. A citation's text that spells its source otherwise than the writer

```````````````````````````````` example flavours=pfm cannot=26
[see  
@b]
. pfm
[see\
 @b]
. reads back
[{"t":"Para","c":[{"t":"Cite","c":[[{"citationId":"b","citationPrefix":[{"t":"Str","c":"see"},{"t":"LineBreak"}],"citationSuffix":[],"citationMode":{"t":"NormalCitation"},"citationNoteNum":1,"citationHash":0}],[{"t":"Str","c":"[see\\"},{"t":"SoftBreak"},{"t":"Str","c":"@b]"}]]}]}]
. written again
[see\
@b]
````````````````````````````````

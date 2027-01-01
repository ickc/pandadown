## What the writer cannot write

An example for each entry of DESIGN.md's "What the writer cannot write",
numbered as there (`cannot=N`): the input, the text written, and what it
reads back to. A number that is missing here is one of 16 (`tables.md`)
or withdrawn. The format is `tests/writer_spec.rs`'s; `--wrap=preserve`.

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

### 6. Math with a `%` before its closer

```````````````````````````````` example json flavours=pfm,commonmark_x cannot=6
[{"t":"Para","c":[{"t":"Math","c":[{"t":"InlineMath"},"\\sim 120%"]}]}]
. pfm
$\sim 120%$
. reads back
[{"t":"Para","c":[{"t":"Str","c":"$"},{"t":"RawInline","c":["tex","\\sim "]},{"t":"Str","c":"120%$"}]}]
. commonmark_x
$\sim 120%$
. reads back
[{"t":"Para","c":[{"t":"Str","c":"$\\sim"},{"t":"Space"},{"t":"Str","c":"120%$"}]}]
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

### 11. Display math that ends in a backslash

```````````````````````````````` example json flavours=pfm,commonmark_x cannot=11
[{"t":"Para","c":[{"t":"Math","c":[{"t":"DisplayMath"},"a\\"]}]}]
. pfm commonmark_x
$$a\$$
. reads back
[{"t":"Para","c":[{"t":"Str","c":"$"},{"t":"Math","c":[{"t":"InlineMath"},"a\\$"]}]}]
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
~~a~ ~b~~.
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

### 27. A line ending inside a line block's line

```````````````````````````````` example json flavours=pfm cannot=27
[{"t":"LineBlock","c":[[{"t":"Str","c":"a"},{"t":"LineBreak"},{"t":"Str","c":"b"}],[{"t":"Str","c":"c"}]]}]
. pfm
| a\
b
| c
. reads back
[{"t":"LineBlock","c":[[{"t":"Str","c":"a\\"}]]},{"t":"Para","c":[{"t":"Str","c":"b"},{"t":"SoftBreak"},{"t":"Str","c":"|"},{"t":"Space"},{"t":"Str","c":"c"}]}]
. written again
| a\\

b
| c
````````````````````````````````

```````````````````````````````` example json flavours=pfm cannot=27
[{"t":"LineBlock","c":[[{"t":"Str","c":"a"},{"t":"SoftBreak"},{"t":"Str","c":"b"}],[{"t":"Str","c":"c"}]]}]
. pfm
| a
b
| c
. reads back
[{"t":"LineBlock","c":[[{"t":"Str","c":"a"}]]},{"t":"Para","c":[{"t":"Str","c":"b"},{"t":"SoftBreak"},{"t":"Str","c":"|"},{"t":"Space"},{"t":"Str","c":"c"}]}]
. written again
| a

b
| c
````````````````````````````````

### 28. Spec example 417's runs, twice in a paragraph

```````````````````````````````` example cannot=28
foo******bar*********baz
foo******bar*********baz
. pfm commonmark_x
foo******bar*********baz
foo****bar***\*\*\*\*\*\*baz
. reads back
[{"t":"Para","c":[{"t":"Str","c":"foo"},{"t":"Strong","c":[{"t":"Strong","c":[{"t":"Strong","c":[{"t":"Str","c":"bar"}]}]}]},{"t":"Emph","c":[{"t":"Strong","c":[{"t":"Str","c":"baz"},{"t":"SoftBreak"},{"t":"Str","c":"foo"}]},{"t":"Str","c":"bar"}]},{"t":"Str","c":"********baz"}]}]
. written again
foo******bar*********baz
foo**bar*********baz
````````````````````````````````

### 29. Strikeout in strikeout, or a subscript in a subscript, beside a word

```````````````````````````````` example json flavours=pfm,commonmark_x,gfm cannot=29
[{"t":"Para","c":[{"t":"Str","c":"x"},{"t":"Space"},{"t":"Strikeout","c":[{"t":"Str","c":"a"},{"t":"Strikeout","c":[{"t":"Str","c":"b"}]}]}]}]
. pfm commonmark_x
x ~~a~~b~~~~
. reads back
[{"t":"Para","c":[{"t":"Str","c":"x"},{"t":"Space"},{"t":"Strikeout","c":[{"t":"Str","c":"a"}]},{"t":"Str","c":"b~~~~"}]}]
````````````````````````````````

At a paragraph's start, `~~~~` is a code block's fence:

```````````````````````````````` example json flavours=pfm,commonmark_x,gfm cannot=29
[{"t":"Para","c":[{"t":"Strikeout","c":[{"t":"Strikeout","c":[{"t":"Str","c":"b"}]},{"t":"Space"},{"t":"Str","c":"c"}]}]}]
. pfm commonmark_x
~~~~b~~ c~~
. reads back
[{"t":"CodeBlock","c":[["",["b~~"],[]],""]}]
. written again
```b~~
```
````````````````````````````````

A subscript that is all of a subscript is strikeout:

```````````````````````````````` example json flavours=pfm,commonmark_x cannot=29
[{"t":"Para","c":[{"t":"Str","c":"x"},{"t":"Space"},{"t":"Subscript","c":[{"t":"Subscript","c":[{"t":"Str","c":"b"}]}]}]}]
. pfm commonmark_x
x ~~b~~
. reads back
[{"t":"Para","c":[{"t":"Str","c":"x"},{"t":"Space"},{"t":"Strikeout","c":[{"t":"Str","c":"b"}]}]}]
````````````````````````````````

### 30. A tight item's block that would go on the one before

```````````````````````````````` example json flavours=pfm,commonmark_x,gfm cannot=30
[{"t":"BulletList","c":[[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]},{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"h"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"c"}]}]]]]]]],[["",[],[]],[]]]}],[{"t":"Plain","c":[{"t":"Str","c":"z"}]}]]}]
. pfm
- - a

  | h |
  |---|
  | c |
- z
. reads back
[{"t":"BulletList","c":[[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]},{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"h"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"c"}]}]]]]]]],[["",[],[]],[]]]}],[{"t":"Para","c":[{"t":"Str","c":"z"}]}]]}]
. written again
- - a

  | h |
  |---|
  | c |

- z
. commonmark_x
- - a

  | h |
  |---|
  | c |

- z
. reads back
[{"t":"BulletList","c":[[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]},{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"h"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"c"}]}]]]]]]],[["",[],[]],[]]]}],[{"t":"Para","c":[{"t":"Str","c":"z"}]}]]}]
````````````````````````````````

```````````````````````````````` example json flavours=pfm,commonmark_x,gfm cannot=30
[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Str","c":"a"}]},{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"h"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"c"}]}]]]]]]],[["",[],[]],[]]]}],[{"t":"Plain","c":[{"t":"Str","c":"z"}]}]]}]
. pfm
- a

  | h |
  |---|
  | c |
- z
. reads back
[{"t":"BulletList","c":[[{"t":"Para","c":[{"t":"Str","c":"a"}]},{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"h"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"c"}]}]]]]]]],[["",[],[]],[]]]}],[{"t":"Para","c":[{"t":"Str","c":"z"}]}]]}]
. written again
- a

  | h |
  |---|
  | c |

- z
. commonmark_x
- a

  | h |
  |---|
  | c |

- z
. reads back
[{"t":"BulletList","c":[[{"t":"Para","c":[{"t":"Str","c":"a"}]},{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"h"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"c"}]}]]]]]]],[["",[],[]],[]]]}],[{"t":"Para","c":[{"t":"Str","c":"z"}]}]]}]
````````````````````````````````

Two quotes, which only a reference definition between them parts:

```````````````````````````````` example flavours=pfm,commonmark_x,gfm cannot=30
- > a
  >
  [x]: /u
  > b
- c
. pfm commonmark_x
- > a

  > b
- c
. reads back
[{"t":"BulletList","c":[[{"t":"BlockQuote","c":[{"t":"Para","c":[{"t":"Str","c":"a"}]}]},{"t":"BlockQuote","c":[{"t":"Para","c":[{"t":"Str","c":"b"}]}]}],[{"t":"Para","c":[{"t":"Str","c":"c"}]}]]}]
. written again
- > a

  > b

- c
````````````````````````````````

### 31. What the reader takes for a blank line, in a tight list

A task item's one line right after the blank line of a loose inner list:

```````````````````````````````` example flavours=pfm,commonmark_x,gfm cannot=31
- group
  - a

    b
  - [ ] c
- x
. pfm commonmark_x
- group
  - a

    b

  - [ ] c
- x
. reads back
[{"t":"BulletList","c":[[{"t":"Para","c":[{"t":"Str","c":"group"}]},{"t":"BulletList","c":[[{"t":"Para","c":[{"t":"Str","c":"a"}]},{"t":"Para","c":[{"t":"Str","c":"b"}]}],[{"t":"Para","c":[{"t":"Str","c":"☐"},{"t":"Space"},{"t":"Str","c":"c"}]}]]}],[{"t":"Para","c":[{"t":"Str","c":"x"}]}]]}]
. written again
- group

  - a

    b

  - [ ] c

- x
````````````````````````````````

An empty definition:

```````````````````````````````` example flavours=pfm,commonmark_x cannot=31
- a
  : {#i}
- x
. pfm commonmark_x
- a
  : 
- {#i}
  x
. reads back
[{"t":"BulletList","c":[[{"t":"DefinitionList","c":[[[{"t":"Str","c":"a"}],[[]]]]}],[{"t":"Div","c":[["i",[],[["wrapper","1"]]],[{"t":"Para","c":[{"t":"Str","c":"x"}]}]]}]]}]
. written again
- a
  : 

- {#i}
  x
````````````````````````````````

### 32. An empty paragraph in a tight item

```````````````````````````````` example flavours=pfm,commonmark_x cannot=32
- [a]: /u
  {#i}
- x
. pfm commonmark_x
-
- x
. reads back
[{"t":"BulletList","c":[[],[{"t":"Plain","c":[{"t":"Str","c":"x"}]}]]}]
````````````````````````````````

### 33. A caption that begins with attributes alone, and goes on

```````````````````````````````` example flavours=pfm cannot=33
| a |
|---|
| b |

: {#i}
  d
  : e
. pfm
+---+
| a |
+===+
| b |
+---+

: 
  d
  : e
. reads back
[{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]]]]]]],[["",[],[]],[]]]},{"t":"DefinitionList","c":[[[{"t":"Str","c":":"},{"t":"SoftBreak"},{"t":"Str","c":"d"}],[[{"t":"Plain","c":[{"t":"Str","c":"e"}]}]]]]}]
. written again
| a |
|---|
| b |

\:
d
: e
````````````````````````````````

With the attributes on the line before the table, where its own
`short-caption` keeps them:

```````````````````````````````` example flavours=pfm cannot=33
{short-caption=s}
| a |
|---|
| b |

: {#i}

  b
. pfm
{#i short-caption="s"}
+---+
| a |
+===+
| b |
+---+

: b
. reads back
[{"t":"Table","c":[["i",[],[["short-caption","s"]]],[null,[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]]]]]]],[["",[],[]],[]]]}]
. written again
{#i short-caption="s"}
| a |
|---|
| b |

: b
````````````````````````````````

### 34. Attributes on part of a word, or on delimiters around nothing

```````````````````````````````` example flavours=pfm,commonmark_x cannot=34
a&#97;{.b}
. pfm commonmark_x
aa{.b}
. reads back
[{"t":"Para","c":[{"t":"Span","c":[["",["b"],[["wrapper","1"]]],[{"t":"Str","c":"aa"}]]}]}]
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x cannot=34
x ""{.b} y
. pfm commonmark_x
x ““{.b} y
. reads back
[{"t":"Para","c":[{"t":"Str","c":"x"},{"t":"Space"},{"t":"Str","c":"“"},{"t":"Span","c":[["",["b"],[["wrapper","1"]]],[{"t":"Str","c":"“"}]]},{"t":"Space"},{"t":"Str","c":"y"}]}]
````````````````````````````````

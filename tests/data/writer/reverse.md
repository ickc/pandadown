## The reader's rules, run in reverse

DESIGN.md, "The markdown writer", "The rest is the reader's rules, run
in reverse": what the writer adds so that its text reads back to the AST
it was given. Spaces at a block's edge and non-ASCII spaces are in
`escaping.md`; lists side by side and thematic breaks in `style.md`. The
format is `tests/writer_spec.rs`'s; `--wrap=preserve`.

### Raw HTML at a line's start

Raw HTML that would start an HTML block at a line's start is written as
a raw code span, indented, or after a reference definition that nothing
uses:

```````````````````````````````` example json flavours=pfm,commonmark_x,gfm
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"SoftBreak"},{"t":"RawInline","c":["html","<div>"]},{"t":"Str","c":"b"}]}]
. pfm gfm
a
    <div>b
. commonmark_x
a
`<div>`{=html}b
````````````````````````````````

```````````````````````````````` example json flavours=pfm,commonmark_x,gfm
[{"t":"Para","c":[{"t":"RawInline","c":["html","<div>"]},{"t":"Str","c":"a"}]}]
. pfm commonmark_x
`<div>`{=html}a
. gfm
[_]: #
    <div>a
````````````````````````````````

A comment's line may interrupt a paragraph:

```````````````````````````````` example json flavours=pfm,commonmark_x,gfm
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"SoftBreak"},{"t":"RawInline","c":["html","<!-- b -->"]},{"t":"Space"},{"t":"Str","c":"c"}]}]
. pfm gfm
a
    <!-- b --> c
. commonmark_x
a
`<!-- b -->`{=html} c
````````````````````````````````

```````````````````````````````` example json flavours=pfm,commonmark_x,gfm
[{"t":"Para","c":[{"t":"RawInline","c":["html","<!-- b -->"]},{"t":"Space"},{"t":"Str","c":"c"}]}]
. pfm commonmark_x
`<!-- b -->`{=html} c
. gfm
[_]: #
    <!-- b --> c
````````````````````````````````

### After an HTML block

A blank line (an HTML block goes on to one), but after one that its own
end closed (a comment's `-->`):

```````````````````````````````` example flavours=commonmark_x
<div>
a
</div>

b

<!-- c -->
d
. commonmark_x
<div>
a
</div>

b

<!-- c -->

d
````````````````````````````````

In a tight item, an HTML block is last or closed by its end:

```````````````````````````````` example flavours=commonmark_x
- <!-- c -->
  a
- b
. commonmark_x
- <!-- c -->
  a
- b
````````````````````````````````

### After a list or a quote

Text after a list or a quote, in a tight item, gets no blank line where
the list or quote does not end in a paragraph (it would run into it,
and make the item loose):

```````````````````````````````` example flavours=commonmark_x
- > ***
  d
- - a
    ***
  e
- f
. commonmark_x
- > ---
  d
- - a
    ___
  e
- f
````````````````````````````````

### A loose list's only item

An only item with one block, loose, gets a reference definition that
nothing uses after a blank line (else it would read as tight). pfm's
reader makes no such list (an only item is `Plain`):

```````````````````````````````` example json flavours=commonmark_x
[{"t":"OrderedList","c":[[1,{"t":"Decimal"},{"t":"Period"}],[[{"t":"Para","c":[{"t":"Str","c":"only"}]}]]]}]
. commonmark_x
1. only

   [_]: #
````````````````````````````````

### An empty paragraph

A paragraph that is empty, or starts with a line ending (what a
reference definition or attributes leave; pfm's reader makes neither),
is written as a reference definition and attributes:

```````````````````````````````` example json flavours=commonmark_x
[{"t":"Para","c":[]},{"t":"Para","c":[{"t":"SoftBreak"},{"t":"Str","c":"a"}]}]
. commonmark_x
[_]: #
{.empty}

[_]: #
{.empty}
a
````````````````````````````````

### An item that starts with spaces

An item whose first block starts with spaces (raw HTML) has its marker
alone on the first line:

```````````````````````````````` example json flavours=commonmark_x
[{"t":"BulletList","c":[[{"t":"RawBlock","c":["html","  <div>\n"]}]]}]
. commonmark_x
-
    <div>
````````````````````````````````

Nor can the line be a marker before two empty items' (`- - -` is a rule):

```````````````````````````````` example flavours=pfm,commonmark_x
- + -
. pfm commonmark_x
-
  - -
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x
- a
- + - +
. pfm commonmark_x
- a
- -
    - -
````````````````````````````````

### A task item

An empty task item swallows the blank line after it (as commonmark-hs
reads it), so in a loose list it gets one more:

```````````````````````````````` example json flavours=commonmark_x,gfm cannot=15
[{"t":"BulletList","c":[[{"t":"Para","c":[{"t":"Str","c":"\u2610"}]}],[{"t":"Para","c":[{"t":"Str","c":"\u2612"},{"t":"Space"},{"t":"Str","c":"b"}]}]]}]
. commonmark_x
- [ ]


- [x] b
. reads back
[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Str","c":"☐"}]}],[{"t":"Para","c":[{"t":"Str","c":"☒"},{"t":"Space"},{"t":"Str","c":"b"}]}]]}]
````````````````````````````````

### Upper-case markers

A fancy list's upper-case marker takes two spaces (one would read as
an initial):

```````````````````````````````` example flavours=pfm,commonmark_x
A.  a
B.  b
. pfm commonmark_x
A.  a
B.  b
````````````````````````````````

### An HTML block left open

An HTML block left open at the end (a comment with no `-->`) keeps the
empty last line a final line ending makes:

```````````````````````````````` example flavours=commonmark_x,gfm
a

<!-- open
. commonmark_x
a

```{=html}
<!-- open

```
. gfm
a

<!-- open
````````````````````````````````

and is written after the notes, which it would take:

```````````````````````````````` example flavours=commonmark_x
a[^1]

[^1]: n

<!-- open
. commonmark_x
a[^1]

[^1]: n

```{=html}
<!-- open

```
````````````````````````````````

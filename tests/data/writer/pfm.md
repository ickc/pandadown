## What the pfm writer adds

DESIGN.md, "The pfm writer" (Phase 3): what pfm's writer does beyond
commonmark_x's. commonmark_x is shown where it has the construct too.
The format is `tests/writer_spec.rs`'s; `--wrap=preserve`.

### Citations

A citation is written as its source text where that reads back as the
same citation:

```````````````````````````````` example flavours=pfm
[see @a, p. 1; -@b] and @c [p. 2] and [@d]
. pfm
[see @a, p. 1; -@b] and @c [p. 2] and [@d]
````````````````````````````````

Else it is built from the citations, as pandoc's writer does (`@{key}`
where the key needs braces). Such an AST comes from elsewhere (a filter):
pfm's reader puts the source text in a citation, so it reads back with
that text, and the block, which then never reads back the same, is
written generously:

```````````````````````````````` example json flavours=pfm cannot=15
[{"t":"Para","c":[{"t":"Cite","c":[[{"citationId":"a.b.","citationPrefix":[{"t":"Str","c":"x"}],"citationSuffix":[{"t":"Str","c":","},{"t":"Space"},{"t":"Str","c":"p.\u00a01"}],"citationMode":{"t":"NormalCitation"},"citationNoteNum":1,"citationHash":0},{"citationId":"c","citationPrefix":[],"citationSuffix":[],"citationMode":{"t":"SuppressAuthor"},"citationNoteNum":1,"citationHash":0}],[{"t":"Str","c":"elsewhere"}]]}]}]
. pfm
[x @{a.b.}, p\.\ 1; -@c]
. reads back
[{"t":"Para","c":[{"t":"Cite","c":[[{"citationId":"a.b.","citationPrefix":[{"t":"Str","c":"x"}],"citationSuffix":[{"t":"Str","c":","},{"t":"Space"},{"t":"Str","c":"p. 1"}],"citationMode":{"t":"NormalCitation"},"citationNoteNum":1,"citationHash":0},{"citationId":"c","citationPrefix":[],"citationSuffix":[],"citationMode":{"t":"SuppressAuthor"},"citationNoteNum":1,"citationHash":0}],[{"t":"Str","c":"[x"},{"t":"Space"},{"t":"Str","c":"@{a.b.},"},{"t":"Space"},{"t":"Str","c":"p\\.\\"},{"t":"Space"},{"t":"Str","c":"1;"},{"t":"Space"},{"t":"Str","c":"-@c]"}]]}]}]
````````````````````````````````

A `;` in a prefix or suffix is escaped, which splits no citations (#91):

```````````````````````````````` example json flavours=pfm cannot=15
[{"t":"Para","c":[{"t":"Cite","c":[[{"citationId":"a","citationPrefix":[{"t":"Str","c":"x;"},{"t":"Space"},{"t":"Str","c":"y"}],"citationSuffix":[],"citationMode":{"t":"NormalCitation"},"citationNoteNum":1,"citationHash":0}],[{"t":"Str","c":"elsewhere"}]]}]}]
. pfm
[x\; y @a]
. reads back
[{"t":"Para","c":[{"t":"Cite","c":[[{"citationId":"a","citationPrefix":[{"t":"Str","c":"x;"},{"t":"Space"},{"t":"Str","c":"y"}],"citationSuffix":[],"citationMode":{"t":"NormalCitation"},"citationNoteNum":1,"citationHash":0}],[{"t":"Str","c":"[x\\;"},{"t":"Space"},{"t":"Str","c":"y"},{"t":"Space"},{"t":"Str","c":"@a]"}]]}]}]
````````````````````````````````

Right after a word, `@a` is text: the word's last character is written as
an entity:

```````````````````````````````` example flavours=pfm
&#97;@a and b&#99;@a [p. 2], &#100;-@a
. pfm
&#97;@a and b&#99;@a [p. 2], &#100;-@a
````````````````````````````````

### Raw TeX

As it is where it reads back: first in a paragraph, or a command:

```````````````````````````````` example flavours=pfm
\foo{x} a \bar{y} b

\begin{x}
a
\end{x}
. pfm
\foo{x} a \bar{y} b

\begin{x}
a
\end{x}
````````````````````````````````

A command right before a letter is written in a raw code span, as a
longer command would be read otherwise (#75):

```````````````````````````````` example flavours=pfm
a `\foo`{=tex}c
. pfm
a `\foo`{=tex}c
````````````````````````````````

An environment that is not math, mid-paragraph, as typed:

```````````````````````````````` example flavours=pfm
a \begin{x}b\end{x} c
. pfm
a \begin{x}b\end{x} c
````````````````````````````````


Raw TeX that took the line ending after it (as pandoc's reader may) is
written in a raw code span, which keeps the line ending:

```````````````````````````````` example json flavours=pfm
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Space"},{"t":"RawInline","c":["tex","\\foo\n"]},{"t":"Str","c":"c"}]}]
. pfm
a `\foo
`{=tex}c
````````````````````````````````

### Raw HTML

An HTML block is as typed, and one from a `{=html}` fence is written the
same (the AST keeps no trace of the fence), where it reads back as that
block:

```````````````````````````````` example flavours=pfm,commonmark_x
<div>
*a*
</div>
. pfm commonmark_x
<div>
*a*
</div>
````````````````````````````````

A tag in a line, from a raw code span or not, as itself (a pair of
`<span>` tags is a span):

```````````````````````````````` example flavours=pfm
a <span>b</span> and `<div>`{=html} and `<script>`{=html}c`</script>`{=html} d
. pfm
a <span>b</span> and <div> and <script>c</script> d
````````````````````````````````

A raw HTML line after a paragraph's first is indented where it would
start an HTML block (`reverse.md`); a `<div>` interrupts a paragraph, as
in commonmark_x, and with native_divs opens a div (closed at the end):

```````````````````````````````` example flavours=pfm
a
<b>b</b>

c
<div>
. pfm
a
<b>b</b>

c

<div>

</div>
````````````````````````````````

### Line blocks

```````````````````````````````` example flavours=pfm
| a *b*
|   c
| d
  e
. pfm
| a *b*
|   c
| d e
````````````````````````````````

### Blocks that would go on the one before, in a tight item

A blank line parts them, where no item has a `Plain` to show that the
list was made loose:

```````````````````````````````` example flavours=pfm
- > a

  | j
. pfm
- > a

  | j
````````````````````````````````

```````````````````````````````` example flavours=pfm
- > a

  | h |
  |---|
  | c |
. pfm
- > a

  | h |
  |---|
  | c |
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x
- > a

  u
  : e
. pfm commonmark_x
- > a

  u
  : e
````````````````````````````````

```````````````````````````````` example flavours=pfm
- - a

  | j
. pfm
- - a

  | j
````````````````````````````````

```````````````````````````````` example flavours=pfm
- | a

  | h |
  |---|
  | c |
. pfm
- | a

  | h |
  |---|
  | c |
````````````````````````````````

```````````````````````````````` example flavours=pfm
- | h |
  |---|
  | c |

  | j
. pfm
- | h |
  |---|
  | c |

  | j
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x
- > [!NOTE]
  > a

  > b
. pfm commonmark_x
- > [!NOTE]
  > a

  > b
````````````````````````````````

```````````````````````````````` example flavours=pfm
- \begin{x}
  \end{x}

  \newpage
. pfm
- \begin{x}
  \end{x}

  \newpage
````````````````````````````````

Where one has, a block quote that ends in a paragraph ends it itself, with
a `>` line:

```````````````````````````````` example flavours=pfm
- > a
  >
  | j
- z
. pfm
- > a
  >
  | j
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x
- > > a
  >
  u
  : e
- z
. pfm commonmark_x
- > > a
  >
  u
  : e
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x
- > [!NOTE]
  > a
  >
  b
- z
. pfm commonmark_x
- > [!NOTE]
  > a
  >
  b
- z
````````````````````````````````

A definition list takes the blank line before a table itself:

```````````````````````````````` example flavours=pfm
- t
  : d

  | h |
  |---|
  | c |
- z
. pfm
- t
  : d

  | h |
  |---|
  | c |
- z
````````````````````````````````

That line is there only where it is needed: what interrupts a paragraph, or
comes after a block that ends in none, is right after it, where a blank line
would make the list loose:

```````````````````````````````` example flavours=pfm,commonmark_x,gfm
- - a
  > [!NOTE]
  > b
- z
. pfm commonmark_x
- - a
  > [!NOTE]
  > b
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x,gfm
- p
  > [!NOTE]
  > b
- z
. pfm commonmark_x
- p
  > [!NOTE]
  > b
- z
````````````````````````````````

```````````````````````````````` example flavours=commonmark_x
- - a
  ::: x
  b
  :::
- z
. commonmark_x
- - a
  ::: x
  b
  :::
- z
````````````````````````````````

```````````````````````````````` example flavours=commonmark_x
- - a
  {#i}
  > b
- z
. commonmark_x
- - a
  {#i}
  > b
- z
````````````````````````````````

```````````````````````````````` example flavours=commonmark_x
- t
  : d
  ::: x
  b
  :::
- z
. commonmark_x
- t
  : d
  ::: x
  b
  :::
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x
- t
  : ```
    x
    ```
  <a>
- z
. pfm commonmark_x
- t
  : ```
    x
    ```
  <a>
- z
````````````````````````````````

A table's caption and attributes come right after it there:

```````````````````````````````` example flavours=pfm
- | h |
  |---|
  | c |
  : cap {#i}
- z
. pfm
- | h |
  |---|
  | c |
  : cap {#i}
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm
- | h |
  |---|
  | c |
  : {#i}
  p
- z
. pfm
- | h |
  |---|
  | c |
  : {#i}
  p
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm
- +---+
  | a |
  +---+
  : cap
  - b
- z
. pfm
- +---+
  | a |
  +---+
  : cap
  - b
- z
````````````````````````````````

or the attributes on a line before it, where it would go on the block before,
or what comes next on its caption:

```````````````````````````````` example flavours=pfm
- - a
  {#i}
  | h |
  |---|
  | c |
  : cap
- z
. pfm
- - a
  {#i}
  | h |
  |---|
  | c |
  : cap
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm
- {#i}
  | h |
  |---|
  | c |
  t
  : d
- z
. pfm
- {#i}
  | h |
  |---|
  | c |
  t
  : d
- z
````````````````````````````````

In the CommonMark flavours too, a table needs no blank line there:

```````````````````````````````` example flavours=pfm,commonmark_x,gfm
- # h
  | h |
  |---|
  | c |
  p
- z
. pfm commonmark_x
- # h
  | h |
  |---|
  | c |
  p
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x,gfm
- | h |
  |---|
  | c |
  - a
- z
. pfm commonmark_x
- | h |
  |---|
  | c |
  - a
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x,gfm
- > a
  >
  | h |
  |---|
  | c |
- z
. pfm commonmark_x
- > a
  >
  | h |
  |---|
  | c |
- z
````````````````````````````````

```````````````````````````````` example flavours=commonmark_x
- t
  : d

  | h |
  |---|
  | c |
- z
. commonmark_x
- t
  : d

  | h |
  |---|
  | c |
- z
````````````````````````````````

but the text after it a backslash before a `|`, and a quote that begins with a
table an empty line, or that line would be a row:

```````````````````````````````` example flavours=pfm,commonmark_x,gfm
- | h |
  |---|
  | c |
  p \| q
- z
. pfm commonmark_x
- | h |
  |---|
  | c |
  p \| q
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x,gfm
- | h |
  |---|
  | c |
  - a \| b
- z
. pfm commonmark_x
- | h |
  |---|
  | c |
  - a \| b
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x,gfm
- | h |
  |---|
  | c |
  >
  > | h |
  > |---|
  > | c |
- z
. pfm commonmark_x
- | h |
  |---|
  | c |
  >
  > | h |
  > |---|
  > | c |
- z
````````````````````````````````

The `>` line is as far in as the quote is, which may end a list or another
quote:

```````````````````````````````` example
- - > a
    >
  p
- z
. pfm commonmark_x
- - > a
    >
  p
- z
````````````````````````````````

```````````````````````````````` example
- > 1. > a
  >    >
  p
- z
. pfm commonmark_x
- > 1. > a
  >    >
  p
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x
- t
  : > d
    >
  p
- z
. pfm commonmark_x
- t
  : > d

  p
- z
````````````````````````````````

```````````````````````````````` example flavours=pfm
- (@) > a
      >
  | l
- z
. pfm
- (@) > a
      >
  | l
- z
````````````````````````````````

Attributes on the block before change nothing:

```````````````````````````````` example flavours=pfm,commonmark_x
- {#i}
  > a

  t
  : d
. pfm commonmark_x
- {#i}
  > a

  t
  : d
````````````````````````````````

Nor is a native div gone on:

```````````````````````````````` example flavours=pfm
- <div>

  a

  </div>

  ```
  x
  ```
. pfm
- <div>

  a

  </div>

  ```
  x
  ```
````````````````````````````````

### Example lists

The AST keeps each example list's start, not its items' markers, nor
labels (a reference is its number). Each item is `(@)` (`@.`, `@)`:
the list's delimiter), which takes the next number, but where the
numbers need otherwise: a later item `(#)`, which takes none, where the
next list starts lower than the count would be; a first item that
starts at a number already taken uses that number's label again, and
the item that took it is given one (its number, or with `x`s before it
where a citation has that key).

```````````````````````````````` example flavours=pfm
(@) a
(@b) b
. pfm
(@) a
(@) b
````````````````````````````````

```````````````````````````````` example flavours=pfm
(@) a
(#) b
(@) c

Text.

(@) d
. pfm
(@) a
(@) b
(#) c

Text.

(@) d
````````````````````````````````

```````````````````````````````` example flavours=pfm
@x. a
@. b

- c

@x. d
#. e

@. f

As @x says.
. pfm
@1. a
#. b

- c

@1. d

@. e

@. f

As 1 says.
````````````````````````````````

```````````````````````````````` example flavours=pfm
(@a) a

See @1 [p. 3].

(@a) b
. pfm
(@x1) a

See @1 [p. 3].

(@x1) b
````````````````````````````````

A note's definition is written at the end, unless the examples in it
were read before the body's: then among the top-level blocks, where
its numbers come (`example_plan`). A grid table's cell, and a metadata
value, number their examples apart (DEVIATIONS.md, 65).

```````````````````````````````` example flavours=pfm
Text[^1].

[^1]: (@) in a note

(@) b
. pfm
Text[^1].

[^1]: (@) in a note

(@) b
````````````````````````````````

```````````````````````````````` example flavours=pfm
Text[^1].

(@) b

[^1]: (@) in a note
. pfm
Text[^1].

(@) b

[^1]: (@) in a note
````````````````````````````````

```````````````````````````````` example flavours=pfm
---
title: |
  (@) a

  (@) b
...

(@) c

+-------+
| (@) d |
+-------+
. pfm
---
title: |
  (@) a

  (@) b
---

(@) c

+-------+
| (@) d |
+-------+
````````````````````````````````

An example item's later lines are indented four columns, whatever its
marker's width (the reader takes them from there, as pandoc's markdown
does: #110), and its marker has one space after it:

```````````````````````````````` example flavours=pfm
(@a) one

text

(@a) again

    more

        code

@. two
    - x
. pfm
(@1) one

text

(@1) again

    more

    ```
    code
    ```

@. two
    - x
````````````````````````````````

### Spans

`[...]{}`, spaces at the text's ends included:

```````````````````````````````` example flavours=pfm,commonmark_x
[a]{.b} and <span class="c"> d </span>
. pfm
[a]{.b} and [ d ]{.c}
. commonmark_x
[a]{.b} and <span class="c"> d </span>
````````````````````````````````

A span around nothing but spaces and line endings (what an attribute
line after an inline makes), or right after a citation's `]`, is a native span: a
`[` there would go with what is before it (raw TeX's argument, a
reference link):

```````````````````````````````` example flavours=pfm
[@lee, p. 3]
{.c}

a \FloatBarrier
{.d}
. pfm
[@lee, p. 3]
{.c}

a \FloatBarrier
{.d}
````````````````````````````````

### Divs

```````````````````````````````` example flavours=pfm,commonmark_x
::: {#a .b c="d"}
e
:::

<div class="f">
g
</div>
. pfm commonmark_x
::: {#a .b c="d"}
e
:::

<div class="f">
g
</div>
````````````````````````````````

### Autolinks

With no class, as commonmark_x reads them (2026-12-16):

```````````````````````````````` example flavours=pfm,commonmark_x
<http://a.b> and <me@a.b> and https://c.d
. pfm commonmark_x
<http://a.b> and <me@a.b> and https://c.d
````````````````````````````````

With autolink_bare_uris, a bare URI in a link's text is a link in the
link (as commonmark_x reads it), and is written bare there (#89):

```````````````````````````````` example flavours=pfm+autolink_bare_uris,commonmark_x+autolink_bare_uris
[http://a.b](/u) and [www.a.b](/u) and [x d@e.f](/u)
. pfm+autolink_bare_uris commonmark_x+autolink_bare_uris
[http://a.b](/u) and [www.a.b](/u) and [x d@e.f](/u)
````````````````````````````````

### Attributes

On headings, code, links, images and tables, as each reads them;
`class="..."` and `id="..."` where `.class` or `#id` would not read:

```````````````````````````````` example flavours=pfm,commonmark_x
# A {#x .y z="1"}

`code`{.c} and [link](/u){#l} and ![image](i.png){width=50%} and
[x]{class="1a" id="2b"}

```{.python #p}
a
```
. pfm commonmark_x
# A {#x .y z="1"}

`code`{.c} and [link](/u){#l} and ![image](i.png){width="50%"} and
[x]{#2b class="1a"}

```python {#p}
a
```
````````````````````````````````

A heading with no text has its attributes on a line before it, which
pfm reads as commonmark_x does (attributes after no text are none); with
mmd_header_identifiers, an identifier alone is the label:

```````````````````````````````` example flavours=pfm,pfm+mmd_header_identifiers
{#only}
#
. pfm
{#only}
#
. pfm+mmd_header_identifiers
# [only]
````````````````````````````````

With mmd_header_identifiers, text that ends in `[...]` and would be read
as a label is escaped generously (#95):

```````````````````````````````` example flavours=pfm+mmd_header_identifiers
# Head \[id]

# Head [a\]]

# Head [a][b]
. pfm+mmd_header_identifiers
# Head \[id\]

# Head {id="a\]"}

# Head [a][b]
````````````````````````````````

In a tight list's item, a heading, a block quote or a div with
attributes right after the text is on the next line (the div fenced),
and two bullet lists side by side are kept apart by their bullets alone:
blank lines would make the item loose:

```````````````````````````````` example flavours=pfm
- a
  ::: d
  b
  :::
- c
  - d
  * e
- f
  # g
- h
  > i
. pfm
- a
  ::: d
  b
  :::
- c
  - d
  * e
- f
  # g
- h
  > i
````````````````````````````````

### Notes

At the end, as definitions; inline (`^[...]`) in a note, after a
superscript, with a space or line ending at an end of its text, or when
empty:

An image alone in a note is written inline (in a definition it would be
a figure):

```````````````````````````````` example flavours=pfm
a^[![b](c.png)]
. pfm
a^[![b](c.png)]
````````````````````````````````

```````````````````````````````` example flavours=pfm
a^[b] and c^d^^[e] and f[^1]

[^1]: g^[h]
. pfm
a[^1] and c^d^^[e] and f^[g^[h]]

[^1]: b
````````````````````````````````

```````````````````````````````` example json flavours=pfm
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Note","c":[{"t":"Para","c":[{"t":"Space"},{"t":"Str","c":"b"}]}]},{"t":"Str","c":"c"},{"t":"Note","c":[]},{"t":"Str","c":"d"},{"t":"Note","c":[{"t":"Para","c":[]}]}]}]
. pfm
a^[ b]c[^1]d^[]

[^1]:
````````````````````````````````

A note in metadata is written inline:

```````````````````````````````` example flavours=pfm
---
title: A^[b]
---

c
. pfm
---
title: A^[b]
---

c
````````````````````````````````

A note's reference in a note's definition is its text, which pfm
reads (DEVIATIONS.md, 61), escaped:

```````````````````````````````` example flavours=pfm
x[^1] y[^2]

[^1]: a [^2] b

[^2]: c
. pfm
x[^1] y[^2]

[^1]: a \[^2] b

[^2]: c
````````````````````````````````

### Figures

The caption is the image's text, its description `alt`, the figure's
attributes the image's:

```````````````````````````````` example flavours=pfm,commonmark_x
![A caption](a.png){#fig:a width=50%}
. pfm commonmark_x
![A caption](a.png){#fig:a width="50%"}
````````````````````````````````

```````````````````````````````` example json flavours=pfm
[{"t":"Figure","c":[["fig",[],[]],[null,[{"t":"Plain","c":[{"t":"Str","c":"Caption"}]}]],[{"t":"Plain","c":[{"t":"Image","c":[["",[],[]],[{"t":"Str","c":"Caption"}],["a.png",""]]}]}]]}]
. pfm
![Caption](a.png){#fig}
````````````````````````````````

### Code languages

One class is a word; more are in braces, in their order, the language
first where it was:

```````````````````````````````` example flavours=pfm,commonmark_x
``` python
a
```

```{.bash .x}
c
```
. pfm commonmark_x
```python
a
```

```{.bash .x}
c
```
````````````````````````````````

A language's name as it is:

```````````````````````````````` example json flavours=pfm
[{"t":"CodeBlock","c":[["",["c++"],[]],"a"]}]
. pfm
```c++
a
```
````````````````````````````````

### Title block lookalikes

A `%` first is escaped (it would open a title block):

```````````````````````````````` example flavours=pfm
\% a
. pfm
\% a
````````````````````````````````

With mmd_title_block, a blank line first where the first line would
read as `Key: value`:

```````````````````````````````` example json flavours=pfm+mmd_title_block
[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Str","c":"a:"},{"t":"Space"},{"t":"Str","c":"b"}]}]]}]
. pfm+mmd_title_block

- a: b
````````````````````````````````

### Small rules

A break at the end of a paragraph, a heading or a table's caption is
a backslash there, with no line ending after it, which pfm reads as a
break, as pandoc's markdown does (escaped_line_breaks; Kolen,
2026-12-19): so an image alone with a break after it stays out of a
figure:

```````````````````````````````` example json flavours=pfm
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"LineBreak"}]},{"t":"Para","c":[{"t":"Image","c":[["",[],[]],[{"t":"Str","c":"b"}],["b.png",""]]},{"t":"LineBreak"}]},{"t":"Header","c":[2,["c",[],[]],[{"t":"Str","c":"c"},{"t":"LineBreak"}]]}]
. pfm
a\

![b](b.png)\

## c\
````````````````````````````````

An empty code span: pfm's reader makes none, so it is written as the
CommonMark flavours write it ("What the writer cannot write", 15):

```````````````````````````````` example json flavours=pfm cannot=15
[{"t":"Para","c":[{"t":"Code","c":[["",[],[]],""]},{"t":"Space"},{"t":"Str","c":"b"}]}]
. pfm
`` b
. reads back
[{"t":"Para","c":[{"t":"Str","c":"``"},{"t":"Space"},{"t":"Str","c":"b"}]}]
````````````````````````````````

In a tight item, a heading or a block quote right after another block:

```````````````````````````````` example flavours=pfm,commonmark_x
- ```
  x
  ```
  # b
- ```
  y
  ```
  > q
. pfm commonmark_x
- ```
  x
  ```
  # b
- ```
  y
  ```
  > q
````````````````````````````````

Emphasis in emphasis with `*` for both, where it reads back:

```````````````````````````````` example flavours=pfm,commonmark_x
***a*** and ***b* c**
. pfm commonmark_x
***a*** and ***b* c**
````````````````````````````````

Nor is there a space between the break that ends a caption and its
attributes, which would make the two a no-break space:

```````````````````````````````` example flavours=pfm
| a |
|---|
| b |

: cap \{#i}
. pfm
| a |
|---|
| b |

: cap\{#i}
````````````````````````````````

### As typed

A tag over several lines, spaces in a superscript or a subscript, a
quotation right after emphasis, a heading over several lines:

```````````````````````````````` example flavours=pfm
a <script
src="x"></script> b
. pfm
a <script
src="x"></script> b
````````````````````````````````

```````````````````````````````` example flavours=pfm
^a b^ and ~c d~
. pfm
^a b^ and ~c d~
````````````````````````````````

```````````````````````````````` example flavours=pfm
*c*'d'
. pfm
*c*'d'
````````````````````````````````

```````````````````````````````` example flavours=pfm
a
b
===
. pfm
a
b
===
````````````````````````````````

A reference before its example list, a list that goes on without a new
number, an image alone in a tight item, raw TeX over several lines first
in a paragraph:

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

```````````````````````````````` example json flavours=pfm
[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Image","c":[["",[],[]],[{"t":"Str","c":"a"}],["b.png",""]]}]}]]}]
. pfm
- ![a](b.png)
````````````````````````````````

```````````````````````````````` example flavours=pfm
\begin{x}
a
\end{x} b
. pfm
\begin{x}
a
\end{x} b
````````````````````````````````

A paragraph that is empty, or begins with a line ending (what a line of
attributes after a reference definition leaves), as commonmark_x's is:

```````````````````````````````` example flavours=pfm,commonmark_x
[o]: /u
{.d}
. pfm commonmark_x
[_]: #
{.empty}
````````````````````````````````

```````````````````````````````` example flavours=pfm
[o]: /u
{.d}
text
. pfm
[_]: #
{.empty}
text
````````````````````````````````

A caption, a cell and a heading are read back as what they are: what
starts a block in a paragraph is text there, and a caption's second line
that would end it is escaped:

```````````````````````````````` example flavours=pfm
| - a | 1. b | > c |
|-----|------|-----|
| + d | # e  | : f |

: Median, in the l-range (of all): about 5.

# 1. - one
. pfm
| - a | 1. b | > c |
|-----|------|-----|
| + d | # e  | : f |

: Median, in the l-range (of all): about 5.

# 1. - one
````````````````````````````````

```````````````````````````````` example flavours=pfm
| a |
|---|
| b |

: one
3\. two
. pfm
| a |
|---|
| b |

: one
3\. two
````````````````````````````````

A tag first in a cell or a heading, where no HTML block starts:

```````````````````````````````` example
| <img src="a.png"> | b |
|---|---|
| <!-- c --> | <div>x |

# <div>a
. pfm commonmark_x
| <img src="a.png"> | b      |
|-------------------|--------|
| <!-- c -->        | <div>x |

# <div>a
. commonmark
| <img src="a.png"> | b |
|---|---|
| <!-- c --> | <div>x |

# <div>a
````````````````````````````````

A cell of a grid table whose first block has attributes, not the cell's:

```````````````````````````````` example flavours=pfm
+-------------+
|             |
| {#m .name}  |
| Earth       |
+-------------+
. pfm
+------------+
|            |
| {#m .name} |
| Earth      |
+------------+
````````````````````````````````

A backslash in a code block's attributes is an entity, as an info
string's escapes:

```````````````````````````````` example flavours=pfm,commonmark_x
```{.a k="x&#92;"}
c
```

[x]{k="x&#92;"}
. pfm commonmark_x
```a {k="x&#92;"}
c
```

[x]{k="x\"}
````````````````````````````````

Indented raw HTML after a definition would be the definition's: fenced:

```````````````````````````````` example flavours=pfm
term
: definition

```{=html}
  <!-- a comment -->
```

after
. pfm
term
: definition

```{=html}
  <!-- a comment -->
```

after
````````````````````````````````

### Neighbours (2026-12-17)

What the random round trip found before pfm 1.0. An empty task item
with a list after it keeps its box as `[ ]` or `[x]` (`☐` would be a
paragraph's text, which an empty item or `-` under it would join or
underline):

```````````````````````````````` example flavours=pfm
- [x]
  3.
- [ ]
  -
. pfm
- [x]
  3.
- [ ]
  -
````````````````````````````````

A definition list right before a table marks its definitions `~` (a `:`
one could be the table's caption, #96):

```````````````````````````````` example flavours=pfm
.

~ ~

| a | b |
|---|---|
. pfm
.

~ \~

| a | b |
|---|---|
````````````````````````````````

An author-in-text citation's key is braced before a native span, whose
`<span` would go on with the key:

```````````````````````````````` example flavours=pfm
a @y
{#o}
. pfm
a @y
{#o}
````````````````````````````````

Raw text over lines, where a line of it would begin a block (a fence,
here): its later lines indented four spaces (the retry that indents raw
HTML's), which the paragraph's reading takes off:

```````````````````````````````` example flavours=pfm
T\begin{center}
    ```
\end{center}
. pfm
T````\begin{center}
    ```
    \end{center}````{=tex}
````````````````````````````````

Found by the random round trip after example lists were made to
round-trip (#108). Raw TeX whose arguments would take what comes after
it, a note's reference or a link's text, on the next line too, is
written in a raw code span (the block is read back to check, and then
written so):

```````````````````````````````` example flavours=pfm
a \foo
^[n] d

b `\foo`{=tex}[l](/u)
. pfm
a `\foo`{=tex}
[^1] d

b `\foo`{=tex}[l](/u)

[^1]: n
````````````````````````````````

In a block quote, raw TeX over lines first in a paragraph (a lazy line's
options here) is written as it is: its arguments go on over the next
quoted line, as at the top level (#111), and the line of text after them
keeps it from being a block:

```````````````````````````````` example flavours=pfm
> \foo
[a][b] c
. pfm
> \foo
> [a][b] c
````````````````````````````````

An empty task item with raw TeX after it, or in a loose list with any
block but a paragraph after it, keeps its box as `[ ]` (`☐` would be a
line of text that the raw TeX goes on, or a `Para`):

```````````````````````````````` example flavours=pfm
- [ ]
  \foo
. pfm
- [ ]
  \foo
````````````````````````````````

```````````````````````````````` example flavours=pfm
- a

- [ ]

  > x
. pfm
- a

- [ ]
  > x
````````````````````````````````

A paragraph that begins `Table:` or `table:` next to a table has its `:`
escaped (it would be the table's caption; found by the random round
trip):

```````````````````````````````` example flavours=pfm
| b |
|---|

table\: a
. pfm
| b |
|---|

table\: a
````````````````````````````````

### Found by the sweep before the freeze (2026-12-17)

A link's or a bracketed span's text that begins with `^` has it
escaped (`[^1]` would be a note's reference, with a note `1`):

```````````````````````````````` example flavours=pfm
[^1]{.n} [^1](/u) ^[c]
. pfm
[\^1]{.n} [\^1](/u) [^1]

[^1]: c
````````````````````````````````

In a tight item, a div with attributes right after a block quote or a
list is fenced on the next line (the fence interrupts their paragraph);
a list that holds a figure is loose (a figure is read from a paragraph
alone); two line blocks in a row have a blank line between them:

```````````````````````````````` example flavours=pfm
- t
  > q
  ::: d
  :::
- u
  - v
  ::: e
  :::
. pfm
- t
  > q
  ::: d
  :::
- u
  - v
  ::: e
  :::
````````````````````````````````

```````````````````````````````` example flavours=pfm
- ![c](u)

  # h
. pfm
- ![c](u)

  # h
````````````````````````````````

```````````````````````````````` example flavours=pfm
- |

  |
. pfm
- |

  |
````````````````````````````````

A box alone, then a definition list, in a tight item: the first term
on the box's line:

```````````````````````````````` example flavours=pfm
- [ ] c
  : d
- e
. pfm
- [ ] c
  : d
- e
````````````````````````````````

A table's caption of blocks alone: the first right after the `:`:

```````````````````````````````` example flavours=pfm
+---+
| a |
+---+

: | x

  > q
. pfm
+---+
| a |
+---+

: | x

  > q
````````````````````````````````

A note in a line block whose text has a line ending is a reference
(an inline note's line ending would end the line block):

```````````````````````````````` example flavours=pfm
| [^1]

[^1]: a
    ^[b]
. pfm
| [^1]

[^1]: a
    ^[b]
````````````````````````````````

After the second sweep: a box alone then a heading over lines, on the
box's line; a code block's language with a brace, before attributes; raw
TeX after a block quote in an item, apart; text `[^1]` has its `^`
escaped where the writer writes a note (in a citation too); a note right
before a bracket is a reference (`^[a][b]` is no inline note); a
metadata value's later line indented where it would begin a block:

```````````````````````````````` example flavours=pfm
- [x] b
  o
  ===
. pfm
- [x] b
  o
  ===
````````````````````````````````

```````````````````````````````` example flavours=pfm
{#f}
```{"
```
. pfm
```{" {#f}
```
````````````````````````````````

```````````````````````````````` example flavours=pfm
- > m

  \foo
. pfm
- > m

  \foo
````````````````````````````````

```````````````````````````````` example flavours=pfm
[\[^1\] @k] and \[^2\]^[m]
. pfm
[\[^1\] @k] and [^2][^1]

[^1]: m
````````````````````````````````

```````````````````````````````` example flavours=pfm
[^1][@r]

[^1]: ^[n]
. pfm
[^1][@r]

[^1]: ^[n]
````````````````````````````````

```````````````````````````````` example flavours=pfm
% T
  <!-- c -->

x
. pfm
---
title: "T\n    <!-- c -->"
---

x
````````````````````````````````

### Found by the last sweep (2026-12-18)

Raw TeX first in a paragraph and over lines, whose text has three
backticks in a row: its code span would begin the paragraph with a
fence's backticks, so it is written as is, its later lines indented
(#116):

```````````````````````````````` example flavours=pfm
\begin{align*}
    ```\end{align*}
. pfm
\begin{align*}
    ```\end{align*}
````````````````````````````````

A fenced div right after a definition list in a tight item, on the next
line, as after a block quote or a list (a blank line would make the list
loose):

```````````````````````````````` example flavours=pfm
- c
  : b
  ::: d
  :::
- u
. pfm
- c
  : b
  ::: d
  :::
- u
````````````````````````````````

An emoji first in a paragraph right before or after a table, as a
bracketed span: its `:` would begin the table's caption:

```````````````````````````````` example flavours=pfm
[😄]{.emoji data-emoji="smile"} A

| a |
|---|
. pfm
[😄]{.emoji data-emoji="smile"} A

| a |
|---|
````````````````````````````````

### Found at the freeze (2026-12-19)

An empty task item's lists in a tight list, kept apart by their bullets
alone, as in any tight item (a reference definition between them, which
needs blank lines, made the item loose):

```````````````````````````````` example flavours=pfm
- a
- [ ]
  - c
  * d
. pfm
- a
- [ ]
  - c
  * d
````````````````````````````````

### A table's attributes named as a caption's (2026-12-25)

`widths`, `row-heads`, `body-heads` and `short-caption` say something of the
table among its caption's attributes. On the line before a table they are
attributes like any other, and are written there again, with the table's
others:

```````````````````````````````` example flavours=pfm
{widths="0.3 0.7"}
| a | b |
|---|---|
| 1 | 2 |
. pfm
{widths="0.3 0.7"}
| a | b |
|---|---|
| 1 | 2 |
````````````````````````````````

```````````````````````````````` example flavours=pfm
{short-caption="s"}
| a | b |
|---|---|
| 1 | 2 |

: Cap {#t}
. pfm
{#t short-caption="s"}
| a | b |
|---|---|
| 1 | 2 |

: Cap
````````````````````````````````

Beside the caption's own of that name:

```````````````````````````````` example flavours=pfm
{widths="0.3,0.7"}
| a | b |
|---|---|
| 1 | 2 |

: Cap {widths="0.5 0.5"}
. pfm
{widths="0.3,0.7"}
| a | b |
|---|---|
| 1 | 2 |

: Cap {widths="0.5 0.5"}
````````````````````````````````

A value that says nothing there (three columns' widths) goes in the caption,
as any attribute does:

```````````````````````````````` example flavours=pfm
{widths="1/3 1/3 1/3"}
| a | b |
|---|---|
| 1 | 2 |
. pfm
| a | b |
|---|---|
| 1 | 2 |

: {widths="1/3 1/3 1/3"}
````````````````````````````````

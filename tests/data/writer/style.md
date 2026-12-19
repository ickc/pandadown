## The writer's style

One example at least for each row of DESIGN.md's "The writer's style"
(2026-12-11): where the AST leaves a choice, the one a formatter would
make. The format is `tests/writer_spec.rs`'s; `--wrap=preserve`.

### Metadata

Plain YAML, keys in the AST's order (the document's, as pandoc's since
pandoc 3.15):

```````````````````````````````` example flavours=pfm,commonmark_x
---
title: A sample
author: [A, B]
abstract: |
  Two

  paragraphs
---
. pfm commonmark_x
---
title: A sample
author:
  - A
  - B
abstract: |
  Two

  paragraphs
---
````````````````````````````````

Double-quoted only where YAML would read the text as something else: an
indicator first, `: ` or ` #` inside, a number,
`null`, a boolean, YAML 1.1's `yes`, `no`, `on`, `off`:

```````````````````````````````` example flavours=pfm,commonmark_x
---
a: '& b'
c: 'd: e'
f: 'g #h'
k: '12'
l: 'null'
m: 'true'
n: 'yes'
o: 'off'
p: 'q#r'
---

Text
. pfm commonmark_x
---
a: "& b"
c: "d: e"
f: "g #h"
k: "12"
l: "null"
m: "true"
"n": "yes"
o: "off"
p: q#r
---

Text
````````````````````````````````

### Heading identifiers

Left out where the reader would make the same one from the text; else
written:

```````````````````````````````` example flavours=pfm,commonmark_x
# A heading {#a-heading}

# Another {#mine}

# A heading
. pfm
# A heading

# Another {#mine}

# A heading
. commonmark_x
# A heading

# Another {#mine}

# A heading {#a-heading-1}
````````````````````````````````

In commonmark-hs's scheme (the CommonMark flavours), a repeat keeps its
identifier:

```````````````````````````````` example flavours=commonmark_x,gfm
# A

# A
. commonmark_x
# A

# A {#a-1}
. gfm
# A

# A
````````````````````````````````

A heading whose identifier is not known from its text alone (a link
here) keeps it:

```````````````````````````````` example flavours=pfm,commonmark_x
# A [link](/u)
. pfm commonmark_x
# A [link](/u) {#a-link}
````````````````````````````````

### Emoji

A `:` is escaped only where it opens `:alias:` with a known alias
(`escaping.md` has more):

```````````````````````````````` example flavours=commonmark_x
output: see \:smile: and :smile:
. commonmark_x
output: see \:smile: and :smile:
````````````````````````````````

### Thematic breaks

`---`:

```````````````````````````````` example
a

***

b

* * *
. pfm commonmark_x
a

---

b

---
````````````````````````````````

`___` first after a list marker (`- ---` is a rule there) and next to a
line of text with no blank line between:

```````````````````````````````` example
- ***

- a
  ***
. pfm commonmark_x
- ___

- a

  ---
````````````````````````````````

In a tight item, after its text:

```````````````````````````````` example flavours=commonmark_x
- a
  ***
- b
. commonmark_x
- a
  ___
- b
````````````````````````````````

With yaml_metadata_block, right before a div's closing fence (pandoc's
markdown would try `---` and the lines after it as a metadata block):

```````````````````````````````` example flavours=pfm
::: d
a

***
:::
. pfm
::: d
a

___
:::
````````````````````````````````

### Lists side by side

The bullet alternates `-` and `*`:

```````````````````````````````` example flavours=commonmark_x,gfm,commonmark
- a

* b

+ c
. commonmark_x
- a

* b

- c
````````````````````````````````

Where no marker keeps two lists apart (pfm's bullet lists, ordered lists
of one delimiter), a reference definition that nothing uses:

```````````````````````````````` example json flavours=pfm
[{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]},{"t":"BulletList","c":[[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]]}]
. pfm
- a

[_]: #

* b
````````````````````````````````

```````````````````````````````` example json
[{"t":"OrderedList","c":[[1,{"t":"Decimal"},{"t":"Period"}],[[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]]]},{"t":"OrderedList","c":[[1,{"t":"Decimal"},{"t":"Period"}],[[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]]]}]
. pfm commonmark_x
1. a

[_]: #

1. b
````````````````````````````````

### Ordered lists

Numbered from the list's start, with its delimiter:

```````````````````````````````` example
3) a
7) b
. pfm commonmark_x
3) a
4) b
````````````````````````````````

pfm's lists of no style of their own are written `#.`:

```````````````````````````````` example flavours=pfm
#. a
#. b
. pfm
#. a
#. b
````````````````````````````````

### Tables

Pipe tables aligned, each column as wide as its widest cell (`tables.md`
has grid tables and the CommonMark flavours' HTML tables):

```````````````````````````````` example
|a|bbb|
|-:|:-:|
|cccc|d|
. pfm commonmark_x
| a    | bbb |
|-----:|:---:|
| cccc | d   |
. commonmark
|a|bbb|
|-:|:-:|
|cccc|d|
````````````````````````````````

### Divs

`::: note` for one class alone that is a word; braces otherwise:

```````````````````````````````` example flavours=pfm,commonmark_x
::: {.note}
a
:::

::: {#x .note}
b
:::

::: {.a-b}
c
:::
. pfm commonmark_x
::: note
a
:::

::: {#x .note}
b
:::

::: a-b
c
:::
````````````````````````````````

### Definition lists

`: Definition`, later lines at column 2:

```````````````````````````````` example flavours=pfm,commonmark_x
Term
:   One
    two

    More

    - c
. pfm commonmark_x
Term
: One
  two

  More

  - c
````````````````````````````````

### Line blocks

A line's leading no-break spaces as spaces:

```````````````````````````````` example flavours=pfm
| a
|    with indent
. pfm
| a
|    with indent
````````````````````````````````

### What a formatter keeps or makes

ATX headings, `*x*` and `**x**`, `- item`, fenced code with backticks,
`\` breaks, notes at the end, inline links, one newline at the end:

```````````````````````````````` example
A heading
=========

_a_ and __b__ and *c*

+ item

~~~
code
~~~

    indented

a  
b

[link][r] and [r]

[r]: /u "title"
. pfm commonmark_x
# A heading

*a* and **b** and *c*

- item

```
code
```

```
indented
```

a\
b

[link](/u "title") and [r](/u "title")
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x
a[^1] b

[^1]: A note.

c
. pfm commonmark_x
a[^1] b

c

[^1]: A note.
````````````````````````````````

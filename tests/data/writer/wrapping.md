## Wrapping

DESIGN.md, "Wrapping": with `--wrap=auto` a paragraph is filled up to
the columns less its indentation, greedily, at the AST's spaces, and
never before a word that could start a block. Read back, the text gives
the same AST but for spaces and soft breaks. The same inputs at the
default (72 columns) and at 20; the format is `tests/writer_spec.rs`'s.

### At 72 columns

```````````````````````````````` example wrap=auto flavours=pfm,commonmark_x
A paragraph long enough to be filled: its words run on past the
seventy-two columns of the default, so the line is broken at the last space that fits.

- An item, whose lines are filled up to the columns less the item's indentation, two spaces.

> A block quote, filled up to the columns less the quote's marker, two
> characters.

Headings are not filled
=======================

A note's first line is three columns shorter, for the `[^1]: ` before it.[^1]

[^1]: The note's text, long enough to be filled at its first line and then at four spaces of indentation.
. pfm
A paragraph long enough to be filled: its words run on past the
seventy-two columns of the default, so the line is broken at the last
space that fits.

- An item, whose lines are filled up to the columns less the item’s
  indentation, two spaces.

> A block quote, filled up to the columns less the quote’s marker, two
> characters.

# Headings are not filled

A note’s first line is three columns shorter, for the `[^1]:` before
it.[^1]

[^1]: The note’s text, long enough to be filled at its first line and
    then at four spaces of indentation.
. commonmark_x
A paragraph long enough to be filled: its words run on past the
seventy-two columns of the default, so the line is broken at the last
space that fits.

- An item, whose lines are filled up to the columns less the item’s
  indentation, two spaces.

> A block quote, filled up to the columns less the quote’s marker, two
> characters.

# Headings are not filled

A note’s first line is three columns shorter, for the `[^1]: ` before
it.[^1]

[^1]: The note’s text, long enough to be filled at its first line and
    then at four spaces of indentation.
````````````````````````````````

### At 20 columns

```````````````````````````````` example wrap=auto columns=20 flavours=pfm,commonmark_x
A paragraph long enough to be filled at twenty.

- An item at twenty columns.

> A quote at twenty columns.
. pfm commonmark_x
A paragraph long
enough to be filled
at twenty.

- An item at twenty
  columns.

> A quote at twenty
> columns.
````````````````````````````````

Never before a word that could start a block (a list marker, `#`, `>`,
`-`), nor after a word ending in a backslash; a long word stays whole:

```````````````````````````````` example wrap=auto columns=20 flavours=pfm,commonmark_x
aaaa bbbb cccc 1. dddd eeee ffff - gggg hhhh iiii # jjjj kkkk llll > mmmm
https://example.com/a/long/address/that/does/not/fit and nn
. pfm commonmark_x
aaaa bbbb cccc 1.
dddd eeee ffff -
gggg hhhh iiii \#
jjjj kkkk llll >
mmmm
https://example.com/a/long/address/that/does/not/fit
and nn
````````````````````````````````

With `--wrap=none`, a paragraph is one line:

```````````````````````````````` example wrap=none flavours=pfm,commonmark_x
A paragraph over
three lines
of text.
. pfm commonmark_x
A paragraph over three lines of text.
````````````````````````````````

A soft break after raw TeX stays a line ending (a space would be the
command's), written as a raw code span where a space follows:

```````````````````````````````` example wrap=auto columns=20 flavours=pfm
aaaa bbbb \foo
cccc dddd eeee \bar cccc
. pfm
aaaa bbbb
`\foo`{=tex} cccc
dddd eeee \bar cccc
````````````````````````````````

## The writer's escaping

What the markdown writer escapes (DESIGN.md, "The markdown writer"):
a character gets a backslash by its context, only where it would mean
something. Each example is read by each flavour shown and written by the
same flavour, `--wrap=preserve`; the format is `tests/writer_spec.rs`'s.

### Backticks

A backtick in text is always escaped.

```````````````````````````````` example
a \` b \`\` c
. pfm commonmark_x
a \` b \`\` c
````````````````````````````````

### Brackets

`[` is left as it is where its `]` is in the same text with plain text
between, and nothing after the `]` continues a link:

```````````````````````````````` example
a [ab] b and [a]c
. pfm commonmark_x
a [ab] b and [a]c
````````````````````````````````

Else it is escaped: the `]` in another word, a link's continuation
after it (`(`, `[`, `:`, `{`), or what the brackets hold could mean
something (`x` or a space as a task box, `@` a citation, `^` a note):

```````````````````````````````` example
[a b] [x] [ ] [@k] [^n] [ab]: c
. pfm
\[a b] \[x] \[ ] [@k] \[^n] \[ab]: c
. commonmark_x
\[a b] \[x] \[ ] \[@k] \[^n] \[ab]: c
````````````````````````````````

```````````````````````````````` example
\[a](b) \[a][b] \[a]\{b}
. pfm commonmark_x
\[a](b) \[a][b] \[a]\{b}
````````````````````````````````

`]` is escaped inside brackets (a link's text), and nowhere else:

```````````````````````````````` example
a] and [b\]c](/u)
. pfm commonmark_x
a] and [b\]c](/u)
````````````````````````````````

### Emphasis delimiters

`*` and `_` are escaped unless between spaces; `_` inside a word neither:

```````````````````````````````` example
2 * 3 and _ y _ and a\*b and \_a_b and snake_case_word
. pfm commonmark_x
2 * 3 and _ y _ and a\*b and \_a_b and snake_case_word
````````````````````````````````

### At a line's start

`#`, `-`, `+`, `>`, `|`, `:` (before a space or `:`) and `=` are escaped
at a line's start, where they could begin a block:

```````````````````````````````` example
a
\# b
\- c
\+ d
\> e
\| f
\: g
\:: h
\= i
. pfm commonmark_x
a
\# b
\- c
\+ d
\> e
\| f
\: g
\:: h
\= i
. commonmark
a
\# b
\- c
\+ d
\> e
| f
\: g
\:: h
\= i
````````````````````````````````

`*` at a line's start is escaped where a list may interrupt a paragraph
(not in pfm, where a list needs a blank line before it):

```````````````````````````````` example
a
\* b
. pfm
a
* b
. commonmark_x
a
\* b
````````````````````````````````

A `#` elsewhere is escaped where it could close a heading (after a
space, before a space, `#` or the end):

```````````````````````````````` example
a \# b and c#d and \#e
. pfm commonmark_x
a \# b and c#d and #e
````````````````````````````````

```````````````````````````````` example
# a \#
. pfm commonmark_x
# a \#
````````````````````````````````

A `:` not before a space or `:` is left:

```````````````````````````````` example
a
:b
. pfm commonmark_x
a
:b
````````````````````````````````

### List markers

`.` and `)` after a list's number or letter at a line's start, and `(`
before a marker:

```````````````````````````````` example
1\. a

2\) b

\(3) c

iv\. d

a
1\. e
. pfm commonmark_x
1\. a

2\) b

\(3) c

iv\. d

a
1\. e
````````````````````````````````

### Attributes

`{` is escaped where attributes could start: at a line's start, after a
space, or after code, a link, an image, a span or attributes:

```````````````````````````````` example issue=9001
a {b} c{d} `e`\{f} [g](/h)\{i}
. pfm commonmark_x
a \{b} c{d} `e`\{f} [g](/h)\{i}
````````````````````````````````

### Entities

`&` is escaped only before what reads as an entity:

```````````````````````````````` example
\&amp; and \&#123; and & x and AT&T and \&copy
. pfm commonmark_x
\&amp; and \&#123; and & x and AT&T and &copy
````````````````````````````````

### Tags

`<` is escaped unless a space, a digit or `=` follows:

```````````````````````````````` example
\<b> and \<http://x.y> and a < b and a<3 and a <= b
. pfm commonmark_x
\<b> and \<http://x.y> and a < b and a<3 and a <= b
````````````````````````````````

### Citations and example references

With citations or example_lists, `@` is escaped before a key, unless
after a word:

```````````````````````````````` example
\@k and a@k and me@example.com and \@{k} and @ k
. pfm
\@k and a@k and me@example.com and \@{k} and @ k
. commonmark_x
@k and a@k and me@example.com and @{k} and @ k
. gfm
@k and a@k and <me@example.com> and @{k} and @ k
````````````````````````````````

A `-` before `@` likewise (an author-suppressed citation):

```````````````````````````````` example flavours=pfm
\-\@k
. pfm
\-\@k
````````````````````````````````

### Smart punctuation

With smart, quotes, two hyphens and three dots are escaped:

```````````````````````````````` example issue=9004
\"q\" and \'r\' and \-\- and \.\.\. and it's
. pfm commonmark_x
\"q\" and \'r\' and \-\- and \.\.. and it’s
. gfm commonmark
"q" and 'r' and -- and ... and it's
````````````````````````````````

pfm reads an abbreviation followed by a space as the abbreviation and a
no-break space (pandoc's markdown); the writer writes the no-break space
as a space. Where the text has a space after the abbreviation instead,
its `.` is escaped (pandoc's markdown would add the no-break space):

```````````````````````````````` example json flavours=pfm
[{"t":"Para","c":[{"t":"Str","c":"e.g."},{"t":"Space"},{"t":"Str","c":"text"}]}]
. pfm
e.g\. text
````````````````````````````````

```````````````````````````````` example issue=9002
e.g. text and Mr. Smith
. pfm gfm commonmark
e.g. text and Mr. Smith
. commonmark_x
e.g\. text and Mr\. Smith
````````````````````````````````

### Dollars

With tex_math_dollars, every `$` is escaped:

```````````````````````````````` example
\$5 and \$x\$
. pfm commonmark_x
\$5 and \$x\$
. commonmark
$5 and $x$
````````````````````````````````

### Superscripts, subscripts and strikeout

`^` and `~` are escaped where their extension is on and the block has
another one (one alone is written as it is):

```````````````````````````````` example
about ~70 and 2^10
. pfm commonmark_x
about ~70 and 2^10
````````````````````````````````

```````````````````````````````` example
about \~70 and \~60, 2\^10 and 3\^4
. pfm commonmark_x
about \~70 and \~60, 2\^10 and 3\^4
. gfm
about \~70 and \~60, 2^10 and 3^4
. commonmark
about ~70 and ~60, 2^10 and 3^4
````````````````````````````````

A note's reference counts as a `^`; `^[` is escaped with inline notes:

```````````````````````````````` example flavours=pfm
a\^b and c\^[d] and e[^1]

[^1]: f
. pfm
a\^b and c\^[d] and e[^1]

[^1]: f
````````````````````````````````

### Mark

With mark, `=` next to another `=`:

```````````````````````````````` example flavours=pfm+mark
a \=\= b and c = d
. pfm+mark
a \=\= b and c = d
````````````````````````````````

### Emoji

A `:` is escaped only where it opens `:alias:` with a known alias:

```````````````````````````````` example
\:smile: and :not_an_alias: and output: see and 12:30
. pfm commonmark
:smile: and :not_an_alias: and output: see and 12:30
. commonmark_x
\:smile: and :not_an_alias: and output: see and 12:30
````````````````````````````````

### An image's `!`

A `!` is escaped where a link follows it (`![` would make an image);
before a `[` that is text, or anywhere else, it is left:

```````````````````````````````` example
a\![b](/c) and d![e] and f!
. pfm commonmark_x
a\![b](/c) and d![e] and f!
````````````````````````````````

### Backslashes

A backslash is escaped unless a space or a letter or digit follows
(where raw TeX is on, a letter is escaped too: `\foo` would be TeX):

```````````````````````````````` example
\\* and C:\\dir
. pfm
\\\* and C:\\dir
. commonmark_x
\\\* and C:\dir
````````````````````````````````

In pfm a backslash before a space is a no-break space, so the minimal
text does not read back and the block is written generously (every
ASCII punctuation character but `, ; ? % /` escaped: the `:` here):

```````````````````````````````` example issue=9003
a \\ b and C:\\dir
. pfm
a \\ b and C\:\\dir
. commonmark_x
a \ b and C:\dir
````````````````````````````````

### Never escaped

`, ; ? % /` and other punctuation that means nothing:

```````````````````````````````` example
a,b;c?d%e/f !g 'h' "i" a's
. pfm commonmark_x
a,b;c?d%e/f !g 'h' "i" a’s
. gfm commonmark
a,b;c?d%e/f !g 'h' "i" a's
````````````````````````````````

### Spaces

Spaces at a block's edge are written `&#32;`, non-ASCII spaces as
entities (they would not stop flanking). pfm reads `&#32;` as a space in
the text, the CommonMark flavours as a `Space`:

```````````````````````````````` example json flavours=pfm
[{"t":"Para","c":[{"t":"Str","c":" a\u00a0b\u2003c "}]}]
. pfm
&#32;a&#xA0;b&#x2003;c&#32;
````````````````````````````````

```````````````````````````````` example
&#32;a&nbsp;b&#32;
. pfm commonmark_x
&#32;a&#xA0;b&#32;
````````````````````````````````

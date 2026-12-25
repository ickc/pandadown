## The writer's escaping

What the markdown writer escapes (DESIGN.md, "The markdown writer").
Text is first written with the escapes that it needs by itself (a block's
marker at a line's start, a quote under smart, an emoji's alias) and
read back: a `*`, a `[` or a backtick that pairs with nothing is as
typed. Where it does not read back, each character that could mean
something where it stands gets a backslash. Each example is read by each
flavour shown and written by the same flavour, `--wrap=preserve`; the
format is `tests/writer_spec.rs`'s.

### Backticks

A backtick is escaped where another of its length would close it:

```````````````````````````````` example
a \` b \`\` c and \` d
. pfm commonmark_x
a \` b \`\` c and \` d
````````````````````````````````

```````````````````````````````` example
a \` b \`\` c
. pfm commonmark_x
a ` b `` c
````````````````````````````````

### Brackets

`[` is as typed where nothing reads it as a link, a citation or a note:

```````````````````````````````` example
a [ab] b and [a]c
. pfm commonmark_x
a [ab] b and [a]c
````````````````````````````````

That is so with what looks like a task's box, a note or a definition,
where it is none:

```````````````````````````````` example
[a b] [x] [ ] [@k] [^n] [ab]: c
. pfm commonmark_x
[a b] [x] [ ] [@k] [^n] [ab]: c
````````````````````````````````

```````````````````````````````` example
\[a](b) \[a][b] \[a]\{b}
. pfm commonmark_x
\[a](b) \[a][b] \[a]{b}
````````````````````````````````

`]` is escaped inside brackets (a link's text), and nowhere else:

```````````````````````````````` example
a] and [b\]c](/u)
. pfm commonmark_x
a] and [b\]c](/u)
````````````````````````````````

### Emphasis delimiters

`*` and `_` are escaped where they would pair:

```````````````````````````````` example
2 * 3 and _ y _ and a\*b and \_a_b and snake_case_word
. pfm commonmark_x
2 * 3 and _ y _ and a*b and _a_b and snake_case_word
````````````````````````````````

Emphasis right beside a word, where its text ends or begins in a space
(a no-break one, say) or punctuation: the delimiter there would not
flank, so the word's character beside it is written as an entity, whose
`;` or `&` is punctuation. (The space written outside the emphasis would
be another AST.) A word at the edge needs none:

```````````````````````````````` example
*a&nbsp;*&#98;c and b&#99;*&nbsp;a* and b&#99;**&nbsp;a&nbsp;**&#100;e
. pfm
*a&nbsp;*&#98;c and b&#99;*\ a* and b&#99;**\ a&nbsp;**&#100;e
. commonmark_x
*a&nbsp;*&#98;c and b&#99;*&nbsp;a* and b&#99;**&nbsp;a&nbsp;**&#100;e
````````````````````````````````

```````````````````````````````` example
*a.*&#98; and &#98;*(a* and *x **a!***&#98; and *a&#x2003;*&#233;
. pfm commonmark_x
*a\.*&#98; and &#98;*\(a* and *x **a\!***&#98; and *a&#x2003;*&#233;
````````````````````````````````

```````````````````````````````` example
*a&nbsp;* b, *a&nbsp;*. and b*c*d and b*c.* d
. pfm commonmark_x
*a&nbsp;* b, *a&nbsp;*. and b*c*d and b*c.* d
````````````````````````````````

So where the emphasis ends or begins in code, a link, math or anything else
written with punctuation there; not where that ends in a letter:

```````````````````````````````` example
**`Vec`**&#115; and &#97;*[b](/u)*&#99; and *~~d~~*&#101; and *$x$*&#121;
. pfm commonmark_x
**`Vec`**&#115; and &#97;*[b](/u)*&#99; and *~~d~~*&#101; and *$x$*&#121;
````````````````````````````````

```````````````````````````````` example flavours=pfm
*see @key*s
. pfm
*see @key*s
````````````````````````````````

A space at an edge of the emphasis is an entity, as at a block's:

```````````````````````````````` example
*a&#32;* b and **&#32;a** and *a&#32;*&#98; and *&#32;* and *x **y**&#32;*
. pfm commonmark_x
*a&#32;* b and **&#32;a** and *a&#32;*&#98; and *&#32;* and *x **y**&#32;*
````````````````````````````````

So too at an edge of strikeout, a superscript or a subscript, whose
delimiters would not flank beside the space:

```````````````````````````````` example
~~a&#32;~~ b and ~~&#32;a~~ and x~~&#32;a&#32;~~y and ~~&#32;~~
. pfm commonmark_x
~~a&#32;~~ b and ~~&#32;a~~ and x~~&#32;a&#32;~~y and ~~&#32;~~
. commonmark
~~a ~~ b and ~~ a~~ and x~~ a ~~y and ~~ ~~
````````````````````````````````

```````````````````````````````` example
x^a&#32;^ b and ^&#32;2^ and H~&#32;2&#32;~O and ^&#32;^ and ~a&#32;~
. pfm commonmark_x
x^a&#32;^ b and ^&#32;2^ and H~&#32;2&#32;~O and ^&#32;^ and ~a&#32;~
. gfm commonmark
x^a ^ b and ^ 2^ and H~ 2 ~O and ^ ^ and ~a ~
````````````````````````````````

And of a quotation, with smart:

```````````````````````````````` example
"a&#32;" b and "&#32;a" and '&#32;a&#32;' and "&#32;"
. pfm commonmark_x
"a&#32;" b and "&#32;a" and '&#32;a&#32;' and "&#32;"
. gfm commonmark
"a " b and " a" and ' a ' and " "
````````````````````````````````

A quotation right beside a word would be an apostrophe or a quotation mark
alone: the word's character beside it is an entity, as beside emphasis:

```````````````````````````````` example flavours=pfm,commonmark_x
&#120;"a" and "a"&#120; and &#120;'a'&#120; and **x**"a"
. pfm commonmark_x
&#120;"a" and "a"&#120; and &#120;'a'&#120; and **x**"a"
````````````````````````````````

Emphasis within emphasis that needs the other delimiter begins or ends in
punctuation too, tried last:

```````````````````````````````` example
a***b* c* a***b* c*
. pfm commonmark_x
&#97;_**b* c* a*b* c_
````````````````````````````````

So is emphasis inside emphasis that opens inside a word, where `_` can
neither open nor close: the words beside it get the entity:

```````````````````````````````` example
o*b***b*o* and x*foo******bar*********baz*
. pfm commonmark_x
&#111;_b*b*o_ and &#120;_foo****bar****_\*\*\**baz*
````````````````````````````````

```````````````````````````````` example flavours=pfm,commonmark_x
o*b***b*o* o*b***b*o* o*b***b*o* o*b***b*o*
. pfm commonmark_x
&#111;_b*b*o_ &#111;_b*b*o_ &#111;_b*b*o_ &#111;_b*b*o_
````````````````````````````````

### At a line's start

`#`, `-`, `+`, `>`, `:` (before a space or `:`) and a line of `=` are
escaped at a line's start, where they would begin a block or make a
heading:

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
| f
\: g
\:: h
\= i
````````````````````````````````

So is `*`, as a list's marker:

```````````````````````````````` example
a
\* b
. pfm commonmark_x
a
\* b
````````````````````````````````

A `#` elsewhere is escaped only where it would close a heading:

```````````````````````````````` example
a \# b and c#d and \#e
. pfm commonmark_x
a # b and c#d and #e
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
space, or after code, a link, an image, a span or attributes; with
commonmark_x's `attributes` (pfm's too), after anything, unless what the
braces hold in the text reads as no attributes (`{b}`); never in gfm and
commonmark, which read attributes nowhere:

```````````````````````````````` example
a {b} c{d} `e`\{f} [g](/h)\{i}
. pfm commonmark_x
a {b} c{d} `e`{f} [g](/h){i}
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

With smart, quotes are escaped, and the first of two hyphens or three
dots:

```````````````````````````````` example
\"q\" and \'r\' and \-\- and \.\.\. and it's
. pfm commonmark_x
\"q\" and \'r\' and \-- and \... and it's
. gfm commonmark
"q" and 'r' and -- and ... and it's
````````````````````````````````

What smart made is written as the ASCII that reads back as it, as
pandoc's writers write it: an apostrophe between letters `'` (not inside
a single quotation, which it could close), dashes `--` and `---`, an
ellipsis `...`, where nothing next to them would join them (a hyphen, a
dot, a citation's `@`) and not at a line's start (a list's marker, a rule,
a setext heading's line); else the character itself (#71):

```````````````````````````````` example flavours=pfm,commonmark_x
it's 1--2 -- a --- b ... c 'it's' a.... ---x a-–-b
–
. pfm commonmark_x
it's 1--2 -- a --- b ... c 'it’s' a…. ---x a-–-b
–
````````````````````````````````

No abbreviation's `.` is escaped: smart in pfm, as in commonmark_x,
adds no no-break space after one (2026-12-16):

```````````````````````````````` example
e.g. text and Mr. Smith
. pfm commonmark_x
e.g. text and Mr. Smith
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
. gfm commonmark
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
. pfm commonmark_x
\:smile: and :not_an_alias: and output: see and 12:30
. commonmark
:smile: and :not_an_alias: and output: see and 12:30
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
\\* and C:\\dir
. commonmark_x
\\* and C:\dir
````````````````````````````````

A backslash before a space or a line ending, or at a paragraph's or a
heading's end, is escaped in pfm, and nothing else: pfm reads `\ ` as a
no-break space (escaped_spaces) and a backslash at a paragraph's or a
heading's end as a line break (escaped_line_breaks), as pandoc's
markdown does (Kolen, 2026-12-19); `\\ ` is a backslash and a space.
The CommonMark flavours read a backslash and a space:

```````````````````````````````` example
a \\ b and C:\\dir
. pfm
a \\ b and C:\\dir
. commonmark_x
a \ b and C:\dir
````````````````````````````````

```````````````````````````````` example json flavours=pfm
[{"t":"Para","c":[{"t":"Str","c":"a\\"},{"t":"SoftBreak"},{"t":"Str","c":"\\"},{"t":"Space"},{"t":"Str","c":"b\\"}]},{"t":"Header","c":[1,["c",[],[]],[{"t":"Str","c":"c\\"}]]}]
. pfm
a\\
\\ b\\

# c\\
````````````````````````````````

A no-break space is written `\ ` where that reads as one
(escaped_spaces, on in pfm; Kolen, 2026-12-19) and the text's own
character follows on the line, a backslash's or an entity's too. Else
it is an entity, as in the CommonMark flavours: at a block's end, where
an editor that strips trailing spaces would leave a backslash, a line
break; before a space or a line ending (wrapping may end the line
there); at the end of an inline's text (emphasis's, a link's), where a
space would stop the closer from flanking; and at a pipe table cell's
end, where the cell is trimmed before it is read:

```````````````````````````````` example flavours=pfm
a\ b and c\ \ d and e\ 

# f\ 
. pfm
a\ b and c\ \ d and e&nbsp;

# f&nbsp;
````````````````````````````````

```````````````````````````````` example flavours=pfm
p.\ 18, Fig.\ [@a] and a\ *b*, *c\ d* and \\\ e\ 
f\  g

| a\ b | c |
|---|---|
| \ d | e\ f |
. pfm
p.\ 18, Fig.\ [@a] and a\ *b*, *c\ d* and \\\ e&nbsp;
f&nbsp; g

| a\ b | c    |
|------|------|
| \ d  | e\ f |
````````````````````````````````

```````````````````````````````` example json flavours=pfm,commonmark_x
[{"t":"Para","c":[{"t":"Str","c":"x"},{"t":"Space"},{"t":"Link","c":[["",[],[]],[{"t":"Str","c":"a\u00a0"}],["u",""]]},{"t":"Space"},{"t":"Str","c":"b\u00a0"},{"t":"Space"},{"t":"Str","c":"c"}]},{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"h"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"\u00a0d\u00a0"}]}]]]]]]],[["",[],[]],[]]]}]
. pfm
x [a&nbsp;](u) b&nbsp; c

| h         |
|-----------|
| \ d&nbsp; |
. commonmark_x
x [a&nbsp;](u) b&nbsp; c

| h             |
|---------------|
| &nbsp;d&nbsp; |
````````````````````````````````

### Never escaped

`, ; ? % /` and other punctuation that means nothing:

```````````````````````````````` example
a,b;c?d%e/f !g 'h' "i" a's
. pfm commonmark_x
a,b;c?d%e/f !g 'h' "i" a's
````````````````````````````````

### Spaces

Spaces at a block's edge are written `&#32;`, non-ASCII spaces as
entities (they would not stop flanking; a no-break space in pfm as
`\ ` where above). Every flavour reads `&#32;` as
a `Space`, so a `Str` with a space is an AST no reader makes ("What the
writer cannot write", 15):

```````````````````````````````` example json flavours=pfm cannot=15
[{"t":"Para","c":[{"t":"Str","c":" a\u00a0b\u2003c "}]}]
. pfm
&#32;a\ b&#x2003;c&#32;
. reads back
[{"t":"Para","c":[{"t":"Space"},{"t":"Str","c":"a b c"},{"t":"Space"}]}]
. written again
&#32;a\ b c&#32;
````````````````````````````````

```````````````````````````````` example
&#32;a&nbsp;b&#32;
. pfm
&#32;a\ b&#32;
. commonmark_x
&#32;a&nbsp;b&#32;
````````````````````````````````

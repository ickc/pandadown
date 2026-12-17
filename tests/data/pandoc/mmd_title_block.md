## mmd_title_block

With `mmd_title_block` (off in pfm), MultiMarkdown's `Key: value` lines at the top, then a blank line, are metadata: the key lowercased without spaces, the value text (a line that begins with a space goes on it). The first value may not be empty.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
Title:  My title
Author: Jane
    Doe
Some Key: v

text
.
<p>text</p>
````````````````````````````````

```````````````````````````````` example
Not a title block

text
.
<p>Not a title block</p>
<p>text</p>
````````````````````````````````

(HTML shows no metadata, so the examples show the block by what is left of the text; the metadata is in the AST of the test's expected output.) The block ends at the first blank line, or at the end of the document, and it is the first thing in the document: a second block of lines after a blank line is text, and so is a block later on:

```````````````````````````````` example
Title: a

Author: b

text

Key: v

more
.
<p>Author: b</p>
<p>text</p>
<p>Key: v</p>
<p>more</p>
````````````````````````````````

A document that is a block and nothing else has no text; a first line may begin with a space; a key repeated takes the last value, and a value after the first may be empty:

```````````````````````````````` example
 Title: a
Title: b
Author:
.

````````````````````````````````

A line that is not `Key: value` ends the reading with no metadata at all, and the lines are text: a line without a colon, a block with no blank line before the text, a `:` line (a definition's), a setext underline, an empty first value, a key with a dot:

```````````````````````````````` example checked
Title: a
text

Title: a
Key.With.Dots: v

Title: a
: b

Title: a
---

Title:

x
.
<p>Title: a
text</p>
<p>Title: a
Key.With.Dots: v</p>
<dl>
<dt>Title: a</dt>
<dd>
b
</dd>
</dl>
<h2 id="title-a">Title: a</h2>
<p>Title:</p>
<p>x</p>
````````````````````````````````

Keys have their spaces taken out and are lower-cased: `Some Key` is `somekey`; `-`, `_` and digits are kept. A value that goes on over lines (an indented line) is one value, with the line endings as soft breaks, and is plain text: Markdown in it is not read:

```````````````````````````````` example
Some Key: v
Other-Key_1: *w*
    and [x](/u)

text
.
<p>text</p>
````````````````````````````````

Off (pfm's default), `Title: a` is a paragraph:

```````````````````````````````` example checked oracle=commonmark_x format=pfm
Title: a
Author: b

text
.
<p>Title: a
Author: b</p>
<p>text</p>
````````````````````````````````

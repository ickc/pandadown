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

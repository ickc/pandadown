## ignore_line_breaks

With `ignore_line_breaks` (off in pfm), a line ending in a paragraph is nothing (for languages written without spaces); a hard line break stays.
The expected outputs are `pandoc -f markdown-latex_macros`'s (with the extension on, for one that is off in pfm).

```````````````````````````````` example
a
b  
c
中
文
.
<p>ab<br />
c中文</p>
````````````````````````````````

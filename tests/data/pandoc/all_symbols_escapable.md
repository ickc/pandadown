## All symbols escapable (extension)

The `all_symbols_escapable` extension (off in pfm, as commonmark_x
reads; on, pandoc's markdown's dialect: Kolen, 2026-12-16) lets a backslash escape
any character that is not a letter, a digit or a line ending; CommonMark
escapes only ASCII punctuation. A backslash before a space is a
non-breaking space. The expected outputs are `pandoc -f markdown`'s.

```````````````````````````````` example checked
a\—b and \«c\» and \£5
.
<p>a—b and «c» and £5</p>
````````````````````````````````

```````````````````````````````` example checked
i.e.\ the and 5\ kg
.
<p>i.e. the and 5 kg</p>
````````````````````````````````

Before a digit, the backslash is text (before a letter, with raw_tex, it
starts a TeX command):

```````````````````````````````` example
\1 and \2
.
<p>\1 and \2</p>
````````````````````````````````

Before a line ending, it is a hard line break, as in CommonMark:

```````````````````````````````` example
a\
b
.
<p>a<br />
b</p>
````````````````````````````````

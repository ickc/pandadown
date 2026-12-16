## Pandoc title block (extension)

With `pandoc_title_block` (on in pfm), lines that begin with `%` at the
very top of the document are its title, its authors and its date, as
metadata. A line that begins with a space goes on the one before; authors
are separated by `;` or line endings; a `%` line may be empty, to give
only the ones after it. These examples follow pandoc's MANUAL ("Metadata
blocks"); the expected outputs are `pandoc -f markdown-latex_macros`'s
(the HTML, without `--standalone`, shows none of it).

```````````````````````````````` example
% My *title*
% Jane Doe; John Roe
% 2026-10-02

Text.
.
<p>Text.</p>
````````````````````````````````

```````````````````````````````` example
% Title
  goes on
%
% 3 March 2019

x
.
<p>x</p>
````````````````````````````````

```````````````````````````````` example
%
% Ada Pike
  Ben Rowe

x
.
<p>x</p>
````````````````````````````````

Not at the top, it is text:

```````````````````````````````` example
x
% not a title
.
<p>x
% not a title</p>
````````````````````````````````

### More title blocks

```````````````````````````````` example
% Title
  goes on
% A. One; B. Two
  C. Three
% 2026

body
.
<p>body</p>
````````````````````````````````

```````````````````````````````` example
%
% Author

x
.
<p>x</p>
````````````````````````````````

```````````````````````````````` example
% T
% A;
% D
% E
.
<p>% E</p>
````````````````````````````````

A YAML metadata block after the title block gives the values it has:

```````````````````````````````` example checked
% T
% A

---
title: Y
---

x
.
<p>x</p>
````````````````````````````````

A title's inlines are read before the document, so a link by reference in
it is text, as if no definition were there (DEVIATIONS.md, 46); pandoc
reads the title with the document's definitions. pandoc reads it so with
the brackets escaped:

```````````````````````````````` example deviation 46
% [a]

[a]: /u
.

.
% \[a\]

[a]: /u
````````````````````````````````

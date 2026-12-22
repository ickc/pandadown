## The source's labels

DESIGN.md, "The source's labels": with source_syntax, the labels of notes,
links and examples, and identifiers typed, are kept (first section);
without, the writer makes its own (second). The format is
`tests/writer_spec.rs`'s; `--wrap=preserve`.

### Notes

Their labels, each defined where it was, after its block or at the end;
one definition for a note referred to twice; inline notes inline:

```````````````````````````````` example flavours=pfm+source_syntax,pfm
A claim[^why], and another^[an aside].

[^why]: The reason.

Again[^why], and[^2].

[^2]: At the end.
. pfm+source_syntax
A claim[^why], and another^[an aside].

[^why]: The reason.

Again[^why], and[^2].

[^2]: At the end.
. pfm
A claim[^1], and another[^2].

Again[^3], and[^4].

[^1]: The reason.

[^2]: an aside

[^3]: The reason.

[^4]: At the end.
````````````````````````````````

### Links

```````````````````````````````` example flavours=pfm+source_syntax,pfm
See [the manual][man], [man] and ![a picture][pic].

[man]: https://example.org/manual "The manual"
[pic]: picture.png {.wide}
. pfm+source_syntax
See [the manual][man], [man] and ![a picture][pic].

[man]: https://example.org/manual "The manual"
[pic]: picture.png {.wide}
. pfm
See [the manual](https://example.org/manual "The manual"), [man](https://example.org/manual "The manual") and ![a picture](picture.png){.wide}.
````````````````````````````````

### Links to headings

```````````````````````````````` example flavours=pfm+source_syntax,pfm
As [Big *news*] and [below][Plans] say.

# Big *news*

# Plans
. pfm+source_syntax
As [Big *news*] and [below][Plans] say.

# Big *news*

# Plans
. pfm
As [Big *news*](#big-news) and [below](#plans) say.

# Big *news*

# Plans
````````````````````````````````

### Examples

```````````````````````````````` example flavours=pfm+source_syntax,pfm
(@good) It works.
(@) It does.

As (@good) shows.
. pfm+source_syntax
(@good) It works.
(@) It does.

As (@good) shows.
. pfm
(@) It works.
(@) It does.

As (1) shows.
````````````````````````````````

### Identifiers

```````````````````````````````` example flavours=pfm+source_syntax,pfm
# Results {#results}

# Methods
. pfm+source_syntax
# Results {#results}

# Methods
. pfm
# Results

# Methods
````````````````````````````````

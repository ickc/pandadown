## Known faults

What the writer writes today where it is known to be wrong, found before
the spec (`t6`) or filed on pandadown (`issue=N`); the other files' faults
are marked where they stand. Each example's text changes when its fault
is fixed, and the diff shows it. The format is `tests/writer_spec.rs`'s;
`--wrap=preserve`.

### A no-break space after `\[`

```````````````````````````````` example flavours=pfm issue=60
x [p. 553][#P] y
. pfm
x \[p.&#xA0;553][#P] y
````````````````````````````````

### A note whose only content is an image

Written as a note's definition, where an image alone is a figure:

```````````````````````````````` example flavours=pfm t6
a^[![b](c.png)]
. pfm
a[^1]

[^1]: ![b](c.png)
. reads back
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Note","c":[{"t":"Figure","c":[["",[],[]],[null,[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]],[{"t":"Plain","c":[{"t":"Image","c":[["",[],[]],[{"t":"Str","c":"b"}],["c.png",""]]}]}]]}]}]}]
````````````````````````````````

### A note in a metadata title

```````````````````````````````` example flavours=pfm t6
---
title: A^[b]
---

c
. pfm
---
title: A[^1]
---

c

[^1]: b
. reads back
{"meta":{"title":{"t":"MetaInlines","c":[{"t":"Str","c":"A[^1]"}]}},"blocks":[{"t":"Para","c":[{"t":"Str","c":"c"}]}]}
. written again
---
title: A\[^1]
---

c
````````````````````````````````

### Raw TeX that took a line ending

pandoc's reader may end raw TeX with the line ending after it; written
in a raw code span, the line ending reads as nothing:

```````````````````````````````` example json flavours=pfm t6
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Space"},{"t":"RawInline","c":["tex","\\foo\n"]},{"t":"Str","c":"c"}]}]
. pfm
a `\foo
`{=tex}c
. reads back
[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Space"},{"t":"RawInline","c":["tex","\\foo"]},{"t":"Str","c":"c"}]}]
. written again
a \fooc
````````````````````````````````

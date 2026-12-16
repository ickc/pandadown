## Known faults

What the writer writes today where it is known to be wrong, found before
the spec (`t6`) or filed on pandadown (`issue=N`); the other files' faults
are marked where they stand. Each example's text changes when its fault
is fixed, and the diff shows it. The format is `tests/writer_spec.rs`'s;
`--wrap=preserve`.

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

## Known faults

What the writer writes today where it is known to be wrong, found before
the spec (`t6`) or filed on pandadown (`issue=N`); the other files' faults
are marked where they stand. Each example's text changes when its fault
is fixed, and the diff shows it. The format is `tests/writer_spec.rs`'s;
`--wrap=preserve`.

### A note's reference in a note

pfm reads it as commonmark_x does, an empty `Str`, which no text writes
back (#97):

```````````````````````````````` example flavours=pfm issue=97
x[^1] y[^2]

[^1]: a [^2] b

[^2]: c
. pfm
x[^1] y[^2]

[^1]: a  b

[^2]: c
. reads back
[{"t":"Para","c":[{"t":"Str","c":"x"},{"t":"Note","c":[{"t":"Para","c":[{"t":"Str","c":"a"},{"t":"Space"},{"t":"Str","c":"b"}]}]},{"t":"Space"},{"t":"Str","c":"y"},{"t":"Note","c":[{"t":"Para","c":[{"t":"Str","c":"c"}]}]}]}]
. written again
x[^1] y[^2]

[^1]: a b

[^2]: c
````````````````````````````````

### A bracketed span right after a citation

A span around the line ending after a citation (an attribute line
after it) is written right after the citation's `]`, and the citation
reads back as text (#98):

```````````````````````````````` example flavours=pfm issue=98
[@lee, p. 3]
{.c}
. pfm
[@lee, p. 3][
 ]{.c wrapper="1"}
. reads back
[{"t":"Para","c":[{"t":"Str","c":"["},{"t":"Cite","c":[[{"citationId":"lee","citationPrefix":[],"citationSuffix":[],"citationMode":{"t":"AuthorInText"},"citationNoteNum":1,"citationHash":0}],[{"t":"Str","c":"@lee"}]]},{"t":"Str","c":","},{"t":"Space"},{"t":"Str","c":"p."},{"t":"Space"},{"t":"Str","c":"3]"},{"t":"Span","c":[["",["c"],[["wrapper","1"]]],[{"t":"SoftBreak"}]]}]}]
. written again
\[@lee, p. 3][
 ]{.c wrapper="1"}
````````````````````````````````

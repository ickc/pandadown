# inline-text: notes

Established by writing ASTs as pandoc JSON and reading pandoc's `alt`
(`pandoc -f json -t html`), and from the contract's two markdown examples
(re-run: same output).

One image whose description holds, in order: `Quoted Single [a, Quoted
Double [b]]`, `LineBreak`, `Underline [u]`, `SmallCaps [s]`, `RawInline
html "<b>"`, `Note [...]`, `Code "x\ny"`, `Math Display "\int"`, `Cite`
with content `[cc]`, `Image` with description `[in]`:

    <img src="i.png" alt="‘a“b”’ usx
    y\intccin" />

So: quotes nest as curly marks around their text; a line break is a
space; underline and small caps give their text; raw inlines and notes
nothing; code and math their text as is (a newline inside code stays);
a citation its content; an image inside an image its description.

The walk uses an explicit stack (no recursion), so any depth of nesting
from JSON is safe; it is linear in the number of inlines.

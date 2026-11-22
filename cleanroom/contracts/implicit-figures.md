# Contract: implicit-figures

`implicit_figures`: an image alone in a paragraph, with a description,
is a figure. On in pfm (pandoc's markdown's reading) and an extension of
commonmark_x and gfm (`+implicit_figures`, commonmark-extensions'
reading, which pandoc's commonmark readers give).

## What to write

`src/convert.rs`:

```rust
fn implicit_figures(bs: &mut [Block], pfm: bool)
```

`bs` are converted blocks (a top-level block and what it holds, a grid
table cell's blocks, or a note's blocks); change them in place, at every
depth (block quotes, lists, divs, table cells...) but inside a `Note`:
a note's own blocks are given to this function when the note is converted
(`Converter::footnote`), and an inline note's text makes no figure. `pfm`
selects markdown's reading.

`crate::builder::text_pieces(&mut Vec<Inline>, &str)` (kept) appends a
text as pandoc's AST holds plain text: words as `Str`, and each run of
spaces, tabs and line endings as one `Space`, or one `SoftBreak` if it
holds a line ending.

## What the callers rely on

- `convert_each` calls it on each top-level block's conversion (the
  reader streams), the grid table converter on each cell's blocks, and
  the note converter on each note definition's blocks (that call was
  added by the clean room's preparer), when the extension is on. Calling it on blocks that hold no image
  changes nothing.
- No panic; linear in the size of the blocks.

## The behaviour

MANUAL: "Extension: implicit_figures" (Images). The spec
`tests/data/pandoc/implicit_figures.md` (pfm) and the commonmark_x
expected outputs show it. Observed
(`printf '...' | "$PANDOC" -f FORMAT -t native`):

```
![cap *e*](a.png "t"){#fig .c k=v}⏎     (markdown, and commonmark_x+implicit_figures)
[ Figure ( "fig" , [] , [] )
    (Caption Nothing [ Plain [ Str "cap" , Space , Emph [ Str "e" ] ] ])
    [ Plain [ Image ( "" , [ "c" ] , [ ( "k" , "v" ) ] ) [ Str "cap" , Space , Emph [ Str "e" ] ] ( "a.png" , "t" ) ] ] ]

![](a.png)⏎            no figure: [ Para [ Image ... [] ... ] ]
x ![c](a.png)⏎         no figure
![c](a.png)\⏎          no figure (markdown: [ Para [ Image ... , LineBreak ] ])
[![c](a.png)](u)⏎      no figure (the image is in a link)
> ![q](a.png)⏎         a figure inside the block quote

![cap](a.png){alt="other text" latex-placement=htbp}⏎
  markdown:      [ Figure ( "" , [] , [ ( "latex-placement" , "htbp" ) ] )
                     (Caption Nothing [ Plain [ Str "cap" ] ])
                     [ Plain [ Image ( "" , [] , [] ) [ Str "other" , Space , Str "text" ] ( "a.png" , "" ) ] ] ]
  commonmark_x+implicit_figures:
                 [ Figure ( "" , [] , [] ) (Caption Nothing [ Plain [ Str "cap" ] ])
                     [ Plain [ Image ( "" , [] , [ ( "alt" , "other text" ) , ( "latex-placement" , "htbp" ) ] ) [ Str "cap" ] ( "a.png" , "" ) ] ] ]

- ![cap](a.png)⏎- b⏎    markdown: the first item is a Figure; commonmark_x: [ Plain [ Image ... ] ] (no figure)
term⏎:   ![cap](a.png)⏎ markdown: the definition is a Figure
a^[![c](i.png)]⏎⏎b[^1]⏎⏎[^1]: ![d](j.png)⏎
                       markdown: the inline note's image stays [ Para [ Image ... ] ];
                       the note [^1] is a Figure
```

So, both readings: a paragraph (`Para`) that is one image with a
non-empty description becomes a `Figure`: the image's identifier moves to
the figure, its caption is the description (as a `Plain`), its content is
the image (in a `Plain`), which keeps its classes, other attributes,
destination and title. Markdown's reading also: an `alt` attribute of
the image becomes its description (the caption stays the text in
brackets), a `latex-placement` attribute moves to the figure; and an
image alone in the `Plain` of a tight list's item or a definition is a
figure too; but not the image alone in an inline note (`^[...]`), whose
text pandoc reads as inlines, not as a paragraph.

The case "In notes" of `pfm.implicit_figures` is listed in
`tests/known_failures.txt` (found by the clean room's preparer): take it
off when it passes.

## How to check

- `cargo test --test conformance`: `pfm.implicit_figures`, `pfm.core`,
  and the commonmark_x cases with figures.
- Fresh inputs: `printf -- '- ![a](b.png){alt=c}\n' | PANDOC="$PANDOC" scripts/parse-diff`,
  and `-a pandoc:commonmark_x+implicit_figures -b pandadown:commonmark_x+implicit_figures`.

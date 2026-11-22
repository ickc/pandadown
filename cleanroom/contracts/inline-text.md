# Contract: inline-text

The plain text of a list of inlines, as pandoc writes it where only text
can go: an image's `alt` attribute in HTML, a figure's check of whether its
caption repeats its image's description, and a few places in the markdown
writer.

## What to write

`src/html.rs`:

```rust
pub(crate) fn inline_text(xs: &[Inline]) -> String
```

`Inline` is panir's (pandoc's AST, `panir::Inline`): `Str`, `Space`,
`SoftBreak`, `LineBreak`, `Code`, `Math`, `RawInline`, `Note`, `Quoted`,
`Emph`, `Underline`, `Strong`, `Strikeout`, `Superscript`, `Subscript`,
`SmallCaps`, `Cite`, `Link`, `Image`, `Span`.

## What the callers rely on

- `html.rs`: the `alt` attribute of every image (escaped by the caller),
  and whether a figure's caption is the same text as its image's
  description (then pandoc marks the caption `aria-hidden`).
- `markdown.rs`: an image's description and a link's text as plain text,
  and a heading's text for its implicit reference label.
- `convert.rs` (east_asian_line_breaks): the text of one inline, to see its
  first and last character.
- Any AST may come (the HTML writer takes pandoc's JSON as input): no
  panic, linear in the size of the inlines, however deep they nest.

## The behaviour

Every character of text, in order, with:

- a space for each `Space`, `SoftBreak` and `LineBreak`;
- a `Code`'s and a `Math`'s text as it is;
- nothing for a `RawInline` or a `Note`;
- a `Quoted`'s inlines between curly quotes: `‘…’` for a single, `“…”` for
  a double quotation;
- for every other inline with inlines inside (emphasis of each kind,
  `SmallCaps`, a `Link`, an `Image`, a `Span`, a `Cite`), the text of its
  inlines (for a `Cite`, its content: the citation's own text, not its
  keys).

```
$ printf '![a $m^2$ `c` '"'"'q'"'"' "d" <b>r</b> x\\\ny [@k] ^[n] **s** [l](u) [sp]{.c}](i.png)\n\ntext\n' \
    | "$PANDOC" -f markdown -t html
<figure>
<img src="i.png" alt="a m^2 c ‘q’ “d” r x y [@k]  s l sp" />
...
$ printf '![a *b* `c` $d$ \\\n"q" [l](u) <span>x</span>](i.png "t")\n' | "$PANDOC" -f commonmark -t html
<p><img src="i.png" title="t" alt="a b c $d$ &quot;q&quot; l x" /></p>
```

(In the first, `<b>` and `</b>` are raw HTML and the note leaves nothing
between its two spaces; `x\` then a line ending is a `LineBreak`.)

## How to check

- `cargo test --test conformance`: 157 cases fail without it (images in
  the CommonMark spec's 3 suites, figures in pfm's); also
  `cargo test --test html_writer` (`writer_is_pandocs`),
  `cargo test --test roundtrip` and `cargo test --test rebase`.
- Fresh documents through the HTML writer on any AST:
  `PATH="$(dirname "$PANDOC"):$PATH" python scripts/check_html.py --real DIR`
  (any folder of markdown files you write; `--json FILE` for an AST).

# Contract: native-divs

pfm's `native_divs`: an HTML block that is only a `<div ...>` tag and a
later one that is only `</div>`, among the same blocks, fold into a `Div`
around the blocks between them.

## What to write

`src/convert.rs`:

```rust
pub(crate) struct Divs { /* yours */ }

impl Divs {
    pub(crate) fn new(depth: usize) -> Divs
    pub(crate) fn feed(&mut self, b: Block, out: &mut Vec<Block>)
    pub(crate) fn finish(&mut self, out: &mut Vec<Block>)
}
```

- One `Divs` folds one list of sibling blocks (a document's top level, a
  block quote's, a list item's, a div's, a grid table cell's...): `new`,
  then `feed` with each block in order, then `finish` once.
- `depth` is how deep these blocks are (0 at the top level), for the
  nesting cap.
- `feed` puts into `out` what is final (blocks that are not inside an
  open `<div>`, and a `Div` when its `</div>` comes); `finish` puts what
  is left.
- Tags are recognised with what the crate has (kept):
  `crate::scan::scan_open_tag(bytes, 0)` and `scan_closing_tag` (the end
  of an HTML tag that starts at 0), and `crate::attrs::html_open_tag(tag)`
  (a tag's name and its attributes as an `Attr`, as pandoc makes them for
  a `Div`).

## What the callers rely on

- `convert_each` feeds the top level one block at a time and passes on
  what `out` gets right away (the reader streams: a document of many
  top-level blocks must not wait for the end). `fold_divs` (kept) does
  one list of blocks for every nested list of blocks. A block inside a
  `<div>` that is still open is held until it closes or `finish`.
- Nesting is capped: a `<div>` that would make blocks deeper than
  `crate::block::MAX_NESTING` (128) counting `depth` and the divs already
  open is not opened (it stays a raw HTML block). Deeply nested input must
  not overflow the stack (`tests/robustness.rs`).
- Linear in the number of blocks (`tests/pathological.rs`: "unclosed div
  tags"); no panic (a lone `</div>`, thousands of `<div>`).

## The behaviour

MANUAL: "Extension: native_divs" (Divs and Spans, Raw HTML). The spec
`tests/data/pandoc/native_divs.md` states pfm's reading with examples.
Observed (`printf '...' | "$PANDOC" -f markdown -t native`):

```
<div id="a" class="b c" data-x="1">⏎⏎text⏎⏎</div>⏎
[ Div ( "a" , [ "b" , "c" ] , [ ( "data-x" , "1" ) ] ) [ Para [ Str "text" ] ] ]
<div>⏎⏎<div>⏎⏎a⏎⏎</div>⏎⏎b⏎          (pandoc warns: unclosed, closed at the end)
[ Div ( "" , [] , [] ) [ Div ( "" , [] , [] ) [ Para [ Str "a" ] ] , Para [ Str "b" ] ] ]
</div>⏎⏎x⏎
[ RawBlock (Format "html") "</div>" , Para [ Str "x" ] ]
<div>⏎⏎para⏎</div>⏎
[ Div ( "" , [] , [] ) [ Para [ Str "para" ] ] ]
<DIV>⏎⏎x⏎⏎</Div >⏎                   a Div (tag names in any case)
- <div>⏎⏎  a⏎⏎  </div>⏎               a Div in the item
```

So: the tag must be the whole HTML block (spaces around it aside): an
opening `div` tag that is not self-closing, or a closing `</div>` (any
case, spaces before `>`); a `</div>` closes the innermost open `<div>` of
the same blocks; one with none open stays raw HTML; a `<div>` still open
at the end of its blocks is closed there, around all that follows it. In
the fourth example the paragraph is a `Para` though `</div>` ends it
without a blank line: a paragraph that is the last block of a `Div` this
way is a `Para`, not a `Plain` (the block converter made it `Plain`,
having seen HTML end it).

Deliberate differences, not this site's (the block parser's, decided
2026-10-02): `<div/>` and `<div>x` on one line are raw HTML in pfm, as
CommonMark reads HTML blocks; pandoc makes divs of them.

## How to check

- `cargo test --test conformance`: `pfm.native_divs`, `pfm.core`;
  `cargo test --test roundtrip`; `cargo test --test robustness`.
- Fresh inputs: `printf '<div class="x">\n\n- a\n\n<div>\n\nb\n\n</div>\n' | PANDOC="$PANDOC" scripts/parse-diff`.

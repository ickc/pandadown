# Contract: meta-strings

How a string in a YAML metadata block becomes metadata: blocks, or
inlines. Every format with `yaml_metadata_block` (pfm, commonmark_x, gfm
with it on) goes through it.

## What to write

`src/yaml.rs`:

```rust
fn string_value(s: &str, parse: &dyn Fn(&str, bool) -> Vec<Block>) -> MetaValue
```

- `s` is the scalar's text as YAML gives it (a string, or a number or
  other scalar as written): line endings are `\n`.
- `parse(text, unterminated)` reads `text` as the document's own format
  (its extensions, without metadata) and returns its blocks. With
  `unterminated` true, the text is read as having no final line ending, as
  pandoc reads a value that does not end with one: then what needs a line
  ending to begin (a list item, an ATX heading, a thematic break...) is
  text. That reading is the parser's; this site only decides which to ask
  for and what to make of the blocks.
- `MetaValue` is panir's: `MetaBlocks(Vec<Block>)` or
  `MetaInlines(Vec<Inline>)` here.

## What the callers rely on

- `to_meta` calls it for every string (and every number shown as text)
  in the metadata, at any depth of lists and maps.
- No panic, for any text; linear in its size (plus what `parse` takes).

## The behaviour

MANUAL: "Extension: yaml_metadata_block" (Metadata blocks).

- A string that ends with a line ending, perhaps followed by spaces or
  tabs (a YAML block scalar, `|` or `>`, or a quoted string ending in
  `\n`), is blocks: the text read as a document, `MetaBlocks`.
- Any other string is inlines, `MetaInlines`: spaces, tabs and line
  endings at its start are dropped, the rest is read with `unterminated`,
  and the blocks become one list of inlines: each block's inlines in turn,
  with a `LineBreak` between one block and the next. A block's inlines
  are: a paragraph's or plain block's (or a heading's) inlines; a line
  block's lines with a `LineBreak` between them; a code block as one
  `Code` (its attributes and text); a raw block as a `RawInline` (its
  format and text); a block quote's, a div's or a figure's blocks, run
  together the same way (with `LineBreak`s between them); each item of a
  list, in order, with nothing between items; for each item of a
  definition list, its term, then `Str ":"` and a `Space`, then its
  definitions; a table's rows in order (head, then each body's head and
  body rows, then foot), with a `LineBreak` between rows and nothing
  between a row's cells; a horizontal rule, nothing (it is still a block:
  the `LineBreak`s around it stay).
- Adjacent `Str`s join into one, as everywhere in pandoc's AST
  (`crate::builder::Inlines` does that joining).

```
$ printf -- '---\na: one *line*\nb: |\n  two\n\n  paras\nc: "- item"\nd: "*e*\\n\\nf"\nf: "x\\n"\ng: "  lead"\n---\n' \
    | "$PANDOC" -f markdown -s -t native
...
          [ ( "a" , MetaInlines [ Str "one" , Space , Emph [ Str "line" ] ] )
          , ( "b" , MetaBlocks [ Para [ Str "two" ] , Para [ Str "paras" ] ] )
          , ( "c" , MetaInlines [ Str "-" , Space , Str "item" ] )
          , ( "d" , MetaInlines [ Emph [ Str "e" ] , LineBreak , Str "f" ] )
          , ( "f" , MetaBlocks [ Para [ Str "x" ] ] )
          , ( "g" , MetaInlines [ Str "lead" ] )
          ]
...
$ printf -- '---\nc: "p\\n\\n> q\\n\\n    code\\n\\n- i1\\n- i2\\n\\nterm\\n:   def\\n\\n***\\n\\n| h |\\n|---|\\n| c |\\n\\nend"\n---\n' \
    | "$PANDOC" -f markdown -s -t native
...
            , MetaInlines
                [ Str "p" , LineBreak , Str "q" , LineBreak
                , Code ( "" , [] , [] ) "code" , LineBreak
                , Str "i1i2" , LineBreak
                , Str "term:" , Space , Str "def" , LineBreak
                , LineBreak
                , Str "h" , LineBreak , Str "c" , LineBreak
                , Str "end" ]
...
$ printf -- '---\nb: "x\\n\\n***"\n---\n' | "$PANDOC" -f commonmark_x -s -t native
...  ( "b" , MetaInlines [ Str "x" , LineBreak ] ) ...
```

## How to check

- `cargo test --lib metadata_value_without_a_line_ending`.
- `cargo test --test conformance`: `pfm.core` ("Metadata values",
  "Metadata strings"), `pfm.citations` (a citation in the metadata).
- Fresh inputs, metadata included: `printf -- '---\nk: "a\\n\\n- b"\n---\n' | PANDOC="$PANDOC" scripts/parse-diff -s`
  (also with `-a pandoc:commonmark_x -b pandadown:commonmark_x`). Where the
  two differ inside a block (pfm reads `<div>x</div>` on one line as raw
  HTML, pandoc's markdown as a div), it is the parser's reading, not this
  site's.

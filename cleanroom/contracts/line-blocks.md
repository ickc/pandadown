# Contract: line-blocks

A line block's lines (pfm's `line_blocks`, on): the block parser (kept)
finds where a line block begins and ends; this site makes its lines.

## What to write

`src/convert.rs`, a method of `Converter`:

```rust
fn line_block(&self, n: usize) -> Vec<Vec<Inline>>
```

- `self.tree.nodes[n].content` is the block's source text: its lines, each
  with its `\n`, as they are after the containers' prefixes (block quote
  markers, list indentation) are taken off and tabs expanded. The first
  line begins with `|`; a later line begins with `|`, or with a space (it
  goes on the line before).
- `self.tree.nodes[n].start_line` is its first line's number in the
  document, for `self.inlines(text, line)`, which reads a text as inlines
  in this document (its references, notes, extensions).
- The result is `LineBlock`'s content: one list of inlines per line.

## What the callers rely on

- One call per line block; no panic for any content the block parser
  gives (a single `|`, a line of spaces, a last line without `\n`).
- Linear in the block's size.

## The behaviour

MANUAL: "Extension: line_blocks" (Line blocks). The spec
`tests/data/pandoc/line_blocks.md` states it with examples. Observed
(`printf '...' | "$PANDOC" -f markdown -t native`):

```
| a⏎|    b  c⏎|⏎| d⏎  e⏎
[ LineBlock [ [ Str "a" ]
            , [ Str "\160\160\160b" , Space , Str "c" ]
            , []
            , [ Str "d" , Space , Str "e" ] ] ]
| x \⏎| y\⏎| *z* ⏎
[ LineBlock [ [ Str "x" , Space , Str "\\" ] , [ Str "y\\" ] , [ Emph [ Str "z" ] ] ] ]
|  ⏎| a⏎
[ LineBlock [ [] , [ Str "a" ] ] ]
| a⏎   b⏎<tab>c⏎
[ LineBlock [ [ Str "a" , Space , Str "b" , Space , Str "c" ] ] ]
| [^1] [l](u)⏎⏎[^1]: n⏎
[ LineBlock [ [ Note [ Para [ Str "n" ] ] , Space , Link ( "" , [] , [] ) [ Str "l" ] ( "u" , "" ) ] ] ]
```

So: after `| `, the line's leading spaces beyond that one are kept as
no-break spaces (U+00A0) joined to the first word; a line that is only
`|` or spaces is an empty line; a line beginning with a space continues
the line before it, joined by a space; a backslash at a line's end is a
backslash (not a hard break, as it would be at a paragraph's end); spaces
at a line's end are dropped; the text is read as inlines (emphasis,
links, notes...).

## How to check

- `cargo test --test conformance`: `pfm.line_blocks`, `pfm.core`.
- Fresh inputs: `printf '|   a\n| b\\\n  c\n' | PANDOC="$PANDOC" scripts/parse-diff`.

# Contract: example-markers

pfm's `example_lists`: an example list item's marker, and the end of an
example's label (in a marker, and in a reference `@label` in text). The
numbering through the document and the references are kept code (the
block parser and `Parser::example_ref` in `src/inline.rs`).

## What to write

`src/block.rs`:

```rust
pub(crate) fn example_label_end(s: &[u8], i: usize) -> usize
fn example_marker(s: &[u8]) -> Option<(String, NumDelim, usize)>
```

- `example_label_end(s, i)`: `s[i]` is just after an `@`; the end of the
  label that begins there (`i` itself if there is none). The bytes are
  UTF-8 text; the end must be on a character boundary.
- `example_marker(s)`: `s` is a line from where a list marker could
  begin. If an example marker begins it: its label (possibly empty), its
  delimiter (`NumDelim::Period` for `@label.`, `OneParen` for `@label)`,
  `TwoParens` for `(@label)`), and the marker's length in bytes. The
  block parser checks what must follow a marker (a space, or the line's
  end) as for any ordered list marker.

## What the callers rely on

- `example_marker` is asked at every line start that could begin a list
  item when example_lists is on; `example_label_end` at every `@` in text
  (with example_lists) to look the label up among the examples. Both must
  be cheap: linear in what they read. No panic on any bytes.

## The behaviour

MANUAL: "Extension: example_lists" ("The label can be any string of
alphanumeric characters, underscores, or hyphens"). Observed
(`printf '...' | "$PANDOC" -f markdown -t native`):

```
(@) a⏎(@) b⏎                 OrderedList ( 1 , Example , TwoParens ) [ a , b ]
@. x⏎                        OrderedList ( 1 , Example , Period ) [ x ]
@) y⏎                        OrderedList ( 1 , Example , OneParen ) [ y ]
(@x_1) a⏎⏎See (@x_1).⏎       ... Para [ Str "See" , Space , Str "(1)." ]
@a.b) z⏎                     no marker (a citation @a.b, then ")")
(@ab-) x⏎                    no marker (`(`, a citation @ab, `-)`)
(@a-b-c) x⏎⏎(@a-b-c)⏎        a marker each (the same label twice)
@é) x⏎                       a marker: OrderedList ( 1 , Example , OneParen )
@_a) x⏎@-a) y⏎               a marker each
@a-) y⏎@a--b) z⏎@-) w⏎       no marker
(@é) x⏎(@中2) y⏎⏎See (@é) and (@中2).⏎
                             ... Para [ Str "See" , Space , Str "(1)" , Space , Str "and" , Space , Str "(2)." ]
(@A1) x⏎⏎@A1 and @a1⏎       Str "1" ... and a citation a1 (labels are case-sensitive)
```

So: a label is letters and digits of any script, with `_` or `-` allowed
where a letter or digit follows them (a label may begin with one, so
`_a` and `-a`, but not end with one, nor have two together); it may be
empty.

## How to check

- `cargo test --test conformance`: `pfm.example_lists`, `pfm.fancy_lists`;
  `cargo test --test roundtrip`. Two cases of `pfm.example_lists`
  ("Labels": a label beginning with `_` or `-`; a label of non-ASCII
  letters) are listed in `tests/known_failures.txt`, found by the clean
  room's preparer: take them off when they pass.
- Fresh inputs: `printf '(@α-1) x\n\n(@α-1)\n' | PANDOC="$PANDOC" scripts/parse-diff`.

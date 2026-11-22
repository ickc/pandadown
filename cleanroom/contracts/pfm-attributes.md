# Contract: pfm-attributes

One attribute inside `{...}` as pfm reads it (pandoc's markdown's
reading of identifiers, classes, `-` and key-value pairs). The group
around it (`{`, whitespace between attributes, `}`, groups back to back,
an empty `{}`) is CommonMark's attributes extension's reading, kept in
`parse_group`; commonmark_x's own attribute reading is `parse_attribute`,
kept.

## What to write

`src/attrs.rs`:

```rust
fn pfm_attribute(s: &str, i: usize) -> Option<((String, String), usize)>
```

- `s[i]` is where an attribute may begin inside a group (after `{` and
  whitespace, or after whitespace that followed an attribute).
- The result: the attribute as `("id", value)` for `#id`,
  `("class", value)` for `.class` (and for `-`), or `(key, value)`; and
  the offset just past it. None if no attribute begins at `i` (the group
  is then no attributes, unless it closes there).
- `id_attribute(s, i)` (kept, commonmark_x's reading of `#id`: word
  characters and `-_:.`, entities read) is there if you find it fits.
  `crate::scan::scan_entity(bytes, i)` reads an entity (its text and
  length); `crate::scan::unescape_entities(text)` resolves entities in a
  text.

## What the callers rely on

- `parse_group` calls it for each attribute when `pfm` is true: on
  headings, fenced code, fenced divs, bracketed spans, links, images,
  code spans, table captions... After the returned end, the group needs
  whitespace or `}`.
- It may be asked at every `{` of a text: linear in what it reads,
  however many unclosed quotes (`tests/pathological.rs`: "unclosed quoted
  span attributes (pfm)", "unclosed quoted heading attributes (pfm)"); no
  panic.

## The behaviour

MANUAL: "Extension: attributes", "Extension: header_attributes",
"Extension: fenced_code_attributes", "Extension: bracketed_spans". The
prose and examples of `tests/data/pandoc/core.md`, "Attributes" and
"Attribute values", state pfm's reading, including where it reads as
CommonMark's attributes spec says instead of as pandoc (a bare value
reads entities; a deviation, decided). Observed
(`printf '[t]{ATTRS}\n' | "$PANDOC" -f markdown -t native`):

```
#id .c k="v a" k2='x y' k3=bare -   Span ( "id" , [ "c" , "unnumbered" ] , [ ( "k" , "v a" ) , ( "k2" , "x y" ) , ( "k3" , "bare" ) ] )
k="a\"b &amp; c"                    ( "k" , "a\"b & c" )
.1x                                 no attributes: the text [t]{.1x}
1k=v                                no attributes
k="a⏎b"                             ( "k" , "a b" )
k="a⏎⏎b"                            no attributes (a blank line ends the paragraph)
k=""      k=                        ( "k" , "" )      ( "k" , "" )
k=a\ b                              ( "k" , "a b" )
k=a}b                               ( "k" , "a" ), then the text b}
k=" lead"                           no attributes (a quoted value may not begin with whitespace)
k="unclosed                         ( "k" , "\"unclosed" )   (an unclosed quote: a bare value)
k=\}x                               ( "k" , "}x" )
x:y=1 x.y=2 x-y_z=3                 ( "x:y" , "1" ) , ( "x.y" , "2" ) , ( "x-y_z" , "3" )
é=1                                 ( "\233" , "1" )
#é .é                               Span ( "\233" , [ "\233" ] , [] )
.a:b.c                              [ "a:b.c" ]
k=a&amp;b                           pandoc: ( "k" , "a&amp;b" ); pfm: ( "k" , "a&b" ) (the deviation above)
```

## How to check

- `cargo test --test conformance`: `pfm.core` (12 cases fail if
  CommonMark's reading is used instead), and every pfm suite with
  attributes.
- `cargo test --release --test pathological -- --ignored --test-threads=1`.
- Fresh inputs: `printf '# h {#a .b c="d e" f=g\\ h -}\n' | PANDOC="$PANDOC" scripts/parse-diff`.

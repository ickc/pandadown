# Contract: unique-identifiers

pfm's automatic identifiers made unique: a heading whose text makes an
identifier already taken gets `-1`, `-2`... added.

## What to write

`src/convert.rs`:

```rust
#[derive(Default)]
struct UniqueIds { /* yours */ }

impl UniqueIds {
    fn reserve(&mut self, id: &str)
    fn unique(&mut self, base: &str, ascii: bool) -> String
}
```

`Converter::assign_pandoc_identifiers` (kept) makes one `UniqueIds` per
document (and one per grid table cell's own document), walks the headings
in document order, and for each: if it has an explicit identifier
(`{#id}`), calls `reserve(id)`; else computes `base` with
`pandoc_identifier(text, ascii)` (or gfm's recipe with
gfm_auto_identifiers) and uses what `unique(base, ascii)` returns as the
heading's identifier. `base` may be empty. `ascii` is ascii_identifiers.

## What the callers rely on

- Called once per heading, in document order; the returned string is the
  identifier as written.
- Linear time in the number of headings, even when thousands make the
  same base (`tests/pathological.rs`, "alike headings": every heading
  `# a`); no panic.

## The behaviour

MANUAL: "Extension: auto_identifiers" ("If the same identifier is used
more than once, ..."). Observed (`printf '...' | "$PANDOC" -f markdown -t json`,
the headings' identifiers in order):

```
# A⏎⏎# A⏎⏎# A {#a-1}⏎⏎# A          a, a-1, a-1, a-2     (pandoc warns of the duplicate a-1)
# x {#x-1}⏎⏎# x⏎⏎# x              x-1, x, x-2
# A⏎⏎# a⏎⏎# A-1⏎⏎# A              a, a-1, a-1-1, a-2
# a {#a}⏎⏎# b {#a}⏎⏎# a          a, a, a-1            (explicit ones are never changed)
# 1. Intro⏎⏎# !!!⏎⏎## !!!⏎⏎# section
                                  intro, section, section-1, section-2
+ascii_identifiers:
# Ä⏎⏎# A⏎⏎# Ä                     a, a-1, a-2
# Ünïcode Ä⏎⏎# Ünicode A⏎⏎# 中文⏎⏎# Ünïcode Ä
                                  unicode-a, unicode-a-1, section, unicode-a-2
```

So: an empty base is `section`; a base not taken so far (by an automatic
identifier or by an explicit one reserved earlier) is used as it is;
else the first of `base-1`, `base-2`, ... not taken; what is used is taken
from then on. An explicit identifier counts only from where it comes. With
ascii_identifiers, the identifiers compared and returned are the ASCII
ones.

## How to check

- `cargo test --test conformance`: `pfm.core` ("Identifiers made unique",
  8 cases fail without it), `pfm.ascii_identifiers`.
- `cargo test --release --test pathological -- --ignored --test-threads=1`
  ("alike headings").
- Fresh inputs: `printf '# a\n\n# a-1\n\n# a\n\n# A {#a-2}\n\n# a\n' | PANDOC="$PANDOC" scripts/parse-diff`.

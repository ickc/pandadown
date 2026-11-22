# Contract: pandoc-identifiers

pfm's automatic identifier for a heading (auto_identifiers, on in pfm;
not gfm_auto_identifiers, whose recipe is commonmark-hs's and is kept):
the identifier the heading's text makes, before it is made unique
(`unique-identifiers.md`), and its ASCII form (ascii_identifiers).

## What to write

`src/convert.rs`:

```rust
fn pandoc_identifier(s: &str, ascii: bool) -> String
fn ascii_only(s: &str) -> String
```

- `s` is the heading's text as plain text (`plain_text` of its inlines,
  kept: code's and math's text included, emphasis and links reduced to
  their text, notes left out; spaces, soft and hard breaks as a space).
- `ascii` is ascii_identifiers.
- `pandoc_identifier` returns the identifier, which may be empty (the
  caller then asks for `section`, `unique-identifiers.md`).
- `ascii_only` is the ASCII form of an identifier; `UniqueIds::unique`
  (the other site) may use it, nothing else calls it now. You may drop it
  if your `unique-identifiers` does not need it.

`crate::ascii_map::ASCII_MAP` (kept; generated from commonmark-extensions,
BSD-3) is a sorted table of characters and their ASCII look-alikes, which
gfm's recipe uses. Whether it gives pandoc's ASCII form for every
character is for you to check by experiment; use it or not.

## What the callers rely on

- Only text in, text out; no panic for any text (any script, controls,
  combining marks); linear in its length.

## The behaviour

MANUAL: "Extension: auto_identifiers" (Heading identifiers) gives the
recipe in words, and "Extension: ascii_identifiers". Observed
(`printf '# TEXT\n' | "$PANDOC" -f markdown -t json`, and with
`-f markdown+ascii_identifiers`; the identifier is the `Header`'s first
attribute):

```
TEXT                                      markdown                  +ascii_identifiers
Hello, World!                             hello-world               hello-world
2. Second *emph* `code` x_y-z.w           second-emph-code-x_y-z.w  (same)
Über Ölung                                über-ölung                uber-olung
123                                       (none: section)           (none: section)
...                                       (none: section)           (none: section)
A  B<tab>tab                              a-b-tab                   a-b-tab
[link](u) and $m^2$                       link-and-m2               link-and-m2
Ça                                        ça                        ca
a—b – c                                   ab-c                      ab-c
中文 title                                 中文-title                 title
_x   -x   .x                              x   x   x                 x   x   x
Q&A; <b>raw</b>                           qa-raw                    qa-raw
1st                                       st                        st
①②                                        (none: section)           (none: section)
Œuvre ß æ ø                               œuvre-ß-æ-ø               uvre---
Ça va? — oui                              ça-va-oui                 ca-va-oui
Ångström Øre Łódź                         ångström-øre-łódź         angstrom-re-odz
```

So: lowercase; keep letters and digits of any script, `_`, `-` and `.`;
drop every other character but whitespace; then each run of whitespace
between the words left is one `-` (a word that is now empty is gone:
`a—b – c`); with ascii_identifiers, each character then becomes its ASCII
look-alike, or is dropped if it has none (so `-` can remain where a word
vanished: `uvre---`); last, drop everything before the first letter.

## How to check

- `cargo test --test conformance`: `pfm.core` (headings, "Identifiers
  made unique"), `pfm.ascii_identifiers`, and others with headings
  (`pfm.fancy_lists`, `pfm.tex_math_dollars`).
- Fresh inputs: `printf '# Ça va? — oui\n' | PANDOC="$PANDOC" scripts/parse-diff`,
  and with `-a pandoc:markdown+ascii_identifiers-latex_macros -b pandadown:pfm+ascii_identifiers`.

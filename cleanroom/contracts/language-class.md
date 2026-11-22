# Contract: language-class

In pfm, the class a fenced code block gets from the language in its info
string.

## What to write

`src/convert.rs`:

```rust
fn language_class(lang: &str) -> String
```

`lang` is the first word of the info string (up to the first Unicode
whitespace), as CommonMark reads it (backslash escapes and entities
already resolved), never empty. The result is the code block's class.
Only pfm calls it (CommonMark's formats keep the word as it is).

## What the callers rely on

- A non-empty result for a non-empty `lang`; no panic for any text.

## The behaviour

MANUAL: "Extension: fenced_code_attributes" and "Extension:
backtick_code_blocks" (Verbatim (code) blocks). Observed
(`printf -- '```LANG\nz\n```\n' | "$PANDOC" -f markdown -t native`):

```
c++            cpp
C++            c++
objective-c    objectivec
Objective-C    objective-c
objective-c++  objective-c++
PYTHON         python
Python3        python3
c#             c#
F#             f#
x-y            x-y
É              é
html+django    html+django
```

So: the word in lower case, except that exactly `c++` is `cpp` and
exactly `objective-c` is `objectivec` (as written, before lowering).

(Pandoc reads ```` ```C++ x ```` as inline code, not a code block;
pfm reads it as CommonMark does, a code block: that is the block
parser's, decided, and not this site's.)

## How to check

- `cargo test --test conformance`: `pfm.core` ("Fenced code's language").
- Fresh inputs: `printf -- '~~~ OCaml\nx\n~~~\n' | PANDOC="$PANDOC" scripts/parse-diff`.

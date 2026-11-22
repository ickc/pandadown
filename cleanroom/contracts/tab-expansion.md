# Contract: tab-expansion

Tabs in the input become spaces before anything is parsed, in every
format.

## What to write

`src/lib.rs`:

```rust
fn expand_tabs(input: &str, tab_stop: usize) -> std::borrow::Cow<'_, str>
```

`tab_stop` is `Options::tab_stop` (4 by default, the command's
`--tab-stop N`; 0 for `--preserve-tabs`).

## What the callers rely on

- It runs once on the whole input, after its line endings are made `\n`
  (`unix_line_endings`) and before Unicode normalization and parsing; it
  is also called directly by the unit test below, with `\r\n` and lone
  `\r`. Line endings stay as they are, where they are: only tabs change.
- With no tab in the input, or with `tab_stop` 0, the input comes back
  unchanged; returning `Cow::Borrowed` then is what keeps the common case
  free of a copy (`owned(...)` in the caller checks for it).
- Linear time, no panic, for any input.

## The behaviour

MANUAL: "--tab-stop=NUMBER" and "--preserve-tabs" (Reader options).

- Each tab is replaced by as many spaces as reach the next tab stop; the
  stops are every `tab_stop` columns, counted from the start of the tab's
  line. A line starts after `\n`, after `\r\n`, and after a `\r` that is
  not followed by `\n`.
- A column is a character (a Unicode scalar value), whatever its width:
  `é` and `中` count one each, like `a`.
- `tab_stop` 0: nothing changes.

```
$ printf '    x\ty\n' | "$PANDOC" -f commonmark -t native
[ CodeBlock ( "" , [] , [] ) "x   y" ]
$ printf '    é\tz\n' | "$PANDOC" -f commonmark -t native
[ CodeBlock ( "" , [] , [] ) "\233   z" ]
$ printf '    \xe4\xb8\xad\tz\n' | "$PANDOC" -f commonmark -t native
[ CodeBlock ( "" , [] , [] ) "\20013   z" ]
$ printf '    a\tb\n' | "$PANDOC" -f commonmark --tab-stop=2 -t native
[ CodeBlock ( "" , [] , [] ) "a b" ]
$ printf '    a\tb\n' | "$PANDOC" -f commonmark --preserve-tabs -t native
[ CodeBlock ( "" , [] , [] ) "a\tb" ]
```

(The code block's text starts after the four columns of indentation, so
`x` is at column 4 and its tab reaches column 8.)

## How to check

- `cargo test --lib tabs_expand_to_stops_from_each_line_start` (the
  three kinds of line ending, characters not bytes, tab stop 0, and a
  tab-indented code block after lone carriage returns).
- `cargo test --test conformance`: 18 cases of the CommonMark spec with
  tabs (`spec.commonmark`, `spec.commonmark_x`, `spec.gfm`, section
  "Tabs"), and every other case through it.
- Fresh inputs: `printf '\ta\tb\n  c\td\n' | PANDOC="$PANDOC" scripts/parse-diff -a pandoc:commonmark -b pandadown:commonmark`.

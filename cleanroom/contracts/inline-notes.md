# Contract: inline-notes

pfm's `inline_notes`: `^[text]` is a note whose text is `text`. The
inline parser (`src/inline.rs`, kept) reads brackets as CommonMark's
algorithm does (a bracket stack and a delimiter stack); this site decides
where an inline note opens and whether a closing `]` closes one, inside
that machinery.

## What to write

`src/inline.rs`, two methods of `Parser`:

```rust
fn inline_note_open(&mut self) -> bool
fn inline_note_close(&mut self, opener: usize, close_pos: usize) -> bool
```

- `inline_note_open`: called at a `^` (`self.s[self.pos]`) when
  inline_notes is on, before the `^` is read in any other way. If an
  inline note may open here (with what may come before it: see the
  examples), read the opening: push whatever tokens and brackets it needs
  and advance `self.pos` past what was read; return true. Else read
  nothing and return false: the `^` is then read as without inline notes
  (a superscript delimiter or text).
- `inline_note_close`: called when the `]` at `close_pos` closes the
  bracket `opener` (an index into `self.brackets`), before that bracket is
  tried as a span, a link or an image. Return true if it is an inline
  note: the caller then makes the bracket's contents a `Note` (its text a
  `Para`), closing emphasis inside it and taking the bracket off the
  stack; you deal with what the opening left behind (a `^` that must not
  show, a delimiter that must not pair). Return false otherwise: the
  bracket is then read as usual, and what the opening pushed must read as
  it would have without inline notes.

The machinery you may use is the parser's (read it in the file): the
token list `self.toks` (`Tok::Skip` is a token that writes nothing),
`self.push_bracket(image, text_start)` (opens a bracket; the new one is
`self.brackets.len() - 1`), `self.delim(c)` and `self.delim_upto(c, end)`
(push a run of delimiter characters), `self.remove_delim(d)`,
`self.process_emphasis(bottom)`, `fmt_spec(b'^', self.ext)` (whether `^`
is a superscript delimiter in this format), and each bracket's
`prev_delim`. You may add fields to `Bracket` (set them in
`new_bracket`) or to `Parser` for your bookkeeping.

## What the callers rely on

- The bracket stack and delimiter stack stay consistent: emphasis inside
  and around a note pairs as it would around a link; a superscript that
  is open before a note may close after it.
- Linear time (`tests/pathological.rs`: "nested inline notes", "unclosed
  inline notes", "inline notes with citations"); no panic.

## The behaviour

MANUAL: "Extension: inline_notes" (Footnotes). The spec
`tests/data/pandoc/inline_notes.md` states pfm's reading, its deviation
included (a superscript right before a note: `H^2^[n]` is read as
CommonMark's superscript extension says). Observed
(`printf '...\n' | "$PANDOC" -f markdown -t native`):

```
a^[note *e*] b       [ Str "a" , Note [ Para [ Str "note" , Space , Emph [ Str "e" ] ] ] , Space , Str "b" ]
a^[n](u) b           [ Str "a^" , Link ( "" , [] , [] ) [ Str "n" ] ( "u" , "" ) , Space , Str "b" ]
a^[n][r] b⏎⏎[r]: u   [ Str "a^" , Link ... [ Str "n" ] ( "u" , "" ) , Space , Str "b" ]
a^[n]{.c} b          [ Str "a^" , Span ( "" , [ "c" ] , [] ) [ Str "n" ] , Space , Str "b" ]
a^[n]{bad b          [ Str "a" , Note [ Para [ Str "n" ] ] , Str "{bad" , Space , Str "b" ]
2^10^ x^[n]          [ Str "2" , Superscript [ Str "10" ] , Space , Str "x" , Note [ Para [ Str "n" ] ] ]
H^2^^[n]             [ Str "H" , Superscript [ Str "2" ] , Note [ Para [ Str "n" ] ] ]
a^[b ^[c]] d         [ Str "a" , Note [ Para [ Str "b" , Space , Note [ Para [ Str "c" ] ] ] ] , Space , Str "d" ]
a^[n⏎⏎b]             [ Para [ Str "a^[n" ] , Para [ Str "b]" ] ]
^[]                  [ Note [ Para [] ] ]
a^[[l](u) x]         [ Str "a" , Note [ Para [ Link ... [ Str "l" ] ( "u" , "" ) , Space , Str "x" ] ] ]
\^[n]                [ Str "^[n]" ]
```

So: `^[` opens a bracket that may be a note; at its `]`, it is a note
unless an inline link's destination `(`, a reference's `[`, or attributes
that read as such (`{.c}`, not `{bad`) follow: then the `^` is text (or a
superscript delimiter) and the bracket is a link or span as usual. A
note's `^` shows nothing. `^^[`: the first `^` is a superscript's closer
(or opener), the second opens the note.

## How to check

- `cargo test --test conformance`: `pfm.inline_notes` (about 30 cases
  fail without it), `pfm.core`, `pfm.citations`;
  `cargo test --test roundtrip`.
- Fresh inputs: `printf 'a *b^[c* d] e*\n' | PANDOC="$PANDOC" scripts/parse-diff`.

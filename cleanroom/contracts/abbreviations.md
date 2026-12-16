# Contract: abbreviations

(History: the code this contract describes was deleted on 2026-12-16,
when pfm took commonmark_x's smart, which puts no no-break space after
an abbreviation.)

pfm's `smart`, as pandoc's markdown has it: the space after an
abbreviation (`Mr. Smith`, `p. 3`) is a no-break space, so that a line
is not broken there.

## What to write

`src/inline.rs`:

```rust
fn abbreviations(xs: &mut Vec<Inline>)
```

`xs` are a text's inlines as the inline parser made them (pfm with
smart). Change them in place, at every depth: the inlines inside
emphasis of each kind, quotations, links, images, spans, and the
paragraphs and plain blocks of an inline note.

- The abbreviations are `ABBREVIATIONS` (kept, in the same file: the 80
  of pandoc's command, being remade by another rewrite; use the constant).
- An escaped period (`\.`) reaches this function as U+FDD0 in a `Str`
  (`ESCAPED_DOT`; the parser turns it back into `.` afterwards). It is
  not a period: a word ending in it is no abbreviation.

## What the callers rely on

- `parse_inlines` calls it once per text, on the top-level inlines, in pfm
  with smart. Every text goes through it, so a text with no abbreviation
  must cost little and come out unchanged (no moves, no copies); linear in
  the number of inlines even when every word is an abbreviation
  (`tests/pathological.rs`: "abbreviations"). No panic.

## The behaviour

MANUAL: "Extension: smart" (and the `--abbreviations` option: pandoc's
command reads its default list). The spec `tests/data/pandoc/smart.md`
(its section on abbreviations) states it. Observed
(`printf '...\n' | "$PANDOC" -f markdown -t native`):

```
Mr. Smith          [ Str "Mr.\160Smith" ]
see p. 3           [ Str "see" , Space , Str "p.\160\&3" ]
e.g. x             [ Str "e.g.\160x" ]
Dr. *x*            [ Str "Dr.\160" , Emph [ Str "x" ] ]
Mr. `c`            [ Str "Mr.\160" , Code ( "" , [] , [] ) "c" ]
Mr. [@k]           [ Str "Mr." , Space , Cite ... ]          (not before a citation)
Mr. @k             [ Str "Mr." , Space , Cite ... ]
Mr. [^1]⏎⏎[^1]: n  [ Str "Mr." , Space , Note ... ]          (not before a note)
Mr.⏎Smith          [ Str "Mr." , SoftBreak , Str "Smith" ]   (only a Space)
xMr. Smith         [ Str "xMr." , Space , Str "Smith" ]      (a whole word)
1Mr. x             [ Str "1Mr." , Space , Str "x" ]
(Mr. Smith         [ Str "(Mr.\160Smith" ]
Mr. Mr. Smith      [ Str "Mr.\160Mr.\160Smith" ]
No\. The           [ Str "No." , Space , Str "The" ]         (an escaped period)
MR. x              [ Str "MR." , Space , Str "x" ]           (as listed, case and all)
U.S.A. x           [ Str "U.S.A." , Space , Str "x" ]        (not in the list)
Ph.D. x            [ Str "Ph.D.\160x" ]
*Mr.* Smith        [ Emph [ Str "Mr." ] , Space , Str "Smith" ]
"Mr. x"            [ Quoted DoubleQuote [ Str "Mr.\160x" ] ]
```

So: where a `Str` ends with one of the abbreviations, as a whole word (the
character before it, if any, is not a letter, a digit or a period), and a
`Space` follows that is not followed by a citation or a note, the space
becomes U+00A0 at the end of that `Str`, and a `Str` right after the space
joins it (which may end in an abbreviation again). The no-break space
stays even when no `Str` follows (`Dr. *x*`).

Known differences, not test cases: pandoc gives the no-break space before
an inline note (`Mr. ^[n]`: `Str "Mr.\160"`, `Note`) but not before a
note reference (`Mr. [^1]`); in pfm both are a `Note` by the time this
runs, so both keep the space. And `Mr. \` then a line ending is
`Str "Mr.\160"`, `LineBreak` in pandoc, while pfm's inline parser drops a
space before a hard break first (CommonMark's reading).

## How to check

- `cargo test --test conformance`: `pfm.citations` (abbreviations in
  prefixes and suffixes: `p. 3`), `pfm.smart`, `pfm.abbreviations`,
  `pfm.example_lists`.
- `cargo test --release --test pathological -- --ignored --test-threads=1`.
- Fresh inputs: `printf '(e.g. *a*) No\\. b Mr. [@k] vs. c\n' | PANDOC="$PANDOC" scripts/parse-diff`.

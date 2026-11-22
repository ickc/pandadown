# Contract: title-block

pfm's `pandoc_title_block`: `%` lines at the very top of the document are
its title, authors and date.

## What to write

`src/title.rs`:

```rust
pub(crate) fn title_block(s: &str, ext: Extensions) -> Option<(Meta, usize)>
```

- `s` is the whole document (line endings `\n`, tabs expanded); `ext` its
  extensions, for reading the title's, authors' and date's inlines.
- If a title block begins the document: its metadata (`title`, `author`,
  `date`, each present only when given; see below) and the offset where
  the document's body begins. None if `s` does not begin with one.
- To read a text as inlines, `crate::inline::parse_inlines(text, &ctx)`
  with an `inline::Ctx` (its fields: the extensions, an empty reference
  map, a `footnote` function that finds none, no `rebase`, `line` 0, no
  examples, and an `inline::Expansion::new(text.len())`): the other uses
  of `Ctx` in the crate show how one is built. A title block cannot refer
  to the body's notes or references (it is read before the body); see
  "Limits".

## What the callers rely on

- `src/lib.rs` asks it first (pfm with pandoc_title_block), then
  `mmd_title_block` (kept), then reads a YAML block after where the title
  block ends; the body starts at the offset returned.
- No panic, linear in the block's size, for any text.

## The behaviour

MANUAL: "Extension: pandoc_title_block" (Metadata blocks). The spec
`tests/data/pandoc/pandoc_title_block.md` states it. Observed
(`printf '...' | "$PANDOC" -f markdown -s -t native`, the metadata; `%`
written `%%` for `printf`):

```
% Title⏎  goes on⏎% A. One; B. Two⏎  C. Three⏎% 2026⏎⏎body⏎
  author: [ [Str "A.",Space,Str "One"], [Str "B.",Space,Str "Two"], [Str "C.",Space,Str "Three"] ]
  date:   [ Str "2026" ]
  title:  [ Str "Title" , SoftBreak , Str "goes" , Space , Str "on" ]       body: Para "body"
%⏎% Author⏎⏎x⏎          author: [ [Str "Author"] ]                            (no title)
% T⏎% A;⏎% D⏎% E⏎       author: [ [Str "A"], [] ]; date: D; title: T         body: Para "% E"
% *T* \⏎                title: [ Emph [ Str "T" ] , Space , Str "\\" ]
 % T⏎                   no title block (body: Para "% T")
% T⏎body right after⏎   title: T; body: Para "body right after"
% T⏎% A;B⏎⏎            author: [ [Str "A"], [Str "B"] ]; title: T
%   ⏎%  ; ⏎% d⏎        author: [ [], [] ]; date: d                          (no title)
% T⏎% A⏎  B⏎% D⏎        author: [ [Str "A"], [Str "B"] ]; date: D; title: T
% T⏎%⏎%⏎⏎x⏎             author: [ [] ]; title: T
```

So: up to three lines that begin with `%`, at the very start; a line that
begins with a space (and is not blank) goes on the `%` line before it.
The first is the title, the second the authors, the third the date; each
is read as inlines, without spaces at its ends. Authors are separated by
`;` or by line endings (a continuation line is the next author); an
author may be empty. A `%` line with nothing on it gives no title and no
date, but an author line that is empty gives one empty author. A fourth
`%` line is body text. The body begins after the title block and any
blank lines after it.

A YAML metadata block after the title block wins where both give a
value (the case of `pfm.pandoc_title_block` about it is listed in
`tests/known_failures.txt`: today `src/lib.rs` keeps the title block's;
that merge is outside this site, a one-line change there for the
integrator). The case "More title blocks" with `% A;` is listed too: an
author line ending in `;` gives an empty last author.

## Limits

A note reference in the title (`% T [^1]`, with `[^1]` defined in the
body) is a note in pandoc's metadata; pfm cannot resolve it from here (the
title block is read before the body): it stays text. Not a test case.

## How to check

- `cargo test --test conformance`: `pfm.pandoc_title_block`.
- Fresh inputs, metadata included: `printf '%% T\n%% A; B\n  C\n%% D\n' | PANDOC="$PANDOC" scripts/parse-diff -s`.

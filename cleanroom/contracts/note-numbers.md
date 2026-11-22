# Contract: note-numbers

pfm's note numbers: every citation's `note_num` (`citationNoteNum` in
pandoc's JSON), which citation styles that put citations in notes need.
The citations themselves are made by the inline parser and `cite.rs`
(`citations.md`) with `note_num` 0; this site numbers them afterwards.

## What to write

`src/cite.rs`:

```rust
#[derive(Default, Clone)]
pub(crate) struct NoteNumbers { /* yours */ }

impl NoteNumbers {
    pub(crate) fn meta(&mut self, meta: &mut panir::Meta)
    pub(crate) fn blocks(&mut self, bs: &mut [Block])
}
```

## What the callers rely on

- `src/lib.rs` makes one `NoteNumbers` per document (`Default`), calls
  `meta` once on the document's metadata, then `blocks` on each top-level
  block of the body in turn, in document order, as each is converted (the
  reader streams: it never holds the whole body). The state carried from
  one call to the next is the count so far; `Clone` is used to number a
  second conversion of the same document from the same start.
- Only with the `citations` extension (pfm's default).
- Each `Note` met at the top level is already converted: its blocks are
  inside it, where the note's reference was (pandoc's AST has no
  references and definitions, only the note at its reference).
- A bare reference to an example label defined *later* in the document
  (example_lists: `@ex` before `(@ex)`) comes as a `Cite` with one
  citation whose `hash` is `-n`, `n` the example's number. It counts as a
  citation; then it is replaced by `Str` of `n` (decimal), which joins any
  `Str` right before or after it into one `Str`.
- No panic; linear in the size of the blocks, however deep they nest.

## The behaviour

MANUAL: "Citation syntax" (it does not state the numbering; pandoc's
output is the statement). The spec `tests/data/pandoc/citations.md`
("Note numbers" and the sections after it) and
`tests/data/pandoc/inline_notes.md` show it. With the compact view of
`citations.md` (`cites.py`: `mode:id[prefix|suffix]#note_num`), on
`printf '...' | "$PANDOC" -f markdown -t json | python3 cites.py`
(it prints in document order, so a note's citations show where the note
is):

```
@a ^[n @b [@c]] @d[^1] @e⏎⏎[^1]: x @f
Cite{A:a[|]#1}
Cite{A:b[|]#2; N:c[|]#2}        (in the inline note, the note's number)
Cite{A:d[|]#3}
Cite{A:f[|]#4}                  (the note [^1], counted where it is referred to)
Cite{A:e[|]#5}

[@a, see @b] @c
Cite{N:a[|, see @b]#2}          (the bracket's citations take the count after their suffixes...)
Cite{A:b[|]#2}                  (...where a key counts)
Cite{A:c[|]#3}

@a [p. 3] @b⏎⏎@c [@d; @e] @f
Cite{A:a[|p. 3]#1}
Cite{A:b[|]#2}
Cite{A:c[|]#3; N:d[|]#3; N:e[|]#3}
Cite{A:f[|]#4}

[x @a](u) @b⏎⏎[y @c]{.s} @d⏎⏎<span>@e</span> @f⏎⏎[x @g][r] @h⏎⏎![i @i](p.png) @j⏎⏎[r]: u
#1 #1   #2 #3   #4 #5   #6 #7   #8 #9
                                (only an inline link's count is undone after it)

![cap @a](i.png)⏎⏎@b
Cite{A:a[|]#1}  Cite{A:a[|]#1}  (an image alone, a figure: the caption and the
Cite{A:b[|]#2}                   image's description share their numbers)

---⏎title: "@m ^[n]"⏎b: "@z"⏎---⏎⏎@a
Cite{A:z[|]#1}  Cite{A:m[|]#2}  Cite{A:a[|]#4}
                                (the metadata first, in the order of its keys
                                 as panir keeps them, sorted; its note is #3)

see @ex and @ex [p] @a⏎⏎(@ex) one
  [ Str "see" , Space , Str "1" , ... Cite ex [p] #2 ... Cite a #3 ]
                                (the bare forward reference counts, as #1)
```

Recorded as accepted differences (DESIGN.md, "Phase 3", 2026-10-16), not
to be matched: pandoc also counts a reference to an undefined note
(`[^x]` with no definition), and gives a note inside an inline note a
number of its own; pfm counts neither (the parser keeps no such note).

## How to check

- `cargo test --test conformance`: `pfm.citations` (about 45 cases fail
  without it), `pfm.example_lists`, `pfm.inline_notes`, `pfm.core`
  ("Note numbers and metadata"). The case `pfm.citations` "Note numbers
  after links, spans and images" is listed in `tests/known_failures.txt`:
  pandoc's reading there was found by the clean room's preparer; match it
  and take the case off the list.
- Fresh inputs: `printf '[@a] ^[@b] @c\n' | PANDOC="$PANDOC" scripts/parse-diff`
  (note numbers show in the native AST as `citationNoteNum`), or the
  compact view on both sides.

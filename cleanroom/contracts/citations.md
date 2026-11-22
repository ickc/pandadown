# Contract: citations

pfm's `citations`: what a citation key is, what may come before its `@`,
what brackets of citations hold, and the text a `Cite` keeps. The inline
parser (`src/inline.rs`, kept) finds where citations may be and calls
these; the note numbers are another site (`note-numbers.md`).

## What to write

`src/cite.rs` (the whole module but `NoteNumbers`):

```rust
pub(crate) fn key(s: &str, pos: usize) -> Option<(bool, String, usize)>
pub(crate) fn after_word(c: Option<char>) -> bool
pub(crate) fn bare(suppress: bool, key: String) -> Inline
pub(crate) fn items(xs: Vec<Inline>) -> Option<Vec<Citation>>
pub(crate) fn textual_suffix(xs: Vec<Inline>) -> Option<(Vec<Inline>, Vec<Citation>)>
pub(crate) fn text(source: &str) -> Vec<Inline>
```

`Inline`, `Citation` (`id`, `prefix`, `suffix`, `mode`, `note_num`,
`hash`) and `CitationMode` (`AuthorInText`, `SuppressAuthor`,
`NormalCitation`) are panir's, pandoc's AST.

- `key(s, pos)`: `s[pos]` is `@`, or `-` then `@`. If a key follows the
  `@`: whether the author is suppressed (the `-`), the key, and the end
  (just past the key, or past its closing brace).
- `after_word(c)`: `c` is the character just before the `@` (or the `-`),
  `None` at the start of the text. True if it keeps a citation from
  starting there.
- `bare(suppress, key)`: the `Cite` of a key without brackets: one
  citation, author-in-text (or author suppressed), empty prefix and
  suffix, `note_num` 0 (numbered later), `hash` 0, and its text.
- `items(xs)`: `xs` is what is between `[` and `]`, as the inline parser
  read it for citations: every key in it at the top level already a
  `bare` citation (a `Cite` whose text is `@key` or, suppressed,
  `@key` too), the rest ordinary inlines. If the brackets hold citations:
  the list, in order. Else None (the brackets are then read otherwise).
- `textual_suffix(xs)`: `xs` is what is between the brackets after an
  author-in-text key (`@a [p. 3]`), read as for `items`, when `items(xs)`
  gave None. The citation's suffix, and any citations that follow it after
  a `;`; None if the brackets cannot be its.
- `text(source)`: the `Cite`'s content, from its source text (for a
  bracketed citation the whole `[...]`; for `@a [p. 3]`, `@a [p. 3]`).

## What the callers rely on

- `key` and `after_word` are asked at every `@` of a text (and
  `markdown.rs`, the writer, asks `key` whether a label would read as a
  citation key): they must be cheap, linear in what they read.
- Prefix and suffix inlines are as the parser made them (emphasis, spaces,
  notes, smart's non-breaking spaces after abbreviations...): keep them,
  only split and trim them.
- No panic, any input.

## The behaviour

MANUAL: "Citation syntax" (Extension: citations). The spec
`tests/data/pandoc/citations.md` (with prose for each rule) is the main
statement of the behaviour; `tests/data/pandoc/example_lists.md` and
`inline_notes.md` have more.

A compact view helps: this script reads pandoc's JSON and prints each
citation as `mode:id[prefix|suffix]#note_num`, and the `Cite`'s text:

```python
# cites.py: pandoc's JSON on stdin; prints each citation, in document
# order (the metadata first), as mode:id[prefix|suffix]#note_num, and the
# Cite's own text.
import json, sys

def text(v):
    if isinstance(v, dict):
        t = v.get("t")
        if t == "Str":
            return v["c"]
        if t in ("Space", "SoftBreak", "LineBreak"):
            return " "
        if t == "Cite":
            return text(v["c"][1])
        return text(v.get("c", []))
    if isinstance(v, list):
        return "".join(text(x) for x in v)
    return ""

def walk(v):
    if isinstance(v, dict):
        if v.get("t") == "Cite":
            cs, content = v["c"]
            parts = [
                f'{c["citationMode"]["t"][0]}:{c["citationId"]}'
                f'[{text(c["citationPrefix"])}|{text(c["citationSuffix"])}]#{c["citationNoteNum"]}'
                for c in cs
            ]
            print("Cite{" + "; ".join(parts) + "} text=" + text(content))
        for x in v.values():
            walk(x)
    elif isinstance(v, list):
        for x in v:
            walk(x)

doc = json.load(sys.stdin)
walk(doc["meta"])
walk(doc["blocks"])
```

Keys (`printf '...' | "$PANDOC" -f markdown -t json | python3 cites.py`):

```
@doe @doe_99 @*x @-doe @{a b} @{a{b}c} @doe:p.33 @doe. @doe, @doe-x @doe-- @http://x.org/a @a.b.c. @{x}y
Cite{A:doe[|]#1} text=@doe
Cite{A:doe_99[|]#2} text=@doe_99
Cite{A:*x[|]#3} text=@*x
Cite{A:a{b}c[|]#4} text=@a{b}c
Cite{A:doe:p.33[|]#5} text=@doe:p.33
Cite{A:doe[|]#6} text=@doe
Cite{A:doe[|]#7} text=@doe
Cite{A:doe-x[|]#8} text=@doe-x
Cite{A:doe[|]#9} text=@doe
Cite{A:http://x.org/a[|]#10} text=@http://x.org/a
Cite{A:a.b.c[|]#11} text=@a.b.c
Cite{A:x[|]#12} text=@x
```

So: `@-doe` and `@{a b}` are no citations; punctuation inside a key
counts only when a key character follows it (`@doe.` is `doe`, `@doe--`
is `doe`); a key in braces may hold balanced braces and loses its outer
ones (`@{x}y` is the key `x`, then text); URLs go on.

Before the `@` (each input alone, `a C@k b`, counting citations):

```
C = .  é  ß  中  ²  ١          no citation (a letter or a digit of any script, or `.`)
C = ,  :  ;  !  ?  '  ~  =  #  +  &  %  $  ^  _  )  ]  }  >  <  |  `  and a no-break space
                              a citation
_@k  x-@k  /@k  *@k*  "@k"     a citation each (`x-@k` is `x-` then an author-in-text @k)
a@b.com  x@k  1@k  .@k         none
```

(`after_word` is asked of the character before the `@`, or before the
`-` of `-@`.)

Brackets:

```
[see @a, p. 3; also -@b ch. 2]   Cite{N:a[see|, p. 3]#1; S:b[also| ch. 2]#1} text=[see @a, p. 3; also -@b ch. 2]
[@a; @b]                         Cite{N:a[|]#2; N:b[|]#2} text=[@a; @b]
[pre @a suf; @b]                 Cite{N:a[pre| suf]#3; N:b[|]#3} text=[pre @a suf; @b]
[@a, p. 3 @b]                    Cite{N:a[|, p. 3 @b]#5} text=[@a, p. 3 @b]   (and @b, author-in-text, in its suffix)
[no key; @a]                     no citation in brackets (an author-in-text @a inside)
[@a;]                            no citation in brackets
[*@a* p]                         no citation in brackets
```

After an author-in-text key:

```
@a [p. 3]          Cite{A:a[|p. 3]#1} text=@a [p. 3]
@a [p. 3; @b]      Cite{A:a[|p. 3]#2; N:b[|]#2} text=@a [p. 3; @b]
@a [@b]            Cite{A:a[|]#3; N:b[|]#3} text=@a [@b]
@a⏎[x]             Cite{A:a[|x]#4} text=@a [x]
```

The fields (`-t json`):

```
$ printf -- '-@doe says [*see* @a,\np.  3]\n' | "$PANDOC" -f markdown -t json
  Cite: [doe, SuppressAuthor] content [Str "@doe"]
  Cite: [a, NormalCitation, prefix [Emph [Str "see"]], suffix [Str ",", SoftBreak, Str "p. 3"]]
        content [Str "[*see*", Space, Str "@a,", SoftBreak, Str "p.", Space, Str "3]"]
```

So a suppressed key's text is `@key`; a suffix keeps what follows the key
(here `,` and the line ending), its leading space, if any, as a `Space`;
the content is the source text as words: each run of spaces or tabs one
`Space`, a line ending a `SoftBreak`, everything else as written.

## How to check

- `cargo test --test conformance`: `pfm.citations` (about 90 cases fail
  without it), `pfm.example_lists`, `pfm.inline_notes`, `pfm.core`; and
  `cargo test --test roundtrip`.
- `tests/pathological.rs`: "citation openers", "keys before brackets",
  "citations in brackets", "keys and semicolons", "citations before
  nested brackets", "nested brackets with a key".
- Fresh inputs: `printf '[a @b; -@c d]\n' | PANDOC="$PANDOC" scripts/parse-diff`,
  and the compact view above on both sides
  (`target/release/pandadown -f pfm -t json | python3 cites.py`).

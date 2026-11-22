# The clean room

(The brief the implementer was given on 2026-11-22, as it was, but for two
edits made for publication: a reason that was the owner's private matter,
and the local path of the pandoc binary.)

This folder is pandadown (a pandoc-compatible markdown reader, with HTML
and markdown writers, in safe Rust; read `README.md`, `ARCHITECTURE.md`
and `DESIGN.md`) with 27 pieces taken out. Each piece is a function, or a
few, whose body is now `todo!("clean room: NAME")`. Your work is to write
them again, from pandoc's behaviour alone.

## Why

pandadown's owner must own every line of it. In the project's first days, the code of
these 27 pieces was written while pandoc's source code (GPL) was open.
Whether any of it was a port cannot be told without comparing it with
pandoc's source, which is not to be done. So it is written again by
someone who has seen neither pandoc's source nor that code: you. This
folder holds no history and none of the removed code; it holds a
contract for each piece, and tests whose expected outputs are pandoc's.

## The rules

1. Never open pandoc's source code, or the source of any GPL-licensed
   relative of it (texmath, skylighting, citeproc...), on this machine
   (any checkout, any cache) or on the web; nor documentation generated
   from their source (Haddock pages and the like). Pandoc's user manual
   is allowed (below), and so is running pandoc.
2. Never open the pandadown repository, its history, its pull requests,
   GitHub, or any other copy of this project, on this machine or on the
   web. Work only in this folder.
3. What you may use: this folder; the pandoc binary below, as an oracle
   (run it on any input you invent); pandoc's manual; public material
   that is not GPL source (the CommonMark spec, the HTML standard,
   LaTeX's and MathJax's documentation, Unicode's data); your own
   knowledge of Rust.
4. If anything in this folder looks like it came from the removed code or
   from pandoc's source, do not use it: say so in your report.
5. Write each piece from its contract and from experiments on pandoc.
   Keep notes of the experiments that decided each rule: they are part
   of what you hand back.

## The oracle and the manual

```sh
export PANDOC=/path/to/pandoc-3.14/bin/pandoc   # pixi's, in .pixi/envs/default/bin
"$PANDOC" --version          # pandoc 3.14
# the manual, as text (its sections are named in the contracts):
"$PANDOC" -f man -t plain "$(dirname "$PANDOC")/../share/man/man1/pandoc.1" > MANUAL.txt
# the scripts call `pandoc` and `python` from PATH; this puts the oracle's first:
export PATH="$(dirname "$PANDOC"):$PATH"
```

(Don't use another `pandoc` you may find on PATH: it is older.)

## Building and checking

```sh
cargo check --all-targets          # compiles now, the stubs included
cargo test                         # fails now: every stub reached panics
cargo test --test conformance      # pandoc's AST and HTML for every case in tests/expected/
PANDADOWN_SHOW=pfm.citations cargo test --test conformance   # show a suite's failing cases
cargo test --release --test pathological -- --ignored --test-threads=1   # linear time
cargo build --release              # for the scripts below
printf 'input\n' | PANDOC="$PANDOC" scripts/parse-diff        # pandoc's pfm reading against pandadown's
python scripts/difftest.py --formats pfm -n 2000               # random documents against pandoc
python scripts/check_writer.py                                 # the pfm writer reads back
python scripts/check_html.py --real DIR                        # the HTML writer against pandoc's
scripts/ci-local test lint                                     # tests, fmt and clippy, as CI
```

`cleanroom/contracts/README.md` explains the contracts' conventions;
`tests/expected/README.md` and `scripts/gen_expected.py` how the expected
outputs are made (do not regenerate them: they are pandoc 3.14's).
`tests/known_failures.txt` lists cases allowed to fail; some are marked
"todo (clean room, NAME)": pandoc's reading, which the removed code did
not give and yours should. When one passes, take it off the list (the
test fails if a listed case passes).

Most stubs are on every path of pfm (every pfm document goes through the
title block, native divs, implicit figures, note numbers, abbreviations),
so until those are written, nearly every pfm test panics. While you work
on one piece, you may give the others a temporary body that does nothing
(the feature off: `None`, `false`, the input unchanged), so that the
tests show only your piece's failures; none may stay in what you hand
back.

## The sites, in the order suggested

Each has a contract, `cleanroom/contracts/NAME.md`. The order goes from
what every document reaches and what is small, to what is large or woven
into the inline parser.

| | site | where | what |
|---|---|---|---|
| 1 | tab-expansion | `src/lib.rs` | tabs to spaces before parsing |
| 2 | inline-text | `src/html.rs` | the plain text of inlines (alt attributes) |
| 3 | language-class | `src/convert.rs` | a fenced code block's language as its class |
| 4 | percent-encoding | `src/scan.rs` | link destinations percent-encoded |
| 5 | span-wrapping | `src/inline.rs` | span classes that are small caps or underline |
| 6 | compact-lists | `src/convert.rs` | lists tight or loose as a whole |
| 7 | task-boxes | `src/convert.rs` | `[ ]` and `[x]` boxes |
| 8 | compact-tables | `src/convert.rs` | grid table cells made tight |
| 9 | grid-widths | `src/grid.rs` | grid table column widths |
| 10 | pandoc-identifiers | `src/convert.rs` | a heading's automatic identifier |
| 11 | unique-identifiers | `src/convert.rs` | identifiers made unique |
| 12 | math-environments | `src/html.rs` | raw TeX that MathJax shows as math |
| 13 | table-layout | `src/html.rs` | table rows laid on columns in HTML |
| 14 | line-blocks | `src/convert.rs` | `| ` lines |
| 15 | meta-strings | `src/yaml.rs` | metadata strings as blocks or inlines |
| 16 | implicit-figures | `src/convert.rs` | an image alone is a figure |
| 17 | native-divs | `src/convert.rs` | `<div>` and `</div>` HTML blocks fold into a div |
| 18 | example-markers | `src/block.rs` | `(@label)` list markers and labels |
| 19 | title-block | `src/title.rs` | `%` lines: title, authors, date |
| 20 | abbreviations | `src/inline.rs` | a no-break space after `Mr.` |
| 21 | pfm-attributes | `src/attrs.rs` | one attribute in `{...}` |
| 22 | pipe-tables | `src/block.rs`, `src/convert.rs` | pipe table cells and widths |
| 23 | backslash-math | `src/tex_math.rs` | `\(...\)`, `\[...\]` and math's text |
| 24 | inline-notes | `src/inline.rs` | `^[note]` |
| 25 | citations | `src/cite.rs` | `@key`, `[@key, p. 3]` |
| 26 | note-numbers | `src/cite.rs` | citations' note numbers |
| 27 | raw-tex | `src/tex.rs` | raw TeX commands, environments and blocks |

Where a stub's file has a comment `// clean room: ... the allowance goes
with it` over an `#[allow(...)]`, remove that allowance when your code
uses what it was for.

## What to hand back

- The changed files (or a patch against this folder as you received it:
  keep a pristine copy to diff against).
- For each site, a short note: the rules you established and, for each,
  the experiments on pandoc that decided it (the inputs and pandoc's
  outputs, or the command that runs them); the public lists you used, if
  any (math environments); what you could not match and why.
- The results: `cargo test` (all passing, or each remaining failure
  explained), the pathological tests, `cargo clippy --all-targets -- -D
  warnings`, and a run of `scripts/difftest.py --formats pfm` with its
  differences explained.
- A statement that you kept to the rules above, and anything that made
  you doubt it (rule 4).

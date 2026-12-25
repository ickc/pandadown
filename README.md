# pandadown

pandoc's CommonMark readers (`commonmark`, `commonmark_x`, `gfm`, with any
of their extensions) and pandoc's HTML writer, in safe Rust; and
`pfm` 1.0: pandoc's `commonmark_x` plus the extensions of pandoc's
own markdown that commonmark_x lacks (citations, raw TeX, grid tables...),
frozen on 2026-12-19 ([SPEC.md](SPEC.md), the way in; what is promised:
[DESIGN.md, "pfm 1.0: what is promised"](DESIGN.md#pfm-10-what-is-promised-kolen-2026-12-19);
[CHANGELOG.md](CHANGELOG.md)). The output is
pandoc's own AST ([panir](https://github.com/ickc/panir)'s types, which
encode as pandoc's JSON), the same AST pandoc gives, checked case by case
against pandoc 3.15.

(Named panmark until 2026-11-22.)

pandadown is a Rust library and a command, at version 0.x: its API and
the command's options may change in any new minor version, without a deprecation
period. A release is the crate `pandadown` on crates.io, and on GitHub the
command and `pandadown.wasm` ([RELEASING.md](RELEASING.md)); what is not
released yet is taken from this repository (Cargo's `git` dependency). It reads
markdown and writes HTML, pandoc's JSON and markdown; it is not a
replacement for pandoc, whose other readers and writers, filters and
citation processing it leaves to pandoc (pandoc can use it as its reader:
below).

```rust
use pandadown::{Extensions, Options, WriteOptions};

let doc = pandadown::parse("Hello *world*", Extensions::COMMONMARK);
assert_eq!(pandadown::to_html(&doc), "<p>Hello <em>world</em></p>\n");

let doc = pandadown::parse_format("# Hi {#top}\n\n- [x] done", "commonmark_x").unwrap();
let json = pandadown::panir::to_string(&doc); // what `pandoc -f commonmark_x -t json` gives

// big documents: straight to HTML, one top-level block at a time
let html = pandadown::markdown_to_html("...", &Options::new(Extensions::GFM));

// the same HTML in pieces, each top-level block's with the lines it came
// from (a source map of the top level, for editors)
for b in pandadown::markdown_to_html_blocks("# Hi\n\ntext\n", &Options::new(Extensions::GFM)) {
    println!("{:?}: {}", b.lines, b.html); // Some((1, 1)): <h1 id="hi">Hi</h1>, ...
}

// where each piece of syntax is in the input, to style the source as the
// reader reads it: elements (a heading, emphasis, a link's destination...)
// and markers (`#`, `*`, a link's brackets...), as byte ranges
for s in pandadown::source_spans("# Hi *you*\n", &Options::new(Extensions::GFM)) {
    println!("{:?} {}", s.range, s.kind.name()); // 0..10 heading, 0..1 heading_marker, 5..10 emphasis, ...
}

// a table as cells that keep their source text (pfm's pipe and grid
// tables), changed and written back as an aligned grid table
let input = "| a | b |\n|---|---|\n| 1 | 2 |\n";
let opts = Options::new(Extensions::from_format("pfm").unwrap());
let t = pandadown::table::table_at(input, 0, &opts).unwrap();
let t = t.merge(1, 0, 1, 2).unwrap().set_text(1, 0, "*one*").unwrap();
let grid = t.to_grid(); // replaces input[t.range.clone()]

// and back to markdown: reading it again gives the same AST
let md = pandadown::to_markdown(&doc, Extensions::COMMONMARK_X);
// filled at 72 columns, as pandoc's --wrap=auto (soft breaks and spaces
// take each other's place)
let md = pandadown::to_markdown_with(&doc, Extensions::COMMONMARK_X, &WriteOptions::default());
```

The command line:

```sh
pandadown [-f FORMAT|taskpaper|json] [-t html|json|spans|taskpaper|FORMAT] [-o FILE] [--tab-stop N | --preserve-tabs] [--columns N] [--wrap auto|none|preserve] [--source LINE:PATH]... [FILE...]
pandadown -f commonmark_x+implicit_figures -t json README.md
pandadown -f gfm -t spans README.md                    # the source spans, a span a line
pandadown -f taskpaper todo.taskpaper                  # TaskPaper to HTML (or -t json, -t pfm, -t spans)
pandadown -f gfm -t taskpaper notes.md                 # markdown to a TaskPaper outline
pandoc -t json doc.docx | pandadown -f json -t pfm   # pandoc's JSON to pandadown's writers
```

Text on standard input that is several files already joined is named with
`--source=LINE:PATH`, once a file: the file at PATH begins at line LINE.
rebase_relative_paths and pfm's metadata block at the top of each file then
work as when the command opens the files.

In JavaScript (Node, Deno, Bun, browsers; no dependencies), the command
built for `wasm32-wasip1` (1.2 MB optimized for size, 0.5 MB compressed) with `js/pandadown.mjs`:

```js
import { load } from "./js/pandadown.mjs";
const pandadown = await load(await (await fetch("pandadown.wasm")).arrayBuffer());
pandadown.convert("Hello *world*", { from: "gfm", to: "html" }); // or "json", "commonmark_x"
```

As pandoc's reader (`pandoc/pandadown.lua`, pandoc 3): pandoc reads with
pandadown, then does everything else (filters, `--citeproc`, its writers).
pfm's extensions are switched on and off as for any format:

```sh
PANDADOWN=path/to/pandadown pandoc -f pandoc/pandadown.lua+mark-smart --citeproc -o out.docx in.md
```

The HTML is what `pandoc -t html5 --math-method=mathjax
--syntax-highlighting=none --wrap=preserve` writes, without `--standalone`.

## Status

- **CommonMark**: all 652 spec examples and commonmark-hs's 37 regression
  tests give pandoc's AST exactly.
- **Extensions**: all 30 of pandoc's for these formats, except sourcepos
  (not supported, on purpose: DESIGN.md). Instead, a source map of its
  own: the lines of each top-level block (`markdown_to_html_blocks`), and
  where each piece of syntax is in the text (`source_spans`: elements and
  markers, true to the AST, compared with pandoc's sourcepos). For an
  editor's tables, `pandadown::table`: a pipe or grid table read as cells
  that keep their source text, written back as an aligned grid table (or
  a pipe table), with operations on rows, columns and merged cells.
- **Test cases**: 2566 of 2568 give pandoc's AST, and the HTML writer
  matches all 2568. The other 2 are a quirk of pandoc's reader and a case
  that uses sourcepos.
- **Where pandoc and CommonMark's spec disagree, the spec wins**:
  deliberate deviations, each rare in real text (an inline tag after a
  list item's paragraph, `[a](b )`, a zero-width joiner beside a `*`...),
  listed in `DEVIATIONS.md` with pfm's, each with an example that a test
  holds, and checked against commonmark.js, the reference implementation.
- **Real documents**: pandoc's MANUAL, changelog and docs give pandoc's AST
  and byte-identical HTML.
- **Safety and speed**:
  - `#![forbid(unsafe_code)]`;
  - linear time on pathological inputs;
  - no stack overflow on any nesting;
  - no output out of proportion to the input (what references and
    YAML's aliases copy is bounded);
  - about 30× faster than pandoc (50 MB/s), with about a tenth of its
    memory (`markdown_to_html`, `markdown_to_json`).
- **pfm 1.2** ([SPEC.md](SPEC.md); DESIGN.md, "Which reading wins: pfm on commonmark_x's base"):
  commonmark_x as pandoc reads it (its dialect, its AST, its `attributes`,
  alerts and emoji), plus pandoc's markdown's extensions that commonmark_x
  lacks, each specified as a commonmark extension, with markdown's
  defaults for them and pandoc's heading identifiers; all 74 of
  markdown's extension names are accepted, all read but 6 out of scope
  (simple and multiline tables among them), and markdown's four dialect
  extensions switch its block rules back
  (`pfm+blank_before_header+blank_before_blockquote-lists_without_preceding_blankline+all_symbols_escapable`).
  Two readings of a backslash are markdown's: `\ ` is a no-break space
  (pfm's own escaped_spaces) and a backslash at a paragraph's end a line
  break (escaped_line_breaks). Tables' widths come from a
  `widths` attribute, not from how a table is drawn (pfm's own
  table_width_attributes), and grid tables and captions hold all of
  pandoc's table AST: bodies, attributes on every part, row and cell, a
  cell's own alignment, short captions and captions of several blocks
  (pfm's own grid_tables_x, table_captions_x and smart_x; a worked
  example of all of it: [`docs/examples/fancy-table.md`](docs/examples/fancy-table.md)). The pfm writer
  (`-t pfm`) writes text that pfm reads back the same (the promise of
  pfm 1.0), and pandoc's
  markdown too with pfm's own extensions off, up to commonmark_x's AST
  conventions (DESIGN.md, "The AST conventions"; STATUS.md). pfm's own table_syntax (off by
  default; for a formatter) records each table's syntax as an attribute,
  `table-syntax=pipe` or `grid`, and the writer then keeps a grid table a
  grid table (DESIGN.md, "The source's table syntax"). Its companion
  source_syntax (off too) records what else the AST has no place for: the
  labels of notes, reference links and examples, where a note was defined,
  and an identifier typed; the writer then keeps them (DESIGN.md, "The
  source's labels"). `remove_source_marks` takes both off a document.
- **TaskPaper** (`pandadown::taskpaper`, `-f taskpaper`, `-t taskpaper`;
  [`docs/taskpaper.md`](docs/taskpaper.md)): the dialect of Kolen's Zed
  extension, as a model with spans for an editor, a reader to pandoc's
  AST and a writer back that round-trips, TaskPaper 3's queries (item
  paths, with dates), and the edits TaskPaper users expect (mark done,
  archive, sort by `@due`, format); to Markdown and back without loss
  (`-f taskpaper -t pfm`).
- **Markdown writer** (`to_markdown`, `-t commonmark_x`): every test input
  reads back to the same AST. The command fills paragraphs as pandoc
  does (`--wrap auto|none|preserve`, `--columns`; pandoc's defaults). On pandoc's own docs the text is a fixed
  point, and pandoc reads it back the same.

See [ARCHITECTURE.md](ARCHITECTURE.md) for how it works (the pipeline,
the modules, diagrams), [DESIGN.md](DESIGN.md) for the reasons and
[STATUS.md](STATUS.md) for what comes next.

## Install

A release's archives on GitHub hold the command
(`pandadown-VERSION-PLATFORM.tar.gz`, checksums in `SHA256SUMS`):

| platform | runs on |
|---|---|
| `linux-64`, `linux-aarch64` | Linux with glibc 2.28 or later: RHEL 8 (and AlmaLinux, Rocky), Debian 10, Ubuntu 20.04, or later |
| `linux-64-musl`, `linux-aarch64-musl` | any Linux, Alpine and older systems included: one static file that needs no library |
| `osx-64`, `osx-arm64` | macOS, Intel and Apple silicon |
| `win-64`, `win-arm64` | Windows, x86_64 and ARM |

The Windows command is one file and needs nothing installed: the C runtime
is linked into it.

On Linux take the first; the static one is for Alpine, for a system older
than those, or for a container with no libc. Both write the same output. The
static one carries the mimalloc allocator, musl's own being slow; built from
the source for a musl system, ask for it with
`cargo install pandadown --features mimalloc`.

## Building and testing

Rust 1.97 or later; nothing else for the library, the command and
`cargo test`:

```sh
cargo build --release          # target/release/pandadown
cargo test
```

The scripts that compare with pandoc, and the expected outputs, use
pandoc 3.15 through [pixi](https://pixi.sh) (`pixi.toml`). pandoc's own
tests are GPL-licensed and are not in this repository: `pixi run
fetch-pandoc-tests` fetches them into `target/` and makes their expected
outputs; without them (offline, or without pixi) `cargo test` says that it
skipped them.

## Development

```sh
cargo test                                                # conformance, robustness, unit
cargo test --release --test pathological -- --ignored --test-threads=1  # linear time
cargo run --release --example pathological                # timings
cargo run --release --example superlinear [SEED [TRIES]]  # a random search for superlinear inputs
cargo run --release --manifest-path bench/Cargo.toml      # against pulldown-cmark, comrak, markdown-rs, markdown-it
pixi run gen-expected                                     # regenerate tests/expected (pandoc 3.15)
pixi run gen-expected --fill                              # pandoc's HTML into pfm's specs; dialect check
pixi run fetch-pandoc-tests                               # pandoc's own tests, into target/ (GPL: never committed)
pixi run python scripts/gen_tex_commands.py               # src/tex_commands.rs (raw_tex): public candidates asked of pandoc
pixi run python scripts/gen_html_attrs.py                 # likewise src/html_attrs_table.rs
pixi run test-lua                                         # pandoc/pandadown.lua through pandoc (cargo build --release first)
pixi run python scripts/difftest.py -n 4000 --real DIR    # differential test against pandoc
pixi run python scripts/difftest.py -n 0 --formats pfm --real DIR  # pfm against pandoc's markdown
pixi run python scripts/difftest.py --formats pfm --against commonmark_x  # pfm against pandoc's commonmark_x
pixi run python scripts/check_writer.py [--real DIR]      # the pfm writer, read back
pixi run python scripts/cmjs_check.py -n 20000            # against commonmark.js, the reference implementation (its header: npm install, once)
pixi run python scripts/check_sourcepos.py -n 20000       # the source map's lines against pandoc's sourcepos
pixi run python scripts/check_spans.py -n 20000           # the source spans against pandoc's sourcepos
scripts/ci-local [test|pandoc|lint|msrv|wasm|linux...]   # CI's Linux jobs, run locally
scripts/parse-diff [-a pandoc:markdown] [-b pandadown:pfm] [-t native|html] FILE...  # two parsers' output, as a diff
PANDADOWN_SHOW=spec.commonmark_x/ast cargo test --test conformance  # show failures
```

`--real DIR` runs a script on a folder of your own documents, read in
place.

## How it was made, and from what

pandoc is the oracle: pandadown's expected outputs are pandoc 3.15's, and
its behaviour is read off pandoc's output, not off pandoc's code. In pfm's
first days (2026-10-01 to 10-17), though, pandoc's source code was read for
some constructs. The 27 places known to have been written that way were
written again in a clean room from pandoc's behaviour alone, and the lists
of names that had come from pandoc's source are now made by scripts from
public sources asked of pandoc. Other code of those days may have been
informed by the same reading without saying so. DESIGN.md tells the whole
of it, with its limits ("Prior art, and what was taken
from where", "The clean room of 2026-11", "The lists and the test data,
made clean"), and `cleanroom/` holds the contracts and notes. What comes
from permissively licensed projects (commonmark-hs and
commonmark-extensions, commonmark.js, pandoc-types, doclayout, gridtables
and others) is listed, with their notices, in `THIRD-PARTY-NOTICES.md`.

## Contributing

Thank you for your interest. Outside contributions (pull requests,
patches) cannot be accepted yet: a contributor agreement still has to be
written, and until it exists no code from others can come in. This will
be said here when it changes.

Bug reports and questions are welcome in the issue tracker. For a fault in
what pandadown reads or writes, the smallest text that shows it, the format
(`-f`, `-t`) and what pandoc gives for it help most.

## Security

See [SECURITY.md](SECURITY.md) for how to report a vulnerability.

## Licence

Copyright (C) 2026 Kolen Cheung

This program is free software: you can redistribute it and/or modify it
under the terms of the GNU General Public License as published by the
Free Software Foundation; either version 2 of the License, or (at your
option) any later version.

This program is distributed in the hope that it will be useful, but WITHOUT
ANY WARRANTY; without even the implied warranty of MERCHANTABILITY or
FITNESS FOR A PARTICULAR PURPOSE. See the GNU General Public License for
more details.

The licence is in [LICENSE.md](LICENSE.md) (the Free Software Foundation's
own Markdown text, from <https://www.gnu.org/licenses/gpl-2.0.md>). It is
the same licence as pandoc's. Parts
come from others' BSD and MIT projects, whose notices are in
`THIRD-PARTY-NOTICES.md` and go with every copy; those of the Rust crates
it links are in `RUST-NOTICES.txt`, and go with every binary. Test data under `tests/`
has its own licences (DESIGN.md).

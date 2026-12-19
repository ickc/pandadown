# The clean room's contracts

One file per site: what to write, what its callers rely on, how pandoc
behaves there, and how to check. They state what the code must do, not
how: no contract describes an algorithm or the code that was there
before. Read `ROOM.md` (at the top of the room) first: the rules and the
commands it sets up are assumed here.

## Conventions

- `$PANDOC` is pandoc 3.14, the oracle (`ROOM.md` gives its path). pfm is
  pandoc's `markdown` read on CommonMark's block structure; its oracle is
  `"$PANDOC" -f markdown-latex_macros`, and with an extension that pfm has
  off by default, `-f markdown+EXT-latex_macros` (pfm's own extensions,
  `table_width_attributes`, `grid_tables_x`, `table_captions_x`,
  `smart_x` and `escaped_spaces`, are not pandoc's: leave them out of the oracle's format).
- An example is a command and pandoc's output, shortened where marked
  `...` (and reflowed onto fewer lines). `printf` reads `\n` as a line ending; a `%` must be written `%%`.
- "MANUAL" is pandoc's manual: render it with
  `"$PANDOC" -f man -t plain "$(dirname "$PANDOC")/../share/man/man1/pandoc.1"`
  and look for the section named.
- `scripts/parse-diff` compares pandoc's reading of a file (or of standard
  input) with pandadown's: `printf 'x\n' | PANDOC="$PANDOC" scripts/parse-diff`
  (pfm against `markdown-latex_macros`; `-s` compares the metadata too;
  `-a pandoc:FORMAT -b pandadown:FORMAT` for others; `-t html` compares
  HTML). It needs `cargo build --release` first.
- Positions are byte offsets into the `&str` given (UTF-8); a returned
  end is the offset just past what was read, on a character boundary.
- Every function must accept any input without panicking (the fuzz
  targets and `tests/robustness.rs` feed it anything), and the reader must
  stay linear in the input's size (`tests/pathological.rs`, run as
  `cargo test --release --test pathological -- --ignored --test-threads=1`:
  each input at two sizes, 8 times apart, may take at most 24 times as
  long). Where a contract passes a `budget`, it is a count of bytes the
  caller allows the scans to read, shared with other scans of the same
  text: take what you read from it, found or not, and read nothing once
  it is spent.
- You may add private helpers, types and fields freely, in the file of
  the site or a new module; the stubs' signatures are the seams the rest
  of the code calls, so keep them unless a contract says otherwise.
- Each contract's "How to check" names the tests that a wrong body fails.
  `cargo test --test conformance` compares every case in
  `tests/expected/` with pandoc's AST and HTML; `PANDADOWN_SHOW=SUITE` (or
  `SUITE:N`, `.../ast`, `.../html`) prints the failing cases of a suite,
  e.g. `PANDADOWN_SHOW=pfm.citations cargo test --test conformance`.
  `tests/known_failures.txt` lists the cases allowed to fail; a listed
  case that passes fails the test too, so remove it then.

# Design

(pandadown was named panmark until 2026-11-22; the name is Kolen's. Nothing
but the name changed.)

pandadown reads markdown into pandoc's AST, and writes that AST as HTML, in
safe Rust. This file is the reasons and the decisions, by date; how the
code is organized and how data flows through it is
[ARCHITECTURE.md](ARCHITECTURE.md). The goal (Kolen, 2026-10-01): pandoc-compatible markdown → AST →
HTML. In order of priority: **safety** (no `unsafe`), **correctness**
(pandoc's AST), **performance** (linear time and modest memory first, raw
speed after), **understanding**.

Issue and pull request numbers (`#14`), "no. 14" in a commit's message,
and commit hashes here and in `cleanroom/` refer to the project's
development repository, which is kept privately; so are its history before
2026-11-22 and `cleanroom/SITES.md`. This repository's history begins at
the end of the clean room. "The private corpus" is about 1,100 real documents of Kolen's,
in pandoc's markdown, never committed and read in place by the scripts;
only counts from it are recorded ("A real-documents corpus" below).

## pfm 1.0: what is promised (Kolen, 2026-12-19)

pfm 1.0 is frozen as of 2026-12-19: its reading is the spec files read
in the order of [SPEC.md](SPEC.md), with the register of deviations
([DEVIATIONS.md](DEVIATIONS.md)); its writer's text is the pinned output
in `tests/data/writer/`. What it was before is in
[CHANGELOG.md](CHANGELOG.md).

**The round-trip promise.** For text that pfm reads, writing the AST and
reading the text back gives the same AST: f∘g∘f = f, where f reads and g
writes. Idempotency follows: g∘f∘g∘f = g∘f, so writing a second time
changes nothing. "The same" is up to the normalisations the round-trip
checks apply, and no others:

- adjacent `Str`s merged (a reader may leave a word in two pieces; the
  text is the same): the random documents of `tests/roundtrip.rs`;
- with wrapping (`--wrap=auto` or `none`), soft breaks and spaces as one
  (wrapping writes either for the other): `tests/roundtrip.rs`,
  `tests/writer_spec.rs`, `scripts/check_writer.py --wrap`.

The spec inputs and the private corpus are compared exactly otherwise.
**What is not promised** (Kolen, 2026-12-22): that pandoc's markdown reads
the written text as pfm does. pfm 1.0 and 1.1 promised it, up to the AST
conventions; it cost the text escapes, fences, spans and unused
definitions that nobody would type, and pfm is the reader of pfm. In its
place is a weaker rule, a tie-breaker: formatting should not change how
pandoc's markdown reads a document from how it read the source, where
that costs the text nothing. Between two equally good texts it decides;
it never makes a text worse. `scripts/check_writer.py` counts it, and no
count gates a change.

**An edit stays local.** In a text the writer has written, a change
inside one block changes, when the text is written again, that block's
lines only (`tests/writer_local.rs`): what a block looks like depends on
the block, and on its neighbours only where the reading does. The
exceptions: a table's columns are as wide as their texts (in the block);
notes are numbered in the order they are used, so a note added or taken
away moves the numbers after it; and what the edit makes the reader read
otherwise elsewhere (a tag or a TeX environment opened, a reference's
target gone).

There is no promise for ASTs that pfm does not produce (from pandoc's
JSON, a filter, another reader): the writer writes them as near as the
format allows, and "What the writer cannot write" is the closed list of
the known gaps, each pinned with what it reads back to. A formatter or
an editor that rewrites a file reads the text it wrote and compares the
ASTs, and refuses to write on a difference (pandablack does): that
check, not the writer, is the safety net.

**What gates a change** to the reader or the writer:

- the spec examples (`tests/data/pandoc/`, each pandoc 3.15's output or
  a named register entry; `gen_expected.py --check`);
- the pinned writer output (`tests/writer_spec.rs`);
- the private corpus (the counts in STATUS.md: `check_writer.py --real`,
  `difftest.py --real --classify`).

The random documents (`difftest.py`, the random round trip) are
advisory: a finding is fixed only when the fix is small and local, else
it goes on the closed list or becomes an issue. No sweeps to
convergence (Kolen, 2026-12-18 and 19).

**How pfm changes after 1.0:**

- a 1.0.x release fixes a bug, a reading or a writing against the spec,
  with a changelog entry;
- a change of reading or of the writer's style is a spec change: a
  changelog entry, and the pull request shows the pinned output's diff
  (`PANDADOWN_UPDATE_WRITER=1`, and the specs' expected outputs). No
  preview switch (Kolen, 2026-12-16).

At each pandoc release the oracle moves as before ("pandoc 3.14", "pandoc 3.15"): each
difference is read and decided, and a change taken is a spec change.
pfm's version is its own: the crate's version (0.x) is not tied to it.

## Scope (decided 2026-10-01)

**Dialect: pandoc's CommonMark readers.** pandoc has two markdown
families. `-f markdown` is pandoc's own dialect: no spec, and
list indentation, HTML blocks, emphasis and laziness all differ from
CommonMark. `-f commonmark`, `commonmark_x` and `gfm` are one reader
(commonmark-hs) with 30 switchable extensions. Kolen asked for "CommonMark
plus extensions"; this is it, and pandoc is the oracle. So:

1. **CommonMark** (`commonmark`): done. All 652 spec examples and commonmark-hs's 37
   regressions give pandoc's AST exactly.
2. **commonmark_x and gfm**: done. All of their extensions, and any
   `+ext`/`-ext` combination: alerts, attributes, autolink_bare_uris,
   bracketed_spans, definition_lists, emoji, fancy_lists, fenced_divs,
   footnotes, gfm_auto_identifiers (and ascii_identifiers),
   hard_line_breaks, implicit_figures, implicit_header_references,
   pipe_tables, raw_attribute, raw_html, smart, strikeout, subscript,
   superscript, task_lists, tex_math_dollars, tex_math_gfm, wikilinks (both),
   yaml_metadata_block. Also east_asian_line_breaks (doclayout's widths)
   and rebase_relative_paths (`Options::sources`; `join_files` joins files
   as the pandoc command does). **Not supported: pandoc's sourcepos** (see
   "Source positions" below).
3. **Syntax only pandoc markdown has** (grid tables,
   line blocks, example lists, citations, `^[inline notes]`...): parsed by
   CommonMark's rules, checked against `-f markdown` where the two agree.
   See "Phase 3: pfm" below. Not started.

**Which tests to target.** pandoc's own suite has little for these readers
(about 40 cases in `test/command/` read `commonmark`/`gfm`). The real tests
are commonmark-hs's, which pandoc's reader is built on:

| suite | from | cases | formats |
|---|---|---|---|
| spec | CommonMark spec 0.31.2 (`spec.txt`) | 652 | commonmark, commonmark_x, gfm |
| regression | commonmark-hs `test/regression.md` (commonmark 0.4) | 40 | commonmark, commonmark_x, gfm |
| ext | commonmark-extensions 0.3 `test/*.md` | 23 files | that extension, and commonmark_x |
| pandoc | pandoc 3.15 `test/command/*.md`, the cases that read commonmark or gfm | 43 | as written |

That makes 2571 cases. For each one, `scripts/gen_expected.py` stores
pandoc 3.15's AST (JSON) and HTML in `tests/expected/`, so `cargo test`
needs no pandoc. The expected outputs are pandoc's, never the test files'
own HTML. There is also differential testing against pandoc (below).

**The HTML target** is `pandoc -t html5 --math-method=mathjax
--syntax-highlighting=none --wrap=preserve`, without `--standalone`. Those
options pick the target that's simplest to meet:

- **MathJax**: the TeX is left as is.
- **No highlighting**: skylighting's tokenizers aren't reimplemented.
- **`--wrap=preserve`**: soft breaks stay line breaks, so the output isn't
  re-flowed at 72 columns.

Other math methods and highlighting are out of scope for now, and so is
wrapping HTML (the markdown writers wrap: "Wrapping" below).

**Markdown writer: done (2026-10-01).** `to_markdown(doc, ext)` (and
`pandadown -t commonmark_x` etc.). Round-trip idempotency was the goal, so the
writer is judged by `parse(write(parse(x))) == parse(x)`, not by matching
pandoc's commonmark writer byte for byte. See "The markdown writer" below.

## The AST: panir's types

The AST is [panir](https://github.com/ickc/panir)'s Rust crate. Its types
are generated from pandoc-types and encode as pandoc's JSON through serde.
Kolen chose this over pandadown-owned types, for two reasons:

- One source of truth: the AST cannot drift from pandoc's.
- JSON comes free, which is how every test compares against pandoc.

panir's Rust types box their struct variants (`Inline::Link(Box<Link>)`,
decided with Kolen 2026-10-01). That makes an `Inline` or `Block` 32 bytes,
not 152 and 360, and the JSON is the same.

## How it works

```
input ─ tabs to spaces (as the pandoc command: tab stop 4)
      ─ NFC, NUL → U+FFFD (as commonmark-hs)
      ─ YAML front matter split off (yaml_metadata_block; pfm: each file's)
      │
blocks: one pass over lines (src/block.rs)
      ─ a tree of blocks in an arena (Vec<Node>, indices; no Rc, no unsafe)
      ─ leaves keep their raw text; link references and footnotes collected
      │
convert (src/convert.rs): heading ids, heading references, then block by block:
      ─ inlines (src/inline.rs): one pass to a flat list of tokens, with the
        spec's delimiter and bracket stacks; then one pass with a stack to
        build the tree
      ─ pandoc's Builder rules (src/builder.rs): Str+Str melds, Space+SoftBreak
        → SoftBreak, Emph+Emph → one Emph, …, so the AST is pandoc's exactly
      │
pandoc's AST (panir::Pandoc)  ──  HTML writer (src/html.rs)
```

- **Blocks.** The CommonMark appendix's algorithm, as commonmark.js has it.
  Each line is matched against the open blocks, then new blocks start, and
  the rest of the line goes to the tip. Extension blocks follow commonmark-hs
  where it differs, because pandoc is commonmark-hs:
  - block start order (extensions before the defaults, pipe tables last);
  - a setext candidate made only of reference definitions leaves the
    paragraph open;
  - the blank line after an empty task item is swallowed;
  - pandoc's quirks in fenced divs, definition lists, tables and attributes.
- **Inlines.** commonmark-hs generalizes emphasis to a spec per delimiter
  character:
  - `*`, `_`;
  - `~`: strikeout (double) and subscript (single);
  - `^`: superscript;
  - `'` and `"`: smart quotes;
  - one fallback character for each that stays unmatched.

  Matches are recorded on the two delimiter tokens instead of splicing a
  tree (as commonmark.js does). A second pass builds the tree, so both
  passes are linear.
- **Attributes** (`{#id .class k=v}`) attach to the token just before them
  (a word, a symbol, an element). Anything that isn't a link, image, span or
  code gets wrapped in a `Span` with `wrapper="1"`, as commonmark-pandoc
  does; blocks likewise in a `Div`.
- **The pandoc command's input handling**:
  - Tabs: `--tab-stop 4`, or `--preserve-tabs` (`Options::tab_stop = 0`).
  - A final line ending: commonmark-hs sees an empty last line after it,
    which unclosed code and HTML blocks keep. The pandoc command gives
    its input one if it has none, and so does pandadown, in the library too
    (Kolen, 2026-11-12, issue #18): `parse(x)` is `parse(x + "\n")`, as
    in commonmark.js, whatever is left open at the end (`<!--` is
    `RawBlock "<!--\n\n"` either way), and metadata's closing `---` on
    the input's last line closes it. A metadata value is still read as
    it is (`parse_unterminated`).
  - Line endings: `\r\n` and a lone `\r` are made `\n` before anything
    reads the text, so the title blocks and YAML's see what the blocks do
    (deviation 5: the pandoc command drops every `\r`).

## The markdown writer

`to_markdown` writes CommonMark with the given extensions. Its contract:
read back with the same extensions, it gives the same AST.

- **Text is escaped only where it would mean something.** A block's text
  is first written **lean**: only what the text around it cannot show by
  being read back gets a backslash, by its context (`needs_escape`):
  what begins a block at a line's start (`#`, `-`, `+`, `*`, `>`, `:`, a
  line of `=`, a list's `1.` or `a)`, with what must follow it), a task's
  box first in an item, `{` where attributes could start, `&` before an
  entity, a `:` that opens an emoji's alias, quotes and the first of two
  hyphens or three dots with smart, `@` before a key, a backslash before
  punctuation (in pfm before a letter too, a TeX command, and before a
  space or at a block's end: escaped_spaces and escaped_line_breaks,
  Kolen, 2026-12-19). A backtick, `*`, `_`, `[`, `]`, `^`, `$`, `<`, `!`
  and `|` are as typed: one that pairs with nothing reads as itself. Then
  the text is **read back** where it stands: a heading's text after a
  `#`, a cell's in a table, a caption's after a table, the rest as a
  paragraph, with stand-ins for the definitions the document has (its
  headings' texts, its notes' numbers). If the inlines are the same, that
  is the text.
- **Where the lean text does not read back**, the same rules with every
  character that could mean something where it stands escaped (`*` and
  `_` not between spaces, `[` unless its `]` follows with plain text
  between, two `$`, `^` or `~` in a block...), and the emphasis
  strategies below; and last **generously**: every ASCII punctuation
  character except `, ; ? % /`, which always reads back as the same
  `Str`. Attempts are bounded: one lean, the eight emphasis strategies
  with needed escapes, then with generous ones those and each emphasis's
  delimiter on its own (at most 64), so a block that nothing writes
  exactly is read back at most 81 times; a note's body is written once
  for all the attempts of its block, and an inline note's text is read
  back on its own. The generous text is a safety net, not a part of the
  style. In the private corpus, formatting adds a backslash to 31 lines
  that had none there (984 under pfm 1.1), nearly all of them text that
  the source had indented or run on, so that the reader took a marker for
  text. Metadata strings are written generously.
- In pfm a line break at the end of a paragraph, a heading or a caption
  is written `\` there, with no line ending after it.
- **Emphasis**: which delimiters (`*` or `_`, and where to alternate) is
  decided per block. Up to eight strategies are tried, and the first whose
  text reads back to the same inlines wins. Strategy one, `*` everywhere, is
  usually what the source had. Then, when a block has at most six
  emphases, every choice of `*` or `_` for each (at most 64 more tries,
  so time stays linear).
- **The rest is the reader's rules, run in reverse**:
  - spaces at a block's edge as `&#32;`, and at an edge of emphasis,
    strikeout, a superscript, a subscript or a quotation, whose delimiters
    would not flank beside one; non-ASCII spaces as entities (they
    don't stop flanking), but a no-break space in pfm as `\ ` where the
    text's own character follows it on the line (below, "Backslashes
    kept from markdown");
  - raw HTML that would start an HTML block at a line start becomes
    `` `…`{=html} `` (not in a heading or a cell, where it starts none), or is indented, or gets a reference definition before
    it that nothing uses (and is indented, so that a comment's line, which
    may interrupt a paragraph, starts no HTML block);
  - after an HTML block, a blank line even in a tight item (an HTML block
    goes on to one); text after a list or quote gets a blank line only
    when the list ends in a paragraph it would run into;
  - in a tight item, a blank line too before what would otherwise go on
    the block before (a line block, a table or a definition list after a
    quote's or a list's paragraph, rows after rows, anything after a
    caption, an alert after a quote, raw TeX after raw TeX);
  - where an item of the list has a `Plain`, a blank line would make the
    list loose, so there is none that is not needed (one place decides:
    `blocks`): a block that interrupts a paragraph (an alert, a fenced div,
    a line of attributes) comes right after it; a table's caption right
    after the table, or its attributes on a line before it, where it would
    go on the block before or the next block on its caption; text right
    after a table's rows, each `|` in it escaped. A block quote that ends in
    a paragraph, alone or at a list's end, ends it with a `>` line, as far
    in as the quote. After a definition list a blank line is not seen before
    text or a pipe table, and is written. What is left has no such text (30
    below);
  - a loose list's only item, with one block, gets an unused reference
    definition after a blank line (else it would be tight);
  - a paragraph that is empty or starts with a line ending (what a
    reference definition and attributes leave) is written as one:
    `[_]: #` then `{.empty}`;
  - an item whose first block starts with spaces (raw HTML) has its
    marker alone on the first line;
  - two lists that would be read as one get different bullets, or a
    reference definition between them ("The writer's style");
  - `---` for thematic breaks, `___` where `---` would read otherwise
    ("The writer's style");
  - a task item swallows the blank line after it;
  - fancy lists' uppercase markers take two spaces;
  - an HTML block left open at the end keeps its empty last line.
- **Checked**:
  - all 2568 test inputs round-trip, and writing again gives the same
    text (`tests/roundtrip.rs`);
  - so do 2000 random documents, compared with adjacent `Str`s merged
    (pandoc's readers leave some apart; the text is the same).
    `PANDADOWN_RANDOM=1000000`: 3 fail (2026-11-13, after "The review";
    200 did), which CommonMark cannot write ("What the writer cannot
    write" below, 12 to 14). `PANDADOWN_RANDOM_DIR=dir` saves the failures;
  - so do pandoc's MANUAL, changelog and docs in all three formats. There
    the written text is a fixed point, and **pandoc itself** reads it back
    to the same AST.
- **Not representable**: some ASTs the reader can't produce (a `Str`
  holding a space, `Underline`, `LineBlock`) are written as near as the
  format allows; tables a pipe table can't show, in "Tables in the
  CommonMark flavours" below. All are in "What the writer cannot write"
  below, the closed list.
- **Pinned**: the text itself, byte for byte, in "The writer's spec"
  below.

### Wrapping (2026-10-17)

`to_markdown_with(doc, ext, &WriteOptions { wrap, columns })`, and the
command's `--wrap auto|none|preserve` and `--columns N`, as pandoc's, with
pandoc's defaults (`auto`, 72: the command's default). `to_markdown` is
`preserve`, the exact round trip. Kolen (2026-10-17): simple over
pandoc's exact line breaks, a formatter's, not costly.

- `preserve`: soft breaks are line endings (what the writer always did).
  `none` and `auto`: soft breaks are spaces, and a paragraph (`Para`,
  `Plain`, outside tables) is one line (`none`) or filled up to the
  columns less its indentation (`auto`: block quotes, items, definitions,
  notes; a note's first line 3 columns less, for `[^12]: `). Reading the
  text back gives the same AST but for spaces and soft breaks, which take
  each other's place, as with pandoc's own `--wrap`.
- Filling is greedy, at spaces only (the AST's, not a code span's or a
  raw inline's), and only before a word that could not start a block:
  a word (not a list marker, `1.`, `a)`, `iv.`, `(1)`, of any number of
  digits, as pandoc's markdown reads them), or text that only opens
  inlines (`*a`, `[a`, `` `a ``, `"a`, `\*`...); never after a word
  ending in `\` (a hard break). Words between those places stay on one
  line, which may then be longer than the columns (a long URL, math,
  an image with attributes; not broken, as in pandoc).
- The paragraph's text is read back as every block's is
  (`block_inlines`): filled, and only if that does not read back,
  unfilled. Headings, table cells, captions, terms and line blocks are
  not filled.
- Before writing, adjacent `Str`s are merged (as are soft breaks made
  spaces): the writer escapes by the text around a character, so text
  read back, which splits `Str`s otherwise, wrote differently, and
  writing the written text again was no fixed point (found by the random
  documents). This copies the AST: wrapped, the writer takes about 20%
  more time and 30% more memory than `preserve`, which copies nothing.
- A soft break that a space can't replace stays one: after raw TeX, a
  space would be the command's (`\foo` then a line ending); there the
  writer writes `` `\foo`{=tex} `` when a space follows, as pandoc does.
- Checked: every test input that round-trips, wrapped at 20 and 72
  columns, reads back the same and writes the same again
  (`tests/roundtrip.rs`); so do the random documents (`random_documents`,
  `random_pfm_documents`: 20,000 of each, none failing only wrapped);
  `scripts/check_writer.py --wrap auto` (also a fixed point every way).
- Known: a line ending between two wide characters (Chinese, Japanese)
  becomes a space when a paragraph is filled, as every soft break does;
  with east_asian_line_breaks the reader has dropped it already.

### The writer's style (2026-12-11)

The writer is a formatter's: what it writes should be what a careful
person would have typed, nothing lost that need not be, and nothing
changed the second time. So where the AST leaves a choice, this decides,
in order:

1. it reads back to the same AST;
2. what the source had, where the AST tells it (a grid table with
   table_syntax, a heading over lines, an autolink, `\ `);
3. what pandoc's `commonmark_x` writer and Prettier (the most used
   Markdown formatter) agree on;
4. the shorter; and between two as good, the one that pandoc's markdown
   reads as it read the source.

Never a character that is not needed: an escape, a fence or a definition
that nothing needs is a fault. In every flavour where the construct
exists:

| construct | written | why |
|---|---|---|
| metadata | plain YAML (`title: A sample`); double-quoted only where YAML would read the text as something else (an indicator first, `: ` or ` #` inside, spaces at an edge, a control, a number, `null`, a boolean, YAML 1.1's `yes`/`no`/`on`/`off`); keys in the AST's order | pandoc's. Since pandoc 3.15 (pandoc-types 1.24) a map keeps its fields in the order they were read, in pandoc and in panir's `Meta`, so the writer keeps a source's order (it wrote them sorted before) |
| heading identifiers | left out where the reader would make the same one from the text (`auto_identifiers` in pfm, `gfm_auto_identifiers` in the others); else written | pandoc's |
| emoji | a `:` escaped only where it opens `:alias:` with a known alias | escaping every colon (`output\: see`) was noise |
| thematic breaks | `---`; `___` first after a marker (`- ---` is a rule) and next to a line of text with no blank line (`---` under text underlines it, and before text could open a metadata block), and before a div's closing fence where metadata blocks are read (as good a text, and pandoc's markdown fails on a document with `---` there) | Prettier's |
| lists side by side | the bullet alternates `-` and `*`; where no marker keeps two lists apart (ordered lists of one delimiter, definition lists), a reference definition that nothing uses (`[_]: #`) | pandoc's own `<!-- -->` is a raw HTML block: an extra block in the AST |
| ordered lists | `1. first`, numbered from the list's start, its delimiter; pfm's lists of no style of their own `#.` (what reads back as that) | pandoc's and Prettier's, but for what the AST needs |
| tables | pipe tables aligned (each column as wide as its widest cell, a space each side); grid tables with the table model's widths: both drawn by `write_table`'s code, shared with the table model, so that the model and the writer leave each other's tables as they are; with pfm's table_syntax, a table read from a grid table stays a grid table ("The source's table syntax", below) | an editor's table editor and Format Document never rewrite each other's tables |
| divs | `::: note` for one class alone that is a word; braces otherwise; without attributes, `<div>` tags | pandoc's; `::: {}` is a div of class `{}` |
| attributes | in the order `#id .class key="value"`, values quoted, with a character as an entity only where the reader needs it; on a paragraph, a list or a table a line before it, on an inline right after it | as typed; pandoc's |
| code blocks | one class a word (`` ```python ``); more in braces, the language first (`` ```{.python .numberLines} `` is `` ```python {.numberLines} ``) | the language is where every editor looks for it |
| emphasis | `*x*`, `**x**`, `***x***`; `_` only where `*` does not read back | pandoc's, and it opens inside a word too |
| raw HTML and TeX | bare where it reads back as itself, else in a `{=html}` or `{=tex}` fence or code span | as typed nearly always |
| no-break spaces | `\ ` in pfm where text follows on the line; `&nbsp;` else | seen, and short |
| links | `<url>` where the text is the URL; a destination in `<>` and a title's quote escaped only where needed | pandoc's and Prettier's |
| definition lists | `: Definition`, later lines at column 2 | pandoc's; pfm and pandoc read it the same, a definition's later paragraphs, lists, code and quotes included (the test inputs; checked on probes) |
| line blocks | a line's leading no-break spaces as spaces (`\|   with indent`) | as typed: the reader makes them no-break spaces |
| unchanged | ATX headings, `- item`, fenced code with backticks, `\` breaks, notes at the end, inline links, one newline at the end | already a formatter's |

**Linear time.** Each rule is decided from the element alone, never by
writing and reading back more than the writer already did:

- identifiers: one pass over the headings in the order they are written,
  with the reader's own `UniqueIds` (a hash set of the identifiers taken,
  and per base the next suffix to try, which only moves forward: a
  thousand headings of the same text are a thousand steps) and the base
  made by the reader's own functions (`convert::auto_identifier_base`);
  then the pass again with the choice made, to check it. Where the base
  is not known from the AST alone (a note in the heading) the identifier
  is written; where a heading is not
  in the text's flow (in a note, a table, a caption), all are. In
  commonmark-hs's scheme (the others), only an identifier that is its
  base, that no other block has (the reader counts blocks' alone), and that no heading before made, is
  left out (so repeats keep theirs: `{#a-1}`). Text ending in `}` keeps
  its identifier (it could be read as attributes there);
- emoji: a look ahead of at most 48 characters (the longest alias is 41)
  and one lookup, per colon;
- YAML: one pass over the string; and reading metadata, two keys are
  compared by hash sets (they were compared pairwise, found by the new
  test of a block of many keys: quadratic, 2026-12-11);
- tables: the widths from the cells' texts, once. The grid's last step,
  a `|` or `+` of a spanning cell's text under a column's edge (read as a
  side), widened the column before it one step at a time, looking at
  every spanning cell each time (quadratic on a cell of `|`): now edge by
  edge from the left, each looking at its cells' lines from the edge's
  place on and stopping where none has a `|` or `+` there; the next edge
  begins past that place, so each line's columns are looked at once;
- the rest (rules, divs, definitions, line blocks, lists side by side)
  look at the block and its neighbour only.

Tested: `tests/pathological.rs`, `linear_time_writer_style`, an input
for each rule at 20 KB and 160 KB in pfm and commonmark_x (headings of
one text, headings with the identifiers they would make given, colons,
colons and aliases, lists side by side, rules, a pipe table of many rows
and a wide one, a grid cell of `|` across every column, a metadata block
of many keys, divs, definitions, line blocks), through the writer
(preserved and wrapped) and the table model; the reader's cases through
the writer as before (`linear_time_writer`). The writer and the table
model agree both ways (`tests/table_model.rs`, `writer_and_model_agree`:
every table the writer writes from the test inputs, in pfm, commonmark_x
and gfm, the model writes back byte for byte; and after an edit in the
model, a row added and a column centred, the writer leaves the model's
table as it is, where the model keeps no column wider than its cells
need: it keeps a column as wide as its source drew it, so that an edit
moves no other column, a width the AST does not have).

### Tables in the CommonMark flavours (2026-12-15)

What pandoc 3.14's commonmark, commonmark_x and gfm writers do with a
table, found by running them (`scripts/gen_table_writer.py`; pandoc's
code not read), and what pandadown does (`fn table` and `table_html` in
`src/markdown.rs`; pfm's tables, above, are another matter). Kolen's
decisions of 2026-12-15.

- **A pipe table** when every cell is one line of inlines (nothing, or
  one `Plain` or `Para` with no `LineBreak`; soft breaks are written as
  spaces) and no cell spans rows or columns (`fits_pipe`), even where
  structure is lost: the head's later rows, the bodies' head rows and the
  foot become body rows, row heads and attributes of cells, rows, bodies
  are dropped, several bodies run together, and the caption is a
  paragraph after the table. commonmark_x writes the table's attributes
  before it (`{#id}`, which it reads back as the table's; pandoc drops
  them, or writes them after the caption's text, which reads back as
  text: upstream issue 25).
- **An HTML table** otherwise, where raw_html is on (and every table, in
  `commonmark`, which has no pipe tables): the HTML writer's text for the
  table, its notes in a footnote section of their own after it, numbered
  from 1 (pandoc's), and the line ending of each blank line (spaces and
  tabs or none) written `&#10;`, so that the text stays one HTML block (a
  code block in a cell has blank lines). It reads back as one raw HTML
  block, as pandoc's does, and is written back as it is. Its text is
  pandoc's but for where lines break: pandoc's HTML writer fills at 72
  columns, pandadown's keeps the AST's soft breaks ("The HTML writer on
  any AST").
- **Without raw_html** pandoc writes `[TABLE]` for a table that needs
  HTML, losing it. pandadown writes the pipe table, flattened: each cell
  in its column, a merged cell's other places empty (where pandoc's
  writer puts them for spans it does flatten), a cell's blocks' inlines
  on one line (code blocks as code), line breaks as spaces. **Without
  pipe_tables either** (`commonmark-raw_html`), that table's text as a
  paragraph (unaligned: the spaces would not read back), which keeps the
  cells' text.
- Deliberately unlike pandoc, besides `[TABLE]` and `{#id}`: a `|` in
  code in a cell is escaped (pandoc's text is no table, upstream issue
  24); a line break in a note in a cell keeps the pipe table (pandoc
  writes HTML; the note is written after the table, the row is one line);
  a caption of several blocks is those blocks (pandoc joins them into one
  paragraph with line breaks).
- A pipe table, or its text, needs a blank line before and after it
  (and its caption is a paragraph after it), an HTML table one after it:
  a tight list whose item has such a table and another block is written
  loose (read back, it would be loose: the text is then a fixed point).
- Fixed before: a line break in a cell split the row, and soft breaks
  did too (`--wrap preserve`); the head's later rows and the caption were
  dropped; a `|` in text in a cell was escaped twice (`\\|`); a row
  span's later rows had their cells one column left (the row was filled
  at its end); a pipe table after a paragraph in a tight item ran into
  it. Without pipe_tables a `|` at a line's start is no longer escaped
  (it means nothing there).

The command refuses **`-t pfm-grid_tables`**: pfm writes a grid table
where a pipe table won't do, so it cannot write without them; `-t gfm`
and `-t commonmark_x` write tables without grid tables (above). Reading
(`-f pfm-grid_tables`) stays allowed, and the library's pfm writer
(`to_markdown*`) ignores grid_tables being off.

Tested (`tests/table_writer.rs`): 35 shapes (`tests/data/table_writer.txt`)
in commonmark, commonmark_x, gfm, gfm-raw_html and commonmark-raw_html
against pandoc's outputs, committed once (`tests/table_writer.json`):
the same kind of table, an HTML table's text the same but for line
breaks, a pipe table the same AST read back; the deliberate differences
(11 of the 175 pairs of a shape and a flavour) listed and pinned.
Every output is a fixed point, preserved and wrapped (20 columns); so
are 2,000 random tables (the table model's generator:
merged cells, cells of blocks, heads, bodies and feet; 100,000 checked
once, 318,192 writes, none failing) in every flavour where they are
representable (raw HTML needs raw_html, notes footnotes, math
tex_math_dollars: not a table's matter). Linear
(`linear_time_writer_tables`: six inputs at 20 KB and 160 KB, among them
a table of many rows written as HTML, in the five flavours, preserved and
wrapped).

### The source's table syntax (2026-12-15)

**Why.** The writer's style writes a table that fits a pipe table as one
(above). An editor's table helpers write a new table as a grid table (a
person's choice: grid tables hold what pipe tables cannot), so Format
Document and the helpers rewrote each other's tables: Insert Table, then
Format Document, gave a pipe table, which the helpers then offered to
make a grid table again. **Kolen's, 2026-12-15:** an extension with which
the reader records each table's source syntax in the AST and the
markdown writer respects it; a formatter turns it on, a typical user
does not, so the record never shows.

**The extension: `table_syntax`**, pfm's own (the CommonMark flavours
refuse it, as they refuse pfm's other own extensions), **off by
default**.

- **Reading**, with it on: every pipe or grid table gets
  `("table-syntax", "pipe")` or `("table-syntax", "grid")` as the last of
  its attributes (after the caption's, and after table_width_attributes
  took its own off), in a grid table's cells and in a caption's blocks
  too. An author's own `table-syntax` in the caption's `{...}` is
  replaced (the source's syntax is the fact; keeping both would read
  back differently, since the writer never writes it). Off: nothing
  changes, and a `table-syntax` in a caption is an ordinary attribute.
- **Writing (pfm)**, with it on: a table whose `table-syntax` is `grid`
  (the first such attribute, as pandoc looks an attribute up) is a grid
  table, never tried as a pipe table; `pipe`, none or any other value, as
  without (a pipe table where it reads back, else a grid table). The
  attribute itself is never written, whatever its value. Whether a pipe
  table reads back is decided with the extension off in the reading and
  the attribute taken off the table (and the tables in its caption): a
  table from elsewhere, with none, written as a pipe table would read
  back marked `pipe`, and is the same table. Off: as before (the
  attribute, if any, is written in the caption like any other).
- With it on in both: the text is a fixed point and reads back to the
  same AST, the attribute included. A table marked `pipe` that no longer
  fits a pipe table (an edit gave a cell two paragraphs) is written as a
  grid table, and read back is marked `grid` from then on.
- **The name** (Kolen's): `table-syntax`, its values pandoc's four table
  formats' names (`grid`, `pipe`, `simple`, `multiline`; pfm reads only
  the first two). An attribute in the table's `Attr`, as pandoc's
  `sourcepos` extension records `data-pos`, so that it can be proposed
  to pandoc as it is. The HTML writer writes it as any attribute
  (`data-table-syntax`), but only a reader with the extension on puts it
  there.
- Unchanged: the table model (`src/table.rs`, which reads and writes
  tables by their source, not their attributes), source spans, the HTML
  writer, the CommonMark flavours' writers (an AST read with the
  extension and written as commonmark_x keeps the attribute, as any).
- Fixed on the way: a table with columns but no rows (`|   |   |` over
  `|---|---|`, a header of empty cells, which reads as none) was written
  as a grid table, though the pipe table reads back the same, in pfm and
  in pandoc: now a pipe table. With the extension it was the one case
  where a pipe table's mark changed on a round trip (found by the random
  documents below).

Tested (`tests/table_syntax.rs`): the marks (pipe, grid, a grid or pipe
table in a grid table's cell, tables in a list and a quote; with a
caption's attributes, widths, a short caption, grid_tables_x's row and
cell attributes; an author's own attribute, on and off); a grid table
that fits a pipe table stays grid with the extension and becomes pipe
without; the attribute never written (`grid`, `pipe`, `simple`,
`multiline`, empty, another value, two of them); every test input read
as pfm: the same AST as without but for the attribute, and each of the
2,834 of 2,852 that round-trip without it round-trips with it, AST and
text; random documents (2,000 by default; 100,000 once: 99,228 that
round-trip without, all with); random grid tables (the table model's
generator: 74,889 of 100,000 once) written as grid tables, the same AST,
a fixed point, and read without the extension, written with it as
without. `linear_time_writer*` unchanged.

### The source's labels

pandoc's AST has a note's text where the note is referred to and a
link's destination in the link: that `[^why]` was its name, that the link
was `[text][ref]`, or that `(@good)` was an example's label is not in it.
For a conversion nothing is lost; a formatter that writes `[^1]` for
`[^why]` spoils the source. (Kolen, 2026-12-22: attributes that hold the
references, as table_syntax does the tables' syntax, over a larger AST or
a record beside it. An attribute goes with its node through a filter or
pandoc's JSON, and the comparison of ASTs that guards a formatter covers
it.)

**The extension: `source_syntax`**, pfm's own and **off by default**, as
table_syntax. A formatter turns it on in the reader and the writer.

| attribute | on | what it says |
|---|---|---|
| `note-label="why"` | a `Div` around the note's blocks | defined as `[^why]:` |
| `note-place="here"` | the same `Div` | defined before the document's last block, not at the end |
| `note-syntax="inline"` | the same `Div` | `^[...]` |
| `link-label="ref"` | the `Link` or `Image` | `[text][ref]`, `[ref][]` or `[ref]`, with `[ref]: ...` elsewhere |
| `link-label=""` | the `Link` | names a heading by its text (implicit_header_references) |
| `example-label="good"` | a `Div` around the item's blocks; a `Span` around the number | `(@good)`; `@good` |
| `id-syntax="explicit"` | the `Header` | `{#id}` typed, though the reader would make the same |

- **Reading.** An author's own attributes of these names are dropped with
  the extension on, as table_syntax's is: only the reader makes them.
  Metadata is read without. Off, nothing changes. The document read with
  it is the one read without but for the marks: `remove_source_marks`
  takes them off (and table_syntax's).
- **A label stands for one thing** (`settle`, run after reading and before
  writing). The first use of a label decides: a note's copy that a filter
  changed is a note of its own, with a number that is no label; a link
  whose destination is not its label's is written inline. A label that
  cannot be written, or would be read as something else, is dropped. What
  has no mark is written as without the extension.
- **A link's label is its definition's**, as spelled there: `[Ref]` with
  `[ref]: ...` leaves the definition alone, and `[text][Ref]` is
  `[text][ref]`. A note's is that of its first reference.
- **A heading's link has an empty label**, not a copy of the heading's
  text: the writer may write that text otherwise (`---` for a dash), and
  the link is to have whatever it wrote.
- **Where a note is defined**: at the end if it was there, else after the
  block (of the top level) that refers to it first. A definition's exact
  place is not kept: one before its reference, or far from it, moves.
- **A shortcut `[ref]`** where the text is the label and nothing around it
  would change how it reads; `[ref][]` there (`@key [ref]`, `[x]` in a
  task); else `[text][ref]`.
- **Definitions of links** are at the end, in the order first used.
- **Dropped marks**, where the AST cannot hold what they say: an
  identifier's, in a document with a heading in a note or a table, where
  the writer gives every heading its identifier; an example's, where
  `@label` is also a citation (before a bracket), or `(#)` in its list
  makes the count another; a figure's image's with attributes of its own.
- **Not kept**, as not in the AST at all: a definition that nothing
  refers to, comments between definitions; and, as a matter of style, how
  a list is numbered (`1. 1. 1.`).
- **Checked** (`tests/source_syntax.rs`): every test input, and random
  documents of references and definitions, round-trip with it, marks
  included, if they do without; read with it and unmarked they are what is
  read without. 800,000 random documents and the private corpus (974
  files): none fails. Linear in the text (`tests/pathological.rs`).

### The writer's spec (2026-12-16)

The writer's text is pinned byte for byte, not only its properties:
`tests/data/writer/*.md`, in the specs' format (prose, then examples),
each example an input and the exact text each flavour writes for it.
After pfm 1.0 a change of style goes in with a changelog entry and the
pinned examples' diff (Kolen, 2026-12-16).

- **The files**: `style.md` (a row of "The writer's style" each),
  `escaping.md` (each character and context of "Text is escaped only
  where it would mean something", and what is not escaped), `reverse.md`
  ("The rest is the reader's rules, run in reverse"), `pfm.md` (what the
  pfm writer adds, "The pfm writer" in Phase 3), `tables.md` (a pipe
  table, a grid table, `table-syntax=grid` kept, an HTML table in the
  CommonMark flavours; `tests/table_writer.json` stays the table
  writer's full set), `wrapping.md` (at 72 and 20 columns, and
  `--wrap=none`), `cannot.md` (an example for each entry below),
  `faults.md` (faults known before the spec, pinned until fixed).
- **An example**: Markdown read by each flavour shown and written by the
  same, or pandoc's JSON (`json`) where no reader makes the AST (a `Str`
  with a space, `Underline`, two `Code` side by side). Written in pfm,
  commonmark_x, gfm and commonmark unless the example names its
  flavours; gfm and commonmark are shown only where they write otherwise
  than commonmark_x; `--wrap=preserve` unless the example says. The format, in full, is in `tests/writer_spec.rs`.
- **The test** (`tests/writer_spec.rs`): each file is written again from
  its inputs and must come out byte for byte. Each written text must read
  back to the input's AST (with wrapping, but for spaces and soft
  breaks) and be a fixed point; where it is not, the example shows what
  it reads back to (`. reads back`) and must name an entry below
  (`cannot=N`) or a known fault (`issue=N`, an issue on pandadown, or
  `t6`, one known before the spec, for a later fix). Both ways: every
  entry below has an example, and every example names an entry that is
  there. Faults found while pinning (2026-12-16) were filed, not fixed:
  #68 to #75; their examples showed what was written then, so each fix
  showed as their diff ("The writer's fixes", below). None is open
  since 2026-12-17 (`faults.md` is empty: "The last faults", below).
- **A deliberate change** is one command, and the diff is the change:
  `PANDADOWN_UPDATE_WRITER=1 cargo test --test writer_spec`. Each changed
  example is read before it is committed, and the pull request says why.

### What the writer cannot write (2026-12-16)

The closed list: an AST below is written as near as the format allows,
and reads back otherwise. Each has its example in `tests/data/writer/`
(in `cannot.md`, numbered as here, but for 16 in `tables.md`): input,
text written, what reads back. A withdrawn entry keeps its number; its
text reads back, and is pinned in `pfm.md`.

1. *Withdrawn* (2026-12-22): an inline HTML tag over several lines; only
   pandoc's markdown read it otherwise, which is no longer promised.
2. *Withdrawn* (2026-12-17): example references and example lists. A
   reference is written as its number, and a reference before its list
   counts for no citation's note number now (DEVIATIONS.md, 64), so the
   citations after it keep theirs. Each example list is written so that
   the count reaches its start: `(#)` items where the next list starts
   lower, a label used again where a list starts at a number already
   taken, and a note's definition that holds examples among the
   top-level blocks where its numbers come ("Example lists
   round-trip", below). An AST whose starts no text gives (a start
   below 1, or above the next number with no item before it that could
   have counted) is not one that pfm reads, and is written as near as
   it goes. Left: a note's examples between two of one top-level
   block's (25).
3. **Table widths, with table_width_attributes off** (pfm): pandoc's
   widths come from the drawing, and the writer draws a table for its
   text.
4. *Withdrawn* (2026-12-22): a space or line ending in a superscript or
   subscript; only pandoc's markdown read it otherwise, which is no
   longer promised.
5. *Withdrawn* (2026-12-22): a quotation in single quotes right after
   emphasis; only pandoc's markdown read it otherwise, which is no
   longer promised.
6. **Math with a `%` before its closer** (`$\sim 120%$`; pfm,
   commonmark_x): a TeX comment there, so no math, for pandoc (since
   3.12.1) and pfm (since pandoc 3.14: "pandoc 3.14" below).
7. **Two code spans side by side** (`[Code "a", Code "b"]`; every
   flavour): their backticks would meet, and nothing between them reads
   as nothing (pandoc's writer writes `` `a``b` `` too, one span).
8. *Withdrawn* (2026-12-16): an image alone in a tight list's item read
   as a figure; pfm makes a figure only from a paragraph now, as
   commonmark_x does.
9. *Withdrawn* (2026-12-22): a heading over several lines; only pandoc's
   markdown read it otherwise, which is no longer promised.
10. *Withdrawn* (2026-12-16): raw TeX over several lines first in a
    paragraph is written in a raw code span, whose line endings pfm now
    keeps, as commonmark_x does.
11. **Display math that ends in a backslash** (pfm, commonmark_x): `$$a\$$`
    has no closer.
12. *Withdrawn* (2026-12-25): emphasis inside emphasis that opens
    mid-word (`o*b***b*o*`); it is written with `_`, and the words beside
    it as entities (`&#111;_b*b*o_`).
13. **A paragraph that is one soft break** (the CommonMark flavours):
    `&#10;` would be text; an empty paragraph is what is written.
14. **A heading that begins with a line ending** (every flavour): the
    heading's text is trimmed.
15. **An AST that no reader of the flavour makes**: a `Str` with a
    space, a break at a block's end (in pfm, at the end of a line
    block's line, a term or a pipe table's cell: a paragraph's, a
    heading's or a caption's is written `\` and reads back, since
    2026-12-19), an empty code span (every flavour; pfm since
    2026-12-16), `Underline` or a line block in the CommonMark
    flavours (pfm reads them), an empty task item's paragraph in a loose list
    (`reverse.md`), and in pfm a citation whose text is not its source
    text (the reader puts the source text there; the writer builds the
    text from the citations, as pandoc's writer does). The writer writes
    them as near as the format allows.
16. **A table that no pipe table holds, in the CommonMark flavours**
    (a cell of several blocks, a span; "Tables in the CommonMark
    flavours"): written as HTML, which reads back as a raw HTML block
    (pandoc's writer does the same); without raw_html, as a flattened
    pipe table, or its text.
17. *Withdrawn* (2026-12-22): a heading with no text but attributes;
    only pandoc's markdown read it otherwise, which is no longer
    promised.
18. *Withdrawn* (2026-12-22): in a tight list's item, what pandoc's
    markdown needs a blank line for; only pandoc's markdown read it
    otherwise, which is no longer promised.
19. **A note's reference in a note's definition, in commonmark_x**:
    commonmark_x reads it as an empty `Str` (as pandoc's does), which no
    text but such a reference writes, and the writer does not make up a
    reference to another note for it: it writes nothing. pfm reads the
    reference as its text, which is written back (DEVIATIONS.md, 61;
    #97). Added 2026-12-17.
20. **A table's caption that begins with a line ending** (pfm): `: ` and
    a line ending would end the caption, so the text is trimmed, as a
    heading's (14). No reader of pfm's makes one since #102 (a caption
    ends at attributes that end a line, as pandoc's markdown reads it):
    such an AST comes from elsewhere. Added 2026-12-17 (#98).
21. **A table with a head and no body that no pipe table holds** (pfm):
    its grid table's `=` line would be its last, which begins the foot;
    pandoc's writer writes the same. Added 2026-12-17.
22. **A subscript that ends a subscript, before punctuation**
    (`~~a~ ~b~~.`; pfm, commonmark_x): the run `~~` before punctuation
    closes the inner subscript only, as pandoc's commonmark_x reads it
    too, and nothing may come between. Added 2026-12-17.
23. **An author-in-text citation right before a bracketed one** (pfm):
    pfm reads `@c[@a]` (or `@c [@a]`, or the two on two lines) as two
    citations only where `[@a]` is a reference definition's label
    (DEVIATIONS.md, 28), and the writer writes no reference definitions
    (links inline); written so, it reads back as one citation with `@a`
    in `@c`'s brackets, as pandoc's markdown reads it. Found by the
    random round trip, 2026-12-17.
24. *Withdrawn* (2026-12-22): a paragraph that is empty or begins with a
    line ending: written as commonmark_x's is (`[_]: #`, then
    `{.empty}`), and read back.
25. **A note's examples between two examples of one top-level block**
    (pfm): a note's definition inside a list item, a block quote or a
    div, whose examples come between examples of the same top-level
    block (`- (@) a`, the item's `[^1]: (@) n`, then `- (@) b`). The
    writer writes notes' definitions between top-level blocks only
    (2 and "Example lists round-trip"), so no place keeps the count.
    Writing them inside containers too, with their prefixes, costs more
    than so rare a shape is worth (Claude, 2026-12-17, Kolen's to
    overrule). Found by hand, 2026-12-17.
26. **A citation's text that spells its source otherwise than the
    writer** (pfm): the reader keeps a citation's source as its text
    (15), and the writer builds the text from the citations; where the
    source spelled something otherwise (a hard line break by two spaces,
    which the writer writes as a backslash), the citations read back the
    same and the text does not. Writing the source's spelling would mean
    keeping it in the AST; not worth it (Claude, 2026-12-17, Kolen's to
    overrule). Found by the random round trip (T9's sweep). So too, only
    when lines are wrapped, a text whose line ending comes after a
    backslash (`[\`, then `[@3]]`): wrapping makes it a space, and the
    two a no-break space (added 2026-12-23).
27. **A line ending inside a line block's line** (a `LineBreak` or a
    `SoftBreak` between a line's inlines; pfm): the reader joins a line
    and the lines that go on it into one text without line endings
    (`| a\`, then `  b`, is `a\ b`: a no-break space), and a line
    ending is all that either break is read from, so no text gives one
    there. pfm reads no such AST: it comes from elsewhere. It is written
    as a paragraph's is, so the line block ends at the break, and what
    follows it, the block's later lines too, reads back as a paragraph.
    Added 2026-12-23 (Claude, Kolen's to overrule).
28. **Spec example 417's runs, twice in a paragraph** (every flavour):
    `foo******bar*********baz` on two lines. The second is written
    `foo****bar***\*\*\*\*\*\*baz`, which reads back otherwise.
    `tests/roundtrip.rs` leaves such documents out. It was so before
    entry 12 was withdrawn, under whose name it was left out. Added
    2026-12-25.
29. **Strikeout in strikeout beside a word, and a subscript in a subscript
    beside one** (`~~a~~b~~~~`): a run of `~` right beside a word closes
    what is open before it opens anything, and an entity for the word's
    character does not change that. So too strikeout that begins with
    strikeout where a paragraph begins (`~~~~` is a code block's fence),
    and a subscript whose whole content is a subscript (`~~b~~` is
    strikeout); a superscript in a superscript beside a word as well. Such
    an AST comes from elsewhere: what a text does give reads back (all
    336,000 texts of up to seven of `~~`, `~`, a letter, a space, `.` and
    an entity, in pfm, commonmark_x and gfm each), as does nesting with a
    space between. Added 2026-12-25.
30. **A tight item's block that would go on the one before** (every
    flavour): a table, a line block, a definition list or text after a list
    that ends in a paragraph, or a table after a paragraph, where a `Plain`
    in the list shows it tight. Only a blank line parts them, which makes
    the list loose, and so it is written: the blocks stay apart, and the
    `Plain`s read back as `Para`s. No reader of the flavour makes one, but
    pandoc's html and docx readers do (`<li>x<table>…`). Where a block
    quote ends the list, a `>` line in it parts them, and that reads back
    (`pfm.md`). Added 2026-12-25. So too two block quotes in a row, which
    a text does give: with a reference definition between them. Nobody
    types that for its own sake, and two quotes from elsewhere (an HTML
    list's) are better off a blank line apart (added 2027-01-01, as are
    31 to 34; Claude, Kolen's to overrule).
31. **What the reader takes for a blank line, in a tight list** (every
    flavour): a task item's one line right after a blank line leaves the
    lists around it as that blank line did, so where a loose inner list
    ends in such an item, and the list around it goes on, that one is
    loose too (commonmark-hs's reading). The input had no blank line
    there, or the text on the line after the box; the writer puts a blank
    line between a loose list's items. An empty definition is such a line
    too (`: `, left by a line of attributes or a reference definition).
    An unused reference definition after either would keep the list tight,
    but whether more of an outer list follows is known only where the
    lists around it are written: some thirty lines, in three places. What
    is lost is that the outer list's texts read back as `Para`s.
32. **An empty paragraph in a tight item** (pfm, commonmark_x): a
    `Plain` with nothing in it, left by a reference definition and a line
    of attributes. It is written as an empty item. It could be written as
    an empty `Para` is (`[_]: #`, then `{.empty}`), but pandoc's other
    readers and filters give empty `Plain`s too, and each would then be
    two lines of that.
33. **A caption that begins with attributes alone, and goes on** (pfm):
    the attributes are the table's, and what they leave is a caption
    whose first line is empty. Where that line is a definition list's
    term's or a heading's, it begins with a line ending or is empty (as
    14 and 20); where the table's attributes are written on the line
    before it, nothing is left to hold an empty first paragraph's place,
    and the next reads back as a `Plain`.
34. **Attributes on part of a word, or on delimiters around nothing**
    (pfm, commonmark_x): attributes go on the last piece of text that the
    reader has, which is a word as a rule, but an entity alone
    (`a&#97;{.b}`), or the two quotes or the strikeout that held nothing
    (`""{.b}`). The writer writes the text, whose last piece is another.

### The writer's fixes (2026-12-17)

The faults filed while pinning, and the causes the random pfm round trip
(`random_pfm_documents`) and `scripts/check_writer.py` found, fixed:

- **#68**: `{` is not escaped in gfm and commonmark, which read
  attributes nowhere (no attributes extension of any kind).
- **#71**: with smart, the ASCII that reads back as smart's characters,
  as pandoc's writers write it: `'` for an apostrophe between letters
  (not in a single quotation, which it could close), `--` and `---` for
  dashes, `...` for an ellipsis, where nothing next to them joins them
  (a hyphen, a dot, a citation's `@`), not at a line's start (a marker,
  a rule, a setext line) and not in a table (borders); else the
  character. The line's start is known from the spaces at the end of
  what is written, so a long line is not scanned again.
- **#72**, **#73**: one line ending at the end, after metadata alone and
  after an HTML block left open but written in a fence.
- **#74**: a note in an inline note is inline too; an empty note is
  `[^1]:` with nothing after it.
- **#75**: raw TeX before a letter (`\foo` then `c`) is read back with the
  letter when it is checked, so it goes in a raw code span.
- **#89**: with autolink_bare_uris, a link in a link's text whose text is
  its URI (commonmark_x's reading of a bare URI there) is written bare.
- **#95**: with mmd_header_identifiers, text ending in `[...]` is escaped
  generously (pfm and pandoc's markdown would read a label); a heading
  with no text but an identifier is `# [id]`; with no text and other
  attributes (and in pfm without the extension), its attributes on a
  line before it ("What the writer cannot write", 17).
- A note holding an image alone is written inline (a definition's would
  be a figure; pandoc's writer writes the definition, which pandoc reads
  as a figure too).
- A citation's text is kept where it reads back as the citation, the
  note numbers of the citations in its suffix aside (`[@c, y&#59; and
  @d]` was written `y\;`, whose text differs).
- A line block's line that begins or ends with a space (`| {.a} b` reads
  so) has it as `&#32;`.
- An empty task item: `[x]` where it reads back as the `Plain` the
  reader made, in a loose list too (the blank line after it is
  swallowed); its character after a paragraph's line or for a `Para`.
- In a tight item: an empty div without attributes, last, as `<div>`
  alone, which the item's end closes (its `</div>` would need a blank
  line); a div with attributes after the text fenced on the next line,
  and two bullet lists apart by their bullets (cannot 18).
- A definition holding a figure is loose (the figure is a `Para`'s).
- A div of attributes on a `Plain` (in a tight item or definition) as
  an attribute line before it: a fence would make it a `Para`.
- A rule last in a fenced div is `___` where metadata blocks are read:
  pandoc's markdown tried `---` and the lines after it as YAML, and
  failed on the document (found in the private corpus).

Found on the way, in the reader (pandoc's reading, each with a spec
example): a line block's empty line is continued by nothing (`| a`,
`|`, then `  c`: `c` is a paragraph); a `{=html}` fence's `<div>` is raw
HTML, not a native div's tag.

Measured (seed of `random_pfm_documents`, 20,000 documents; the
documents change with the spec inputs they are made from):

| | before | after |
|---|---|---|
| random pfm round trip | 374 fail | 125 fail: 68 example references (cannot 2), 53 a note's reference in a note (#97), 1 two code spans side by side (cannot 7), 3 one-offs (#98) |
| `check_writer.py`, spec inputs | 413 of 444 | 418 of 447: 18 that pandoc's markdown reads otherwise as input already (pfm's dialect, the register), 1 citation numbers after an inline link (DEVIATIONS.md, 58), 8 tables' widths (cannot 3), 1 example list (cannot 2), 1 #97 |
| `check_writer.py --real` | 973 of 996 | 974 of 996: the 22 left are read otherwise as input already |
| the generous fallback, the private corpus | 1 block | none (36 blocks of raw TeX alone, written the same either way) |

`scripts/roundtrip_causes.py` names each random failure's cause (an
entry of the closed list or an issue); none is unexplained.

### The last faults (2026-12-17)

The three issues left before the freeze, and what the random round trip
found once the specs they added had changed its documents:

- **#97, a note's reference in a note's definition** (a reading call:
  Claude's under the reading rule, 2026-12-17, Kolen's to overrule):
  commonmark-hs's footnote spec has no example of one, so the rule's
  first level leaves it open and the third settles it: pfm reads the
  reference as its text, `Str "[^2]"`, as pandoc's markdown does
  (DEVIATIONS.md, 61; commonmark_x's empty `Str` loses the source's
  text, an accident by the look of it). The writer escapes it as any
  text. pandadown's commonmark_x keeps pandoc's empty `Str`, which its
  writer cannot write back (the closed list, 19).
- **#96, `: text` before a table after a paragraph**: pandoc's markdown
  reads a definition list of one term with one `:` definition, after a
  blank line, that is one paragraph, right before a table (blank lines
  between), as a paragraph and the table's caption; with no blank line
  before the `:`, a second definition, a definition of more blocks, `~`,
  or an earlier item in the list, a definition list (black box, with and
  without definition_lists, before and after the table). pfm does the
  same, after the parse (no line's reading can wait for the table): one
  pass over the blocks turns such a list into a paragraph and a
  `Caption`, so linear. A list's item that holds them is loose then (a
  blank line between its blocks). Spec examples in `table_captions.md`.
- **#98**, three one-offs:
  - a span around nothing but spaces and line endings (what an
    attribute line after an inline makes) or right after a `]` (a
    citation's) is written as a native span: a bracketed span's `[` went
    with what was before it (`[@a][ ]` a reference link, `\foo[ ]` raw
    TeX's argument);
  - a caption whose text begins with a line ending is trimmed, as a
    heading's (the closed list, 20). pfm makes one from `: {#t}` and the
    text on the next line, where it drops the attributes and pandoc's
    markdown ends the caption after them: a reader's difference, matched
    since (#102, "Before the freeze" below);
  - a grid table whose borders inside a spanning cell trace a cell of
    their own: the reader drops a cell where an earlier one (by its top
    left corner) already is, as pandoc does, so a row has no more cells
    than the table has columns and nothing overlaps (the source spans'
    and the table model's guards against overlapping cells stay).
- Found by the random round trip on the new documents, all old:
  a caption of one `Para` (table_captions_x, after a line of attributes
  alone) was written as a one-paragraph caption, which reads as `Plain`:
  now after an empty first paragraph. Three more are in the closed list:
  an example list whose items did not each take a number (2), a grid
  table with a head and no body (21), a subscript that ends a subscript
  before punctuation (22).

- Found by the differential test on the new documents (seed 3), old:
  pfm pairs emphasis around a native span by CommonMark's delimiter
  rules, the span a unit as a bracketed span is (`*a <span>b* c</span>
  *d*`: `*d*` emphasis), where pandoc's markdown closes the first `*` at
  the `*` after the span. Kept, the reading rule's second level (Claude's
  call, 2026-12-17, Kolen's to overrule): DEVIATIONS.md, 62, a class of
  `diffclass.py`. Two artefacts of the checks fixed with it: raw TeX's
  indentation is taken out before its line endings become spaces
  (`conventions.py`), and `--against commonmark_x` skips a heading whose
  text pandoc's markdown writer does not write back (a link's
  destination ending in a backslash or holding parentheses), whose
  identifier the oracle then makes of other text.

Measured (20,000 random pfm documents, `random_pfm_documents`; the
documents change with the spec inputs):

| | before | after |
|---|---|---|
| random pfm round trip | 125 fail: 68 example references (cannot 2), 53 #97, 1 cannot 7, 3 #98 | 60 fail: 56 example references and 1 example list's numbers (cannot 2), 1 each of cannot 20, 21 and 22; none unexplained |
| `check_writer.py`, spec inputs | 418 of 447 | 422 of 451: 19 that pandoc's markdown reads otherwise as input already (18) or DEVIATIONS.md 58 (1), 9 tables' widths (cannot 3), 1 example list (cannot 2) |
| `check_writer.py --real` | 974 of 996 | 974 of 996 |

### Before the freeze (2026-12-17)

The last four issues before pfm 1.0, and what the checks of "Done when"
found on the documents their specs changed:

- **#101, a control symbol as a command's argument** (black box): pandoc's
  markdown gives a control symbol taken as an argument without braces
  arguments of its own. An accent (`\'`, `\"`, `` \` ``, `\^`, `\~`,
  `\=`, `\.`, and `\|`) takes one as `\b` does, or none; `\(` and `\[`
  take math to `\)` or `\]`; `\\` the whitespace and options after it,
  `\ ` the whitespace; TeX's own symbols (`\-`, `\/`, `\@`, `\$`, `\#`,
  `\_`, `\,`, `\&`, `\%`, `\{`, `\}`) none; any other is read as a command
  pandoc does not know (options, then brace groups right after), and a
  group that does not close fails it, and with it the command it is the
  argument of (`\b\*{` is `\b`, then text). pfm does the same
  (`tex::control_symbol`), its scans within the raw TeX budget, an
  accent's nesting bounded as a command's; spec examples in `raw_tex.md`,
  two linear-time cases.
- **#102, a caption's attributes alone on its first line, `:` alone**:
  pandoc's markdown ends a caption at attributes that end one of its
  lines (`: {#t}` then text; `: cap {#t}` then text): the caption has
  them and the lines after are a paragraph after the table; before a
  table, such a caption is none (the paragraph is text). pfm does the
  same when converting (`convert::caption_end`; the paragraph's spans
  too). A `:` alone with text on the next line is a caption of that text
  (a paragraph, not table_captions_x's container); pfm then reads the
  next line as CommonMark does, so a heading or a list there is a block
  (commonmark_x's dialect), where pandoc's markdown reads it as the
  caption's text.
- **#103**: `tests/cli.rs` takes a broken pipe, writing to a command that
  refused its options before reading, as no failure.
- **#104**: `native_divs.md`'s HTML as pandoc 3.14 writes it (a blank line
  in a div's tags), and `gen_expected.py --check`: both generations made
  and compared with the files, nothing written; it fails if either would
  change a file.
- Found by `difftest.py`, seed 3, on the new documents: a note inside a
  note counts for no citation's note number in pfm, where pandoc's
  markdown counts an inline one and then reads the outer note's
  citations as outside notes. Known, accepted (DEVIATIONS.md, 63): the AST
  does not say which notes were inline.
- Found by the random round trip on the new documents, all older than
  this work, fixed in the writer: an empty task item with a list after
  it keeps its box as `[ ]` (`☐` was a paragraph's text, which the list's
  marker joined or underlined); a definition list right before a table
  marks its definitions `~` (a `:` one could be the table's caption, #96);
  an author-in-text citation's key is braced (`@{y}`) before a native
  span, whose `<span` went on with the key; raw TeX and raw code spans
  over lines take the retry that indents raw HTML's later lines (a line
  of `` ``` `` began a fence). Two more are in the closed list (23, 24).

Measured, all at once ("Done when" of the finalisation; the documents
change with the spec inputs):

| check | result |
|---|---|
| `tests/pfm_vs_commonmark.txt` | 2 cases, both named (pandoc's identifiers) |
| `gen_expected.py --check` | 0 files differ: every pfm spec example is pandoc's output or a marked deviation |
| `difftest.py` pfm `--neutral --classify`, seeds 1 to 3 × 3,000 | 13, 28 and 32 differ, 0 unexplained (DEVIATIONS.md, "Random and real documents"); after #108 and #109 ("The older faults"), 31, 26 and 38, unexplained 1, 1 and 0: one difference, #110 |
| `difftest.py --against commonmark_x`, seeds 1 to 3 × 3,000 | 0 differ |
| the private corpus, classified | 477 of 974 differ, 0 unexplained |
| random pfm round trip, 20,000 | 51 fail (60 before): 48 example references and 1 example list's number (cannot 2), 1 cannot 23, 1 cannot 24; none unexplained; after #108 and #109, 3 fail, all cannot 24 |
| `check_writer.py`, spec inputs | 429 of 458 (the 29 as before: 18 read otherwise as input, 1 DEVIATIONS.md 58, 9 widths, 1 example list); after #108 and #109, 435 of 464 (19 read otherwise as input, 66's example among them; 1 DEVIATIONS.md 58; 9 widths) |
| `check_writer.py --real` | 974 of 996 (all 996 in pfm; the 22 read otherwise as input) |
| "The writer's style" | each of its 11 rows has a section of pinned examples in `style.md` (tables also in `tables.md`) |

### Example lists round-trip (2026-12-17)

Kolen (2026-12-17): example lists are to round-trip exactly, so entry 2
of the closed list is withdrawn: every AST that pfm reads from example
lists and their references is written as text that pfm reads back to
it.

**How pandoc numbers examples** (black box, and pfm reads the same): one
count through the document, in the order the text is read. `(@)` (`@.`,
`@)`) and a label not used before take the next number; a label used
again takes its number again, and takes none; an item `#` with the
list's delimiter (`(#)`, `#.`, `#)`) goes on an example list and takes
none. A list's start is its first item's number. So the AST, which
keeps the starts only, does not say which items counted, nor which
labels there were (a reference is its number).

**The reader**, two changes:

- A reference to an example labelled later (`(@a)` before `(@a) x`) is
  the number, as before, and counts for no note number now: pandoc's
  markdown reads it as a citation first, which counts, so the citations
  after it were numbered one higher, and the writer, which writes the
  number, could not give that back. Claude's call under Kolen's call of
  document order (DEVIATIONS.md, 58), Kolen's to overrule:
  DEVIATIONS.md, 64.
- In a citation's brackets, a label is a citation's key, before its list
  or after (`[@a]`, `[see @a, page 3]`), as pandoc's markdown reads it.
  pfm read the key as the number: `[1]`, and before the label
  `[see @a, p. 3]` became `1.`, its text lost.

**The writer** (`example_plan`, one pass back and one forward over the
items, linear): each list's first item is `(@)` where its start is the
next number, else a label used again (the item that took that number is
given a label: its number, with `x`s before it where a citation has that
key, `(@x3)`); its other items are `(@)` while the count is short of what
the lists after need, then `(#)`. The order is the written text's: the
top-level blocks, then the notes' definitions. A note's definition that
holds examples stays at the end where every start can be read so;
otherwise, block by block, it goes before the first top-level block
where its start is the next number, and one that starts at a label used
again goes before the first block that cannot be read without the count
it adds. A grid table's cell and a metadata value are read apart, each
from 1 (DEVIATIONS.md, 65), and planned apart.

An AST whose starts no text gives (a start below 1, or above the next
number with no item before it that could have counted) is not one that
pfm reads; it is written as near as it goes, and is not in the promise.
One that pfm reads is left (closed list, 25): a note's definition inside
a container whose examples come between two of one top-level block's;
the writer puts definitions between top-level blocks only.

**Checked**: a generator of documents of example lists, labels, `#`
items and references in every container (block quotes, items, divs,
definitions, headings, pipe and grid tables, notes defined before and
after their references, metadata): 10,000 documents, all read back and
written again the same. Pinned examples in `pfm.md` ("Example lists")
and `cannot.md` (2, withdrawn); spec examples in `example_lists.md`;
three linear-time cases (`linear_time_writer_style`).

**Found on the way, older, not fixed here** (fixed since, or entry 66: "The older faults" below):

- pandoc's markdown reads `-@a` with a label from later as the number
  (the `-` dropped), and `x@a` (after a word) as `x` and the number;
  pfm reads a citation and text. Neither is in the random documents.
- The random round trip's documents changed with the new spec examples
  (they are spliced from the specs' inputs), and 7 of the new 20,000
  fail on `main`'s build as on this one, none by example lists: raw TeX
  right before a note's reference, an empty task item's box, raw TeX in
  a block quote's lazy line, a table's foot.
- `difftest.py`, seed 2: a pipe table's caption in a list item, followed
  by a line that ends in a raw attribute, is the caption's text in pfm;
  pandoc's markdown gives the table no caption (at the top level both
  read the caption). Unexplained on `main` too.

Measured:

| check | before | after |
|---|---|---|
| random pfm round trip, 20,000 | 51 fail: 49 example references and lists (cannot 2), 1 cannot 23, 1 cannot 24 | the same documents: 2 fail (cannot 23, 24); the documents of the new specs: 7 fail, none by example lists, all 7 on `main`'s build too |
| `check_writer.py`, spec inputs | 429 of 458 | 434 of 462: 19 pandoc's markdown reads otherwise (18 as input, 1 DEVIATIONS.md 58), 9 tables' widths (cannot 3) |
| `difftest.py` pfm `--neutral --classify`, seeds 1 to 3 × 3,000 | 13, 28, 32 differ, 0 unexplained | 17, 31, 33 differ; 64 in 1, 4 and 1; unexplained 0, 1 (the caption above), 0 |
| `difftest.py --against commonmark_x`, seeds 1 to 3 × 3,000 | 0 differ | 0 differ |
| the private corpus, classified | 477 of 974 differ, 0 unexplained | the same |
| `check_writer.py --real` | 974 of 996 | 974 of 996 (all 996 in pfm; the 22 read otherwise as input) |

### The older faults (2026-12-17)

The two issues that "Example lists round-trip" filed, before the freeze.

**#108, the writer's five round-trip faults** (each pinned in the
writer's spec, `pfm.md`, "Neighbours", and `tables.md`):

- Raw TeX whose arguments would take what comes after it (a note's
  reference `[^1]`, a link's text, on the next line too: `\foo` then
  `[^1]` is `\foo[^1] ` to pandoc's markdown and pfm): a block with raw
  TeX is read back, as before only where the raw TeX was first; where
  it does not read back, the raw TeX first in it goes in a raw code span,
  and then all of it (`tex_code`). A constant number of tries more, and
  only for blocks with raw TeX that failed.
- In a block quote, raw TeX over lines first in a paragraph (a lazy
  line's options, `> \foo` then `[a][b] c`) goes in a raw code span at
  once: the block's text is read back alone, where its lines go on, but
  in the quote the next line's `>` ends a raw TeX block's arguments, so
  the first line would be a raw TeX block. The reader's side (pfm reads
  `> \foo` then `> [a]` as a block and a paragraph, pandoc's markdown as
  one raw TeX block) is older and rare: #111.
- An empty task item's box: written `[ ]` (not `☐`) before raw TeX
  (which would go on the box's line) and, in a loose list, before any
  block but a paragraph (`☐` alone would be a `Para` there).
- A grid table with no body rows (pandoc reads a line of `=` right
  before the bottom border as an empty body and a foot of one empty row):
  the line of `=` before the foot is the empty body's, so its attributes
  are written there, not the foot's.

Found by the random round trip on the new documents: a paragraph that
begins `table:` next to a table read back as its caption; a `:` after
`Table` or `table` first on a line is escaped now.

**#109, the reader** (spec examples in `example_lists.md` and
`table_captions.md`):

- `-@a` and `x@a` with an example labelled `a`: as pandoc's markdown
  reads them (black box): where no citation can be (after a word, after
  emphasis), the number, its label from before or later; `-@a` after
  its label `-` and the number, before it the number alone (pandoc reads
  a citation first and drops its `-`). Two small functions in
  `inline.rs`, each a lookup.
- A table's caption last in a list item, right before the next item:
  pandoc's markdown reads a paragraph there (but where the caption ends
  in attributes, before a blank line, a nested item, the document's,
  a div's or a note's end), pfm the caption. Kept (Claude's call under
  the reading rule, Kolen's to overrule): DEVIATIONS.md, 66, a class of
  `diffclass.py`. (The issue's raw attribute was a lazy line of the
  caption; the next item is what matters.)

Found by `difftest.py` on the new documents, older, filed as #110: a line
indented four spaces under an example item whose marker is five columns
wide or more is the item's in pandoc's markdown, a code block or a lazy
line in pfm.

Measured:

| check | before | after |
|---|---|---|
| random pfm round trip, 20,000 | 7 fail: raw TeX before a note's reference 2, an empty task box 2, raw TeX in a quote's lazy line 1, a task box before raw TeX 1, a foot's attributes 1 | the same documents: none fail; the documents of the new specs: 3 fail, all cannot 24 |
| `difftest.py` pfm `--neutral --classify`, seeds 1 to 3 × 3,000 | 17, 31, 33 differ; unexplained 0, 1 (the caption), 0 | 31, 26, 38 differ; unexplained 1, 1, 0 (both #110) |
| `difftest.py --against commonmark_x`, seeds 1 to 3 × 3,000 | 0 differ | 0 differ |
| the private corpus, classified | 477 of 974 differ, 0 unexplained | the same |
| `check_writer.py`, spec inputs | 434 of 462 | 435 of 464: 20 pandoc's markdown reads otherwise (19 as input, 66's example new among them; 1 DEVIATIONS.md 58), 9 tables' widths (cannot 3) |
| `check_writer.py --real` | 974 of 996 | 974 of 996 |

### The sweep before the freeze (2026-12-17)

Each fix so far added spec examples, and the random documents are
spliced from the specs' inputs, so each round met one or two older,
rarer faults. This sweep looked at many more documents at once: seeds 1
to 10 × 3,000 for `difftest.py` (pfm `--neutral --classify`, and
`--against commonmark_x`), 100,000 random pfm documents for the round
trip (`random_pfm_documents`, `PANDADOWN_RANDOM=100000`, with
`roundtrip_causes.py`), the private corpus classified and
`check_writer.py` on the spec inputs and `--real`; then the faults
fixed and all of it run again, three times.

**First, the two older issues:**

- **#110**: an example item's later lines are its own from the fourth
  column of its container, whatever the marker's width and indentation
  (`(@a) x`, a blank line, `    y`; `@. x` with three spaces is not
  enough), as pandoc's markdown reads them (black box); the writer writes
  example markers with one space and their later lines at four columns.
- **#111**: raw TeX's arguments go on over a block quote's lines (`>
  \foo` then `> [a]` is one raw TeX block, as pandoc's markdown reads
  it; a lazy line with fewer `>` too), and a command whose options took
  the line ending makes a block only where a blank line or the end
  follows (`\foo[a]` then text is a paragraph's). The writer's
  workaround of #108 for raw TeX in a quote (a raw code span) is gone:
  the plain text reads back now.

**The reader's faults found, fixed** (spec examples for each):

- A definition list's next term is tried before a line block or a raw
  TeX block (`| x` then `: y`, after blank lines too), as pandoc's
  markdown does.
- A command's `*` takes the whitespace after it, a line ending too; in an
  optional argument a brace that does not close is a character (`\a[{]
  b`), and after one, every brace of that option (so that each is not
  looked for again: linear).
- Dollar math in a citation's brackets is read whole, as a code span is
  (`[see @a, $[0, 1)$]`).
- Attributes alone at an item's or a definition's end go to the next
  item's first block (commonmark_x; they were dropped); before a task
  item they apply to nothing (DEVIATIONS.md, 59).
- A fenced div's blank lines are its own, as a fenced code block's: an
  item that ends with a div, closed or not, leaves its list tight
  (commonmark_x).
- A citation's key that goes on past an example's label (`@a:b`, `@a.b`)
  is a citation; the label only when it is the whole key.
- Reference definitions before a setext underline define nothing unless
  a heading takes them: a definition list's term keeps them as text
  (commonmark_x).
- Kept, with a register entry: raw TeX's arguments take a superscript's
  or subscript's closer (`a ^b\x[c^d]e`), raw TeX being read before
  delimiters, as code spans are (DEVIATIONS.md, 67, Claude's call,
  Kolen's to overrule).

**The writer's faults found, fixed** (pinned in `tests/data/writer/pfm.md`,
"Found by the sweep before the freeze"): a `^` first in a link's or a
bracketed span's text, or after a `[` in text, escaped (`[^1]` would be a
note's reference); a citation whose text holds `[^1]` built from its
parts; a fenced div right after a block quote or a list in a tight item,
on the next line; a list with a figure loose; two line blocks apart; raw
TeX after a quote or a list apart; a box alone then a definition list or
a setext heading, on the box's line; a caption of blocks alone, the first
right after the `:` (the `{}` placeholder read as text); a note with a
line ending in a line block, and a note right before a bracket, a
reference; a code block's language with a brace before its attributes; a
metadata value's inlines written as a paragraph (its retries: a later
line that would begin a block indented). One case added to the closed
list: 26, a citation's text that spells its source otherwise.

**Measured**, sweep by sweep (each on the build of the fixes before it):

| check | sweep 1 | sweep 2 | sweep 3 | sweep 4 (the last rare issues) |
|---|---|---|---|---|
| `--neutral --classify`, seeds 1 to 10 | 31, 34, 21, 31, 31, 21, 34, 28, 31, 35 differ; 16 unexplained by the classifier: 4 reader faults (fixed), 67, the rest classes the classifier learnt (a citation's brackets nested, `@*` keys, lazy lines of the dialect, raw TeX that both read alike) | 37, 26, 31, 35, 24, 31, 33, 27, 45, 32; 4: 1 fault (`@a:b`, fixed), 3 read by hand (the dialect with 64, 34, the dialect in a grid cell) | 29, 29, 38, 29, 26, 35, 33, 37, 26, 41; 2, both read by hand (DEVIATIONS.md, "Random and real documents"); no fault | 36, 28, 34, 31, 38, 40, 39, 43, 40, 32; 9: 1 reader difference (filed, #119), 8 read by hand (67, 34, the dialect where commonmark_x lacks the syntax) |
| `--against commonmark_x`, seeds 1 to 10 | 2 differ: 1 fault (attributes at an item's end), entry 9 | 2: 1 fault (an unclosed div's blank lines), 61 | 2: 1 fault (reference definitions in a term), 61 | 2: 61, 1 filed (#120) |
| random pfm round trip, 100,000 | 26 fail: 15 writer faults (fixed), 9 cannot 24, 1 cannot 21, 1 cannot 26 (new) | 16: 7 writer faults (fixed), 5 cannot 24, 2 cannot 21, #113 (2), #114, #115 | 17 (3 only wrapped): 11 cannot 24, 1 cannot 26, 1 cannot 7, #116 | 15 (2 only wrapped): 2 writer faults (fixed), 6 cannot 24, 2 cannot 26, 2 cannot 21, 1 cannot 23; after the fixes, 13 (2 only wrapped), all closed-list |
| the private corpus, classified | 477 of 974 differ, 0 unexplained | the same | the same | the same (53 in 2) |
| `check_writer.py`, spec inputs | 441 of 470 | 444 of 476 | 445 of 478 (24 pandoc's markdown reads otherwise, as input; 9 tables' widths, cannot 3) | 450 of 486 (26 pandoc's markdown reads otherwise, as input; 10 tables' widths) |
| `check_writer.py --real` | 974 of 996 | 974 of 996 | 974 of 996 | 974 of 996 |

The third sweep found one reader fault (fixed with it) and one writer
fault; the sweeps stop there, as planned, and what is left is filed:
#113 (reader: a citation right after emphasis around a native span),
#114 (reader: an inline note's citations inside a citation's brackets),
#115 (reader: a grid_tables_x head cell that spans past the line of
`=`), #116 (writer: a raw code span that begins a line with a fence's
backticks). `roundtrip_causes.py` names each.

### The last rare issues (2026-12-18)

The five issues the sweeps left, then one sweep more, as the third ran
(the fourth column above); no other sweep after it.

- **#113** (reader): the check that a citation right after a `*` that
  closes emphasis is none counted a run inside a link's text or a span
  as closing emphasis opened before it. A bracket keeps the count of
  runs that may open emphasis from when it opened, and gives it back
  when it closes, so `*<span>*</span>*@e` is emphasis then text (the
  span a unit, DEVIATIONS.md, 62), and `[*a](u)*@e` a citation, as
  pandoc's markdown reads it. A bracket that does not close leaves the
  count as it went on.
- **#114** (reader): in a citation's brackets, an inline note's text is
  read as any note's (`[^[[@2]] @r]`: `[@2]` a citation in brackets), as
  pandoc's markdown reads it. The contents of brackets read again now
  share one budget with the parser they are in, so nested notes and
  brackets stay linear (a pathological case).
- **#115** (reader): a grid table's cell traced past a line of `=` whose
  `+` signs do not line up ends at that line, and what it would cover
  below is empty cells, as pandoc's grid tables read it; with
  grid_tables_x, at each line of `=` that begins a part.
- **#116** (writer): raw TeX first in a paragraph, over lines, whose text
  has three backticks in a row is written as is, its later lines
  indented, where its code span would begin the paragraph with a fence;
  tried last, and taken only if it reads back.
- **#118** (reader): kept, with a register entry (DEVIATIONS.md, 68):
  pandoc's markdown reads a command with its arguments missing, or on
  the next line, by what its LaTeX reader knows of each command, and not
  by one rule (`\section` and `\href` alone are text, `\cite` takes a
  group on the next line where `\url` does not); pfm keeps its two rules
  (a command of `BRACED_ARG` is text without a group on its line, any
  other is raw TeX). Claude's call, Kolen's to overrule.

The sweep found two writer faults, fixed and pinned (`tests/data/writer/
pfm.md`, "Found by the last sweep"): a fenced div right after a
definition list in a tight item goes on the next line, as after a block
quote or a list; an emoji first in a paragraph right before or after a
table is written as a bracketed span (its `:` would begin the table's
caption). And two reader differences, filed: #119 (a known command's
argument with a `$` that closes no math: text in pandoc's markdown, which
reads such arguments as LaTeX, command by command, as in 68) and #120
(commonmark_x puts attributes alone in a definition on a heading later
in the next definition too).

### At the freeze (2026-12-19)

The random round trip on the build of pfm 1.0 (100,000 documents) had 9
failures: 8 closed-list (5 entry 24, 2 entry 21, 1 entry 26) and one
writer fault, small and local, so fixed (the rule of "pfm 1.0: what is
promised"): an empty task item's later lists in a tight list were
written with a reference definition between them, which needs blank
lines and made the item loose, where any other tight item keeps them
apart by their bullets (the item's depth was not counted on that path).
Pinned in `tests/data/writer/pfm.md`, "Found at the freeze". After it, 8
of 100,000, all closed-list.

## Extensions

`Extensions` is a 128-bit set (82 names) and a dialect flag (pfm or
CommonMark); `Extensions::from_format("commonmark_x-smart")` (or
`"commonmark_x-smart".parse()`) parses pandoc's syntax, and sets can be
constants (`Extensions::GFM.with(Extension::Smart)` is a `const fn`). Each extension is a branch at the point it acts (a
block start, a delimiter, a post-pass), so turning extensions off costs
nothing. One code path serves every combination. Kolen's worry was that
switchable extensions might cost too much; they don't.

## Validation

- `tests/conformance.rs`: every case in `tests/expected/`, three ways:
  - pandadown's AST equals pandoc's;
  - HTML written from pandoc's AST equals pandoc's (the writer alone);
  - HTML from pandadown's AST equals pandoc's (end to end).

  `tests/known_failures.txt` lists the cases that may fail, each with a
  reason (`deviation N`, an entry of `DEVIATIONS.md`, or `todo`). Anything
  else failing fails the test, and so does a listed case that passes, so
  the list only shrinks.
- `tests/pfm_vs_commonmark.rs` (2026-12-16): CommonMark's spec (652
  examples), commonmark-hs's regressions (37) and its 23 extension specs
  (229 cases, each in its `commonmark+X` format) read **as pfm**, against
  CommonMark's reading (pandoc's AST for the case). pfm's first authority
  is those specs ("Which reading wins"), but until then they ran only as
  `commonmark`, `commonmark_x` and `gfm`, and nothing tied a difference
  to its rule. The extensions are aligned to the case (pfm's `same` and
  `dialect` rules on, as they are pfm's core; its `new` and own ones off;
  a `cmx` one on if the case's format has it; commonmark's `attributes`
  as markdown's four), so what differs is pfm's reading of shared syntax.
  Every case that differs is a line of `tests/pfm_vs_commonmark.txt` with
  its reasons, from a vocabulary its header defines once, each a rule
  written down with an example (a section of `core.md`, a dialect
  extension's spec, ...) or an open issue; as `known_failures.txt`, an
  unlisted difference fails, and so does a listed case that no longer
  differs. First run: 185 of 918 differ (spec 124 of 652, regressions 18
  of 37, extensions 43 of 229): 143 only in markdown's AST (49 a raw HTML
  block's final line ending, 31 an autolink's class, 28 a list's numbering
  style with fancy_lists off, 14 percent-encoded destinations, 14 `Plain`
  or `Para`...); 42 by syntax, each a dialect rule of pfm's (29 a block
  that may not interrupt a paragraph, 12 commonmark's attributes, which
  are not pfm's, then escapes, a backslash at the end, pipe tables, task
  boxes). Four cases also show a bug, filed and listed with its number:
  #61 (a thematic break's line read as empty nested items, 1 case) and
  #62 (a line ending before a title's closing quote, 3). The
  rules that were not yet written with an example were added: attributes
  only where markdown puts them (`core.md`), a `\|` in code in a pipe
  table, a task box before a line ending, the classes of bare URIs
  (`autolink_bare_uris.md`).
  Since pfm's base became commonmark_x's (2026-12-16), 2 differ, both
  pandoc's identifiers (kept on purpose); `attributes` is pfm's own.
- `tests/deviations.rs` (`register`): `DEVIATIONS.md` against the tests,
  both ways ("Deliberate deviations from pandoc" below).
- `scripts/difftest.py`: random documents, spliced from every test input and
  from characters markdown cares about, run through pandoc and pandadown, AST
  against AST; with `--real DIR`, real files. Results on 2026-10-01:
  - Random: 4000 documents × 3 seeds, 0–2 differences per run, all known
    (below).
  - Real: pandoc's MANUAL.txt, changelog.md, README, doc/*.md, in all three
    formats: 0 of 63 differ.
  - Against pandoc 3.13 (2026-11-06): random, 4000 documents × seeds 1–3,
    3, 1 and 2 differ: a metadata value's last line (Upstream issues 5)
    and a list marker `é)` (3); pfm `--neutral`, 3000 × seeds 1–2, 99 and
    76 differ (smart quotes, CommonMark's dashes and the other recorded
    differences, STATUS.md). Real: pandoc's docs as above (24 files) and
    the 216 READMEs and changelogs in the cargo registry, in all three
    formats: 0 of 72 and 0 of 648 differ; as pfm against pandoc's
    markdown, 6 of 24 and 51 of 216 (CommonMark's syntax and HTML blocks).
    The same documents differ, and pandadown's output on them is the same,
    before and after the review's changes.
- `scripts/difftest.py --formats pfm --neutral --classify` (2026-12-16):
  each random document that pfm and pandoc's markdown read differently is
  sorted into classes (`scripts/diffclass.py`): DEVIATIONS.md's entries,
  pfm's own extensions, the open bugs. A class is checked, not guessed
  from a pattern: it takes its own part of the difference away, and holds
  only where pfm's reading there is what its rule says. The ways:
  - a source rewrite that pfm reads the same and that makes pandoc read
    as pfm, written as the rule says: a run of hyphens as the spec's
    dashes (39), `***a***` as `*__a__*` (23), a reference with no note
    escaped (49), a `*` in a citation's brackets escaped (50), a blank
    line before a line pfm does not take lazily (23) or pandoc does not
    (#65), `p\. 2` (#59);
  - an extension off on both sides where the readings show the entry's
    case: smart, once pfm's quotes, in order, are commonmark.js's (48;
    else #64); raw HTML (6, 7, 24, 51), raw TeX with a blank line in
    pandoc's (38), superscript and subscript with a space in pfm's (41),
    simple tables in pandoc only (25), the title block (46), pfm's own
    extensions;
  - what is left read as CommonMark: pfm's AST equals commonmark.js's
    (`scripts/cmjs_canon.js`, in `cmjs_check.py`'s common form), or
    commonmark_x's where commonmark.js has no node for it (23; 52 for a
    div's fence; 6 where commonmark-hs reads otherwise).
  The steps run in order on what the last left; what is left at the end
  is unexplained and fails. A real document is cut into the runs of
  top-level blocks the two readings differ in (`examples/blocks`), each
  classified alone. Results: DEVIATIONS.md, "Random and real documents".

  On pfm's new base (2026-12-16) the classes of shared syntax are three,
  each checked against `pandoc -f commonmark_x`, not guessed: commonmark_x's
  AST conventions (both ASTs equal once `scripts/conventions.py`'s
  normalisers have run), commonmark_x's dialect (`dialect`: pfm reads the
  piece as commonmark_x does, pandoc's markdown otherwise; a `|` in code
  or math on a pipe table's row is one, escaped as the step `pipe_bars`
  writes it), and `attributes`. The issues' classes (#59, #64, #65, #66)
  went: their inputs read as commonmark_x now. A real document's piece is
  read with the document's own readings, and a piece that reads the same
  alone is tried again with its notes' definitions.
- Big documents: the 12 MB changelog (pandoc's ×10) and the MANUAL give
  byte-identical HTML to pandoc's in all three formats.
- `scripts/check_html.py` and `tests/html_writer.rs`: the HTML writer on
  any AST, not only on what pandadown's reader makes (random ASTs, filters'
  outputs, other readers' documents): "The HTML writer on any AST".
- `tests/robustness.rs`: deep nesting of every kind (100,000 `>`, 50,000
  brackets, 2000-deep lists and divs...), NUL, CR, BOM, combining marks. No
  panic, and no stack overflow in a thread with 1 MiB of stack, as on
  wasm32 (2 MiB without optimizations).
- `tests/pathological.rs`: cmark's pathological inputs and more for the
  extensions (124 in all; two for `attributes` meeting pfm's own syntax,
  2026-12-16), at n and 8n. Run with
  `cargo test --release --test pathological -- --ignored --test-threads=1`
  (one test at a time: they time themselves); time must grow linearly.
  Four were found superlinear and fixed at first (nine more on
  2026-11-06: "Linear time, again"):
  - nested lists and nested divs rescanned leading spaces and colons;
  - pipe tables counted a paragraph's lines on every line;
  - too-deep inlines copied their content per level;
  - backslash math (pandoc 3.12.1's grammar) didn't charge a failed scan
    (a `%` with no newline after it, an unclosed `{`) to its budget.

## Deliberate deviations from pandoc

The reader matches pandoc's AST except where pandoc (commonmark-hs) contradicts
the CommonMark spec or its own documentation. Kolen said not to be
bug-for-bug compatible, so pandadown follows the spec there.

Every place where pandadown reads otherwise than pandoc, on purpose or
accepted, is an entry of **`DEVIATIONS.md`** (2026-12-16), once, with a
number that stays, what each reads, why (the reading rule's level, or a
decision and its date) and its examples. It replaced the list that was
here (entries 1 to 17 keep their numbers; pfm's, spread over "Phase 3"
and the specs, were numbered after them) so that one place says it and a
test holds it: `tests/deviations.rs` (`register`) fails on an `example
deviation` of the specs, a case of `tests/deviations.rs` or a `deviation
N` line of `tests/known_failures.txt` that names no entry, and on an
entry without an example (or whose "Examples" line lists other ones).
pfm's own extensions are no entries (pandoc has no reading of them):
their examples name the extension (`example deviation native
grid_tables_x`). The marker syntax is `example deviation [html|native]
WHAT`, `WHAT` the entry's number or the extension (`scripts/gen_expected.py`).

The longer reasons stay here, by the register's numbers:

Deviation 5: **A lone carriage return ends a line** (found 2026-11-06). The pandoc
command drops every `\r` before its reader sees the text (`T.filter
(/='\r')` on each input), so for it `# a\r# b` is one heading, `a# b`;
CommonMark's spec, commonmark-hs and pandadown end a line there (two
headings). `\r\n` reads the same either way. Tabs are expanded from
the start of each line as pandadown ends lines, lone `\r`s included.
A byte order mark, which the command also drops from each file, is
dropped by pandadown too (it was read as text: `\ufeff# Hi` was a
paragraph). Kept as it is: Kolen, 2026-12-16 (ickc/pandadown#12).

Deviation 9: **The rule of three, and what a failed closer leaves, go by the
delimiter runs' lengths.** The spec's algorithm keeps, for each kind
of closer (its character, whether it also opens, its run's length
modulo 3), how far down no opener is worth trying. commonmark-hs keeps
that by what is *left* of the run, and gives a matched element its
opener's place, so a closer partly used stops at another closer's
mark: `a****r***a` is `a**<strong>r</strong>*a` for pandoc 3.14
(3.10.2 read it as the spec: a regression), and
`a*<em><strong>r</strong></em>a` for pandadown and commonmark.js;
`q**y a* b **c***` likewise. Smart quotes are matched by the same
algorithm: `""~"-""/` nests two quotations.

Deviation 12: **A fenced div's closing fence closes the innermost open div that
the line reaches**, through the containers it goes on in (a block
quote's `>`, an item's indentation), as every CommonMark container
ends. commonmark-hs holds the fence for any open div inside the one
it could close, one in a block quote that the line has left too, and
then closes nothing: after `::: a`, `> ::: b`, the line `:::` is
text in `a`. And a `:::` that would close a div it does not reach is
no lazy continuation of a paragraph in that div (with the container's
marker it would not be paragraph text): it is a paragraph after the
container.

Deviation 16: **What references copy into a document is bounded** (Kolen,
2026-11-13). pandoc's AST has no reference: a footnote's blocks, and a
reference definition's destination, title and attributes, are copied
to each place that refers to them, and the AST is pandoc's (panir).
What references add is at most **16 times the document's size, and
100 KB always** (`inline::Expansion`); past that a reference is not
one, and stays text (`[^a]`, `[a]`), as in cmark, whose bound is the
document's size or 100 KB. No option sets it (as
the nesting cap: a constant until someone needs another value): in
1,700 real documents (the private corpus's 1131, pandoc's manual, changelog and
docs, the 583 READMEs and changelogs of the crates in cargo's
registry; 17 MB) references add 0.5% to 4.5% overall and at most
0.56 times a document (a changelog whose every issue number is a
reference link); a reference used once copies what the document
already holds, so only a text made of little but repeated references
to long definitions comes near, and at 16 times it needs labels a
sixteenth of their destinations' length. None of those documents
reads differently.

## Safety

- `#![forbid(unsafe_code)]` in pandadown.
- Dependencies:
  - panir: serde and serde_json;
  - unicode-normalization (NFC);
  - optionally saphyr-parser (YAML): no `unsafe` of its own, but its ring
    buffer, arraydeque, has some. It's the `yaml` feature (on by
    default), so `--no-default-features` gives a dependency tree whose own
    code has no `unsafe` beyond serde_json and std.
- No panics on any input (the robustness tests).
- No unbounded recursion: the nesting caps above. The YAML reader has its
  own cap (64).
- No output out of proportion to the input: what references copy is
  bounded (deviation 16), a pipe table's short rows are filled with at
  most 200,000 cells, those of all the document's tables with 200,000
  and one for each byte of its text (in a grid table's cell or a
  metadata value, 4 for each of its bytes), and YAML's aliases add at
  most 100,000 nodes and characters to a metadata block (pandoc's own
  limit since 3.13: ten lines of ten aliases each to the line before are
  10^10 nodes from 500 bytes, which took all the memory there was; past
  the limit the block is no metadata, as any YAML that pandoc refuses;
  the blocks of the files after the first share one limit).

## Performance and memory: realistic expectations

- **Time: linear**, on everything tested (above).
- **Throughput** on the 12 MB changelog, single thread, HTML out:

  | format | pandadown | pandoc | |
  |---|---|---|---|
  | commonmark | 0.21 s | 7.2 s | 34× |
  | commonmark_x | 0.26 s | 9.5 s | 37× |
  | gfm | 0.33 s | | |
  | pfm | 0.31 s | | |

  That's about 50 MB/s (`examples/bench.rs`; 2026-10-17). cmark runs at
  hundreds of MB/s. The pfm writer, from the AST read (`bench md`, `bench
  wrap`): 0.56 s preserved, 0.68 s wrapped, half of it reading each
  block's text back. The tuning so far:
  - no allocation per token in the tree builder, and melding decided by
    reference;
  - NFC line by line (one combining mark used to send all 12 MB through
    the normalizer);
  - a table of the bytes that matter;
  - panir's `Text` (2026-10-01): a string of up to 22 bytes, as nearly
    every word is, is not on the heap; 8–12% faster, a whole AST 16%
    smaller. Before it, the allocator was 30% of the time. Its price:
    reading one checks its UTF-8 again (safe Rust has no other way from
    bytes to a `&str`), about 5% of the time;
  - 2026-10-17: pfm's abbreviations looked at every `Str` (now only one
    ending in `.` before a space: pfm 20% faster); the writer copied
    each block's inlines to count or compare them, and the document for
    its headings (now panir's `Visit`, which reads in place: 20% faster,
    a tenth less memory). End to end, 12 MB of pfm to pfm: 1.17 s to
    0.86 s preserved, 1.38 s to 1.01 s wrapped. What is left is spread
    out (building `Str`s, `text_pieces`, the allocator), as before.
  - 2026-11-06, measured in instructions (callgrind, deterministic where
    this machine's clocks vary by 10-20%), 1 MB of prose to HTML: gfm
    372M to 249M (bare autolinks were looked for at every word, each word
    decoded three times: now a URL only at `w`, `h` or `f`, an email only
    before the last `@`; tex_math_gfm's walk over every inline only where
    a code block was made, its inline math made by the parser),
    commonmark 213M to 183M, commonmark_x 254M to 222M, pfm 304M to
    275M; the writer 17-19%. A `Str` made from `&str`,
    not a `String` that `Text` copies inline and frees (most words);
    lines found with memchr; NFC checked line by line; the special-byte
    table built from groups; the writer copies a plain word whole, not
    a character at a time. What is left: the allocator, copying, `Text`'s
    UTF-8 check on every read (the price of no `unsafe`), escaping.

  - 2027-01-01, the same counts on 1 MB of prose, after pfm's new base,
    source_syntax and the writer's formatting: HTML as in November
    (commonmark 188M, commonmark_x 226M, gfm 269M; pfm 233M, where it was
    274M), memory the same. The pfm writer 537M, 10% more than on
    2026-12-19: about half for the formatter's choices, which read more
    of the text back, half for source_syntax's labels.

  As wasm (`js/pandadown.mjs`, Node), the speed is the same: 0.6 MB in 13 ms.

  Against Rust's CommonMark libraries, on the same 12 MB as CommonMark to
  HTML (their HTML is CommonMark's, not pandoc's):

  | | time | peak memory | what it builds |
  |---|---|---|---|
  | pulldown-cmark 0.13 | 0.05 s | 82 MB | no tree: events, borrowed strings |
  | comrak 0.40 | 0.16 s | 257 MB | an arena tree |
  | pandadown `markdown_to_html` | 0.20 s | 117 MB | pandoc's AST, a block at a time |
  | pandadown `parse` + `to_html` | 0.22 s | 276 MB | pandoc's whole AST |
  | pandoc 3.12 | 7.2 s | 1.5 GB | pandoc's AST |

  `bench/` (2026-11-06) makes this comparison again, reproducibly: on
  texts in the repository (its docs, the CommonMark spec), with
  markdown-rs and markdown-it too, CommonMark and GFM, HTML and each
  one's tree, time and peak memory (bench/README.md). Its findings agree
  with the table above: pulldown-cmark 3-6× pandadown's speed (at about
  2.5× the input in memory), comrak 1.3-1.5× (at 8-10×, where pandadown's
  `markdown_to_html` takes about 4×), markdown-it about 0.7×; and
  markdown-rs, about 10× slower than pandadown on 1 MB, is superlinear:
  10 MB take it about 55 s.

  **Realistically:**
  - pulldown-cmark's speed is out of reach while pandadown's output is
    pandoc's AST, built of owned strings and `Vec`s.
  - comrak's speed is within reach: it is about 1.25× faster now.
  - Linear time and bounded stack hold everywhere. Memory is linear, and
    small when streaming.
- **Memory: linear, not constant.** Constant memory isn't possible for
  markdown. A link can use a reference defined at the end of the document,
  so the whole document has to be read first, and so do footnotes and
  heading identifiers. What is possible:
  - `markdown_to_html` and `markdown_to_json` hold the input, the block
    tree (its raw text is about the input's size) and the AST of **one
    top-level block** at a time. For the 12 MB changelog, HTML peaks at
    117 MB and JSON at 168 MB, where pandoc takes 1.5 GB. The JSON is
    byte-identical to pandoc's.
  - `parse` returns the whole AST: about 23× the input, 276 MB for the same
    file. Before panir boxed its struct variants it was 80× (981 MB), and
    before its `Text` 29× (345 MB).
  - Streaming the input itself (two passes: references first, then blocks)
    would make memory proportional to the largest block. That's possible
    later if needed.

## Which reading wins: pfm on commonmark_x's base (Kolen, 2026-12-16)

**pfm (pfm 1.0 since 2026-12-19) is commonmark_x as pandoc reads it,
plus pandoc's markdown's extensions that commonmark_x lacks**, each written as a commonmark-style
extension with its spec (Kolen, 2026-12-16). Before, pfm was pandoc's
markdown read by CommonMark's rules, with markdown's dialect and AST
("Phase 3" below, the rule of 2026-10-16: history now). Why one base:
pandoc's author has said he means to replace the markdown reader's parser
with a commonmark core, so commonmark_x is where both of pandoc's readers
are heading; and two authorities for the same syntax (CommonMark's specs
and markdown's dialect) made each difference a choice, where one base
makes it a fact that pandoc's commonmark_x settles, black box.

**The reading rule:**
1. commonmark_x as pandoc reads it: CommonMark's spec, commonmark-hs's
   extension specs (`tests/data/ext/`), and commonmark.js where
   commonmark-hs contradicts CommonMark's spec (the register's
   entries that say so).
2. For markdown's extensions that commonmark_x lacks (citations, raw
   TeX, grid tables, line blocks, example lists, inline notes, native
   divs and spans, title blocks...): pandoc's syntax, specified as a
   commonmark extension (blocks before inlines, local rules, no
   backtracking).
3. pandoc's markdown exactly, only where the first two leave a question
   open.
4. Linear time over all.

The AST follows the syntax: where both read the same syntax, pfm builds
commonmark_x's AST ("The AST conventions" below); where an extension of
markdown's makes nodes of its own (citations and their note numbers,
notes, grid tables, line blocks, example lists, raw TeX), they are as
pandoc's markdown makes them.

**The dialect is CommonMark's.** A list, an ATX heading, a block quote, a
thematic break, a fenced div, a footnote's definition and an HTML comment
or block interrupt a paragraph (a list only when it starts at 1);
escapes are CommonMark's. Two readings of a backslash are markdown's
(Kolen, 2026-12-19; DEVIATIONS.md, 69 and 70), both what pandoc's
markdown documents rely on, and both meaning what nobody would mean by
CommonMark's visible backslash: `\ ` is a no-break space
(escaped_spaces, pfm's own, on: in text, not in a destination, a title
or an attribute), and a backslash at the end of a paragraph, a heading
or a table's caption is a line break (escaped_line_breaks, on;
`![x](y.png) \` keeps an image out of a figure). The writer writes a
backslash there as `\\` and such a break as `\`. The
four dialect extensions of markdown stay, under their names, as switches,
with commonmark_x's behaviour as pfm's default:
lists_without_preceding_blankline on; blank_before_header,
blank_before_blockquote and all_symbols_escapable off. So
`pfm+blank_before_header+blank_before_blockquote-lists_without_preceding_blankline+all_symbols_escapable`
reads an old pandoc document's blocks as markdown does. Markdown's other
dialect behaviours went (a thematic break, a div's fence, a note's
definition or a comment that did not interrupt a paragraph; a `$$` line
as a fence; a paragraph's kept
indentation), with their code.

**Attributes are commonmark_x's** (`attributes`, on in pfm): after any
inline (a span with `wrapper="1"` around one whose node has no
attributes) and as a line of attributes before a block, as pandoc's
commonmark_x reads them; one syntax (pfm's own attribute parser went: no
`{}`, no single quotes, a class may start with a digit). Markdown's four
names (header_attributes, fenced_code_attributes, inline_code_attributes,
link_attributes) stay accepted: with `attributes` off they give
markdown's narrow positions. Where attributes meet pfm's own syntax (a
table's caption keeps its attributes, citations, bracketed spans, raw
TeX's `\cmd{...}`, math, `{=format}`, title blocks):
`tests/data/pandoc/attributes.md`, an example for each, checked against
pandoc's commonmark_x where it has the syntax.

**Kept from markdown on purpose (what pandoc's markdown documents rely
on):** pandoc's heading identifiers (auto_identifiers: markdown's recipe
and uniqueness; gfm_auto_identifiers available); implicit_figures on (as
commonmark_x's extension makes them: of a `Para` only, `alt` and
`latex-placement` left on the image); native_divs and native_spans;
raw_tex, tex_math_dollars and markdown's other defaults that commonmark_x
lacks; fancy_lists' `#.` items and startnum. commonmark_x's own defaults
are on too: alerts, attributes, emoji, task_lists and the rest
(`tests/data/pandoc/EXTENSIONS.md`, kinds and defaults).

**Metadata at the top of each file** (Kolen, 2026-12-16): `pandadown
a.md b.md` in pfm reads a YAML block at the start of each file (where
`join_files` says it begins; stdin is one file), a later file's keys
replacing an earlier one's, as pandoc's markdown merges them; the
block's lines are left blank, so lines keep their numbers. Nowhere else:
pandoc's markdown reads a block anywhere, its commonmark_x only at the
top of the first file, and the CommonMark flavours keep that
(DEVIATIONS.md, 26).

**What went** (code deleted where it was only markdown's): smart's
no-break space after `Mr.`, `p.` and the rest (and the abbreviation list
with its generator); markdown's `Plain`/`Para` choice and item
tightening; percent-encoding of destinations; autolinks' `uri` and
`email` classes; trimming of link text and `$` math; entities as part of
their word; the fenced code language's lowercasing and renaming; task
boxes in definitions; pipe tables' widths from long rows and markdown's
cell rules (a `|` in code or math splits a cell now; a header of empty
cells is a header); bracketed spans' `SmallCaps`/`Underline` (native
spans keep them); figures from a `Plain`.

**Oracles.** pfm's specs' expected outputs still come from pandoc, never
by hand (`scripts/gen_expected.py`): an example of syntax commonmark_x
reads takes `pandoc -f commonmark_x` (pandoc's identifiers made by
reading the headings' text back with markdown); an example of markdown's
extensions takes `pandoc -f markdown` with pfm's dialect, on input both
read alike (dialect-neutral), or is a marked deviation. `tests/pfm_vs_commonmark.txt`
fell from 210 cases to 2 (pandoc's identifiers, kept on purpose).
`scripts/difftest.py --against commonmark_x` holds pfm against pandoc's
commonmark_x on random documents of commonmark_x's syntax: 0 of 3,000
differ on seeds 1, 2 and 3.

### The AST conventions (2026-12-16)

Where pfm reads syntax pandoc's markdown also has, it builds commonmark_x's
AST, and markdown builds its own. Each such difference is a convention,
with a normaliser in `scripts/conventions.py` that brings both ASTs to one
form; `check_writer.py`, `diffclass.py` (the class `conventions`) and the
corpus measurements compare up to them. One each:

- `plain_para`: `Plain` or `Para`: markdown decides by what follows a
  paragraph and by a list's items as a whole, commonmark_x by a list's
  tightness.
- `autolink_class`: an autolink's class: markdown's `uri` or `email`,
  commonmark_x's none.
- `url_encoding`: a destination as written (commonmark_x) or with
  whitespace and ``<>|"{}[]^` `` percent-encoded (markdown).
- `code_spaces`: a code span's ends: markdown drops every space there,
  CommonMark one at each end when both have one; a raw code span keeps
  its spaces and line endings in commonmark_x, markdown makes the line
  endings spaces.
- `pipe_escapes`: a `\|` in code or math in a pipe table's cell:
  commonmark_x drops the backslash, markdown keeps it.
- `raw_line_ending`: a raw block's final line ending: commonmark_x keeps
  it, markdown not.
- `link_text_ends`: a link's or an image's text (and so an implicit
  figure's caption): markdown trims spaces and breaks off its ends.
- `title_lines`: a title over lines: markdown makes each line ending a
  space, commonmark_x keeps it.
- `math_ends`: `$` math's text: markdown trims it, commonmark_x not; and
  a line's indentation inside it: markdown keeps it, commonmark_x strips
  it as it does every paragraph line's. TeX reads both the same.
- `code_classes`: a fenced code block's language: markdown lowercases it,
  renames `c++` and `objective-c` and puts it before the attributes'
  classes; commonmark_x keeps it as written, after them.
- `implicit_figure`: an image alone in a paragraph is a figure in
  commonmark_x only from a `Para`, in markdown from a `Plain` too.
- `figure_alt`: markdown takes an image's `alt` attribute for the
  figure's description and `latex-placement` for the figure's;
  commonmark_x leaves both on the image.
- `small_caps`: a bracketed span of class `smallcaps`, `underline` or
  `ul` (or a small-caps style): markdown makes `SmallCaps` or
  `Underline`, commonmark_x a `Span`.
- `task_boxes`: markdown reads a task box in any list's item and in a
  definition, from the item's text; commonmark_x only in a bullet
  list's item, from the source.
- `empty_head`: a pipe table's header of empty cells: no head in
  markdown, a row of empty cells in commonmark_x.
- `raw_tex_indent`: raw TeX over a paragraph's lines: markdown keeps the
  lines' indentation, commonmark_x's paragraph has none.
- `text_runs`: an entity's character is part of its word in markdown (a
  space too), and markdown's smart puts a no-break space after its
  abbreviations; commonmark_x does neither.
- `dashes`: a run of hyphens under smart: commonmark_x splits it into
  dashes of one kind where it can (`----` two en dashes), markdown
  greedily (`—-`).

### The writer on the new base (2026-12-16)

pfm's writer writes for the new reading: its text read again by pfm gives
the same AST (a fixed point), and that is all it writes for: attributes
go wherever commonmark_x's `attributes` reach (`x{.a}` on any inline, a
line before any block), a heading or a quote needs no blank line before
it in a tight item, and two bullet lists are apart by their bullets.
`SmallCaps` and `Underline` are the `<span class=...>` pfm reads; a span
or a div with no attributes is `<span>` or `<div>` (`[x]{}` is no span,
and `::: {}` a div of class `{}`). Until 2026-12-22 the text also kept
free of what pandoc's markdown reads otherwise (pfm 1.0's second
promise, "pfm 1.0: what is promised").

### Backslashes kept from markdown (Kolen, 2026-12-19)

Two of markdown's readings of a backslash came back to pfm, each an
extension on in pfm and unknown to the CommonMark flavours, which keep
commonmark_x's reading (DEVIATIONS.md, 69 and 70). Both are what pandoc's
markdown documents rely on, and both replace a CommonMark reading (a
visible backslash) that nobody means. The cases, each black-box against
pandoc 3.14's markdown and with a spec example
(`tests/data/pandoc/escaped_spaces.md`, `escaped_line_breaks.md`):

- **`\ ` is a no-break space** (escaped_spaces, pfm's own: pandoc has no
  name for it, its markdown reads it by all_symbols_escapable, which
  stays a switch, off, for the rest). In text only: a code span, math,
  raw HTML's attributes, a link's destination and title and an
  attribute's value read a backslash and a space, as CommonMark (pandoc's
  markdown makes a plain space of it in a title or an attribute, and
  `%20` in a destination; neither is a no-break space, and keeping
  CommonMark's reading there keeps the extension small). Before a line
  ending it is a no-break space and a soft break (`\ ` and two spaces:
  a hard one). At a paragraph's or a heading's end it stays, as in
  pandoc's markdown, though CommonMark trims a block's final spaces: an
  escaped space is text, not trailing whitespace, and `5\ ` reads the
  same at a line's end as anywhere (djot makes a backslash of it at a
  block's end; a file whose trailing spaces an editor strips reads a
  backslash, then a line break by the next rule). At a pipe table
  cell's end it goes with the cell's spaces, as in pandoc's markdown
  (the cell is trimmed before it is read). Several in a row are as
  many no-break spaces; `\\ ` is a backslash and a space, `\\\ ` a
  backslash and a no-break space. A tab is spaces before the text is
  read (`--tab-stop`), so `\` and a tab is a no-break space and what is
  left of the tab, as in pandoc. Emphasis flanks by CommonMark's rules on
  the source, so `*a\ *b` is no emphasis (pandoc's markdown: emphasis),
  one more of commonmark_x's dialect.
- **A backslash at a paragraph's end is a line break**
  (escaped_line_breaks, markdown's own name: in pandoc's markdown it
  turns off both readings of a backslash before a line ending; in pfm,
  off, CommonMark's break mid-paragraph stays). Where pandoc's markdown
  reads it so: a paragraph's end wherever the paragraph is (a list
  item's, a block quote's, a note's, a div's, a grid table cell's), an
  ATX or setext heading's end, a table caption's end. Not a line block's
  line, a definition's term, a pipe table's cell, nor a metadata value
  of one line (its text has no line ending after the backslash), where
  pandoc's markdown reads a backslash too. The spaces before the
  backslash go (`![x](y.png) \` is an image and a break, which keeps it
  out of a figure); an even run of backslashes is text. In the reader it
  is a line ending put after the block's text, which the inline parser
  reads as CommonMark's break (`block_text` in `convert.rs`).
- **The writer**: a backslash before a space or a line ending or at a
  block's end was escaped already (`\\`); a line break at the end of a
  paragraph, a heading or a caption is written `\` with no line ending
  after it (before, `\` and a line ending, which made a list's item
  loose and a heading a setext one). Pinned in
  `tests/data/writer/escaping.md` and `pfm.md`.
- **A no-break space written `\ `** (Kolen, 2026-12-19): with
  escaped_spaces (or all_symbols_escapable) on, the writer writes a
  no-break space in text as `\ `, which is how pandoc's markdown
  documents spell it (`p.\ 18`), where `&#xA0;` was written before. It
  stays `&#xA0;` wherever `\ ` would not read back or would be fragile:
  before a space, a line ending or a block's end (an editor that strips
  trailing whitespace would leave a final `\`, a line break; wrapping
  may end a line at the next space), at the end of an inline's text (a
  closing delimiter after the space would not flank), at a pipe table
  cell's end (the cell is trimmed before its escapes are read), and in
  the CommonMark flavours. Before another inline (a citation, emphasis,
  math) it is `\ `: each is written beginning with a character that is
  not whitespace. Pinned in `tests/data/writer/escaping.md`. Measured
  against main: `check_writer.py` the same (463 of 500 spec inputs, 466
  of 500 wrapped, 991 of 996 of the private corpus), the random pfm
  round trip the same 9 of 100,000.

### Measured (2026-12-16)

- Random documents, seeds 1, 2 and 3, 3,000 each: against pandoc's
  commonmark_x 0 differ; against pandoc's markdown 27, 15 and 24 (85, 77
  and 87 before), none unexplained (DEVIATIONS.md, "Random and real
  documents").
- The private corpus (974 files): 499 differ from pandoc's markdown (70
  before), all explained, 293 only by the conventions. Between the old
  build and the new, 488 read otherwise: 325 by the conventions only, 63
  in their inlines, 100 in their block structure (the dialect: listed
  privately, to be rewritten so that both readers agree).

## Phase 3: pfm, pandoc's markdown on CommonMark (decided 2026-10-02)

**What pandadown is for.** Markdown parsing first; *a* useful HTML is good
enough. pandadown doesn't compete with pandoc's writers; its special case is
a text editor. Where pandoc's HTML is unhelpful in that setting,
pandadown's may differ, documented.

**A format, `pfm`** ("pandoc-flavored markdown", as `gfm` is GitHub's):
pandoc's `markdown` with the same 74 extension names, the same 47 on by
default and the same `+ext`/`-ext`, but read by CommonMark's rules plus a
written spec for each extension. pandoc rejects these extensions for its
CommonMark reader, so the oracle is `pandoc -f markdown+...`, trusted where
the two dialects agree; where they don't, the spec decides and the case is
a recorded deviation (as for CommonMark: spec over pandoc).

**One spec per extension**, `tests/data/pandoc/EXT.md`, in the CommonMark
spec's format (prose, then examples), run by the existing harness; the
expected outputs are generated from pandoc, never written by hand, except
for marked deviations (the output we expect and why). Examples come from
the MANUAL, pandoc's `test/command/*.md` and `test/*.txt`, then from
differential testing restricted to the extension's syntax. Every one of
the 74 extensions gets an entry, of one of three kinds: new syntax (a full
spec); already in CommonMark or commonmark_x (the equivalence stated); a
rule of pandoc's own dialect (made on top of CommonMark where it means
something, e.g. blank_before_header; else accepted and inert, with the
reason). A table generated from the test run (per extension: kind,
examples, passing, deviations) is how progress is tracked.

**The 74, by kind** (`tests/data/pandoc/EXTENSIONS.md`, 2026-10-02): 26
new, 31 that pandadown already reads for commonmark_x (`cmx`: markdown's
differences recorded), 7 CommonMark already does (`same`), 6 dialect rules
(4 applied: all_symbols_escapable, blank_before_blockquote,
blank_before_header, and lists_without_preceding_blankline when off; 2
inert), 4 out of scope.

**Which reading wins (Kolen, 2026-10-16; replaces the rule of
2026-10-02, "where markdown reads a `cmx` extension differently, pfm takes
markdown's"; itself replaced on 2026-12-16 by "Which reading wins: pfm on
commonmark_x's base", above, and kept here as history):**
1. CommonMark, wherever it says how to read something: the CommonMark
   spec, and the specs of the extensions commonmark-hs already has
   (`tests/data/ext/`; task lists are GFM's). These are CommonMark's
   trajectory.
2. For syntax CommonMark has no spec for, pandoc's syntax, read in
   CommonMark's way where that applies (blocks before inlines, local
   rules, no backtracking).
3. pandoc's markdown exactly, only where the first two leave a question
   open.
4. Any of these gives way to linear time.

This is about syntax. Where both read the same syntax, pfm still builds
markdown's AST (identifiers, `Plain` or `Para`, note numbers, a link
text's spaces: decided 2026-10-02). Where pandoc's markdown reads a
`cmx` extension differently and a spec decides, the spec wins and the
difference is a recorded deviation. Example: smart puts a non-breaking
space after `Mr.`, `p.` and pandoc's other abbreviations in markdown;
commonmark-hs's spec says nothing about it, so pfm does (it is in every
citation locator). Dashes: the spec splits `----` into two en dashes,
pandoc's markdown reads `—-`; pfm follows the spec. Where CommonMark's
own implementations disagree with commonmark-hs's spec, commonmark.js
(the reference implementation) is CommonMark: an unmatched `"` that
cannot open is a right quote (Upstream issues 4).

**smart_x (pfm's own, on; Kolen, 2026-10-16):** an unmatched quote right
after a digit is a prime, `"` `″` and `'` `′` (not a `'` before a letter,
`70's`; not a run of two, `28''`), as WordPress's `wptexturize`. Quotes
that pair are untouched, so an inch mark that pairs with an earlier quote
stays a quote, the price of keeping `He said "it costs 33"` right. A
constant-time look at the character before and after each quote left
over; off, smart's `”` and `’`. (Found in the private corpus.)

**How far the oracle is from CommonMark (measured 2026-10-02).** On the 652
spec examples, pandoc 3.12's `markdown` (its new extensions off, the shared
ones on) and `commonmark` (with commonmark_x's) disagree on 219: HTML
blocks, setext and ATX headings, lists, emphasis, links, escapes... pfm
follows CommonMark on all of them. So `-f markdown` is an oracle only for
an example that is *dialect-neutral*: with the extension off, both read it
the same (smart off on both sides). `pixi run gen-expected --fill` checks
every example and writes pandoc's HTML into the spec; an example that is
not neutral must be read by hand and marked `example checked` (pandoc is
right by pfm's rules) or `example deviation` (with a third section: input
that pandoc reads the way pfm reads the first, so even a deviation's
expected output is pandoc's, never hand-written).

**Citations: spec written (2026-10-02)**, `tests/data/pandoc/citations.md`,
38 examples from the MANUAL, `test/markdown-citations.txt` and pandoc's
reader. All neutral but one (checked: citation brackets act as link
brackets, so emphasis does not cross them, as in pandoc). One deviation: a
link reference definition whose label is a key (`[@a]: /u`) is a
definition, as in CommonMark (pandoc reads a citation and text); Kolen
agreed, 2026-10-02. Two things
are not syntax but must match pandoc's AST: the `Cite`'s text (its source,
but `@key` for a bare author-in-text key, braces dropped), and
`citationNoteNum` (a counter in document order over citations and notes;
a note's citations take its number; a bracketed citation reads it after its
suffix), which is a pass over the AST after parsing. pandadown's HTML writer
already writes all 38 from pandoc's AST. The private corpus's citations
are all of the forms in the spec.

**Decided per extension (Kolen, 2026-10-02):**
- **raw_tex: in.** `RawInline`/`RawBlock "tex"` as pandoc; HTML as pandoc's
  with MathJax: math environments (`align`...) become display math, other
  raw TeX is dropped. Quirks for the spec: a bare command takes the space
  after it (`\foo `), one with arguments doesn't; pandoc splits a paragraph
  at a block-level command (`\section*{x}`, `\begin{x}`) mid-line; an
  environment may contain blank lines (a block from `\begin{env}` to its
  `\end{env}`, like CommonMark's `<pre>` blocks).
- **latex_macros: the AST of `markdown-latex_macros`** (`\newcommand` stays
  a `RawBlock tex`, math is not expanded). **HTML: the definitions are
  emitted for MathJax** (pandoc drops them, so MathJax never sees them and
  `$\R$` breaks): a deviation from pandoc's HTML, on purpose.
- **native_divs, native_spans: in.** CommonMark already reads `<div ...>`,
  markdown, `</div>` (with blank lines) as raw blocks around blocks, and
  `<span ...>`...`</span>` as raw inlines around inlines; these extensions
  fold matched pairs into `Div`/`Span`. The parse is CommonMark's; only the
  AST changes. (Unmatched tags, and a span that crosses emphasis, for the
  spec.)
- **markdown_in_html_blocks: out of scope.** It replaces CommonMark's rule
  for HTML blocks (a block-level tag starts raw HTML that ends at a blank
  line) with pandoc's (markdown between matched tags). With it off, pfm
  reads HTML blocks as CommonMark does.

**A real-documents corpus**, never committed: about 1,100 of Kolen's own
documents ("the private corpus"), read in place by `scripts/difftest.py
--real` (and the other scripts' `--real`), differences under `target/`;
only counts from it are recorded. It uses most of pfm's syntax: fenced
divs, citations, footnotes and inline notes, pipe tables, macro
definitions, raw TeX, raw HTML.

**The `pfm` format (2026-10-02; its attributes, smart and dialect are
commonmark_x's since 2026-12-16: "Which reading wins: pfm on
commonmark_x's base").** `Extensions` knows all 77 names (the
union of markdown's 74 and commonmark's 30) and the dialect: `pfm` has
markdown's 47 defaults, and, as pandoc, each format refuses names it lacks
(`pfm+attributes`, `commonmark+citations`). An extension not read yet is
accepted and does nothing. Where pandoc's markdown reads a shared extension
differently, pfm reads it as markdown does:
- **Attributes** are markdown's four: header_attributes,
  fenced_code_attributes, inline_code_attributes and link_attributes
  (attributes after code, a link or an image only); commonmark's
  `attributes` (attributes on anything, attribute blocks) is not pfm's.
- **Identifiers**: auto_identifiers is pandoc's recipe (lowercase; keep
  letters, digits, `_-.`; words joined by `-`; drop what comes before the
  first letter; `section` if empty), unique against every id so far,
  explicit or not, by `-1`, `-2`... (as pandoc's markdown, not
  commonmark-hs's counters); with gfm_auto_identifiers, gfm's recipe.
- **smart** puts a non-breaking space after an abbreviation (the 80 of
  pandoc's `abbreviations` data file, which its command uses, not the
  library's 28) followed by a space, unless a citation or a note follows.

**Citations: implemented (2026-10-02)**, all 39 examples (the 39th, added
later, is a fix: the bracket scan asked for code spans ahead of the parser
and spoiled its lookup, which now searches instead of moving a cursor). How (`src/cite.rs`, `src/inline.rs`):
- At `[` (after footnote references and wikilinks): find the matching `]`
  (one pass per paragraph, skipping escapes and code spans); unless a link
  destination, a span's attributes or a reference (`[`, not `[^`) follows,
  read the contents again as inlines in which a key is a bare citation, and
  split the top level into items at `;` (in `Str`s; a `;` inside code or
  emphasis does not split): prefix, key, suffix. A citation if every item
  has its key. The citation is then a token, so emphasis does not cross
  its brackets, as a link's.
- At `@`/`-@` not after a letter, digit or `.`: the key; then brackets on
  the same or the next line, not followed by `[`, `(` or `{` and not a
  reference link, are either more citations (`@a [@b]`) or a suffix and
  more (`@a [p. 3; @b]`).
- Inside a bracket's contents, keys never take brackets after them and
  brackets are never citations: one level of re-reading. With a budget
  (4 bytes re-read per byte of the paragraph, plus 1 KiB), the work stays
  linear (five pathological inputs).
- Note numbers: a pass over each top-level block, after parsing (it
  streams), in document order (Kolen, 2026-12-16: an inline link's text
  counts as a reference link's does; pandoc's markdown forgets it,
  DEVIATIONS.md, 58). An implicit figure's image shares its caption's
  numbers. (2026-11-22, the clean room: in pandoc 3.14 only an inline
  link forgets;
  `cleanroom/contracts/note-numbers.md`.)

On the private corpus, leaving out the files that use what pfm does not
read yet (inline notes, simple, grid and multiline tables, line blocks,
example lists): of 312 citations, 297 are pandoc's exactly, note numbers
included. The other 15 are in one file, and all trace to one image whose
destination has spaces: pandoc's markdown allows that, CommonMark does not,
so pfm reads no image there (and the image's copy of the caption's
citation is missing). **Decided (Kolen,
2026-10-02):** CommonMark's syntax, as open question 8 (write
`<my file.pdf>`); a deviation in `core.md`. What pfm does take is the
AST: pandoc's markdown percent-encodes whitespace and `<>|"{}[]^`` ` ``
in every destination, and so does pfm (`scan::percent_encode_destination`).

**pandadown as pandoc's reader (2026-10-02):** `pandoc/pandadown.lua`, a
custom reader that pipes the input through `pandadown -f pfm... -t json` and
hands pandoc the AST (`pandoc.pipe`, `pandoc.read(json, 'json')`). It
declares markdown's 74 extensions with their defaults, so `-f
pandadown.lua+mark-smart` works, and passes `--tab-stop`. With `--citeproc`
the output is pandoc's: this is how pandadown gets citeproc without
reimplementing it (a CSL processor, bibliography formats and pandoc's
integration: as large as pandadown, and its output would have to match
pandoc's quirks). For a live preview, an editor can render `Cite` nodes
with citeproc-js or hayagriva, as math is left to MathJax. `pixi run
test-lua` (in CI, Linux, with pixi's pandoc 3.12.1) checks every pfm input
through pandoc, and `--citeproc`'s HTML against pandoc's own reader.
Not passed on: `--abbreviations` files.
The input files' names are (2026-12-25): the command takes
`--source=LINE:PATH` for text on standard input that is files already
joined, which is what pandoc tells a custom reader (and libpandoc a
registered format's: libpandoc-js) of its sources. LINE is `Source`'s
`first_line`; pandoc's sources each end with a line ending, so their lines
add up to where the next begins.

**Inline notes (2026-10-02)**, `tests/data/pandoc/inline_notes.md`, 16
examples. `^[` pushes the `^` (a superscript delimiter, or text) and a
bracket marked as a possible note. At its `]`, if no `(`, `[` or
attributes follow (pandoc's condition), it is a note: emphasis inside is
matched, the `^` is dropped, and the contents become `Note [Para ...]`.
Otherwise the bracket goes on as any other (link, span, text) and the `^`
stays what it was. So a note is a bracket as a link is: emphasis and quotes
do not cross it, code spans and autolinks come first, and it nests (links
in notes, notes in links, notes in notes) without re-reading anything, in
linear time. A note comes before a reference link and a footnote reference
(`^[a]` with `[a]` defined, `^[^1]`), as in pandoc. In a run `^^[`, the
last `^` is the note's. One deviation: pandoc reads a superscript from its
first `^`, so in `H^2^[n]` the second `^` closes it and `[n]` is text; pfm
matches emphasis after brackets, so `^[n]` is a note (pandoc reads
`H\^2^[n]` as pfm reads it). The HTML writer now numbers a note inside a
note as pandoc's does (from the outer note's number, the inner text
dropped) and puts a backlink in an empty note's paragraph.

**Raw TeX (2026-10-02)**, `tests/data/pandoc/raw_tex.md`, 23 examples; the
oracle for every pfm spec is now `markdown-latex_macros` (pfm expands no
macro). How far raw TeX goes is pandoc's LaTeX reader's business, so pfm
takes rules and data from it rather than reimplementing it
(`src/tex.rs`):
- A command is `\` and letters, an optional `*`, the spaces after it,
  options `[...]` (with spaces and a line ending around them), a dimension
  (`\hspace 3pt`, `\foo1`) and brace groups, which
  nest, take `\` as an escape and `%` as a comment to the line's end.
  `\verb|...|`; `\begin{env}` to its `\end{env}` (nesting); `\end` alone
  and anything unclosed are text.
- How many groups a known command takes (font sizes none, `\emph` one,
  the rest all) and whether it is inline: `src/tex_commands.rs`, generated
  by `scripts/gen_tex_commands.py`, which asks pandoc about each of the
  1153 names in its LaTeX reader (as `ABBREVIATIONS` comes from pandoc's
  data file).
- A raw block: a line, at its container's content with no indentation,
  of commands none of which is inline (macro definitions always qualify,
  with their arguments in any order, over as many lines as their groups
  take); or a non-math environment on its own lines, blank lines
  included; following lines like it join it. It does not interrupt a
  paragraph. The document-level scan for a block, like the paragraph-level
  scans, has a budget (4 bytes per byte, plus 1 KiB) that each scan stops
  at: six pathological inputs, linear.
- Deviations, each with pandoc input that reads as pfm does: pandoc splits
  a paragraph at a block-level environment or command anywhere (pfm: raw
  inline, block structure first); a group over a blank line.
- HTML, as pandoc's with MathJax: a math environment is display math,
  `\ref`/`\eqref` inline math, other raw TeX nothing, and a paragraph
  that writes nothing is not written.

On the private corpus: 176 of the 185 raw TeX nodes pandoc finds are
pfm's; the rest are accent commands with an unbraced argument (`\v i`),
and one definition in a list item. Two dialect rules came
with it (markdown's, so pfm's): display math over lines (`$$` open in a
paragraph) is not interrupted by lines that would start a block (`=`
under it was a setext heading; spec `tex_math_dollars.md`), and a
paragraph's continuation lines keep their indentation for what keeps text
as it is (raw TeX, math, code; spec `core.md`), the inline parser dropping
it elsewhere.

**Native spans and divs (2026-10-02)**, specs `native_spans.md` (8) and
`native_divs.md` (6).
- A `<span ...>` tag is a bracket on the inline parser's stack, as a
  link's `[` is, and `</span>` closes the nearest: emphasis does not cross
  a span (pandoc reads a span as a unit), and spans nest without reading
  anything twice. A link's brackets come first: `]` passes over `<span>`s
  above its `[` (they become raw HTML if the link forms), and a `</span>`
  does not close while a `[` above its `<span>` has its `]` later (the
  paragraph's bracket map from citations). Unmatched tags are raw HTML.
- As pandoc's markdown makes spans (for bracketed spans too, in pfm): the classes
  `smallcaps`, `ul`, `underline` and a small-caps `style` are `SmallCaps`
  and `Underline`.
- `<div>`: CommonMark's HTML blocks; a block that is only `<div ...>` and
  a later one only `</div>`, among the same blocks, fold into a `Div`. At
  the top level this is done as blocks stream out (a div's blocks wait for
  its `</div>`); a `<div>` that does not close closes at the end of its
  blocks, as in pandoc; divs nest no deeper than `MAX_NESTING` in all.
- markdown's raw HTML blocks have no final line ending; pfm's neither.

On the private corpus: all 444 spans pandoc finds are pfm's, and no others.
Divs are another matter: of 265 `<div` tags in it,
pandoc makes 149 divs and pfm 2, because nearly all have markdown on the
very next line, which CommonMark's HTML block swallows as raw HTML
(pandoc reads markdown between div tags even with native_divs and
markdown_in_html_blocks both off). Open question 7.

**Dialect rules and pipe tables (2026-10-02).** Measured on the private
corpus as a whole (`blocks` identical to `pandoc -f
markdown-latex_macros`'s): 569 of 787 files after native divs, then:
- **Interrupting a paragraph** (specs `blank_before_header.md`,
  `blank_before_blockquote.md`, `lists_without_preceding_blankline.md`,
  `core.md`): in pfm a block quote, an ATX heading, a list, a thematic
  break and a fenced div do not interrupt a paragraph; a list does inside
  a list item (a sublist, or the next item), as in pandoc; with
  lists_without_preceding_blankline, anywhere. Fenced code and HTML may.
- **Pipe tables** (spec `pipe_tables.md`): as markdown, without
  table_width_attributes (see "Tables"), a table with a row wider than
  `columns` (72; its cells as written, wide characters two, a column for
  each `|`) gets relative widths from its dividers' lengths;
  the HTML writer writes them as pandoc does (`<colgroup>`, whole
  percents). pandoc's JSON writes these widths as Haskell shows a Double
  (`3.9e-2`), so panir now does too (its Rust generator marks `f64`
  fields), and the JSON stays byte-identical.

After these: 609 of 787 files identical. Then:
- **Plain and Para** (spec `core.md`): a paragraph is `Para` when a blank
  line, fenced code or the end of the document follows it, else `Plain`
  (in a list item before a sublist, or before HTML that interrupts it);
  each list is then made tight or loose as a whole, as pandoc does. This replaces
  CommonMark's per-list tightness in pfm (the block tree's
  `last_line_blank` says what follows a paragraph).
- **HTML comments** (and processing instructions, declarations, CDATA) do
  not interrupt a paragraph: raw HTML in it, as in markdown.
- **Task lists** (spec `task_lists.md`): the box is read from an item's
  inlines after parsing (`[ ]`, `[x]`, `[X]`), in any list; task items do not start a list
  of their own.

**More of markdown's readings, from the private corpus (2026-10-02)**:
a `|` in code, `$` math or an HTML tag does not end a pipe table cell, and
a pipe table's header of empty cells is none; an implicit figure's `alt`
attribute is the image's description and `latex-placement` the figure's;
a hard line break at the very end of a list item's text stays (pandoc
reads an item's text again on its own). The private corpus: 660 of 787
files identical. What is left is mostly HTML (open question 7) and
choices of CommonMark's on purpose: emphasis flanking (CJK, `**a **`),
a bullet of another character starting a new list, an indented ATX
heading, lazy lines of a list in a block quote.

**The extensions off by default (2026-10-02)**, a spec each: mark
(`==`, delimiter rules, in twos), short_subsuperscripts (an unmatched
`^`/`~` before letters and digits), tex_math_single_backslash and
tex_math_double_backslash (with `\text{}`; since pandoc 3.12.1 groups
and comments too: see "Backslash math" below),
old_dashes, ignore_line_breaks, spaced_reference_links,
mmd_header_identifiers, abbreviations (definition lines dropped),
mmd_link_attributes, mmd_title_block (after the pandoc title block, as
pandoc tries them). With them a rule of markdown's for superscript and
subscript, which are on: no spaces between the delimiters. With this, all
74 extensions are read, or decided against (markdown_in_html_blocks,
markdown_attribute, literate_haskell, gutenberg). One deviation: mark
closes by CommonMark's rules where pandoc's does not (`==a == b==`).

**Title block (2026-10-02)**, spec `pandoc_title_block.md` (`src/title.rs`):
the `%` lines at the very top, read before YAML front matter (which may
follow it); its values win over YAML's. A title's inlines are read with
no references (pandoc's would see the document's: a deviation only for a
link by reference in a title).

**Grid tables (2026-10-02)**, spec `grid_tables.md`: `src/grid.rs` ports
the `gridtables` package (0.1.1.0, MIT) that pandoc reads them with:
cells traced from corners along their borders (row and column spans),
`=` separators for header and footer, colons for alignments, widths from
the columns over 72 (without table_width_attributes). A character takes
doclayout's `charWidth` columns (wide ones two); zero-width ones (combining
marks, controls) take none and go with the character before them, so a
border after `ते` still lines up. gridtables puts them with the character
after, which hides a border right after a mark (a deviation; "Upstream
issues" 1). The recursion that scans right is a loop, and a step
budget (64 per grid character) bounds the tracing, which in `gridtables`
is unbounded on grids of corners that close no cells. A cell's text is
read as a document of its own by a nested converter whose references,
notes and examples are the document's (a `parent` link); cells in cells
nest 8 deep, then a grid table is text. Cells made tight, and the
header normalized, as in pandoc. The HTML writer now writes a cell of
one `Para` with its `<p>`, and the foot right after the last body, as
pandoc's.

**Simple and multiline tables (2026-10-02; dropped the same day, see
"Tables" below)** were read as pandoc's markdown reads them. Found on the way: pfm's unique identifiers searched
`-1`, `-2`... from 1 for each heading, which made many alike headings
quadratic; each base now resumes where it stopped (same identifiers).

**Line blocks and example lists (2026-10-02)**, specs `line_blocks.md`
and `example_lists.md`.
- A line block is a leaf block of `| ` lines (and lines that begin with a
  space or a tab, which go on the line before: a line of only spaces too,
  as pandoc's markdown, 2026-12-17, #86); it does not interrupt a paragraph,
  and a line whose next line is a pipe table's divider row is a table's
  header instead.
- Example lists: `(@label)`, `@label.`, `@label)` markers; the block parser
  numbers items in document order (a label seen before keeps its number)
  and keeps each label's number and line for the inline parser. `@label`
  in text from a block after the label is the number; before it, it is
  read as a citation and is the number only without brackets after it, as
  in pandoc, and it still counts for note numbers (pandoc #6836): the
  note-number pass makes such a citation, marked by a negative hash, the
  number. The HTML writer marks example lists `class="example"`.

**Table captions (2026-10-02)**, spec `table_captions.md`: a paragraph
that begins with `:` (not before punctuation) or `Table:`, right before or
after a table among the same blocks, is its caption; the trailing
`{...}` its attributes (table_attributes). Found in a pass over the tree
before converting (left to right: a caption after a table is that
table's unless it has one before), so the top level still streams.

**latex_macros (2026-10-02)**, spec `latex_macros.md`: the AST is
`markdown-latex_macros`'s, as decided; the HTML writer gives a raw TeX
block or inline that is only macro definitions (`src/tex.rs`:
`only_definitions`) to MathJax as inline math, which shows nothing, with
no paragraph around it. The writer sees only the AST, so it does this for
any such raw TeX, from any reader. The spec format gained `example
deviation html` for it: the AST is pandoc's for the example, the HTML
pandoc's for the third section (raw HTML there), so the expected output
is still pandoc's.

Then 640 of 787 files gave pandoc's blocks exactly (81%). What is left,
by the first difference: block-level HTML (pandoc ends a paragraph at a
block-level tag mid-line, reads markdown between tags: open question 7),
raw HTML blocks' text, and smaller ones (spaces in link destinations,
accents in raw TeX, a few list shapes).

**Markdown's core, where it shows in the AST (2026-10-02).** Comparing the
notes in the private corpus found differences outside any extension that
pfm takes from markdown (spec `tests/data/pandoc/core.md`): an autolink has
the class `uri` or `email`; a link's or image's text is trimmed of
spaces and line breaks (a span's too, until pandoc 3.12.1). And two that belong to extensions: with
all_symbols_escapable, `\` escapes any non-alphanumeric character and `\ `
is a non-breaking space (spec `all_symbols_escapable.md`); with smart, an
unmatched `"` is `”` unless it could open (CommonMark's is `“`), and
abbreviations get their non-breaking space inside notes too. Of the 229
notes in those documents (files with tables, line blocks or example lists
left out), 225 are pandoc's; the other 4 are in lists that CommonMark ends
at a fence in column 0, where markdown's lists go on (block structure:
CommonMark's on purpose). Citations: 622 of 707 with note numbers, the rest
in four files with that block structure or an image with spaces in its
path.

**Closer to pandoc where only the AST differs (2026-10-02, later).** The
pfm writer's checks (below) found more places where pfm read pandoc's
syntax but built another AST; pfm now builds pandoc's (each with an
example in `core.md`, or the extension's spec):

- attributes: `{}` is attributes, one group only; a `.class` starts with
  a letter (then letters, digits, `-_:.`); `class="a b"` is two classes
  (commonmark_x too); values may be in single quotes; a heading's
  attributes may be all its text;
- a link's destination is percent-encoded as pandoc's markdown does
  (whitespace and ``<>|"{}[]^` ``); spaces without `<...>` stay
  CommonMark's (decided, as open question 8);
- code spans: all spaces at the ends dropped, line endings as spaces, raw
  ones (`{=format}`) too; a fenced raw block's text has no final line
  ending;
- a backslash ending a paragraph or a heading is a hard break (not in a
  line block);
- an entity's character is part of the word (`a&#32;b` is one `Str`);
- a fenced code block's language: lowercased, `c++` is `cpp`,
  `objective-c` `objectivec`, and before the attributes' classes;
- right after a run that closes open emphasis, no `@key` is a citation
  (pandoc counts that as after a word; `*a* b*@key` is one: that `*`
  closes nothing);
- a TeX command pandoc knows reads no optional argument unless pandoc's
  does (`\emph[x]` is `\emph[`; `NO_OPTIONS`, generated);
- a TeX command's optional arguments do not cross a blank line;
- citations and notes in the metadata take note numbers first.

Not as pandoc, accepted (2026-10-16): pandoc's note counter also counts an
undefined note's reference (`[^x]` with no definition, which it warns
about) and gives a note inside an inline note its own number, which
citations after it in the outer note then take; pfm counts neither. Both
are rare (the first an authoring error) and would need the reader to
carry parse-time marks into the AST, which the count is made from.

The private corpus: 673 of 787 files gave pandoc's blocks exactly. Counted
again with `scripts/difftest.py --formats pfm` over all 854 files (tables
apart from widths): 704; a command's argument without braces (`\v is`
is `\v i`) came after, and simple and multiline tables
went (5 files).

**The pfm writer (2026-10-02; decided by Kolen):** `to_markdown` with
pfm's extensions (`-t pfm`), read back to the same AST; the style is the
markdown writer's; tables are pipe tables where they can be, else grid
tables. What it does beyond commonmark_x's writer:

- citations: a `Cite`'s content is its source text, so that, if it reads
  back as the same citation (`-` added for an author-suppressed one);
  else built from the citations, as pandoc's writer does (`@{key}` when
  the key needs braces); `;` escaped in the brackets;
- raw TeX and raw HTML as they are where they read back (else a code
  span, `` `...`{=tex} ``, or a fence); raw HTML lines after a
  paragraph's first indented where they would start a block; a
  paragraph's interrupting HTML block or `<div>` right after it (in a
  tight item, a div with attributes fenced right after it); raw HTML
  that is indented, after a definition, a caption or a line block, whose
  continuation it would be, in a fence;
- line blocks, example lists (`(@)`), spans as `[...]{}`, divs `:::`,
  autolinks with their classes, `class="..."`/`id="..."` where
  `.class`/`#id` would not read;
- notes inline (`^[...]`) in a note (an inline note's too), after a
  superscript, with a space or line ending at an end, when empty, or
  when an image alone (a definition's would be a figure; 2026-12-17); an
  empty note (`Note []`) as a definition with nothing after `[^1]:`;
- tables: a pipe table if one holds it and reads back (cells of one line,
  no spans, no footer); else a grid table, drawn on a canvas
  (`src/write_table.rs`), spans, header and footer included; then the
  caption with the table's attributes, and with table_width_attributes
  the widths and row header columns among them (see "Tables" below);
- figures (the caption the image's text, its description `alt`, the
  figure's attributes the image's); a `%` first
  escaped (a title block); with mmd_title_block, a blank line first
  when the first line would read as `Key: value` (`- a: b`; escaping the
  colon would change code, emoji and bare URIs; 2026-10-30); a backslash
  for a break ending a block; `` ` ` `` for an empty code span.

Checked: pfm's spec inputs round-trip (`tests/roundtrip.rs`; 8 of 174
listed: 7 are pipe and grid tables read with pandoc's widths, which the
writer no longer reproduces), and `scripts/check_writer.py` reads the text
back with pfm and pandoc: 165 of 174 spec inputs (the same 7, and 2
below), and of the private corpus's 854 files all read back in pfm, 811 in both.
Random pfm documents (`random_pfm_documents`, run with `--ignored`): 24
of 2000 fail, nearly all for the first two entries of "What the writer
cannot write" (under "The markdown writer"), the closed list of what it
cannot write, each with its example in `tests/data/writer/`; and the HTML
that pandoc reads differently (open question 7).

## Tables (decided 2026-10-02)

Tables are where pandoc's markdown writer and reader stumble most: the
AST's column widths come from how a table is drawn (a pipe table gets
widths when a row is wider than `--columns`, 72 by default; a grid table
always, each column's characters over 72 or the table's width), so
editing a cell or drawing the table again changes the AST, and pandoc's
writer cannot write most widths back (panblack's findings agree:
resetting widths was the only stable setting). Kolen's decisions:

- **table_width_attributes** (pfm's own extension, on in pfm): a table's
  widths are its caption's `widths` attribute, one per column, a fraction
  (`1/3`), a decimal (`0.25`), a percentage (`25%`) or `*` for a column
  without one; without the attribute, a table has no widths, however it
  is drawn. `row-heads` sets the bodies' row header columns (one number
  for all, or one per body). Both are taken off the attributes when valid
  (`src/table_attrs.rs`). Each width is read as one division, so the
  writer's choice (the fraction with the smallest denominator up to 1000
  that gives the float, if shorter than the float's shortest decimal; so
  `1/3`, `19/72`, `0.3`) reads back as the same float: widths are exact,
  not approximated. The writer is a function of the AST and reads back to
  it, so formatting twice changes nothing. pantable (`width`,
  `table-width`, `ns-head`, `alignment-cells`, `ms`) was the reference;
  it may change to match.
- With it off, pfm reads widths as pandoc does, against the reader's
  `columns` (`Options::columns`, `--columns`, default 72), and the
  writer doesn't reproduce them (it was a search over dash counts, plus
  simple and multiline tables for widths a grid can't give; removed).
- The writer's check against pandoc is "the same AST apart from tables'
  widths, row header columns and those two attributes", which pandoc
  doesn't read (`scripts/check_writer.py`, `scripts/difftest.py`).
- **Simple and multiline tables are not read** (`+simple_tables` and
  `+multiline_tables` are refused, `-` accepted). pandoc's own writer is
  their main source, and `pandoc -t markdown-simple_tables-multiline_tables`
  rewrites them as pipe or grid tables; dropping them took a look-ahead
  with a byte budget out of the block parser (a line of dashes is a setext
  underline or a thematic break, as in CommonMark). The private corpus: 8
  such tables in 5 files.
- Character widths are doclayout's `charWidth` (`src/widths.rs`, generated
  from `unicodeWidth.inc`): East Asian wide characters 2, combining marks
  and controls 0, the rest 1 ("ambiguous" ones too). That is the `wcwidth`
  convention, not a rendering standard: GUI editors may draw CJK fallback
  glyphs narrower than two cells, CJK locales draw ambiguous characters
  wide, and emoji sequences vary. With widths from attributes, character
  widths only decide where a grid table's cells are, and an editor that
  draws tables with the same function shows what the parser counts. (A
  joiner between emoji counts 0 here; doclayout's `realLength` makes the
  sequence 2 wide: pipe table widths without table_width_attributes only.)
- The HTML writer lays each part's rows on the columns as pandoc's HTML
  shows them (cells under a row span skip its columns, a short
  row is filled with empty cells, cells past the last column dropped):
  row header cells are `th`, and a cell's alignment is its first column's.

### The rest of the table AST (decided 2026-10-16)

An exploration came first (2026-10-05, branch `explore/grid-table-ast`,
draft PR #2: what pandoc does with each candidate syntax, the prior art in
pandoc #8266, #9856, #6317, #9085, pandoc-ext/list-table and pantable).
It looked for syntax that pandoc reads harmlessly (empty spans in cells,
`on=row`). Kolen's decisions changed the bar:

- **Two pfm extensions, both on in pfm, off for pandoc's reading**:
  `grid_tables_x` (the grid's own syntax) and `table_captions_x` (captions,
  for pipe tables too). Off, a table reads and is written as pandoc's
  (lossily, as before); on, the writer's "pandoc reads it the same"
  contract doesn't hold for what they add.
- **A good syntax over compatibility**: one pandoc could take as is (in
  tarleb's `gridtables` and its markdown reader), so that there is one
  standard. Syntax pandoc has no meaning for may be used: no document
  pandoc reads now changes.
- **One rule for attributes**: pandoc's `{...}`, after the thing they are
  for, as for headings and code blocks:
  - a full line of `=` between the header and the footer begins a new
    body (tarleb's idea in #8266);
  - `{...}` after the top border is the head's (the first body's, without
    a header), after a `=` line the part's that begins below it (a body,
    or the foot);
  - `{...}` after a row's last `|`, on its first line, is the row's;
  - `{...}` alone on a cell's first line is the cell's; `align=left`,
    `center` or `right` is its own alignment (#9085: a spanning cell
    aligned unlike its columns);
  - anywhere else (a `-` line, the bottom border, a row's later line) it
    isn't attributes, and the table is read as pandoc reads it.
- `body-heads=1` (or one number per body) among the caption's attributes,
  beside `row-heads`, in table_width_attributes: each body's head rows
  (rare; nothing in the grid reads better).
- `short-caption="..."` among the caption's attributes, read as inlines
  (pantable's name), and **captions of several blocks**: blocks after a
  `:` caption, indented as a definition's (jgm's idea in #6317), in
  table_captions_x. The table's attributes stay at the end of the
  caption's first paragraph.
- Names: `align=left|center|right` (CSS's words; no attribute is the
  default), `row-heads` kept (list-table's `header-cols`), `body-heads`,
  `short-caption`.

Dropped from the exploration: empty-span attribute lines (`[]{...}`),
`on=row|head|body|foot`, `:` before every line of a caption.

How it is read (specs `grid_tables_x.md`, `table_captions_x.md`,
`table_width_attributes.md`):

- `src/grid.rs`: the table's width is its top border's; a line's `{...}`
  is what follows that many columns and a space, to the line's end. The
  attributes are taken off before the cells are traced, and their places
  checked after; any in the wrong place and the table is traced again
  from its lines as written (pandoc's reading). A cell's first line is
  `src/table_x.rs`'s.
- A caption of several blocks is a container in the block parser
  (`Kind::Caption`), opened by `:` right after a table and continued as a
  definition is. Not a table's caption (its table had one before it), it
  is the paragraph it was and its blocks. A `Table:` caption, or one
  before its table, stays one paragraph.
- The writer: a header row of empty cells where bodies, a foot or the
  head's attributes need one; `{...}` after the lines; a cell's
  attribute line first; a caption's later blocks indented 2 under `: `
  (`: {}` if the first block isn't a paragraph).

Limits (the writer can't say them, so they don't read back): a one-paragraph
caption is `Plain` (a `Para` reads back as `Plain`, as in pandoc's
markdown); a body without rows; a cell's own attribute named `align` with
`left`, `center` or `right` is read as what it names. (A table's own named
`short-caption`, `widths` or the like is written on the line before the
table, where it is an attribute as any other, since 2026-12-25; with
`attributes` off there is no such line.)

Results: every one of the private corpus's 888 files reads and writes identically
with the extensions on and off (none uses them); pandoc's own test
tables (209 in 43 files of pandoc 3.12's `test/`, 206 outside other
blocks; `examples/table_roundtrip`): 163 read back the same with both
extensions (152 without), the rest markdown's limits (`Para` or `Plain`,
an empty header row, an ordered list's default style) and two writer bugs
for the hardening pass (STATUS.md). With the extensions off, pandoc reads
205 of 206 written tables as pfm does (the one left: alignment colons
under a spanning header cell, a writer bug).

## pandoc 3.12.1 (2026-10-09)

pandoc 3.12.1 changed four things pandadown copies; all four are now pandoc's:

- **Task lists work in commonmark_x** (commonmark-hs tried fancy_lists'
  items first). Deviation 2 is gone: 2507 of 2518 cases give pandoc's AST
  (2499 before).
- **A bracketed span keeps its spaces** (`[ c ]{.x}`), and pfm its line
  endings too. pandoc reads a span's text on its own, so a line ending just
  before its `]` meets the end of that text and is dropped: a quirk, not
  copied (a deviation, spec `core.md`; upstream issue 2 below). The pfm
  writer no longer writes a span with spaces at its edges as `<span>`, and
  writes a final line ending as a line ending and a space, which both read
  back.
- **pandoc reads all its math one way**, `$`, `$$`, `\(`, `\[` and their
  doubled forms: a `{...}` group (balanced, else no math) and a `%`
  comment (to the end of its line, else no math) may hold the closer, a
  backslash takes the next character, and the text is trimmed, display
  math's too. pfm's backslash math reads the same ("Backslash math"
  below; the digit rule is `$`'s alone now: `\(a\)5` is math). pfm's `$` and `$$` keep
  commonmark-hs's syntax (open question 8) but take markdown's trimmed
  text. The old "no closer after this point" cache doesn't hold with groups
  and comments; the scan has a budget of 4× the text instead, as raw TeX
  does: every byte read is charged, a failed scan's too (beyond it, no
  math: pathological input only), and a form whose closer doesn't occur
  after the opener at all isn't scanned.
- The writer: `$a$5` is no math, so a digit after inline math is written
  as an entity (`$a$&#53;`); with tex_math_single_backslash, `(`, `)`,
  `[`, `]` in text are entities (an escaped `(` would open math); and
  math that `$` can't hold (`\(j \ \)`, trimmed to end in `\ `) is written
  between backslashes when an extension reads them.

Against CommonMark (commonmark_x, which pfm builds on): spans are now
read as commonmark_x reads them (pfm trimmed them before); `$$` math's
text is trimmed where commonmark_x's isn't (`$$ x $$`: `x`, not ` x `),
only spaces and line endings at its ends, which TeX ignores; `$` and
`$$` syntax is commonmark-hs's as before (markdown's new `%` comment rule
not taken); backslash math is markdown's alone (commonmark_x has none).

The private corpus (971 files now): 805 give pandoc's blocks exactly (790
with pandoc 3.12; 15 fixed, none worse); the pfm writer's output reads back
the same by pandoc for 924 (905).

## pandoc 3.13 (2026-10-27)

pandoc 3.13 (released 2026-10-26; the oracle since 2026-10-27, its release
binary at first; since 2026-10-30 `pixi.toml` takes it from
[pandoc-forge](https://prefix.dev/pandoc-forge), as conda-forge lags
pandoc's releases) changed nothing in the 2518 cases' ASTs or HTML: they regenerate
identically but for the version. Three things pandadown copies changed:

- **YAML is 1.2's core schema** (pandoc now reads it with yamlet, not
  Haskell's `yaml`; `src/yaml.rs`, rewritten from pandoc 3.13's
  behaviour, probed on about 250 inputs). `yes`, `no`, `on`, `off`, `y`,
  `n` (any case) are strings; booleans are `true`/`True`/`TRUE` and the
  same `false`s. `.5`, `5.`, `.5e1` are numbers (`0.5`, `5`, `5`),
  `.inf` is `+inf`, `.nan` null. A key is its text as written (`yes`,
  `1.0`, `0x1F`, `~` stay so); pandadown resolved keys as values before (so
  `n:` was the key `false`, a bug against 3.12.1 too). Two keys with the
  same text, or the same value (`1` and `01`, `31` and `0x1F`, `null` and
  `~`, `1e3` and `1000.0`, two NaNs; not `1` and `1.0`, an int and a
  float, nor `0.0` and `-0.0`), are an error; so is a core tag
  (`!!null`, `!!bool`, `!!int`, `!!float`) whose value doesn't fit it
  (`!!bool yes`, `!!int 1.0`). A core tag applies to a quoted value too
  (`!!int '07'` is 7); any other tag makes a string (`!local true`).
  Decided (Kolen, 2026-10-27): pfm follows pandoc, duplicates are an
  error; pandadown's reader has no errors, so the block is then not
  metadata and reads as markdown, as with any YAML pandoc rejects (above).
  The pfm writer quotes every string and key that either version would
  read as anything but that string (a number, `null`, a boolean, YAML
  1.1's `yes`), so what it writes reads back under either version; the
  rest are plain since 2026-12-11 ("The writer's style").
- **Grid tables: a separator part spanning columns aligns all of them**
  (gridtables 0.1.1.1). Before, its alignment went to the first column
  and the parts after it to the columns after that one; now each column
  takes the alignment of the part over it (`src/grid.rs`, `table`; spec
  `grid_tables.md`).
- pandoc's markdown writer: wide tables as grid tables, notes in notes,
  code languages. Nothing of pandadown's: its writers answer to pandoc's
  reader, not its writer.

Also: the spec examples for empty backslash math (added 2026-10-17, their
expected outputs not generated then) are now checked, which found the
writer writing empty math as `\(\)`, no math; it writes `\( \)` (the
text is trimmed). The private corpus (900 files): 737 give pandoc's blocks
exactly, as with 3.12.1; none newly differ. pandoc 3.13 refuses 10 of
them, with MultiMarkdown headers that repeat a key (`LaTeX
Input:`); pfm reads those headers as markdown, a thematic break and a
heading over several lines, which the pfm writer can't write for pandoc
(below), so its output reads back the same by both for 838 (847): those
9, none other. The four upstream issues below still reproduce in 3.13.

## pandoc 3.15 (2026-12-17)

pandoc 3.15 (released 2026-12-17, with commonmark 0.4,
commonmark-extensions 0.3, commonmark-pandoc 0.3.1 and pandoc-types 1.24)
is the oracle, from pandoc-forge. The tests take commonmark 0.4's three
new regression examples (CRLF then LF, spaces before a destination's `)`,
an HTML block that ends on its first line) and commonmark-extensions
0.3's new attributes example (a line of spaces after block attributes):
2571 cases, all read as pandoc reads them but the same two as before. What
changed:

- **Metadata keeps its order** (pandoc-types 1.24: `Meta` and `MetaMap`
  are ordered maps, compared in order). pandadown's metadata already came
  in the document's order through panir; the writer now writes it so
  instead of sorted (a writer spec example re-pinned: "Metadata" in
  `tests/data/writer/style.md`), as pandoc 3.15's markdown writer does. A
  sorted writer would now break the round trip (f∘g∘f = f). A title
  block's fields are in pandoc's order: date, author, title. The tests
  read pandoc's JSON through `serde_json::Value` with `preserve_order`
  (a dev-dependency feature), else they compared sorted maps.
- **The TeX command lists** (`src/tex_commands.rs`) asked of pandoc 3.15,
  whose LaTeX reader knows more (`\clearpage`, `\strut`, `\bgroup`,
  `\path`...; `\and` is no longer inline).
- **pfm 1.1, Kolen's calls of 2026-12-19** (proposal in the umbrella's
  `dev/pandoc-3.15/RESUME.md`): raw TeX as pandoc 3.15 reads it, which
  is TeX's reading: a command's brace groups end before one that does not
  close, a `%` comment hiding its `}` too (`\foo{%x}` is `\foo`, then
  text), and a control symbol is a command's argument (`\b\*`; pfm 1.0
  read `\*` as an escape when a group after it did not close). Backslash
  math's text as `$` math's: display math's as written (as commonmark_x
  keeps `$$` math's), inline math's without whitespace at its ends (which
  `$` math cannot have), nothing added; pandoc 3.15 trims spaces, keeps
  one line ending at each end (jgm/pandoc#12082) and adds a space after a
  final `\\` (DEVIATIONS.md, 71). The reason for one rule: whitespace at
  math's ends means nothing to TeX, and as written is lossless.

Three of the upstream issues below are fixed in it (6, 8 and 12), and
pandoc reads them as pandadown did: deviations 8, 11 and 22 withdrawn.
The others' reproductions give what they gave with 3.14 (two of them
faster: 17 and 19).

The private corpus (996 files) against pandoc 3.15: 469 differ as pfm (477
against 3.14), the same one unexplained as at the freeze (simple tables);
the writer's text reads back the same in pfm for all and in both for 991,
as at the freeze. The CommonMark flavours: no file differs. Random
documents: 0 of 3,000 differ on seeds 1 and 2, and pfm against
commonmark_x 0 of 3,000 (seed 1).

pfm 1.1 against 1.0 (2026-12-19): the private corpus (974 markdown files,
each content once) reads the same in both, every file: its unclosed
brace groups are in math or close on a later line, and backslash math
is off by default. Random documents against pandoc 3.15: 0 of 20,000
differ against markdown and 0 of 20,000 against commonmark_x (seed 315).
One random document of 1.0's run (seed 1915) was `cm` with no entry
named: `foo******bar*********baz`, deviation 9 (pandoc 3.15 keeps the
regression); the classifier now names it.

## pandoc 3.14 (2026-11-12)

pandoc 3.14 (released 2026-11-12, with commonmark 0.3.2 and
commonmark-extensions 0.2.8) is the oracle; the expected outputs come from
its release binary until pandoc-forge publishes it (`pixi.toml` asks for
3.14 already). The tests take commonmark-extensions 0.2.8's new examples
(fancy_lists, math, strikethrough: 2568 cases). What changed that pandadown
copies:

- **A thematic break wins over a fancy_lists item** (jgm/commonmark-hs#180,
  block specs replaced in place): `* * *` and `- - -` in commonmark_x are
  thematic breaks, as pandadown read them. Deviation 1 is gone: 2566 of
  2568 cases give pandoc's AST (the rest: regression 34 and sourcepos).
- **A delimiter run matches only where the spec has a constructor for its
  length** (#181, `delimsMatch`): strikethrough has `~~` only, so a single
  `~` matches nothing and no longer swallows the delimiters between
  (`~~a ~1 b~~` is struck out; `~4 **~75 GB.**` is strong). pandadown had
  this for mark's `=` alone; it is now the rule for every spec
  (`src/inline.rs`, `process_emphasis`). Found in the private corpus: one
  file, now read as pandoc reads it.
- **`$` and `$$` math take TeX's `%` comments** (commonmark-extensions
  0.2.8): a comment runs to just after its line's end, and its braces and
  dollars don't count; no line end, no math (a lone CR is none: pandoc
  drops it). pfm takes it too: its `$` syntax is commonmark-hs's (open
  question 8), which now agrees with pandoc's markdown, so `$\sim 120%$`
  is no math in either. pfm still refuses inline math whose text ends in a
  line ending (`$a%` then `$` on the next line), commonmark-hs's rule;
  pandoc's markdown reads it.
- **The end of the input ends a line** (#179): Upstream issue 5 is fixed;
  pandadown read it so already.
- Footnotes listed twice (`gfm+footnotes`): pandadown never did.

The writer: inline math whose text has a later line that starts a block
(`***` after a `%` comment) is written with those lines indented four
spaces, which the reader drops (found by the random round trip; older than
3.14). `tests/roundtrip.rs` exempts the documented `foo******bar*********baz`
case (spec example 417, "Checked" above), which the new inputs bring into
its default 2000 documents. At 100,000: 20 fail (8 with 3.13's inputs, not
the 2 recorded before), older writer gaps not looked at yet: a quote
starting `[!NOTE]` that reads back as an alert, list tightness, a heading
(looked at since: "The review" below, issues #19 to #21).

The private corpus (913 files): as pfm, 761 give pandoc 3.14's blocks
exactly (760 against 3.13 before the bump): one more, a `%` in `$` math,
and none fewer; the pfm writer's output reads back the same by both for
853 (851). Its files written for commonmark_x and gfm, in those formats too:
the same files differ as before. Added to the corpus (Kolen, 2026-11-12):
218 more files; as pfm, 169 identical, the writer 212, the same with
3.13 and 3.14 (their 49 differences not yet looked at). In all: 1131
files, 930 identical, the writer 1065. Random difftest, 4000 documents × seeds 1–3: 0, 1 and 0
differ. A run of 30,000 (seed 7) finds 8: 3 are deviation 2, and 5,
like seed 2's one, are older and not recorded: declarations (`<!a>`:
commonmark-hs wants whitespace after the name, spec 0.31.2 doesn't, and
pandadown follows the spec), a definition list before a sublist in a list
item, `![[foo]]` beside a reference definition, and an emphasis in gfm. The other upstream issues below still reproduce with 3.14.

## The review (2026-11-12)

A review of the whole of pandadown, correctness first, then speed, then
interfaces (Kolen, 2026-11-12), with the nine issues filed in the 3.14
bump (#14 to #22). The order of authority is the reading rule's: where
CommonMark's spec says, it wins over pandoc.

**How.** Two reviewers read the block layer and the inline layer and
proved each finding with an input. Random documents went through pandadown
and pandoc (`scripts/difftest.py`, 30,000 at a time), through the writer
and back (`tests/roundtrip.rs`, up to 1,000,000), and through the random
search for superlinear inputs (`examples/superlinear.rs`). New: pandadown
against **commonmark.js**, the reference implementation
(`scripts/cmjs_check.py`): where the spec decides, pandoc is no oracle,
and a difference that pandadown shares with pandoc never shows in
difftest. It found deviation 6 (369 of 200,000 documents). The private
corpus's 1131 documents were read and written before and after.

**The reader, where the spec decides** (each a deliberate deviation above,
6 to 15, with a case in `tests/deviations.rs` and an upstream draft
below, 7 to 16): a seventh-kind HTML block and a lazy paragraph;
declarations (#14); whitespace before a link's `)` (#15); the rule of
three by the runs' lengths (pandoc 3.14 regressed here); flanking by
Unicode's P and S (new tables `unicode::PUNCT` and `CASE_FOLD`,
`scripts/gen_unicode.py`); an HTML block that ends on its first line; a
fenced div's closing fence, by containers; an empty definition in a list
item (#16); brackets in a heading's label (#17); a heading in a footnote.
Also from the spec: a label's 999 characters are characters, not bytes;
no form feed in a tag's whitespace.

**The reader, as pandoc** (no spec against it; they were bugs): the end
of the input ends its last line, in the library too (#18, Kolen: `parse(x)`
is `parse(x + "\n")`; metadata's closing `---` on the last line was not
seen); line endings are made `\n` first, so CRLF works in a MultiMarkdown
title block and lone CRs around YAML's; labels are case folded (full
folding: a dotless `ı` is no `I`); gfm's email autolinks take any letters
in the name; a tight list's paragraph with block attributes is `Plain`;
a note's reference in a note is not converted to be thrown away.

**pfm** (pandoc's markdown the oracle): a footnote's definition does not
interrupt a paragraph, a sublist may begin `a.` or `i.` under an item's
paragraph, a definition followed at once by another is `Plain` (the
three found in the private corpus's newer files, #22); a title over lines is one
line; a grid table on a list item's or a definition's first line, or
under `>` with other spacing (the look-ahead goes through the containers
as the parser does); reference definitions before a tight term; a
paragraph of reference definitions after one that takes two lines;
`[a <span>b</span>]` as a reference; a backslash before any Unicode
space; in a pipe table's row an escaped `$` or backtick opens nothing.
Decided under the reading rule: a row's backtick run is a code span or
text whole, as CommonMark's code spans (pandoc's markdown lets the later
backticks of a run open a shorter span; spec `pipe_tables.md`, a
deviation).

**Linear time**: 17 more inputs, now cases in
`tests/common/pathological_cases.rs` (113 in all). One was exponential:

| input | where | before | the cause |
|---|---|---|---|
| notes that each name the next twice | cmx, gfm | 24 notes, 370 bytes: 2.9 s (2^n) | a note's reference in a note converted the note named, to drop it |
| reference definitions, then a line that could start a block, again and again | pfm | 400 KB: 30 s | "is the paragraph only definitions so far?" parsed them all at each line |
| a grid table's short lines, then one long | pfm | 112 KB: 1 GB | every line padded to the widest |
| `Mr. x` again and again | pfm | 960 KB: 23 s | each abbreviation took its space out of the middle of the list |
| `@k`, a line ending, `[;`, nested | pfm | 240 KB: 7 s | brackets after a citation were looked up as a label before the budget was charged |
| a pipe table row of backticks | pfm | 640 KB: 80 s | an unmatched run was read to the row's end from each of its backticks |
| `{a=b` again and again in an info string | pfm | 160 KB: 2 s | attributes were tried at every `{`, each reading to the end |
| thousands of classes, or attribute lines | cmx | 40,000: 3.9 s | each class looked for among those before it, and put first |
| east_asian_line_breaks | | 160,000 lines: 5.8 s | each soft break taken out of the middle |
| `$%` again and again; `$$` whose later `$$` are in `%` comments | cmx | 80 KB: 0.4 s; 160 KB: 4 s | a comment looked for its line's end from every `$`; a `$$` read to the end each time (now a budget for scans that find no closer). pandoc takes 44 s for the first: Upstream issues 17 |

**The writer** (#19, #20, #21, and what the random round trip showed
after them): a quote that begins like an alert; raw HTML and titles over
lines, a later line of which would start a block (written again with
those lines indented four spaces, as inline math is); a setext heading
whose last line with its attributes starts a block; `~` at a line's
start; bullets across a list's attributes; an HTML block that ended
needs no blank line, one left open takes none after its list, and at the
document's end goes after the notes; two definition lists in a row; an
empty heading's attributes. The read-back now compares text however it
is split into `Str`s: a block the reader had left in several `Str`s
failed every attempt and was written the first way tried. Random
documents: 3 of 1,000,000 fail (200 did); random pfm documents, 130 of
20,000 (157; most are example lists' references, `@a` right after a
word).

**Interfaces** (Kolen: may break freely): the command takes `-o FILE`
(pandoc's); `join_files` takes any strings; the library's documentation
says how the text is read. Looked at and kept: `Options` and
`WriteOptions` as plain structs with pandoc's defaults (`to_markdown` is
the exact round trip, `WriteOptions::default()` pandoc's `--wrap=auto`),
the three ways in (`parse`, `parse_format`, `parse_with`), the streaming
pair, `Extensions` as a `const` set that parses pandoc's format strings.

**Speed** (callgrind, 1 MB to HTML, before and after): commonmark, gfm
and commonmark_x 0.4 to 0.8% more instructions, pfm 0.2 to 1.0%, the
writer 0.8 to 1.6% (the line endings' pass and the new checks); nothing
else moved. The input is no longer copied where it needs no change
(tabs, NFC, a final line ending).

**The private corpus** (1131): as pfm, 920 give pandoc's blocks exactly
(915 before), none reads worse; the writer's output reads back the same
by pfm and pandoc for 1066 (1065). The 218 added on 2026-11-12 (#22): 49
differed, of which 3 were the pfm bugs above; of the 46 left, 38 are HTML
blocks with markdown in them (open question 7), 5 `^` across words (the
spec's superscript, decided 2026-10-16), 2 primes (smart_x) and 1
`***x***` (CommonMark's nesting, question 8). Its files written for
commonmark_x and gfm, in those formats: 568 of 568 that pandoc reads are
identical (567).

**Against pandoc 3.14 after it**: difftest, 30,000 documents × 3 seeds,
with the deviations a pattern can find left out: 2, 3 and 1 differ, five
of them deviation 9 (the rule of three, which no pattern finds) and one
deviation 2; pfm `--neutral`, 3000: 85 (the recorded differences, as
before); commonmark.js, 100,000 documents: 1 differs, commonmark.js's
own (of two definitions of a label, the later wins when a setext
underline follows it). The fuzzers' corpus (66,957 inputs) reads and
writes without a panic.

**Decided after it (Kolen, 2026-11-13): pfm follows pandoc's markdown in
two places the review had left open.**

- **A div's closing fence in code.** In commonmark_x a line of `:::`
  closes a fenced div wherever it comes, inside a fenced code block in
  the div too (pandoc's commonmark_x the same: containers come first, as
  a block quote's code block ends where the `>` stop). pandoc's markdown
  reads the code block first, which a document that shows div syntax
  inside a callout wants. pfm now does: a `:::` that reaches a block
  which keeps its lines as they are until its own end (fenced code and
  raw blocks, an HTML block of CommonMark's first five kinds, raw TeX,
  `$$` math) is that block's text, **if the block's end comes** on a
  later line before its containers end; if it never comes, the fence
  closes the div, as before (pandoc's too; it then reads no code block,
  where CommonMark, and pfm, end the block with its container). The
  look-ahead (`ends_ahead`, `src/block.rs`) is asked once for a block
  and charged to a budget, so it stays linear. Spec: `core.md`, "A div's
  closing fence in code". commonmark_x and gfm are unchanged. (Gone on 2026-12-16 with markdown's dialect: a
  `:::` in fenced code closes the div, as in commonmark_x; a raw TeX
  block still holds one up to its known end.)
- **`#` list markers** (issue #23): `#.`, `#)` and `(#)`, pandoc's
  markdown's item numbered by the writer (fancy_lists, on by default). A
  list that begins with one is `DefaultStyle` from 1 (`#.`:
  `DefaultDelim`) and goes on with `#` or a number; a `#` item goes on
  any ordered list of its delimiter, example lists too (after `A.`, with
  two spaces). Read off pandoc's output, 46 inputs. The pfm writer
  writes `#` markers for a list numbered from 1 in no style of its own
  (what they read as: the exact round trip, by pfm and pandoc; pandoc's
  own writer writes `1.`, which reads back as a decimal list). Spec:
  `fancy_lists.md`. The private corpus: one file had them; none reads
  worse.

- **What references copy is bounded** (deviation 16), after
  `examples/superlinear` flagged an output that grew faster than its
  input. It was no slow code: the output itself was that large, and the
  "linear time on any input" of this file had no such input in its
  tests. Kolen: a cap, as the others; no option. Looking for what
  else copies found YAML's aliases, which had no bound at all (now
  pandoc's: "Safety"), and that the headings' identifiers converted
  every note in a heading to leave it out (no longer).
- **pfm with fancy_lists or startnum off** does what pandoc's markdown
  does on purpose (deviation 17 for the two places where it does not):
  both were read as if on.

**Left as it is:**

- pfm's link destinations hold 32 levels of parentheses, as
  commonmark-hs's (the spec allows a limit); pandoc's markdown has none.

## Backslash math

**Rewritten 2026-10-17 from pandoc's behaviour, without its source**
(Kolen: pandadown must hold no GPL code; the first version, of 2026-10-09,
was written from pandoc 3.12.1's source). The rules, as pandoc's output shows them, for
`\(...\)` and `\[...\]` (tex_math_single_backslash) and the doubled
forms (tex_math_double_backslash), are stated in
`cleanroom/contracts/backslash-math.md`; the code, `src/tex_math.rs`, is
written again in the clean room of 2026-11 (below). The first version got
one rule wrong: the closer right after the opener is no math (`\(\)`,
`\\[\\]`); with anything between, a space even, it is.

Checked by a differential fuzzer (random inputs made of `\`, `(`, `)`,
`[`, `]`, `{`, `}`, `%`, letters, spaces and line endings, pfm against `pandoc -f
markdown-latex_macros`, math nodes compared), 12,000 inputs per
extension: the first version disagreed on 7.5% of them, the rewrite on 18
of 24,000, all one older difference that is not the scanner's: a `]`
inside `[...]` closes the bracket before the math in pandoc (`a [\(b] c\)
d` is no math; also the `[` left by a `\\[` that is not math, closed by a
later `\\]`), while pfm reads the math first, as CommonMark does code
spans. Left as is (the reading rule, "Which reading wins"). Without bare
brackets in the inputs: no difference with tex_math_single_backslash, and
10 of 12,000 with tex_math_double_backslash, all that `\\[` case.

## Linear time, again (2026-11-06)

A random search for superlinear inputs found nine; the fuzzers' check on
their corpus had found none (their inputs are short). The search: two to
four atoms (markdown's special characters, block starts, a few
constructs) repeated n and 8n times, 20 KB and 160 KB, in each format,
through the reader and through the writer; a case is flagged at a time
ratio over 24 and kept if 16n confirms it. Three are in gfm's defaults.
Each is now a case in `tests/common/pathological_cases.rs`:

| input | where | before | the cause |
|---|---|---|---|
| a paragraph, then fenced code or HTML, ×n | pfm | 2 MB: 10 s | `md_plain` found the paragraph among its siblings from the first |
| definition lists among headings | all | 2.7 MB: 10 s | a term was taken off its parent by `retain` over all its siblings |
| `:` lines after footnote definitions | cmx, gfm | 320 KB: 0.14 s (16× the input, 150× the time) | a term was looked for back past every footnote definition |
| `<span>`×n, then `]`×n | pfm | 280 KB: 8 s | the innermost `[` was searched for past every open `<span>`, and a failed `[` taken out from under them |
| `<span>`, `[a`×n, `</span>`×n | pfm | 180 KB: 12 s | each `</span>` checked every open bracket above it |
| `www_`×n | gfm | 160 KB: 13 s | a failed domain was read again from each start inside it |
| `a.`×n, `@` | gfm | 80 KB: 21 s | an email name that reached an `@` with no domain was read again from each start before it |
| `[-[`×n | wikilinks | 320 KB: 4.8 s | each `[[` searched to the end for a `]` |
| `=[@a1`×n, `w:~`×n | short_subsuperscripts | 320 KB: 2.4 s | the no-space-inside test scanned the text for every opener tried, of any character |

The fixes are the techniques of ARCHITECTURE.md, "Linear time": each
node's next sibling and last block kept as the tree is built; the bracket
stack as two stacks (open brackets, open spans) ordered by bracket
number, with each bracket's reach kept as it is pushed and the link
barrier a bracket number; failed domains, email names and `]` searches
remembered; the space test asked last, from a table. The output is the
same on 200,000 random documents (JSON, HTML and the markdown writer's,
byte for byte).

### And again (2027-01-01)

The search was made wider (`examples/superlinear.rs`): two more shapes, a
square (`a` s times, then `b`, all s times), which finds work and output
that are a product of two lengths, and a long head with many lines that use
it; numbered labels, pfm's own syntax and source_syntax; the HTML in
pieces, the source spans and the filled writer beside the HTML; the size of
the document beside the time. It counts the thread's own time on the
processor, so it can run on a busy machine. Found, in 8,400 inputs, and
none in 10,400 more once mended:

| input | where | before | the cause |
|---|---|---|---|
| `{`×n, `#`×n | the writer | 160 KB: 0.1 and 0.6 s, 320 KB: 0.5 and 2.5 s | each looked for a `}`, or the end of the run, through the rest of its word |
| `\foo%`×n in a text without a line ending | the reader, pfm | 160 KB: 1 s, 320 KB: 4 s | each `%` looked for its comment's end to the end of the text, which was not taken from the budget |
| `one two [x]`, lines filled, source_syntax | the writer | a panic | a place in the text counted one byte after a character of two |

The size of no document was out of proportion, now that the cells which
short rows are filled with are bounded for the whole document ("Safety").

## The HTML writer on any AST (2026-11-21)

The HTML writer is also meant to follow filters (pandadown's reader, then
filters, then this writer, as for a live preview), so it meets ASTs no
markdown test input holds. Until now it was
compared with pandoc's HTML only on the ASTs of the 2,568 test inputs.
`scripts/check_html.py` compares the two writers on any AST, as pandoc
wrote it (pandoc reads each document first), from three sources:

```
cargo build --release
pixi run python scripts/check_html.py --random 5000 --seed 1     # panir's fuzzer (--panir ../panir)
pixi run python scripts/check_html.py --filters ../panir-filters # the filter collection's recorded outputs
pixi run python scripts/check_html.py --real DIR... --json FILE...  # pandoc -f markdown; ASTs as they are
```

A difference is grouped by its kind (where the two outputs part: the
tag, its attributes' names, the token before), and each kind's smallest
document is shrunk (elements taken out, nodes replaced by their children,
strings shortened, while the kind stays) and shown; `--pandadown` runs
another build. The recorded differences below are taken out of both
outputs first (`KNOWN`, `KNOWN_AST`), so one hides no other; the exit
status is 1 if anything else differs. `tests/html_writer.rs` holds a small
hand-made AST (pandoc's native format, `tests/data/html_writer.txt`) or a
markdown input for each kind, pandoc's HTML generated once
(`scripts/gen_html_writer.py`); `tests/html_writer_known.txt` lists the
deliberate ones, which must differ, and the test pins what pandadown writes
for them.

| documents | before | after |
|---|---|---|
| random, 5000, seed 1 | 2347 the same, 432 known, 2221 differ (642 kinds) | 3335 the same, 1665 known, 0 differ |
| random, 20,000 each, seeds 5, 6, 7 | | 0 differ |
| the filter collection's ([panir-filters](https://github.com/ickc/panir-filters)) 941 outputs | 856 the same, 1 known, 84 differ | 940 the same, 1 known |
| pandoc's manual, MANUAL.txt, changelog | 3 the same | 3 the same |
| 28 documents of other formats (LaTeX, HTML, org...), their ASTs cached locally | 10 the same, 18 differ | 27 the same, 1 known |
| the private corpus's 1111 files (15 pandoc refuses) | 857 the same, 239 differ | 1071 the same, 25 known |

("Known": only recorded differences; before, the same list was applied
to the old writer.)

**Matched** (pandoc's intended output; each a case of
`tests/data/html_writer.txt`):

- **Attributes**: an empty class is left out, a class written once, a
  key's first value only (pandoc warns of the rest), a key that is empty
  left out.
- **Captions**: a table's or figure's caption is its blocks as blocks (a
  `Para` keeps its `<p>`: pantable's captions); a caption is written if
  it has any block (`Plain []` too), not when it has none.
- **What takes a line**: a block counts as nothing only if it is raw
  text not written (or a paragraph of only that, `Para []` too); any
  other takes its line even if it writes no character (`Para [Str ""]` is
  `<p></p>`, `Plain [Str ""]` an empty line). It was what was written.
- **Sections.** pandoc makes sections of the top level's blocks and of a
  div's (not a block quote's, an item's...), and writes them without
  `--section-divs`:
  - a heading there is written `class`, keys, `id`; elsewhere `id` first;
  - its section, the blocks after it up to a heading (or a section div)
    of its level or higher, is written as the heading, a line ending and
    the blocks, so blocks that write nothing (raw TeX: `# A`, `\clearpage`,
    `# B`) leave a blank line;
  - a div that begins with a heading, with no heading of that level or
    higher after it (nor a div that begins with one) and none of the
    classes `cell`, `column`, `columns`, `fragment`, is a `<section>`: the
    div's identifier (else the heading's, which the heading then loses),
    the heading's classes then the div's (`section` dropped), the
    heading's keys over the div's. If the div adds no class (as a list,
    duplicates dropped, equal to the heading's) and no key, and the two
    have no two identifiers, it is the heading alone, with the
    identifier: `Div ("",[],[]) [Header ...]`. `::: note` then `# H` in
    plain markdown is `<section id="h" class="note">`;
  - a div of class `section` (no heading) is a `<section>`.
- **Headings** of a level below 1 or above 6 are paragraphs; above 6 with
  the class `heading`.
- **Links**: a link in a link is a `span` (HTML has no `a` in `a`).
- **citeproc's output**: a link to `#ref-...` in a citation has the role
  `doc-biblioref` (before its keys); a div `refs` or of class
  `csl-bib-body` the role `list`, of class `csl-entry` `listitem` (after
  its keys); an entry's paragraphs are written bare; a span's classes
  `csl-no-emph`, `csl-no-strong`, `csl-no-smallcaps` are a style.
- **Images**: `width` and `height` as pandoc's manual says
  ("Extension: link_attributes"): a number (digits, an optional
  fraction), optional spaces, a unit (`px`, `cm`, `mm`, `in`, `inch`,
  `pt`, `pc`, `em`, `%`, or none); in pixels an attribute, a whole number
  (truncated); in another unit a CSS length in `style` (`%` as Haskell
  shows a double: `50.0`, `1.0e-2`; others to five decimals: `1.5cm`);
  anything else left out. The style is the image's own (if any), `;`,
  the lengths; it comes before the other keys, the pixels after them. The
  alt text is written if the image has any inline (an empty one too). By
  the source's extension (after `?` and `#`, not a host's) or a `data:`
  URI's type, an image is a `<video>` or `<audio>` (`controls`, a link to
  it inside, its text the alt or `Video`, `Audio`) or an `<embed>` (a PDF,
  any type but an image): pandoc asked once for each extension of
  `/etc/mime.types` (`scripts/gen_media.py`, `src/media_table.rs`).
  `![](x.png){width=50%}` and `![](clip.mp4)` are plain markdown.
- **Table cells**: `colspan`, `rowspan`, the identifier and classes, the
  alignment's style, the keys. A cell's own `style` with an alignment is
  written after it, its declarations again (`color: red;`), `text-align`
  dropped, all dropped if one is not a declaration. A footer of empty
  cells is none by their spans as laid out.
- **Smaller**: a definition list's term with no definition leaves a blank
  line; a note whose blocks write nothing has no line before its back
  link; ↩ and ↔ in inline code get U+FE0E as in text; code of class
  `variable` or `sample` is a `var` or `samp`; a span's classes
  `underline`, `mark`, `dfn`, `kbd`, `abbr`, `smallcaps` are elements, one
  in another in their order, the first with the span's attributes.
- **Slides' conventions, which pandoc applies in any HTML**: a `column`
  div's `width` is `style="width:...;"` (as written); a `columns` div's
  blocks are joined with no line ending; inside an `incremental` div
  (until a `nonincremental` one) every list has the class `incremental`.

**Deliberate differences** (pandoc's own bugs, not copied; Upstream issues
20 to 23, with a reproduction each): an empty bullet list is no task list
(20); a note's links stay links when its reference is in a link (21); a
span's classes before an element class are kept, and a small-caps span's
other classes are in its one `class` (22); an incremental list's
`example` or `task-list` class shares its one `class` (23). And, from
before, raw TeX that is only definitions given to MathJax ("Phase 3",
latex_macros).

**Known, not engineered for** (only the fuzzer's shapes):

- a column width beyond what 64 bits hold, or not finite: pandoc writes
  all its digits (`99999999999999991611392%`), pandadown a saturated one;
- a section's div with a key twice: pandoc keeps the last value and
  moves it after the others, pandadown the first, in place;
- a figure of one image whose caption is not one paragraph: pandoc
  compares the image's alt text with the caption's text for
  `aria-hidden`, pandadown only with a paragraph's;
- an extension pandoc knows that `/etc/mime.types` does not list is an
  `<img>`; a cell's style that is no list of declarations (`a:b:c`) is
  read more loosely than pandoc reads it;
- the classes that keep a div from being a section are those found by
  asking (`cell`, `column`, `columns`, `fragment`);
- a heading whose text is one NUL character: pandoc writes no heading at
  all (an empty line), pandadown an empty one (`<h2></h2>`; two NULs, or a
  NUL in a paragraph, are the same in both). Found in review by a seed
  the first runs had not used (11).

Both writers write invalid HTML in two places, left as pandoc's: a note
reference in a link is an `a` in the `a` (`[a^[n]](/u)`), and a key `id`
or `class` is a second attribute of that name.

Speed (callgrind, 1.2 MB of the manual repeated, to HTML): gfm 294.5M
instructions before, 293.4M after; pfm 418.7M, 421.7M. A `Str`'s text
was scanned twice, for ↩ and ↔ and then to escape it; one pass now.

## Upstream issues (found; reported where it says so)

Bugs found in pandoc or its libraries while matching them, with a
reproduction each, to report (Kolen decides when).

1. **gridtables: a combining mark against a border hides the border**
   (tarleb/gridtables 0.1.1.0 and `main` as of 2026-09-27; pandoc 3.12;
   still in gridtables 0.1.1.1, pandoc 3.13 and 3.14).
   `toCharGrid` (`Text/GridTable/Trace.hs`) puts zero-width characters
   with the character *after* them (`CZ marks c`), so in `o̞|` the `|` is
   a `CZ`, not a border. Unicode's combining marks follow their base; they
   belong with the character before. Reproduction (`o` then U+031E):

   ```
   $ printf '+---+---+\n| o\xcc\x9e| b |\n+===+===+\n| x | y |\n+---+---+\n' | pandoc -t native
   ```

   The header is one cell over both columns, `o̞| b |`, where it should be
   two, `o̞` and `b`. Introduced by the fix for gridtables #10 (combining
   characters made cells span rows), which gave them no column; #4 (open:
   zero-width joiners) is related. Fix: attach zero-width characters to
   the preceding character (`C c` followed by its marks), as pfm does
   (`src/grid.rs`, `to_grid`; spec `grid_tables.md`, a deviation).

2. **pandoc's markdown reader drops a line ending just before a span's
   `]`** (pandoc 3.12.1, 3.13, 3.14). Since 3.12.1 (435570250, "don't trim spaces in
   inline span", for insertions and deletions, #11904) a span's spaces
   stay, but its text is parsed on its own (`inBalancedBrackets inlines`),
   so a final line ending meets `eof` in `endline` and gives nothing:

   ```
   $ printf '[a\n]{.x} [b \n]{.x} [\nc]{.x}\n' | pandoc -t native
   ```

   gives `Span [Str "a"]`, `Span [Str "b", Space]` and
   `Span [SoftBreak, Str "c"]`: the first should end in `SoftBreak`, as the
   third begins with one, and the second in `SoftBreak` as elsewhere (a
   line ending after spaces). Fix: in `endline`, `eof` gives a soft break
   too inside such a sub-parse, or the span's text is parsed in place.
   pfm keeps the line ending (spec `core.md`, a deviation).

3. **commonmark-hs's fancy_lists takes any lowercase letter as a list
   marker** (pandoc 3.12.1, 3.13, 3.14; found 2026-10-16). `é)` and `ß.` start ordered
   lists numbered 137 and 127 (the letter's code point minus `a`'s, plus
   one); pandoc's markdown takes only `a`–`z`, as its manual says:

   ```
   $ printf 'é) x\n' | pandoc -f commonmark_x -t native
   ```

   gives `OrderedList (137, LowerAlpha, OneParen) [[Plain [Str "x"]]]`.
   Fix: `isAsciiLower` (and `isAsciiUpper`) for the marker. pandadown takes
   `a`–`z` only (a random difference in `scripts/difftest.py`).

4. **commonmark-hs's smart spec: an unmatched `"` is an opening quote**
   (`test/smart.md`, pandoc 3.12.1, 3.13, 3.14; found 2026-10-16). Its prose says
   any unmatched double quote is a left one, so `a 33" TV` gives `33“`;
   its one example is a `"` that could open (dialogue continued over
   paragraphs). commonmark.js 0.31.2 (CommonMark's reference
   implementation, with `smart`) and pandoc's markdown read a `"` that
   cannot open as a right quote:

   ```
   $ printf 'a 33" TV\n' | pandoc -f commonmark+smart -t native
   ```

   gives `Str "33\8220"`; commonmark.js gives `33”`. Fix: the prose, and
   the implementation, as commonmark.js: only a `"` that can open is a
   left quote. pfm follows commonmark.js (Kolen, 2026-10-16; spec
   `smart.md`).

5. ~~**commonmark-hs reads the end of its input as no line ending**~~
   **Fixed in commonmark 0.3.2 (pandoc 3.14)**: its token stream always
   ends with a line ending (jgm/commonmark-hs#179, reported by someone
   else); 348 generated metadata values now read as pandadown reads them.
   (commonmark 0.3.1; pandoc 3.1.3, 3.13; found 2026-10-16 for headings,
   the rest 2026-11-06). CommonMark's spec ends a line "by a line ending or
   by the end of file"; commonmark-hs's block parsers look for a `LineEnd`
   token (`lookAhead lineEnd`), so on a last line without one `***` is no
   thematic break, a pipe table's divider or row no row, `<span>`, `<div`
   and `<script` no HTML block, and `-`, `1.`, `:` and `- [ ]` no marker;
   and a paragraph starts wherever nothing is left of that line after a
   container's start, an ATX heading, attributes or a block closed on it
   (`paraSpec` asks only `notFollowedBy lineEnd`): `# h` is
   `[Header, Para []]` (`pandoc.read("# h", "commonmark")` in pandoc's
   Lua). pandoc's command gives its input a final line ending, so a
   document never shows it; a metadata string without one is parsed as
   it is:

   ```
   $ printf -- '---\na: "# h"\nb: "-"\nc: "***"\n---\n' | pandoc -f commonmark_x -s -t native
   ```

   gives `a` `[Str "h", LineBreak]` (the empty paragraph's separator),
   `b` `[Str "-"]` and `c` `[Str "***"]`; pandadown reads them as the spec
   does: `[Str "h"]`, `[]` (an empty item) and `[]` (a thematic break).
   Only an HTML block's text ends without a line ending, as
   commonmark-hs's (there is none). Of 9,030 generated values (block
   starts on one to four lines), 1,418 differ, all but 12 (deviation 1)
   for this. Fix: `void lineEnd <|> eof` wherever a line ending is looked
   for (the fences and setext underlines have it), and no paragraph start
   at the end of the input. pandadown's reading is kept (Kolen,
   2026-12-16; DEVIATIONS.md, 20); with pandoc 3.14 the only metadata
   values left that differ (12 of 2,400 generated, 2026-12-16) are
   deviation 6's (an HTML block of the seventh kind after a lazy line).

6. **commonmark-hs's block attributes: a line indented by one to three
   spaces after them fails the whole parse** (commonmark 0.3.1 and
   0.3.2, pandoc 3.13 and 3.14; found 2026-11-06). **Fixed in
   commonmark-extensions 0.3 (pandoc 3.15)**: deviation 22 withdrawn.

   ```
   $ printf '{#id}\n x\n' | pandoc -f commonmark_x -t native
   ```

   exits with `Error at (line 2, column 2): unexpected x`, and so do
   `{#id}` before `   # h` or indented code; in a metadata value, the
   whole metadata block is refused. `attributeSpec`'s `blockContinue`
   (`Blocks.hs`) has no `try`: `nonindentSpaces` takes the spaces, the
   attribute parser then fails having consumed input, and `checkContinue`'s
   `<|>` does not backtrack. pandadown gives the attributes to the block
   that follows, as without the spaces (` x`: `Div ("id", [],
   [("wrapper", "1")]) [Para [Str "x"]]`; indented code: `CodeBlock ("id",
   [], []) "code"`). Fix: `try` the continuation.

7. **commonmark-hs: a declaration needs whitespace after its name**
   (commonmark 0.3.2, pandoc 3.14; issue #14; deviation 7).

   ```
   $ printf 'x <!b>\n' | pandoc -f commonmark -t native
   ```

   gives `Str "<!b>"`; commonmark.js 0.31.2 and cmark give raw HTML.
   Spec 0.31.2: "the string `<!`, an ASCII letter, zero or more
   characters not including the character `>`, and the character `>`".
   `htmlDeclaration` (`Tag.hs`) reads a name of ASCII letters, then
   `whitespace`, which is the older spec's rule ("a name consisting of
   one or more uppercase ASCII letters, whitespace..."). Fix: after
   `<!`, a token that begins with an ASCII letter, then anything but
   `>`.

8. **commonmark-hs: whitespace before an inline link's `)` only where a
   title follows** (commonmark 0.3.2, pandoc 3.14 and 3.10.2; issue #15;
   deviation 8). **Fixed in commonmark 0.4 (pandoc 3.15)**: deviation 8
   withdrawn.

   ```
   $ printf '[a](b )\n[c](d\n)\n' | pandoc -f commonmark -t native
   ```

   gives text for both; commonmark.js gives two links. `pInlineLink`
   (`Inlines.hs`): `title <- option "" $ unEntity <$> (whitespace *>
   pLinkTitle)` consumes the whitespace and then fails on the missing
   title without backtracking, so the `optional whitespace` after it is
   never reached. Fix: `try (whitespace *> pLinkTitle)`.

9. **commonmark-hs: a closer partly used stops at another closer's
   bottom** (commonmark 0.3.2, pandoc 3.14; pandoc 3.10.2 reads it as the
   spec; deviation 9).

   ```
   $ printf 'a****r***a\n' | pandoc -f commonmark -t html
   ```

   gives `a**<strong>r</strong>*a`; commonmark.js and cmark give
   `a*<em><strong>r</strong></em>a`. `processEm` (`Inlines.hs`) keys
   `stackBottoms` by `length ts mod 3`, what is left of the closer's run
   (the spec's `openers_bottom` goes by the run's own length), and the
   new element takes its opener's position (`chunkPos chunk`): after
   `****` and `***` make the strong, the last `*` (one left of three)
   has the key that `****` left when it found no opener (four, so 1),
   the cursor stands on the strong at that very position, and the search
   stops before the `**` to its left. So for `q**y a* b **c***`, and for
   smart quotes (`""~"-""/`). Fix: key by `delimLength`, and give the
   element a position after its opener's.

10. **commonmark-hs: an HTML block of the seventh kind interrupts a lazy
   paragraph** (commonmark 0.3.2, pandoc 3.14; deviation 6).

   ```
   $ printf -- '- o\n<a href="">\n' | pandoc -f commonmark -t native
   ```

   gives the list, then `RawBlock "<a href=\"\">\n"`; commonmark.js and
   cmark keep the tag in the item's paragraph, as a lazy continuation.
   `interruptsParagraph` (`Blocks.hs`) looks at the node stack's top,
   but `processLine` has closed the unmatched paragraph before block
   starts are tried. Fix: refuse a block that cannot interrupt a
   paragraph also where `maybeLazy` holds.

11. **commonmark-hs: every character that is no letter, digit, mark or
   space is punctuation for flanking** (commonmark 0.3.2; deviation 10).
   `a*` U+200D `b*` is no emphasis for pandoc, and none either with a
   soft hyphen, a zero-width non-joiner or a private-use character
   there; spec 0.31.2 defines Unicode punctuation as the general
   categories P and S (commonmark.js: emphasis). `pDelimChunk` asks
   `next /= WordChars`. Fix: punctuation by `isPunctuation c || isSymbol
   c`; whitespace by Zs and tab, line feed, form feed, carriage return.

12. **commonmark-hs: an HTML block whose end is on its first line goes
   on** (commonmark 0.3.2, pandoc 3.14; deviation 11). **Fixed in
   commonmark 0.4 (pandoc 3.15)**: deviation 11 withdrawn.

   ```
   $ printf '<!-->\n*a*\n' | pandoc -f commonmark -t native
   ```

   gives one `RawBlock "<!-->\n*a*\n\n"`; commonmark.js gives the HTML
   block `<!-->` and a paragraph with emphasis (also `<!--->`, `<?>`).
   The end is looked for after the start (`<!--`, `<?`), but the spec's
   end condition is "the line contains the string `-->`", which begins
   inside the start here. Fix: look for the end in the whole line.

13. **commonmark-extensions' fenced divs: a closing fence is held for an
   open div that the line does not reach** (0.2.8; deviation 12).

   ```
   $ printf '::: a\n> ::: b\n:::\nx\n' | pandoc -f commonmark_x -t native
   ```

   gives `Div a [BlockQuote [Div b []], Para [":::", SoftBreak, "x"]]`:
   the `:::` closes nothing and is text (pandoc's markdown closes `a`).
   The div's continuation refuses to close when any open div is inside
   it, though the block quote that holds `b` ends on this very line.
   Fix: only a div in containers that the line continues may take the
   fence.

14. **commonmark-extensions' definition lists: an empty definition in a
   list item ends the list** (0.2.8; issue #16; deviation 13).

   ```
   $ printf -- '- d\n\n  :\n  b\n' | pandoc -f commonmark_x -t native
   ```

   gives `BulletList [[DefinitionList [([Str "d"], [[]])]]]`, then `Para
   [Str "b"]` outside the list, though `b` is indented into the item; in
   a block quote or a fenced div the same lines keep `b` inside, and so
   does `  : x`.

15. **commonmark-extensions' implicit heading references: a label with
   brackets** (0.2.8; issue #17; deviation 14).

   ```
   $ printf '![[foo]]\n# [Foo]\n[foo]:l\n' | pandoc -f commonmark_x -t native
   ```

   gives an `Image` to `#foo`: `addHeadingRef` inserts the heading's
   source text `[Foo]` as a label, and a shortcut reference's label is
   the source between its brackets, never checked against the spec's
   "unescaped square bracket characters are not allowed". Fix: check
   the label where it is looked up (or where the heading's is made).

16. **commonmark-hs with footnotes: a heading in a footnote gets no
   automatic identifier and is no implicit reference** (pandoc 3.14;
   deviation 15).

   ```
   $ printf '[^1]\n\n[^1]:\n    # o\n' | pandoc -f gfm -t native
   ```

   gives `Header 1 ("", [], [])` in the note; pandoc's markdown gives it
   `"o"`. The identifiers' and references' final passes walk the
   document's blocks; a footnote's are kept elsewhere.

17. **commonmark-extensions' math: `$%` again and again is quadratic**
   Reported 2026-12-22: jgm/commonmark-hs#196.
   (0.2.8, pandoc 3.14; found 2026-11-12 by `examples/superlinear`).

   ```
   $ python3 -c "print('\$%'*40000)" | pandoc -f commonmark_x -t json
   ```

   takes 44 s (80 KB; 8 s for 40 KB; 15 s with pandoc 3.15): since 0.2.8 a `%` in `$` math is a
   comment to the line's end, and with no line ending every `$` reads to
   the end of the text and fails. pandadown remembers the failed search
   (`no_line_end_from`).

18. **pandoc's markdown reads `#.` with fancy_lists off** (pandoc 3.14;
   found 2026-11-13; deviation 17). MANUAL.txt: "The `fancy_lists`
   extension also allows '`#`' to be used as an ordered list marker in
   place of a numeral".

   ```
   $ printf '#. a\n' | pandoc -f markdown-fancy_lists -t native
   ```

   gives `OrderedList (1, DefaultStyle, DefaultDelim)`, where `#) a`,
   `(#) a` and `a. x` are paragraphs, as the manual says of all four.
   (`markdown_strict` reads it as a heading.) Fix: `#` only with
   fancy_lists, or the manual.

19. **pandoc: n references to one footnote or definition copy it n
   times** (pandoc 3.14, every reader that has them; found 2026-11-13;
   deviation 16). Reported 2026-12-22: jgm/pandoc#12279.

   ```
   $ python3 -c "n=1333; print('\n---\n[^a]'*n + '::: a'*n)" | pandoc -f commonmark_x -t json | wc -c
   ```

   gives 65,823,742 bytes from 18,662, in 12 seconds and 400 MB (2
   seconds with pandoc 3.15); twice
   the input, four times the output. So for `[a]` n times and `[a]: /`
   with n characters. It follows from the AST (a `Note` holds its
   blocks, a `Link` its target), so only a bound helps: cmark has one
   (`references.c`: what reference links add is at most the document's
   size, or 100 KB; then a reference is not resolved), and pandoc has
   one for YAML's aliases since 3.13 (100,000 nodes and characters).
   Suggested: the same for references and notes.

20. **pandoc's HTML writer: an empty bullet list is a task list** (pandoc
   3.14; found 2026-11-21). A list is a task list if all its items are
   tasks, and a list of no items passes:

   ```
   $ printf '[BulletList []]\n' | pandoc -f native -t html5
   ```

   gives `<ul class="task-list">`. Filters make empty lists (in the
   collection: deflists). Fix: a task list has an item. pandadown writes
   `<ul>`.

21. **pandoc's HTML writer: a note's links are spans when its reference
   is in a link** (pandoc 3.14; found 2026-11-21). The writer turns a
   link in a link into a span, and the note's body, written at the end of
   the document, is still "in" the link:

   ```
   $ printf '[Para [Link ("",[],[]) [Str "a", Note [Para [Link ("",[],[]) [Str "b"] ("/n","")]]] ("/u","")]]\n' | pandoc -f native -t html5
   ```

   gives `<li id="fn1"><p><span>b</span>...`: the note's link is lost.
   Fix: write a note's body outside the link. pandadown keeps the link.

22. **pandoc's HTML writer: a span's classes before an element class are
   dropped; with `smallcaps`, the others are a second `class`** (pandoc
   3.14; found 2026-11-21).

   ```
   $ printf '[d]{.x .dfn}\n' | pandoc -t html5
   $ printf '[Plain [Span ("",["smallcaps","x"],[]) [Str "s"]]]\n' | pandoc -f native -t html5
   ```

   give `<dfn>d</dfn>` (no `x`; `[d]{.dfn .x}` keeps it) and
   `<span class="smallcaps" class="x">s</span>` (two `class` attributes;
   a browser reads the first). Fix: the other classes on the element, in
   one `class`. pandadown writes `<dfn class="x">` and
   `<span class="smallcaps x">`.

23. **pandoc's HTML writer: an incremental list's other class is a second
   `class`** (pandoc 3.14; found 2026-11-21).

   ```
   $ printf '::: incremental\n(@) a\n\n- [ ] b\n:::\n' | pandoc -t html5
   ```

   gives `<ol class="incremental" class="example" type="1">` and
   `<ul class="incremental" class="task-list">`. Fix: one `class`.
   pandadown writes `class="incremental example"` and
   `class="incremental task-list"`.

24. **pandoc's CommonMark writers: a `|` in code in a pipe table's cell
   is not escaped** (pandoc 3.14; found 2026-12-15). commonmark-hs splits
   a row's cells before it reads code, so the text is no table:

   ```
   $ printf '| a | `x\\|y` |\n|---|---|\n| 1 | 2 |\n' | pandoc -f gfm -t gfm | pandoc -f gfm -t native
   ```

   writes `` | a   | `x|y` | `` (three cells over a divider of two), which
   reads back as a paragraph. Fix: escape every `|` of a cell's text, in
   code too, as pandadown does (`` `x\|y` ``).

25. **pandoc's CommonMark writers: a table's attributes after its
   caption's text** (pandoc 3.14; found 2026-12-15). A table written as a
   pipe table, with a caption and an identifier, gets
   `Cap {#t}` after it, in gfm and commonmark_x alike; neither reads the
   `{#t}` as anything but text:

   ```
   $ printf '<table id=t><caption>Cap</caption><tr><th>a</th></tr><tr><td>1</td></tr></table>' | pandoc -f html -t gfm
   ```

   Fix: leave them out (gfm), or write them before the table
   (commonmark_x reads `{#t}` there as the table's), as pandadown does.


26. **commonmark-extensions: attributes alone in a list item go to every
   block of the next item** (pandoc 3.15; found 2026-12-18; deviation 72).
   A line of attributes that nothing follows in its item is given to the
   next item, which gives it to each of its blocks:

   ```
   $ printf -- '- {#y}\n- c\n\n  d\n' | pandoc -f commonmark_x -t html
   ```

   gives `<p id="y">c</p>` and `<p id="y">d</p>`, one identifier twice;
   in a definition list alike. Fix: the first block only, or attributes
   that end an item on nothing.

## Math: MathJax now, an editor later (2026-10-02)

pandadown writes math as pandoc does for MathJax: the TeX untouched, in
`<span class="math inline">\(...\)</span>` and `display` with `\[...\]`.
That form is the renderer's input, not a choice of renderer: MathJax,
KaTeX's auto-render or a host's own converter all read it. MathJax is the
reference renderer (the most complete TeX: environments, `\newcommand`,
`\tag`, extensions); KaTeX is faster with less TeX; native MathML (all
major browsers render MathML Core) makes a rendered equation a plain,
cacheable string, but converting TeX to MathML is pandoc's texmath, a large
job, so if wanted it comes from a library (MathJax's TeX-to-MathML, or a
Rust crate), not from pandadown. Caveat to check before relying on native
MathML: MathML Core leaves out `mlabeledtr`, which is how MathJax writes
`\tag`.

**What an editor needs, and what that fixes in pandadown's design now:**
1. **Each equation renders on its own**: its output is a function of its
   TeX, inline or display, and the macros in force, nothing else. A host
   can then cache rendered math by that key and re-render only equations
   whose key changed, whatever renderer it uses.
2. **So macros are explicit data**, not hidden state: pandadown emits each
   definition as its own element, in document order (effective from where
   it is), and an API can list the definitions in force at any equation
   (for cache keys, or KaTeX's `macros`).
3. **No numbering by the renderer** (MathJax's automatic `tags: "ams"`, or
   `\label`/`\eqref` resolved by it): those make every equation depend on
   the ones before it. Explicit `\tag{...}` is per equation and fine;
   automatic numbers and cross-references, if wanted, are computed by
   pandadown from the AST (e.g. Quarto-style `{#eq-x}`), as text.
4. **Source ranges per math node**: part of the native source map; its
   first slice, the lines of top-level blocks, exists ("Source
   positions"), ranges inside blocks do not yet.

## Source positions (decided 2026-10-01; the top level's lines, 2026-11-22; where the syntax is, 2026-11-23)

**pandoc's sourcepos extension is not supported, on purpose.** It wraps
every word and space in a `Span` (or every block in a `Div`) with
`data-pos="line:col-line:col"`, with the quirks of commonmark-hs's tokens.
That changes the AST's shape for every filter and writer, and copying its
quirks is work for a niche feature. If a pandoc-compatible consumer ever
needs it, it can come later as an opt-in.

For editors, a **pandadown-native source map** is the plan: the AST
exactly pandoc's, and beside it, source ranges. Two slices exist: **the
lines of each top-level block** (`markdown_to_html_blocks`, below), and
**where each piece of syntax is in the text** (`source_spans`, "Source
spans" below).

**`markdown_to_html_blocks`** gives `markdown_to_html`'s HTML in pieces:
one for each top-level block, in order, each with the lines of the input
it came from (its first and last, counted from 1, as the reader counts
lines: `\n`, `\r\n` and a lone `\r` each end one), and one for the end,
where the writer puts the footnotes and the final line ending, which has
no lines. The pieces joined are `markdown_to_html`'s HTML byte for byte
(`tests/source_map.rs`, on every test input and on random documents). That
is what an editor needs to keep a source pane and a preview pane together:
which part of the preview a line made, and which lines a part of the
preview came from. `markdown_to_html_blocks_with` gives a function each
block before it is written, for what a filter would do in a document
read whole. The questions of 2026-10-01, answered for this slice:

- **Lines, not offsets.** The reader changes the text before it parses
  it: tabs become spaces, `\r\n` and `\r` become `\n`, the text is made
  NFC, a byte order mark is dropped, NUL becomes U+FFFD. Each of these
  moves offsets; none changes the number of lines or which line a
  character is on. A map in lines needs no bookkeeping of the
  changes; a map in offsets would.
- **The top level only**, identified by order: a piece is the next
  top-level block. Blocks inside blocks, and inlines, are a later slice.
- **Beside the HTML, not in it**: no `data-pos` attributes, so the HTML
  stays pandoc's.
- **No incremental re-parsing**: the whole text is read each time (it is
  fast: about 40 MB/s).

**How.** The block parser records where each block's first line is (it
did already). Its last line comes after the parse (`end_lines` in
`block.rs`), from one fact: a line that is not blank belongs to the
top-level block that is last when it is read, the one it goes on in or
the one it begins. So a top-level block's lines run up to the next one's
first line, and its last is found from there backwards, past blank lines:
reading a line costs nothing more. The converter gives each top-level
block's AST its lines, and the HTML writer's output is cut where each
block's HTML ends. `markdown_to_html` itself does the same work as
before, within noise (1 MB of this repository's documents, instructions
counted by callgrind: gfm 228.3M before, 228.5M after; pfm 247.0M, 247.0M;
runs of the same build differ by up to 0.15M); `markdown_to_html_blocks`
costs about 1% more than `markdown_to_html` (gfm 231.2M, pfm 249.8M).

**The rules.**

- A block runs from its first line to its last line that is not blank.
  Blank lines after a block are no block's, even where they are text of
  a code block that the end of the input closes.
- A block that the next one interrupts (no blank line between) ends on
  the line before.
- A paragraph's leading link reference definitions are the paragraph's
  (as in pandoc's sourcepos). A setext heading begins with its text, a
  pipe table with its header row.
- An attribute block (`{#id .class}` on lines of its own,
  commonmark_x's `attributes`) belongs to the block it is for, which
  comes right after it, and the blank lines between are that block's
  too.
- pfm, for which pandoc has no sourcepos: a fenced div runs to its
  closing fence; a table and its caption, before or after it, are one
  piece; a definition list begins with its first term; a line block, a
  raw TeX block (an environment to its `\end`) and `$$` display math
  (its paragraph's) are pieces as any block; with native_divs, a
  `<div>`, what it holds and its `</div>` are one piece, as the writer
  makes them one `Div`.
- What makes no block of its own is in no piece: a metadata (YAML) block,
  a title block (pfm), footnotes' definitions (their text is in the end
  piece), link reference definitions on their own, abbreviations'
  definitions (pfm), an attribute block for nothing (at the end, or
  before a footnote's definition).
- A block that writes nothing in HTML (raw TeX, which pandoc's HTML
  writer leaves out) has a piece all the same, an empty one, with its
  lines.
- A piece's HTML begins with the line ending that separates it from the
  one before (the writer writes it before a block, not after).

`tests/source_map.rs` checks, on every test input (all formats, pfm
too) and on 2,000 random documents per run (200,000 once), that the
pieces join to `markdown_to_html`'s HTML; that their lines are in order,
do not overlap, begin and end on lines that are not blank; and that every
line that is not blank is in a piece or is part of something that makes
no block (the run of such lines, read alone, makes no block either). It
pins the rules above, with inputs made for them. The robustness tests,
the fuzz target `read` and `tests/pathological.rs` (`linear_time_blocks`)
run `markdown_to_html_blocks` too.

**Against pandoc's sourcepos** (`scripts/check_sourcepos.py`): pandoc
3.14's `-f FORMAT+sourcepos` wraps each top-level block in a `Div` with
its `data-pos` (or gives the block its own), in commonmark, commonmark_x
and gfm. On the test inputs (the CommonMark spec's examples in the three
formats, commonmark-hs's regressions, commonmark-extensions' tests) and
20,000 random documents made as `scripts/difftest.py` makes them, less
those of the deliberate deviations (whose AST is not pandoc's): 20,047
documents, 41,254 blocks. 6,870 documents differ, every difference of one
of five kinds, all of them pandoc's quirks or a rule above:

| kind | blocks | pandoc's lines | here |
|---|--:|---|---|
| next-line | 6,054 | a block ends on the first line of what comes next, when that line ends it (a paragraph a list interrupts; any list, before whatever follows it, a definition included) | the line before |
| to-end | 2,906 | a block that the end of the text closes (a list, a definition list, a code or HTML block left open) runs over the blank lines to the end, or past it | to its last line that is not blank |
| setext | 971 | a setext heading begins at its underline | at its text |
| table-header | 239 | a pipe table begins at its divider row | at its header row |
| attributes | 24 | a block begins after its attribute block | at the attribute block |

On the test inputs alone (2,423 documents, 3,054 blocks): next-line 95,
to-end 329, setext 92, table-header 18, attributes 6; the rest are the
same.

### Source spans: where the syntax is (2026-11-23)

An editor that previews with this reader wants to style its source with
the same reader, so that the two never disagree: the ranges of what is a
heading, emphasis, a link and its destination, and of the characters that
are syntax and not content, to dim them or, later, to hide them in place.

**`source_spans(input, opts)`** gives a list of `Span { range, kind }`:
`range` is a range of bytes of the input as given (before tabs are
expanded, the text made NFC, a byte order mark dropped, NUL replaced;
always on character boundaries), `kind` a `SpanKind`. A kind is an
*element*, a construct's whole extent (`Heading(level)`, `Emphasis`,
`Link`, `LinkText`, `LinkDestination`, `CodeBlock`, `InfoString`...), or a
*marker*, characters that are syntax inside the element they belong to
(`HeadingMarker`, `EmphasisMarker`, `CodeMarker`, `LinkMarker`,
`ListMarker`, `QuoteMarker`, `Escape`, `Entity`, `HardBreak`,
`TablePipe`...): `SpanKind::is_marker` tells them apart, `SpanKind::name`
names them. The spans come in document order: by start, an outer one
before the ones inside it. Any two nest or are apart; none crosses
another. `pandadown -t spans FILE` prints them, a span a line, indented by
nesting (`examples/spans.rs` gives them to scripts as JSON):

```
$ printf '# Hi *you*\n\n> [a](u "t")\n' | pandadown -f gfm -t spans
0..10 heading 1 "# Hi *you*"
  0..1 heading_marker "#"
  5..10 emphasis "*you*"
    5..6 emphasis_marker "*"
    9..10 emphasis_marker "*"
12..24 block_quote "> [a](u \"t\")"
  12..13 quote_marker ">"
  14..24 link "[a](u \"t\")"
    14..15 link_marker "["
    15..16 link_text "a"
    16..17 link_marker "]"
    17..18 link_marker "("
    18..19 link_destination "u"
    20..23 link_title "\"t\""
    23..24 link_marker ")"
```

**How.** The parsers record what they already know as they read, into a
sink that exists only when spans are asked for (`Option`, `None` for every
other entry point), and nothing about them is put in the AST:

- The block parser (`block::parse_recording`, `spans::BlockRec`) records
  markers where it matches them (a `>` as a line goes on in a quote, a
  list item's marker, fences, a table's rows and pipes), each block's start
  and the end of its last line that is not blank, and, for each block that
  has text (`Node::content`), where each of its lines came from in the
  document and how much has since been taken off its front (link
  reference definitions, a fenced code block's info line, abbreviations'
  definitions).
- The inline parser records each finished token's spans where it makes it
  (a code span's backticks, math's dollars, an autolink, an entity, an
  escape: `atom`), keeps on each bracket where it opens, closes and what
  follows it ends (a link's destination and title, a reference's label),
  and after emphasis is matched walks the tokens as `build` does
  (`record`): a match's delimiters are on its two delimiter runs, so each
  emphasis's range is found from them, with `build`'s frames and depth
  limit. It builds no inlines.
- One walk over the block tree (`convert::inline_spans`) reads each
  block's inline text as the converter reads it (the same text, trimmed
  the same; the same references, headings among them; the same rule for a
  note's reference in a note), once, in document order: a heading is read
  once (the converter reads one twice, for its identifier), and a note's
  text where its definition is (the converter reads it where it is
  referred to, once for each reference).
- An offset then goes from the inline text to the block's text, to the
  document (`spans::Pieces`, a line's start in each), to the text as the
  reader prepared it, and back to the input (`spans::Origin`): each step of
  the preparation (a byte order mark and `\r\n`; tabs; NUL; NFC) as the
  stretches it replaced, found again from the input; none where nothing
  changed, which costs one comparison. NFC's stretches are found between
  Unicode's stable boundaries (a starter that is NFC alone), line by line
  as the reader normalizes. The map is monotonic: an offset inside a
  stretch maps to the stretch's start, so spans that nest still nest, and a
  span inside one stretch (inside a tab's spaces) may become empty and is
  dropped.
- The spans are sorted (by start, the longer first, the outer first where
  two have one range: a link's text that is all emphasis); a span that
  would cross one before it is dropped, which a debug assertion says never
  happens (none does on any test or fuzzed input).

**The rules**, where a choice was made:

- An element runs from its first character (its marker, where it has one:
  a list item from its bullet, a quote from its first `>`, a fenced code
  block from its fence) to its last; a block to the end of its last line
  that is not blank, or of its last marker after it (a closing fence, a
  quote's last `>`). Blank lines after a block are no element's. A setext
  heading begins at its text (after any reference definitions before it).
- A container's markers on later lines (a quote's `>`) lie inside
  whatever runs over those lines (a list item, a code block, a code span or
  emphasis over lines): they nest by range in what they do not belong to.
  An editor that dims markers needs no more; one that asks which element a
  marker is for looks at the kinds (a `QuoteMarker` is a quote's).
- Emphasis, strong, strikeout, superscript, subscript and highlight have
  their two delimiters as markers: the characters of their runs that the
  match used, the innermost match nearest the text (`***a***` is emphasis
  `*`...`*` around strong `**`...`**`). A delimiter that matched nothing is
  text. Two of a kind side by side are two spans, though the AST melds them
  into one inline (`*a*_b_` is one `Emph`).
- A link or image: `[` (`![`), its text (`LinkText`), `]`, then `(`, its
  destination (as written, `<...>` included), its title (quotes included),
  `)`; or `[`, its label, `]` (a reference); its parts and markers cover it
  but for whitespace. Attributes after it (`{...}`) are a marker beside it.
  A link reference definition likewise: `[`, label, `]:`, destination,
  title.
- A code span: its two backtick runs; a raw inline (`` `x`{=html} ``)
  also its `{=html}`. A fenced code block: its fences, and its info
  string as an element (attributes in it included); a raw block
  (```` ```{=html} ````): its fences and its `{=html}`.
- A heading: its `#`s, and its closing `#`s where they close it (before
  attributes they are text, as pandoc reads them); a setext heading's
  underline; attributes are a marker in it.
- A pipe table: each row (header and body; the delimiter row is a marker
  of its own), each cell's text without the spaces around it, each `|`;
  a row's cells past the header's count (which the AST drops) have no
  cell. In CommonMark's tables a cell's `\|` has its backslash as an
  escape, in a code span too.
- A grid table (2026-11-27): its head, bodies and foot (`TableHead`,
  `TableBody`, `TableFoot`) and each row (`TableRow`), as whole lines, from
  the first line's start to the last's end, the borders between them
  outside; attributes after a line, a marker; the borders as markers,
  each `|` a `TablePipe` and each run of `+`, `-`, `=` and `:` along a line
  a `TableBorder`. A cell is a rectangle, so its text is a `TableCell` on
  each of its lines that is not blank (after the space the reader takes
  off, without the spaces at its end), and its own spans (its text is read
  as the converter reads it, a document of its own: `grid_spans`) are cut
  at its lines: an element over several of them is a span on each, the
  later ones `Span::continued`, all but the last `Span::continues`. Such
  pieces nest in the line's `TableCell`, which nests in the row (or, on a
  line between rows that a cell spanning rows goes through, in the part).
  A cell that overlaps one before it has no spans: they would cross the
  other's (a guard since 2026-12-17: the grid reader drops a cell where
  an earlier one is, as pandoc does, #98).
- An escape's backslash, an entity, a hard break's backslash or trailing
  spaces (or the tab the reader made them from), and attributes (on a line
  of their own, or after the word, link or code they are for) belong to
  the text or block they are in, which may have no element (a paragraph
  has none): the only markers outside any element.
- A footnote's reference: `[^` and `]`; its definition: `[^label]:`. An
  inline note: `^[` and `]`. A citation (pfm): the whole of it, and each
  key in it (`CitationKey`); the text in its brackets has its own spans. A
  task box: gfm's where the block parser finds it, pfm's where the
  converter does (in the inlines).
- An HTML comment, inline or a block, is `HtmlComment`; raw TeX, inline or
  a block, `RawTex`.

**What is covered.** The constructs of CommonMark, of `commonmark_x`'s and
`gfm`'s extensions, and pfm's syntax in rough order of how common it is in
writing:

| construct | element | markers |
|---|---|---|
| ATX and setext headings | `Heading(level)` | `#`s, closing `#`s, underline; attributes |
| emphasis, strong | `Emphasis`, `Strong` | delimiters |
| strikeout, superscript, subscript, highlight (`==`) | their own | delimiters (a short `^x`'s one) |
| code spans | `Code` | backticks |
| fenced and indented code | `CodeBlock`, `InfoString` | fences |
| links, images (inline, reference) | `Link`, `Image`; `LinkText`, `LinkDestination`, `LinkTitle`, `LinkLabel` | `[` `![` `]` `(` `)`; attributes |
| autolinks (`<...>`, bare URLs and emails) | `Autolink` | `<` `>` |
| wikilinks | `WikiLink`; with a `|`, `LinkText` (what is shown) and `LinkDestination` (the page), on the sides the extension says, each without the spaces around it | `[[` `]]`, `|` |
| link reference definitions | `LinkDefinition`, `LinkLabel`, `LinkDestination`, `LinkTitle` | `[`, `]:` |
| block quotes, alerts | `BlockQuote` | `>`, `[!NOTE]` |
| list items, task items | `ListItem` | bullet or number; `[ ]`, `[x]` |
| thematic breaks | `ThematicBreak` | |
| inline and display math (`$`, `$$`, `\(`, `\[`) | `InlineMath`, `DisplayMath` | delimiters |
| raw HTML (inline, blocks), HTML comments | `RawHtml`, `HtmlBlock`, `HtmlComment` | |
| raw TeX (pfm), raw attributes | `RawTex`, `RawInline`, `RawBlock` | backticks or fences; `{=format}` |
| escapes, entities, hard breaks | | backslash; the entity; backslash or spaces |
| fenced divs | `Div` | fence lines |
| bracketed and native spans | `Span` | `[` `]` and attributes; the tags |
| footnote references and definitions, inline notes | `FootnoteReference`, `FootnoteDefinition`, `InlineNote` | `[^` `]`, `[^label]:`, `^[` `]` |
| pipe tables | `Table`, `TableRow`, `TableCell` | pipes, the delimiter row |
| definition lists | `DefinitionTerm`, `Definition` | `:` or `~` |
| attributes (blocks, inlines, headings, code) | | `{...}` |
| citations (pfm) | `Citation`, `CitationKey` | |
| example lists (pfm) | `ListItem` | `(@label)` |
| line blocks (pfm) | `LineBlock` | each `\|` (their text's spans, as the converter makes it: lines joined, indentation as no-break spaces) |
| metadata: YAML, pfm's title block | `MetadataBlock`, `TitleBlock` | |
| emoji | `Emoji` | |
| grid tables (pfm) | `Table`, `TableHead`, `TableBody`, `TableFoot`, `TableRow`, `TableCell` (a line each), and their cells' text's spans, cut at its lines | `\|`, borders (`+-=:`), attributes |
| table captions (pfm) | | their text's spans; no element |

Not covered yet, so unstyled text: smart quotes, dashes and ellipses (text that the reader replaces, with no
markup to dim); an example's reference (`@label`, a number in the AST);
abbreviations' definitions (pfm); MultiMarkdown's heading identifiers
(`# Heading [id]`); a table's caption's `:`; the attributes inside a code
block's info string, apart from it.

**True to the AST** (`tests/source_spans.rs`). A span is there exactly
when the AST has its construct: on every test input in its format, on
1,000,000 random documents (2,000 in each run; 300,000 again with grid
tables' insides, 2026-11-27) and on 50,000 random grid tables (the table
model's, `random_grid_tables`: nested, crooked, between paragraphs; 2,000
in each run), the spans of each kind are
as many as the AST's constructs of that kind (outside notes, which both
sides count where their text is), with these differences, each pinned by
a test:

- side by side, two emphases of a kind are two spans and one inline (the
  AST's `Builder` melds them);
- an implicit figure's caption repeats its image's text (counted once);
- native_divs: `<div>` and `</div>` are HTML blocks here, a `Div` in the
  AST; tex_math_gfm: ```` ```math ```` is a code block here, display math
  in the AST;
- a footnote definition that nothing refers to has its spans, and no
  place in the AST;
- a citation in another's brackets (`[@a @b]`) is a key here, a `Cite` in
  the AST's suffix;
- an element that a grid table's cell cuts at its lines is a span on
  each line (counted once: the first, which is not continued);
- a grid table's cell that overlaps one before it (a crooked table's)
  had no spans, and the AST its text twice (`overlapping_cells`); since
  2026-12-17 the reader drops such a cell, as pandoc does (#98);
- what is not covered (above): a table's short caption (an attribute's
  value read as inlines).

Every span is well formed (in order, nested or apart, in the text, on
character boundaries, a marker inside an element but those above), and
the markers have the properties that no oracle checks: emphasis's two
delimiters are at its ends, alike, one or two of `*_~^=` as its kind
says, and between them is its content; a code span's two backtick runs
are alike and at its ends, and the text between, as CommonMark (or pfm)
strips it, is the AST's code (as sets, on every test input); a heading's
`#`s are its level, or its underline is `=` for 1 and `-` for 2; a link's
parts and markers cover it but for whitespace; a quote marker is `>`, a
table pipe `|`, an escape `\`, an entity `&...;`. Offsets are the
input's through every change the reader makes (`offsets_of_the_input_as_given`):
against a model of the preparation written apart, with a tab and a NUL at
every position of documents of every construct, `\r\n` and `\r`, a byte
order mark, and decomposed characters that NFC composes. `examples` and
`where_the_spans_and_the_ast_differ` pin the rules above.

**Against pandoc's sourcepos** (`scripts/check_spans.py`). pandoc
3.14's `+sourcepos`, in commonmark, commonmark_x and gfm, gives a
`data-pos` to each inline it wraps in a `Span` and each block it wraps in
a `Div`, and to those with attributes of their own (a code span, a link,
a heading, a code block...): for each kind compared (emphasis, strong,
strikeout, super- and subscript, code, links, autolinks, images, math, raw
HTML and comments, bracketed spans, emoji, note references; headings,
code blocks, raw blocks, block quotes and alerts, thematic breaks, tables,
fenced divs), in order. Inlines are compared by their first and last
character, blocks by where they begin and the line they end on. pandoc
gives a list item no position (a block in an item has its own), so items
are not compared; pfm has no oracle. On the test inputs and 20,000 random
documents made as `scripts/difftest.py` makes them, less the deliberate
deviations: 20,047 documents, 31,221 elements; 2,190 differ, every
difference of one of six kinds:

| kind | elements | pandoc's | here |
|---|--:|---|---|
| setext | 974 | a setext heading begins at its underline | at its text |
| to-end | 689 | a block that the end of the text closes runs over the blank lines to the end | to its last line that is not blank |
| closer-run | 547 | emphasis whose closing run another match inside it shares ends inside the run (`***a***`'s emphasis ends before its last `*`) | after its own delimiter |
| table-header | 254 | a pipe table begins at its delimiter row | at its header row |
| tab | 56 | a position inside a tab's spaces (an indented code block in a quote: `>\t\tcode`) | the tab's start: an offset of the input is never inside a character |
| html-indent | 53 | an HTML block begins with its indentation (its text) | at its `<` |

On the test inputs alone (2,423 documents, 2,479 elements): setext 83,
to-end 21, closer-run 52, table-header 20, tab 9, html-indent 6; the rest
are the same.

**Costs.** Nothing is recorded unless spans are asked for, and the other
entry points take the same paths: 1 MB of this repository's documents,
instructions counted by callgrind, before and after (runs of the same
build differ by up to 0.4M):

| | gfm before | gfm after | pfm before | pfm after |
|---|--:|--:|--:|--:|
| `markdown_to_html` | 272.9M | 273.2M | 301.1M | 301.1M |
| `markdown_to_html_blocks` | 274.5M | 274.9M | 303.1M | 302.7M |
| `parse` and `to_html` | 271.2M | 271.3M | 299.5M | 299.4M |

`source_spans` costs less than a plain `parse` (it builds no inlines):
193.9M where `parse` takes 217.2M (gfm), 198.0M where it takes 244.9M
(pfm); about 12 ms for the megabyte, 44,000 spans, at a peak of 12.7 MB
(`parse`: 25 MB). A document of ordinary size (tens of kilobytes) takes
well under a millisecond: fast enough to read again at each keystroke.

**A few kinds alone** (`source_spans_where(input, opts, keep)`,
2026-12-03). A reader that wants only some kinds (Panda's rename, which
reads every link destination and wikilink of a note to keep them working)
paid for every span: about 7 spans for each `[a](x.md)`, held three times
over at the end (the parsers' list, the sorted one, the answer), 24 bytes
each. `keep` is asked of each span's kind as it is made: the block
parser's spans and the element spans are filtered before they are
gathered, and the inline walk filters each block's spans when the next
block begins (`convert::keep_from`), so what is not kept is held for one
block at a time; `finish` filters what is left (a title block's,
metadata's). The answer is `source_spans`' filtered, which
`tests/source_spans.rs` checks on every test input (the links' kinds,
markers, elements, each kind alone) and on the random documents and grid
tables. Measured by Panda (`panda-core`'s `examples/links_memory.rs`,
peak resident memory of its scan of one note, release build), before and
after:

| note | before | after |
|---|--:|--:|
| prose, a link every three sentences, 10 MB | 58.9 MB (162 ms) | 34.3 MB (100 ms) |
| a list, a link an item, 1 MB | 29.3 MB | 21.5 MB |
| nothing but links, in paragraphs of 80, 13 MB | 481 MB (1.5 s) | 134 MB (0.7 s) |
| nothing but links, one paragraph, 13 MB | 976 MB | 982 MB |

The last is the inline parser's own state for one paragraph of 1.3
million links (its brackets, 168 bytes each, its tokens, and the
paragraph's spans before they are filtered), which `parse` holds too
(1.41 GB for that note). Lowering it would mean a smaller bracket and
filtering inside `Parser::record`, for a paragraph no real note has: not
done.

**What is left**: what is not covered (above); spans for a changed block
alone (the whole text is read each time, as for the lines); offsets in
the units a consumer counts in (UTF-16 in JavaScript: a conversion per
line at the API's edge, not inside); a JavaScript API for the spans
(`-t spans` already works through `js/pandadown.mjs`, as text, in UTF-8
bytes).

## The table model (2026-11-27)

Panda keeps the source file as the truth. Kolen decided on 2026-11-27
that tables get a spreadsheet-like table editor that supports merged
cells from the start, and helpers in the text that work on grid table
syntax directly, as Emacs org-mode's tables do (Tab to the next cell, the
table realigned as one types, rows and columns added, moved, removed).
Pipe tables are limiting: a pipe table given what it cannot hold becomes
a grid table. Both need the same thing from pandadown: a table read as
cells that each keep their own source text, and that model written back
as an aligned grid table. That is `pandadown::table` (`src/table.rs`).

**The model.** `table::tables(input, opts)` reads every table of the
input (not those in another's cells) as a `Table`; `table::table_at(input,
offset, opts)`, the one at a byte offset (in it or its caption, or at
their end). A `Table` holds:

- `kind`: `Pipe` or `Grid`, and the `extensions` it was read with;
- `columns`: each `Column`'s alignment and `width`, the characters the
  source drew between its borders (a pipe table's, its delimiter's
  dashes and colons);
- `parts` (`Part`: `Head`, `Body` or `Foot`, how many rows, the
  attributes after the line above it) over `rows` (`Row`: its attributes
  after its first line, its lines in the input);
- `cells`: each `Cell` at its first row and column (counted over the
  whole table) with its row and column spans, its `text`, where each line
  of the text is in the input (`lines`), and its own alignment (`align=`
  in its attributes). Every place of the grid is covered by one cell, and
  no cell crosses from one part into another;
- `caption` (`Caption`): its text as written, where it is, whether it
  comes before the table, and what is between them;
- `range` (what the writers' text replaces: the table, its caption and
  what is between), `table_range`, the `prefix` its later lines begin with
  (a block quote's `> `, a list item's indentation, the table's own
  indentation) and the `line_ending` (`\r\n` where the input has it).

A cell's text is its source: a pipe table's cell, its line without the
spaces around it (escapes kept: `a \| b`); a grid table's, its lines as
the reader gives them to the cell's own block parser (without the space
after the `|` where every line has one, without spaces at their ends),
blank lines at its end left out. So the text alone reads as the cell's
blocks (a pipe table's, as its inlines), its first line `{...}` its
attributes (grid_tables_x). The texts are those of the text as the
reader prepared it (tabs expanded, NFC, `\n`); the ranges are the input's
as given, as the source spans' are. A grid table whose cells overlap
(no grid's text can show them) is not read: the editor shows it as
text. Since 2026-12-17 the reader makes none (a cell where an earlier one
is is dropped, as pandoc does, #98).

**The grid writer** (`Table::to_grid`) writes the table where it was:
its later lines after the prefix, its caption and the text between kept
as they were. The layout:

- each column as wide as its widest one-column cell's widest line needs,
  a space on each side, and never narrower than `Column::width`, nor than
  a dash (1), a colon and a dash (2, left or right) or `:-:` (3, centred);
  a cell spanning columns that needs more widens the last of them (the
  narrowest spans first); and a column is made wider while a `|` or `+`
  of a spanning cell's text falls on an inner column edge, where the
  reader could take it for a side;
- each row as high as its tallest one-row cell; a cell spanning rows adds
  what it lacks to its last row;
- a cell's lines after one space, padded with spaces to the column's
  border (a character of no width that begins a line goes with that
  space, as the reader reads it);
- alignments as colons on the head's line of `=`, or on the top border
  without a head, with a `+` at every column edge on that line; a line of
  `=` after the head, between bodies and before the foot; without a head
  where bodies or a foot need that line, a head row of empty cells (a
  header of empty cells is none in the AST);
- an inner column edge that no cell's side shows, a `+` on the top
  border; a row line that no cell's side shows (every place of the row is
  a cell's from above), a `+` on the left border, which the reader takes
  as a row's line as it takes the top border's for a column (the second
  is new, 2026-11-27, in `write_table.rs`, so the pfm writer has it too);
- grid_tables_x's attributes after the top border, a line of `=` or a
  row's first line, as they were read; without grid_tables_x none, and
  the bodies one.

The rules make the writer's layout a fixed point: what it writes reads
back as the same model, and is written again byte for byte; a table
already in this layout is written back as it is.

**Widths.** With table_width_attributes (pfm's default) a table's widths
are its caption's `widths` attribute and nothing in the drawing changes
them: realigning never changes the AST. Without it, pandoc's reading,
the AST's widths come from the dashes: a grid table's columns' relative
widths are their characters over the line length (72) or the table's
width. So the writer keeps each column at least as wide as the source
drew it (`Column::width`) and widens only where a cell needs more: a
column's rendered width changes in pandoc's reading exactly when a cell's
line grows past its column, or when columns are added, merged across or
deleted (and then every column's, the denominator being the table's
width once it is wider than 72). A column is never narrowed by the
writer; to fit a table to its text, set the widths to 0 first. A pipe
table has widths in pandoc's reading only where a row is wider than 72;
written as a grid table, it always has them: converting a pipe table
changes its widths in pandoc's reading, never in pfm's. On the test
inputs read without table_width_attributes, 1 of 30 grid tables (a cell
touching its border) and every one of the 56 pipe tables written as
grid tables have other widths; nothing else differs.

**The pipe writer** (`Table::to_pipe`), when the table fits one
(`Table::pipe_misfit` says why not: `Merged`, `Lines` (a cell of several
lines), `NotInline` (a cell that would not read as the same inlines in a
pipe table: blocks, attributes), `HeadRows` (more than one), `Foot`,
`Bodies` (more than one), `Attributes` (a part's or a row's)): a header
row (of empty cells without a head), the delimiter row with its colons,
the body's rows, each column as wide as its widest cell and its
`Column::width` less the two spaces. A `|` in a grid cell's text that
would end a pipe cell gets a backslash (`a \| b`; in pfm, not one in code
or math). Whether a grid cell reads as the same inlines in a pipe table
is checked by reading both (a one-cell grid table and a one-row pipe
table), not guessed.

**A pipe table's cells in a grid table** (`Table::as_grid`, which
`to_grid` and `merge` use): a pipe cell is a line of inlines, a grid
cell blocks, so a text that would begin a block is changed so that it
reads as the same inlines: as it is where it reads the same; raw TeX
alone after a space (` \checkmark`: at a line's start it is a TeX
block); else with a backslash before the first punctuation (`\# x`, `\-
y`, `1\. z`, `\{.c}`, `\> q`), where that reads the same. What neither
helps is named by `Table::grid_misfits` (for the editor to warn): an
image alone (implicit_figures makes it a figure, with a caption shown),
`---` alone with smart (an em dash in a pipe cell, a rule in a grid
cell), an HTML block's tag. pandoc's own writer has both of the first
two: it writes such cells as they are, and reads back a figure and a
rule.

**Operations**, pure functions of a `Table` that give a new one or a
`TableError` (`OutOfRange`, `Crosses`, `Parts`, `Empty`) and leave it as
it was; each says what it does with a cell that spans what it cuts, and
none loses a cell's text but what it deletes:

| operation | a cell that spans the cut |
|---|---|
| `insert_row(at)`, `insert_column(at)` | spans the new line too; the new row joins the part of the row it goes before (or the last part) |
| `delete_row(r)`, `delete_column(c)` | spans one line less, its text kept (one that begins on the line now begins on the next); the cells of the line alone go; a part left without rows goes, with its attributes; not the last row or column |
| `move_row(from, to)`, `move_column(from, to)` | refused (`Crosses`): a spanning cell's lines move together or not at all; a row moves within its part (`Parts`) |
| `move_row_to(r, Head \| Body \| Foot)` | refused where it would be cut or cross parts; the row goes to the head's end, the foot's start, or (from the head) the first body's start, (from the foot) the last body's end, the part made if there is none |
| `merge(row, col, rows, cols)` | refused if partly inside (`Crosses`) or across parts (`Parts`); the texts that are not empty, in reading order, each a paragraph (a blank line between); a pipe table's texts made blocks first |
| `split(row, col)` | the cell becomes cells of one row and column, its text in the top left |
| `set_align(col, a)`, `set_text(row, col, text)` | none cut; `set_text` reads the cell's alignment again from its attributes |

Merging was the case to decide: the texts in reading order, each kept
as its own blocks, is the rule that never loses one and needs no choice;
a cell's attribute line that is not first then becomes attributes of the
block after it, or text. Refusing a partly covered merged cell rather
than growing the rectangle keeps every operation's result predictable.
`cell_covering(row, col)` and `part_of(row)` find what is at a place.

**Results** (`tests/table_model.rs`). Each table read, written as a grid
table in its place, the document read again: the same AST (Strs merged);
the writer's text read and written again: the same text; each cell's text
changed alone in the model: no other cell's text changes; where it fits,
written as a pipe table: the same AST, a fixed point too. On every table
of the test inputs in pfm (87: 30 grid, 57 pipe; 65 fit a pipe table;
437 cells changed one at a time), in pfm without grid_tables_x and
table_captions_x (83) and without table_width_attributes (widths above);
on pandoc's own test tables (530 tables of 141 files of pandoc 3.14's
`test/`, as `examples/table_roundtrip` takes them: written by pfm's
writer; 6,259 cells changed; an ignored test, `PANDADOWN_TABLE_JSON`); on
the private corpus (228 tables in 1,018 files, 5,633 cells changed; an
ignored test, counts only); and on 100,000 random tables (merged cells,
cells of several blocks, wide characters and marks, `|` and `+` in text,
code and math with `|`, escaped `\|`, cells that begin blocks, attributes
after lines, in a block quote; a third shaped as pipe tables, half of
those read as pipe tables), each then given one to four random
operations (249,708, of which 159,860 were done and the rest refused):
every result keeps its texts and reads back as itself. No failure; the
limits below are counted apart (1 table of the test inputs, 2 of the
private corpus). The source spans' tests take the random tables too.

**Limits**, which the writer cannot keep:

- a pipe cell whose text begins or ends with white space other than a
  space or a tab (a no-break space): a grid cell's lines lose it (1 of
  the test inputs);
- what `grid_misfits` names (above: 2 tables of the private corpus, an
  image alone in a cell and `---` alone);
- a pipe table's cells past the header's count are dropped (the AST has
  none of them either), and the delimiter row is written anew;
- container prefixes: every later line gets the second line's (`>` and
  `> ` on different lines become one);
- tabs in a table become spaces (the text is the prepared text's);
- a part without rows has no line for its attributes, which are dropped;
  a body without rows is not drawn (as the pfm writer's limit);
- the fixed point needs a cell's text without trailing blank lines and
  without spaces at its lines' ends (the reader takes them off).

**Fuzzing**: `fuzz/fuzz_targets/table.rs` reads every table of any
input, writes it as a grid and a pipe table, reads the grid's text again
and writes it again (a fixed point), and tries each operation; and takes
the source spans. Its first 15 minutes (2026-11-27) found 53 inputs, all
one kind: crooked tables whose cells overlap, which are now not read as
models; then 20 minutes (8 processes, 922,225 inputs, seeded with the
`read` target's corpus): nothing.

**Cost.** The other entry points take the paths they took: the grid
reader keeps where things are only when asked (a constant parameter, so
its own path is unchanged), outside its cells. Instructions counted by
callgrind, before and after, on 1 MB of this repository's documents and
1 MB of the test inputs that have tables (pfm's grid and pipe tables; runs
of the same build differ by up to 0.3%):

| | before | after |
|---|--:|--:|
| documents, gfm, `markdown_to_html` | 291.6M | 290.9M |
| documents, pfm, `markdown_to_html` | 325.0M | 321.1M |
| documents, pfm, `parse` | 264.5M | 261.1M |
| tables, gfm, `markdown_to_html` | 396.5M | 396.5M |
| tables, pfm, `markdown_to_html` | 1159.2M | 1160.9M |
| tables, pfm, `markdown_to_html_blocks` | 1169.1M | 1170.2M |
| tables, pfm, `parse` | 1117.3M | 1117.8M |
| tables, pfm, `source_spans` | 618.7M | 1401.6M |

`source_spans` does more where there are grid tables (each cell is read
as a document, as the converter reads it): about 1.25 times a `parse` on
a megabyte of nothing but tables, 0.8 times on ordinary documents.
Reading the model costs a block parse with recording; writing a pipe
table's cells as a grid's reads each cell twice (as a pipe cell and as a
grid cell), which is for converting, not for typing.

## TaskPaper (2026-11-27)

*Claude's design, Kolen's to overrule.* TaskPaper is Kolen's second most
used writing syntax, and he wants it in Panda. His questions (2026-11-27):
"plain text only or AST? Could we make a taskpaper reader and writer to
pandoc ast? How about query?" The answer built here: **the text is the
truth and the tree is beside it** (as for markdown: the editor edits the
text; the model, the spans and the AST are read from it, never the other
way); a reader and a writer between TaskPaper and pandoc's AST; queries
in **TaskPaper 3's own language**. This is the library half
(`pandadown::taskpaper`, `src/taskpaper/`; `docs/taskpaper.md` is the
user's account); the editor's half calls it.

**The dialect is zed-taskpaper's.** Kolen's Zed extension already decided
it (a task begins with `-` only, tags only at the end of a line, `@done`
and `@cancelled` inherited, a level per whitespace character), and its
tree-sitter scanner is the precise statement: the model follows the
scanner where its language server's `model.rs` differs from it, so that
the grammar's 25 corpus cases (copied into `tests/data/taskpaper/`) give
the same tree. Two places differ: a line indented between two open
levels is the shallower level's (an indent stack; `model.rs` made it the
child of the nearest shallower item), and only spaces and tabs are
whitespace (`model.rs`'s `trim` took any Unicode space, so `Foo:` then
U+3000 was a project there and a note in the grammar). Lines end as
pandadown's markdown reader ends them (`\n`, `\r\n`, a lone `\r`, as the
scanner too), so the HTML pieces' line numbers agree with
`markdown_to_html_blocks`'s. Nesting stops at 128 levels, the scanner's
stack, which also bounds every walk of the AST.

**The model and the edits are ported, not written again** (`model.rs`,
`actions.rs`, `analysis.rs`; `chrono` and the LSP types dropped): the
toggles, the archive with its `@project(A / B)` breadcrumb, sort by
`@due`, task and note, the formatter, the counts. One bug fixed in the
port: the formatter put a space before the first tag of a note of tags
alone (`@a @b`), which indented it a level. Edits are byte ranges of the
text and their new text (`Edit`), what an editor applies to its buffer.

**The AST.** The mapping asked for, with one refinement: a project is a
`Div` of class `project` around its `Header` and its children, not a
`Header` followed by them. Headings cannot close a section: after `B:`
inside `A:`, a task of `A`'s would read back as `B`'s, and past level 6
a child project would come back a sibling; `read(write(read(x))) ==
read(x)` could not hold. A section `Div` is pandoc's own form
(`--section-divs`, `makeSections`), pandadown's HTML writer makes it a
`<section class="project">`, and writers that ignore the class still
write the heading. The same `Div` holds a project under a task or a note.
A note with children is a `Div` of class `note`; tags are org's `Span`s;
a task is a `Plain` with pandoc's box (`☐`, `☒` for its own `@done`).
The writer also reads other readers' ASTs (headings nest by level, list
items are tasks, paragraphs notes, the rest its text), so `pandadown -f
gfm -t taskpaper` works. Whitespace inside a line is pandoc's (`Space`),
so the writer normalises it; what else cannot round-trip is listed in
`docs/taskpaper.md`. The tests: the corpus, the demo, 20,000 random
outlines and the fuzzer, for `read(write(read(x))) == read(x)` and
`write(read(x))` equal to the text normalised (computed from the model
alone).

**Queries are TaskPaper 3's item paths**, not a language of pandadown's:
Kolen already writes them, and birch-outline (MIT, by TaskPaper's author)
publishes the grammar (`item-path-parser.pegjs`) and the evaluator
(`item-path.coffee`). The parser is written by hand after the grammar,
rule by rule, with pegjs's cache where the grammar reads a predicate
twice (the look-ahead that tells `(a and b)` from `(//a union //b)`), its
right recursions as lists (a query of 50,000 `or`s is no stack), and
errors in words at the furthest place reached ("at character 8: expected
a predicate or the end of the query, found 'and'"). Evaluation follows
birch, step by step, with two changes for time: a step from many items
without a slice is one pass over the outline (birch merges each item's
results into the others', quadratic), and a `count()` of an absolute
path is counted once. What is left that can be quadratic (a slice from
every item over `following::`, a relative `count()` of `following::`)
stops at a budget of 20 million items looked at, with an error, rather
than more machinery; parentheses nest at most 32 deep. `matches` is an
error: a regular-expression engine is a dependency (or a module) of its
own, for a feature Kolen's queries rarely need; the owner's call.

**Dates without a clock.** `[d]` comparisons and `@due` sorting need
"now"; the caller gives it (`DateTime`), and the civil-date arithmetic is
Howard Hinnant's algorithms, written here. birch's date expressions
(`today`, `next friday`, `jul 7 2pm +1d`) are its PEG read with
moment.js's arithmetic (months clamp to their last day, days overflow
into the next month), local and naive: no time zones, no daylight
saving. The ported birch tests use a fixed now.

**For the editor**: `spans` gives each line's kind and parts with the
state to dim them by (`inherited` for a finished ancestor, as Zed's
`dim_` nodes); `Query::evaluate` the matching items and `with_ancestors`
the rows a filter shows; `to_html_blocks` the preview's pieces with
their lines; `project_counts` the "3 open" hints.

**To Markdown and back** (added the same day). Kolen: "at times I find
taskpaper's syntax not rich enough, so if there's a quick way to convert
it to markdown losslessly (similar to ipynb to markdown pairing) then it
will be great. (Of course only one directional losslessness, if
possible.)" `to_markdown` and `from_markdown` do it. The mapping is the
reader's, with tags as plain trailing text (escaped, `\@due(...)`) rather
than bracketed spans, for a person to write in: projects headings, tasks
task-list items, notes paragraphs, children inside their item. As the
coordinator described FoldingText (the TaskPaper author's later outliner
on Markdown), it keeps headings, list items and paragraphs as projects,
tasks and notes and `@tag(value)` as trailing text; this mapping agrees
with that description, and no further: FoldingText's guide is not
reachable from here, so nothing was checked against it. The guarantee
runs one way: `from_markdown(to_markdown(x))` is `x` as the writer
normalises it (and NFC), tested on random hostile outlines. Plain Markdown
has no shape for a few outlines, and those alone get attributes: a
project whose section a heading cannot close (deeper than six levels, or
followed by its parent's task or note) a `::: {.project}` div, a note
with children a `::: {.note}` div, a project whose name ends in what
reads as a tag a heading with the class `taskpaper` that holds the line.
It is written by pandadown's markdown writer (no second writer), on the
pfm dialect without implicit_header_references: with them, a task's
`[x]` under a heading whose identifier is `x` reads as a link (a finding
about pfm itself, left for Kolen). The random outlines found two places
where the markdown writer's text did not read back (its check is block
by block): a fenced div right after a paragraph, and any block right
after a div written as HTML tags in a tight list item; both now get a
blank line before them (`src/markdown.rs`; the random pfm documents'
failures are the same 36 of 2000 before and after).

**Open, for Kolen**: whether projects should be bare `Header`s after all
(simpler ASTs for pandoc's other writers; nesting lost where noted);
whether `matches` is worth a regular-expression engine; whether the
writer should keep blank lines where the text has them (pandoc's AST has
no place for them; now one before each top-level project); whether the
query's keywords (for highlighting a query as one types it) are wanted.

**Kolen's answers (2026-11-27).**
A project as a `Div` of class `project` around its heading, rather than a
bare heading: "That's fine." The writer's one rule for blank lines (one
before each top-level project, none elsewhere), rather than keeping the
text's own: "Not important. Round trip idempotency is more important than
identity, as in pfm": so the guarantee stays that writing what was read is
a fixed point, not that it is the bytes that were read. `@tags` as an
extension of pfm, so that TaskPaper's features would work on Markdown task
lists: parked by him indefinitely ("unless revisited"; Panda's `LATER.md`,
"Parked"). `matches`: asked whether the engine would be pandadown's or the
editor's, and whether it is of the linear-time kind; not decided (TaskPaper's
own is JavaScript's `RegExp`, which backtracks; Rust's `regex` is linear
and has no backreferences or lookaround, so it would read most patterns
and refuse those; it could be an optional feature here that only the
editor turns on, or a matcher the caller hands to the evaluation).

**`matches`, decided (Kolen, 2026-11-28: "Yes").** His question had been
"does pandadown needs it, or only panda editor? What kind of regex is it,
the kind that guarantee linear time?" Built as proposed: the `regex`
crate (MIT or Apache-2.0), which matches in time linear in the text and
so has no backreferences and no look-around, as an optional feature of
this crate, `taskpaper-regex`, off by default: the library and the
command stay without the dependency, and the editor turns it on. The
pattern is compiled when the query is read (an error in words there, at
the relation's place, never a failure while filtering), bounded to 1 MB
compiled, written in the query and not taken from the outline's text,
found anywhere in the left's text, with case by the modifier.
`docs/taskpaper.md` lists where this is not JavaScript's `RegExp`.


## Fragments: one document, a structure each (2026-11-28)

**`Options::fragments`** reads only some lines of a text, in ranges
(each a *fragment*), as one document for everything a document resolves
as a whole, and with a block structure of its own for each fragment. The
case it is for: a notebook whose Markdown cells sit between code cells in
one text (Jupytext's Markdown). Jupyter, and pandoc's own `-f ipynb`, read
each cell on its own, which breaks what a document shares: a footnote or a
reference link defined in one cell is text in another. Read as one
document, the cells share it; read as one *text*, a fence or a list left
open in one cell would swallow the cells after it, which is not how a
notebook's cells are written or kept (a cell is saved on its own).

What is shared, and how each behaves (as in one document):

| | across the fragments |
|---|---|
| link reference definitions | one table; a label defined twice: the first wins (CommonMark's rule, commonmark-hs's; pandoc's markdown reader keeps the last, with a warning) |
| footnote definitions | one table, the first wins; notes numbered across the fragments and written once, at the end (`markdown_to_html_blocks`' end piece) |
| automatic identifiers | kept unique across (`# Intro` twice: `intro`, `intro-1`) |
| headings as implicit references | any fragment's heading, from any fragment |
| example lists | `(@)` numbered across; `(@label)` references resolve across |
| citations' note numbers | counted across |
| metadata, title block | only at the start of a first fragment that begins at line 1; elsewhere `---` is what it is in a document's body |

What ends with each fragment, as the end of a text ends it: every open
block (a fenced or indented code block, an HTML block, a list, a block
quote, a fenced div, a footnote's definition, display math, raw TeX), so
also emphasis and links, which never cross blocks. A fragment's first
lines continue nothing before it: no lazy continuation, no definition's
term from the fragment before, no table's caption across the boundary, no
attribute block reaching the next fragment's block, no native `<div>`
folded around what is between fragments. Lookahead (grid tables, raw TeX,
a div's fence held by a code block) stops at the fragment's end.

**How.** One block parser and one tree for all fragments. The parser
skips the lines between fragments (their numbers still counted, so lines
and offsets are the text's), and at a fragment's end does what the end of
a text does (an empty last line read, every block closed), then adds a
`PartEnd` node to the top level: nothing in the AST, but a block, so that
nothing after it takes a block before it for its own (a definition list's
term, a table's caption) and the converter ends a native div and drops
attributes there. Everything collected for later (references, notes,
example labels, headings for identifiers) is the tree's, so the second
phase resolves across fragments with no change. A text read whole is
the same as before (the loop's only new work is a line count: a 14 MB
pfm document to HTML, 619 ms before and 622 ms after, ±5 ms, the same
memory); a text read in fragments costs what its fragments' lines cost,
plus a vector of line starts.

**Tested** (`tests/fragments.rs`): definitions shared, one document's
first-wins, identifiers, examples and implicit references across, the
metadata rule, the lines and spans of the text; and 3,000 random
documents of fragments that refer to nothing (open fences, lists, quotes,
divs, `<div>`s, comments, attribute blocks, terms, captions, display
math, raw TeX, unique headings), with unread lines between: their HTML
pieces and source spans are each fragment's read alone, exactly.

## JavaScript and wasm

pandadown has no `unsafe`, and wasm exports from Rust (`no_mangle`, reading
pointers) would need it. So JS gets the **command**, built for
`wasm32-wasip1` (1.2 MB optimized for size, 0.5 MB compressed; 1.1 MB
without YAML; measured 2026-11-22 with `opt-level = "z"`, LTO and one
codegen unit, where 2026-10-01 had 775 KB and 560 KB).
`js/pandadown.mjs` runs it with a WASI of its own: 14 functions, standard
input and output in memory, no files, no dependencies. It works in Node,
Deno, Bun and browsers. Each `convert` is a fresh instance of a module
compiled once. CI checks that it gives exactly what the native command
gives. Compare libpandoc.wasm: 56 MB and seconds to load.

For a browser, strip the module's debug sections. The release profile keeps
them (`debug = 1`: 15 MB, of which 2.0 MB is code and data), and Chromium
refuses to instantiate a module over 8 MB synchronously on the main thread,
which is what `convert` does (`RangeError: WebAssembly.Instance is
disallowed on the main thread, if the buffer size is larger than 8MB`;
found 2026-11-22, Chromium 159). Stripped, the
same module runs in Chromium, Firefox and WebKit.

## Prior art, and what was taken from where

- **commonmark.js** (BSD-2) and the **CommonMark spec's appendix**: the
  block and inline algorithms.
- **commonmark-hs and commonmark-extensions** (BSD-3, John MacFarlane): the
  behavior pandoc has, ported. Also the entity table (`src/entities.rs`)
  and the ASCII map for identifiers (`src/ascii_map.rs`), generated.
- **emojis** (BSD-3, John MacFarlane): the emoji aliases
  (`src/emoji_table.rs`, generated).
- **pandoc-types** (BSD-3): the Builder's melding rules.
- **doclayout** (BSD-3, John MacFarlane): character widths
  (`src/widths_table.rs`, generated). **gridtables** (MIT, Posit): grid
  tables (`src/grid.rs`, a port). The Unicode Character Database (Unicode
  License v3): `src/unicode.rs`, generated.
- The notices of all of these, which must go with every copy:
  `THIRD-PARTY-NOTICES.md` (2026-10-17).
- **pandoc** (GPL-2.0-or-later): only run, as the oracle. Its behavior was
  read off its output; no code is copied. Backslash math was rewritten
  that way on 2026-10-17 ("Backslash math"), as the first version had been
  written from pandoc's source. The four lists of names that came from
  pandoc (its abbreviations, deleted since 2026-12-16; the HTML attributes and block tags its
  readers and writers know, the LaTeX commands its reader knows) are made
  again, since 2026-11-22, by scripts that take candidates from public
  documents and ask pandoc about each ("The lists and the test data, made
  clean", below). pandoc's own tests are fetched when the tests run,
  never committed; its manual is read, and no example of it is in the
  tests any more.
- `tests/data/spec.txt` is the CommonMark spec (CC-BY-SA 4.0), with its
  notice in `THIRD-PARTY-NOTICES.md`.
- The public documents the generated lists' candidates come from
  (WHATWG's and the W3C's specifications, LaTeX's documentation, the
  Unicode CLDR, and others): named in each table's header and, with their
  licences, in `THIRD-PARTY-NOTICES.md`.
- cmark's pathological tests (BSD-2): their inputs, rewritten.

**pandadown's own licence is the GPL-2.0-or-later since 2026-12-10**
(Kolen's decision: the same licence as pandoc's and libpandoc's; as the
sole copyright holder he can license his own code separately where the GPL
cannot go, such as an app store. AGPL-3.0-or-later from 2026-11-22,
BSD-3-Clause before that, never published). Everything listed above is
permissive and goes into it with its notices. It does not make others' GPL
code welcome: every line is to be Kolen's own (his decision of
2026-10-17).

**An audit on 2026-11-22 found that the pandoc item above says less than
the repository does** (a read-only audit of the repository and its whole
history, kept with that history; pandoc's source was not opened for it, so
it reports what this repository says of itself):

- pandoc's source was read in pfm's first days, before the decision of
  2026-10-17. 23 comments, all written on 2026-10-01, 10-02 or 10-16, name
  the pandoc function a piece of code follows (the names are in
  `cleanroom/SITES.md`, which is kept out of the clean room), in
  `src/cite.rs`, `convert.rs`, `block.rs`, `tex.rs`, `title.rs`, `yaml.rs`,
  `inline.rs`, `markdown.rs`, `html.rs`, `grid.rs`, `attrs.rs`, `lib.rs`).
  Whether that code is a port or only informed by the reading is not known.
- Backslash math from pandoc's source began on 2026-10-02, not 10-09; the
  nine lines of its text trimming were from that version still.
- Two more lists came from pandoc's source, on 2026-10-16: `HTML_ATTRS` and
  the event handlers (`src/html.rs`), and `PANDOC_BLOCK_TAGS` and
  `PANDOC_EITHER_TAGS` (`src/markdown.rs`).
- More test data is pandoc's than the item says: the inputs in
  `tests/rebase.rs`, and 34 lines of its manual in `tests/data/pandoc/`.

Kolen's decision (2026-11-22): make it clean. The code those comments and
commits point at has been written again in a clean room ("The clean room
of 2026-11", below); the lists are made again from public candidates asked
of pandoc, and pandoc's test data is fetched instead of committed, in a
second step ("The lists and the test data, made clean", below: done the
same day). Read "only run, as the oracle" above as true of the work since
2026-10-17 and of everything the clean room rewrote; of the rest of the
first days' code it is not known (the clean room's limits, below).

## The clean room of 2026-11

**Why.** The audit of 2026-11-22 (above) found that pandoc's source was
read in pfm's first days and that comments name the pandoc function a
piece of code follows. Whether that code is a port cannot be told
without reading pandoc's source next to it, which the rule of 2026-10-17
forbids. Every line is to be Kolen's own, so the code those comments and
commits point at is written again by
someone who has seen neither pandoc's source nor that code.

**The roles.**

- The *preparer* (2026-11-22, branch `clean-room`) may read this
  repository and its whole history, run pandoc, and read pandoc's
  `MANUAL.txt`; never pandoc's source or any GPL relative's (texmath,
  skylighting...), nor documentation generated from it. The preparer
  found the sites (`cleanroom/SITES.md`), pinned their behaviour with
  tests whose expected outputs are pandoc 3.14's, wrote a contract for
  each (`cleanroom/contracts/`), removed the code, and built the room.
- The *implementer* works in the room only: a copy of the branch's tree
  without `.git`, without `cleanroom/SITES.md` (which names pandoc's
  functions as evidence) and without `scripts/gen_tex_commands.py`
  (which reads pandoc's source), with `ROOM.md` at its top. They may use
  the room, the pandoc binary as an oracle and its manual; never pandoc's
  or any GPL source, this repository, its history, GitHub, or any other
  copy of the project. They write the stubs' bodies from the contracts
  and from experiments on pandoc, and hand back the changed files with a
  note per site of how its behaviour was established.
- The *integrator* brings the files back onto the branch (they may see
  both), checks that the work stayed inside the sites, runs every check
  (`scripts/ci-local`, `scripts/difftest.py --formats pfm`,
  `scripts/check_writer.py`, `scripts/check_html.py`, the fuzz targets),
  takes the "clean room" allowances out, removes the known failures the
  work fixed, and merges. The integrator does not show the implementer
  old code, nor diffs against it.

**The sites** (27; `cleanroom/SITES.md` has what named each, the commits,
the sizes and the tests): tab expansion, the plain text of inlines,
metadata strings, citations, note numbers, grid table widths, tight table
cells, implicit figures, unique identifiers, the code block's language,
line blocks, tight and loose lists, task boxes, pfm's identifiers, pipe
table cells and widths, native divs, raw TeX, example list markers, the
title block, MathJax's environments, table layout in HTML,
percent-encoded destinations, span classes, pfm's attribute values,
backslash math and math's text, abbreviations, inline notes. About 2,080
lines of code. Lists taken from pandoc's source (`HTML_ATTRS`, the block
tag lists, `src/tex_commands.rs`, `ABBREVIATIONS`) and pandoc's test data
are another rewrite's (the next section).

**What the preparation changed besides.** Seams made neutral where they
only fitted one algorithm (backslash math in `src/tex_math.rs`, pfm's
attribute in `pfm_attribute`, `UniqueIds`, `language_class`, one inline
note opener); names that were pandoc's function names in Rust's spelling
renamed; 40 spec examples added, which found seven readings where the
old code and pandoc 3.14 differ (six are in `tests/known_failures.txt`,
"todo (clean room ...)"; the seventh, a task box in a definition, needed
only a call site); two call sites added so that pandoc's reading is
within reach (a task box in a definition, figures in a note's
definition).

**The limits, stated plainly.**

- Only the identified sites are written again. Other code from
  2026-10-01 to 10-17 may have been informed by the same reading without
  saying so (the block parser's markdown readings, the writers, the
  example numbering, `mmd_title_block`, native spans: `SITES.md`,
  "Considered, not included"); a site was included when anything pointed
  at it, not when nothing did.
- The contracts and tests were written by someone who had read the old
  code: they state behaviour as pandoc shows it, with examples run on
  pandoc, but their choice of what to test was informed by that code.
- Everything written since 2026-10-17 was written from pandoc's
  behaviour; the history says so and nothing in it says otherwise, but
  that is the repository's word.
- Kept: code ported from BSD- and MIT-licensed libraries (commonmark-hs,
  commonmark-extensions, commonmark-pandoc, pandoc-types, doclayout,
  gridtables), with their notices.
- The implementer was an AI model, as the preparer and the integrator were.
  Its training may have included pandoc's public source: "has seen neither"
  is true of what it was given and allowed to open, not of what a model may
  have learnt.
- The contracts keep the callers' seams, so a module's split into functions
  is as it was (citations: a key, what may precede it, a list in brackets),
  though each body is new.

**The outcome (2026-11-22).** The implementer wrote all 27 sites in the
room, building offline, with a note for each of the experiments on pandoc
that decided its rules (`cleanroom/notes/`). One seam changed
(`tighten_items` is told whether figures are on, since a paragraph that
becomes a figure does not make a list loose). Outside the sites they
changed two fields of the parser's bracket record, added a shared
`scan::is_alnum`, and made a YAML block's values win over a title block's
(`src/lib.rs`: pandoc's reading, found by the pinning). They report keeping
to the separation, and that outside their folder they looked only into the
cargo cache for one function's name in `unicode-normalization`.

The integrator's checks, each run on the branch against `main` as it was:

- **The private corpus, 1,108 documents** (read in place; counts only): the tree, the
  HTML and the pfm written are byte for byte the same in 1,106. The two
  that differ are tables, and in both the new reading is pandoc's where the
  old was not (a pipe table whose header holds two `$`, read as a paragraph
  before; a table whose cells were split otherwise than pandoc's, 33 of 72
  cells right before, 72 after).
- **Random documents against pandoc** (`scripts/difftest.py --formats pfm
  -n 2000`): 824 and 818 differ (seeds 1 and 2) where `main` had 877 and
  848; with `--neutral`, 53 as before.
- **The writers:** `scripts/check_html.py` on 5,000 random documents and on
  the filter collection's outputs: no unrecorded difference.
  `scripts/check_writer.py`: 263 of 284 read back the same (229 of 244
  before the 40 new examples); one new example (a note in the title, in
  metadata) shows that the pfm writer's text for it is not a fixed point,
  on `main` as well: the writer's, not the clean room's, to fix.
- **Speed** (callgrind, 1.2 MB to HTML): gfm 0.1% more instructions, pfm
  2.7% fewer.
- `scripts/ci-local` (tests, the Lua reader against pandoc, lint, the
  minimum Rust, wasm) passes. Fuzzing: the `read` target, four minutes on six workers (about 217,000 runs each), found no panic and no hang; the `roundtrip` target found six inputs the writer cannot express, each failing on `main` in the same way.

Not matched then, each in its site's note: an escaped or entity `;`
still separated authors and citations; a braced citation key was read
for at most 1 KB; a line block's continuation after an empty line; some
rarer raw TeX commands (`\cites`, `\texorpdfstring`, `\si`, `\rule`, font
declarations). Matched since (2026-12-17, #86, #91 to #93): a `;` written
`\;` or as an entity is text in citations' brackets
(`cite::TEXT_SEMICOLON`); a braced key has any length, each `{`'s closing
`}` found once per text (`cite::brace_ends`); a line block takes a line
of spaces as a continuation; biblatex's multi-citation commands
(`tex::multi_cite`), `\texorpdfstring`, and siunitx's `\SI`, `\qty`,
`\SIrange` and `\qtyrange` (`tex::arg_shape`) read their arguments as
pandoc's markdown does (but the last one without braces: DEVIATIONS.md,
60); `\rule` and `\hrule` are DEVIATIONS.md, 37; `\si` and the font
declarations were already pandoc's. Still not matched, as rare: a
title block's `\;` between authors (`cleanroom/notes/title-block.md`); siunitx's
`\SIlist`, `\qtylist` and `\numrange`, a size declaration's empty groups
(`\tiny{}`), and `\(` or `\[` in a multi-citation's note. Random command soups differ from pandoc in 52 of 600 inline and 87 of 500
block cases; common commands agree, and on the private corpus nothing
changed.

## The lists and the test data, made clean (2026-11-22)

**The rule.** A list of names is clean when a committed script makes it
from candidates taken from public sources that are not pandoc's source,
each classified by running pandoc and looking at its output: the script
is the provenance. The old list is never a source of candidates; after
generating, only the numbers of its entries that the new list reproduces,
misses and adds were counted, and a missed name was not added back. The
generators share `scripts/sources.py`, which caches what they fetch in
`target/sources/` (ignored: nothing fetched is committed, since several
licences would need their notices or their share-alike terms carried
with an extract; a fresh run fetches again). Each generated file's
header names its sources (address, licence, the day fetched) and the
pandoc that was asked. At a new pandoc release each script is run again
and its diff read.

- **Abbreviations** (deleted on 2026-12-16 with pfm's move to
  commonmark_x's smart, which puts no no-break space after them; the
  record stays as history) (`scripts/gen_abbreviations.py`,
  `src/abbreviations_table.rs`). What the list decided: after which words
  pandoc's markdown (smart) puts a no-break space (`Mr. x` is
  `Str "Mr.\160x"`); the pfm reader does the same, and the pfm writer
  uses it to know where a period needs care. Candidates: the Unicode
  CLDR's English sentence-break suppressions, pragmatic_segmenter's
  English abbreviations (MIT), Wikipedia's list of Latin abbreviations
  (CC BY-SA 4.0), the Citation Style Language's English terms (CC BY-SA
  3.0), chapter 9 of the U.S. GPO Style Manual (public domain; read with
  `pdftotext`), the repository's test inputs, and words met in real
  documents (`scripts/candidates/abbreviations.txt`: one so far); each
  also lower-case and capitalised. 2,862 candidates, each written as
  `w CANDIDATE x` and kept if pandoc joins it to `x`: 76 words. Of the old
  list's 80, it reproduces 76, misses 4 and adds none.
- **HTML attributes** (`scripts/gen_html_attrs.py`,
  `src/html_attrs_table.rs`). What it decides: pandoc's HTML writer
  writes an attribute it knows as it is and any other with `data-`
  before it (`{foo=1}` is `data-foo="1"`); names with `data-` or `aria-`
  first, or with a `:`, are written as they are by a rule, which the
  script checks. Candidates: the WHATWG HTML standard's indexes of
  attributes and event handlers and its obsolete features (CC BY 4.0),
  the W3C's HTML 5.3 draft index, HTML 4.01's index, WAI-ARIA 1.2, RDFa
  Core 1.1, SVG 2's and MathML Core's attributes (W3C Document License),
  the test inputs. 908 candidates, written on spans: 216 names. Of the
  old list's 219 (with the event handlers), it reproduces 216, misses 3
  and adds none.
- **Block tags** (`scripts/gen_block_tags.py`,
  `src/block_tags_table.rs`): gone since 2026-12-22, with the promise
  they served (which raw HTML inlines pandoc's markdown would not read
  back). They were made again as the others: 930 candidates from public
  vocabularies, 121 names.
- **LaTeX commands** (`scripts/gen_tex_commands.py`,
  `src/tex_commands.rs`; the old generator, which read pandoc's source,
  is gone, never run again). The tables keep their meaning (how many
  brace groups a command takes, whether it takes options, whether alone
  on a line it is a paragraph, which commands define macros, which
  environments are inline), asked as before; `MACRO_DEFS` and
  `INLINE_ENVS`, copied by hand before, are now asked too (a definition
  makes what it defines expand after it, or is a prefix such as
  `\global`; an inline environment alone on a line is a paragraph). The
  six lists that `src/tex.rs` had derived from the old tables in the
  clean room (`BRACED_ARG`, `ARG_OPTIONAL`, `ARG_ANY`, `ARG_NO_LETTER`,
  `DECLARATIONS`, `DEF_OR_COMMAND`) are generated with them, by the
  probes `cleanroom/notes/raw-tex.md` describes. Candidates: every
  `\name` (and `\cs{name}` and the like, in documentation) and every
  environment in KaTeX's table of functions (MIT), MathJax's list of
  commands and environments (Apache-2.0), the LaTeX2e unofficial
  reference manual, LaTeX's own source and its guides for authors and
  for amsmath, and the documentation of biblatex, natbib, siunitx,
  hyperref, acronym, glossaries, csquotes, etoolbox, listings, xcolor,
  ulem, polyglossia, babel, fontawesome5, breqn and cleveref (LPPL), and
  the test inputs; 11,008 commands and 305 environments. Sources that
  added nothing the others had not (unicode-math's symbol table, the
  Comprehensive LaTeX Symbol List, mathtools, physics, mhchem, soul and
  more) were tried and left out. Against the old tables (reproduced,
  missed, added; the old tables held starred names, `\foo*`, which the
  reader never looks up, and so do these):
  `ZERO_ARGS` 160, 8, 7 (167); `ONE_ARG` 136, 17, 34 (170); `NO_OPTIONS`
  50, 5, 3 (53); `INLINE` 329, 33, 54 (383); `MACRO_DEFS` 32, 1, 0 (32);
  `INLINE_ENVS` 23, 0, 0 (23). Against the clean room's six lists:
  `BRACED_ARG` 69, 7, 0; `ARG_OPTIONAL` 21, 0, 0; `ARG_ANY` 2, 0, 0;
  `ARG_NO_LETTER` 5, 0, 0; `DECLARATIONS` and `DEF_OR_COMMAND` the same.
  Every missed name was missing from the candidates, not classified
  otherwise: on the names both lists hold, the probes agree.

**What changed against pandoc** (names lost read as an unknown name
does; names gained now read as pandoc does):

- Abbreviations (until 2026-12-16, when the list went): after 5 words
  (lower-case scholarly abbreviations no public list above has), pfm no
  longer put the no-break space pandoc puts.
- HTML attributes: 3 names (one an event handler) are written with
  `data-` where pandoc writes them as they are.
- Block tags: a raw inline `<!ELEMENT ...>`, `<!ATTLIST ...>`,
  `<!ENTITY ...>` or `<!NOTATION ...>` is written as a raw code span, so
  that it reads back; two tags that ended a paragraph in the old list now
  only start a block first in one, as pandoc reads them.
- LaTeX: 15 polyglossia language commands (`\textgerman{x}` and the
  like) take one argument and are inline, and `\addtocounter` is inline,
  as in pandoc; about 25 rarer commands that lost their entry take every
  brace group and may start a raw block, as an unknown command does.

**The test data.** pandoc's own tests (43 cases from 18 of its
`test/command/` files) are no longer committed: `pixi run
fetch-pandoc-tests` (`scripts/fetch_pandoc_tests.py`) fetches those files
from pandoc's repository at the tag 3.14, only under `test/`, into
`target/pandoc-tests/`, and writes their expected outputs there; the
tests use them when they are there and print that they skipped them when
not; `scripts/ci-local` and the CI workflow fetch first, and offline go on
with a note. `tests/rebase.rs` has inputs invented here (two notes
folders), with paths checked against pandoc 3.14. The examples of pandoc's
manual in the pfm specs (`grid_tables`, `citations`, `example_lists`,
`inline_notes`, `line_blocks`, and two lines of `pandoc_title_block`),
and the citation lines that matched pandoc's tests, are replaced by
invented ones that exercise the same rules; their HTML and expected
outputs were made again from pandoc. `tests/data/spec.txt`, the CommonMark
spec (CC BY-SA 4.0), stays, with its notice.

**The checks.** `scripts/ci-local` passes. `scripts/difftest.py --formats
pfm -n 2000` gives 808 and 821 differing documents (seeds 1 and 2), where
the clean room's branch gave 824 and 818: the random documents are spliced
from the test inputs, and the replaced spec examples change them; on the
old inputs this branch gives 824 and 818 exactly, so the new lists change
nothing there. `scripts/check_html.py --random 5000 --seed 11`: no
unrecorded difference (1,710 known, 3,290 the same).
`scripts/check_writer.py`: 263 of 284 read back the same, as before.

**The limits, stated plainly.**

- Whoever made the lists had the old ones in front of them in the files
  they replaced; the candidates come only from the sources named, and no
  missed name was added back, but the choice to widen toward citation and
  language packages was made knowing which kinds of names were short.
- The names of the macro definitions' shapes in `src/tex.rs`
  (`macro_shape`) are the clean room's, written from the old hand-copied
  list; 32 of the 33 are in the generated `MACRO_DEFS`, and the one that
  no public source has was removed at integration.
- Wikipedia's and the CSL's lists are CC BY-SA: only words that pandoc
  confirmed are used, with notices; if a share-alike source is unwelcome,
  dropping them costs 1 and 6 abbreviations.
- One abbreviation, `incl.`, is in no public list: it is a candidate
  through `scripts/candidates/abbreviations.txt` (words met in real
  documents; pandoc decides), found at integration, when two documents of
  the private corpus read differently without it.
- `scripts/gen_abbreviations.py` needs `pdftotext` (poppler) for the GPO
  manual.

## Open questions (all decided)

1. ~~Box panir's big variants?~~ **Done (2026-10-01)**: in panir's
   generator; libpandoc-rs and its filters updated.
2. ~~Deviations 1–3: spec or pandoc?~~ **Decided (Kolen, 2026-10-01): follow
   the spec.**
3. ~~Nesting cap of 128?~~ **Decided (Kolen, 2026-10-01)**: keep it a
   compile-time constant (`MAX_NESTING`, `MAX_INLINE_NESTING`). Make it an
   `Options` field only if someone needs another value: it is used in a
   handful of places, so that is a small change.
4. ~~sourcepos~~ **Decided**: not pandoc's; a native source map when an
   editor needs it ("Source positions": its first slice, the lines of
   top-level blocks, since 2026-11-22).
7. ~~`<div>` with markdown next to it?~~ **Decided (Kolen, 2026-10-02):
   keep native_divs and native_spans on (pandoc's defaults: filters and
   non-HTML formats see a `Div`/`Span`), matched tags only, no markdown
   read inside or next to HTML tags.** Documents that do it get fixed at
   the source; new writing uses `:::` and `[...]{}`. The
   question was: pandoc reads
   `<div class="x">`, then markdown on the next line, then `</div>`, as a
   `Div` around the markdown; CommonMark makes it all one raw HTML block,
   so the markdown in it is not read (in HTML it shows as source). In
   the private corpus this is nearly every div: pandoc 149 divs, pfm 2.
   Options: (a) keep CommonMark's rule (now); (b) in pfm with native_divs,
   a line that is only a `<div ...>` or `</div>` tag is an HTML block of
   its own, so the pair folds as with blank lines (a narrow change to
   CommonMark's rule; tags with other HTML on the line, such as a comment
   before `<div>`, stay raw); (c) pandoc's whole rule,
   markdown_in_html_blocks, which was put out of scope. To look at the
   difference: `scripts/parse-diff tests/data/samples/div_tags.md` (or
   any file: pandoc's AST against pfm's, as a diff).
8. ~~CommonMark's syntax where markdown's differs?~~ **Decided (Kolen,
   2026-10-02): keep CommonMark's** (a simpler spec; the sources get
   fixed). The question was (2026-10-02): pfm
   keeps CommonMark's rules for syntax, and takes markdown's where only
   the AST differs. On the private corpus, the differences left that are
   syntax (not HTML) are: emphasis flanking (`**Time: **overnight` is
   strong in pandoc, not in CommonMark; `****a****`), a list item with
   another bullet character (`-` then `*`) starting a new list
   (markdown: the same list), an ATX heading indented by a space (markdown:
   a paragraph), a block quote's list going on in lines without `>`. A
   handful of files each. Keep CommonMark's (now), or take markdown's,
   rule by rule?

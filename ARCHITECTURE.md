# Architecture

How pandadown is built: the stages markdown goes through, the modules that
do them, the data that passes between them, and the rules that keep the
whole linear in time. Why it is built this way, and what was decided
when, is in [DESIGN.md](DESIGN.md); what is done and what comes next, in
[STATUS.md](STATUS.md).

## The pipeline

Markdown goes in one end; pandoc's AST comes out of the middle; HTML,
pandoc's JSON or markdown come out of the other end. Every format
(`commonmark`, `commonmark_x`, `gfm`, `pfm`, with any `+ext`/`-ext`) takes
the same path: an extension is a branch where it acts, not a separate
parser.

```mermaid
flowchart LR
    input["markdown text"] --> prepare["prepare<br/><i>lib.rs, title.rs, yaml.rs</i>"]
    prepare -- "body" --> blocks["block parser<br/><i>block.rs</i>"]
    prepare -- "metadata" --> meta[("Meta")]
    blocks --> tree[("block tree<br/>an arena of nodes,<br/>references, notes,<br/>examples")]
    tree --> convert["converter<br/><i>convert.rs</i>"]
    convert -- "a leaf's text" --> inline["inline parser<br/><i>inline.rs, cite.rs,<br/>builder.rs</i>"]
    inline -- "Vec#lt;Inline#gt;" --> convert
    convert --> ast[("pandoc's AST<br/><i>panir</i>")]
    meta --> ast
    ast --> html["HTML<br/><i>html.rs</i>"]
    ast --> json["pandoc's JSON<br/><i>serde, via panir</i>"]
    ast --> md["markdown<br/><i>markdown.rs,<br/>write_table.rs</i>"]
    md -. "each block's text,<br/>read back" .-> blocks
```

The AST is [panir](https://github.com/ickc/panir)'s: pandoc-types' types,
generated, which serialize as pandoc's JSON. pandadown owns no AST of its
own; the block tree is internal and never leaves the crate.

## Modules

| module | lines (about) | what it does |
|---|--:|---|
| `lib.rs` | 800 | the API: `parse*`, `markdown_to_html`, `markdown_to_html_blocks`, `source_spans` (`source_spans_where`: some kinds alone), `markdown_to_json`, `join_files`; input preparation |
| `spans.rs` | 770 | the source spans: their kinds, what the parsers record into, the map from the prepared text back to the input, a grid table cell's spans cut at its lines, the spans put in order |
| `main.rs` | 200 | the `pandadown` command |
| `ext.rs` | 570 | `Extension` (81 names), `Extensions` (a 128-bit set and a dialect flag), format strings |
| `block.rs` | 2730 | block structure: lines in, a tree of blocks out (CommonMark's algorithm, commonmark-hs's extensions, pfm's dialect rules) |
| `convert.rs` | 1700 | the block tree to pandoc's blocks: identifiers, heading references, captions, lists, tables; the post-passes |
| `inline.rs` | 2620 | inlines: tokens with delimiter and bracket stacks, then a tree; links, emphasis, math, autolinks, notes, spans, raw TeX |
| `builder.rs` | 170 | pandoc's `Builder` rules: how adjacent inlines meld (`Str`+`Str`, `Space`+`SoftBreak`...) |
| `cite.rs` | 390 | pfm's citations: keys, items in brackets, note numbers |
| `attrs.rs` | 420 | attributes `{#id .class k=v}`, raw attributes `{=format}`, HTML tags' attributes |
| `scan.rs` | 710 | scanners shared by the parsers: entities, link parts, HTML tags and blocks, character classes |
| `grid.rs` | 860 | grid tables (a port of the `gridtables` package), and where each cell's lines and the borders are, when asked |
| `table_attrs.rs`, `table_x.rs` | 310 | pfm's own table extensions: widths and heads as attributes; the rest of the table AST |
| `tex.rs` | 400 | where raw TeX begins and ends (pfm's raw_tex) |
| `tex_math.rs` | 60 | backslash math, and the text pfm keeps for math (since 2026-11-22; written again in the clean room) |
| `title.rs`, `yaml.rs` | 760 | pfm's title blocks; YAML front matter (YAML 1.2's core schema, as pandoc 3.13) |
| `html.rs` | 1860 | the HTML writer (pandoc's `-t html5`, MathJax, no highlighting), on any AST |
| `markdown.rs` | 4300 | the markdown writers (CommonMark formats and pfm), which read their text back; their style (DESIGN.md, "The writer's style") |
| `write_table.rs` | 410 | tables drawn, for the writers and the table model alike: grid tables on a canvas, their widths, aligned pipe tables |
| `table.rs` | 1300 | the table model (`pandadown::table`): tables read as cells with their source text, written back as grid or pipe tables; operations |
| `widths.rs` | 70 | characters' display widths (doclayout's) |
| `taskpaper/` | 4600 | TaskPaper (`pandadown::taskpaper`, below): `mod.rs` the model, `spans.rs`, `pandoc.rs` the reader and writer, `query.rs` TaskPaper 3's queries, `date.rs` dates without a clock, `edit.rs` the edits |
| generated tables | 9600 | `entities.rs`, `emoji_table.rs`, `ascii_map.rs`, `unicode.rs`, `widths_table.rs`, `schemes.rs`, `tex_commands.rs`, `media_table.rs`, `abbreviations_table.rs`, `html_attrs_table.rs`, `block_tags_table.rs` (see "Generated tables") |

Who uses whom (generated tables left out):

```mermaid
flowchart TD
    lib --> block & convert & html & markdown & title & yaml & cite
    markdown -. "read back" .-> lib
    markdown --> inline & write_table & table_attrs & table_x & title
    convert --> block & inline & grid & table_attrs & table_x & html
    title --> inline
    inline --> cite & builder & attrs & scan & tex & tex_math
    block --> grid & tex & attrs & scan
    grid --> attrs
    yaml --> builder
    cite --> builder
    html --> tex
```

## 1. Preparing the input (`lib.rs`)

`prepare` does what the pandoc command does to a file before its reader
sees it, then splits off the metadata:

1. a byte order mark at the start is dropped (also from each file that
   `join_files` joins); line endings (`\r\n`, a lone `\r`) are made
   `\n`, so that everything after reads one kind;
2. tabs become spaces to the next stop (`Options::tab_stop`, 4; 0 keeps
   them, `--preserve-tabs`);
3. the text is NFC, and NUL is U+FFFD (as commonmark-hs), line by line:
   a line of bytes below 0xCC (all characters below U+0300) is not read;
4. a document's last line is ended if the input does not end it
   (`parse(x)` is `parse(x + "\n")`); the text is the input itself,
   borrowed, where none of this changed it;
5. pfm: a title block (`%` lines, `title.rs`; or MultiMarkdown's), then
   YAML front matter (`yaml.rs`), whose string values are themselves
   read as markdown (`read` again, with no metadata of their own).

`Prepared` holds the text, where the body starts, the metadata, and the
note numbers that pfm's citations count from the metadata on.

## 2. Block structure (`block.rs`)

The CommonMark spec's appendix algorithm, as commonmark.js implements
it. The document is read once, a line at a time; each line goes through
three steps:

```mermaid
flowchart TD
    line["the next line<br/>(lines found with memchr)"] --> s1
    s1["1. continue the open blocks:<br/>for each open container, deepest last,<br/>does the line go on in it? (continue_block)"]
    s1 --> s2["2. new blocks: while the line could start one<br/>(a cheap byte test first, maybe_special),<br/>try each start in commonmark-hs's order<br/>(try_block_starts, try_leaf_starts)"]
    s2 --> s3{"3. the rest of the line"}
    s3 -- "a paragraph left open,<br/>no new block" --> lazy["lazy continuation:<br/>onto the paragraph"]
    s3 -- "the tip takes lines<br/>(paragraph, code, HTML...)" --> add["add_line"]
    s3 -- "text, and nothing open<br/>takes it" --> para["a new paragraph"]
```

- **The tree** is an arena: `Vec<Node>`, nodes referring to each other by
  index (`parent`, `children`); no `Rc`, no `unsafe`. A node has a `Kind`
  (document, quote, list, item, fenced div, footnote, definition list,
  paragraph, heading, code, HTML, raw TeX, line block, grid or pipe table,
  attributes...) and, for leaves, its raw text (`content`), which is
  parsed as inlines later, once every reference is known.
- **Closing a block** (`finalize`) settles what its last line could not:
  a paragraph's leading reference definitions go into `refmap`; a
  heading's attributes and a code block's info string are read; a list
  learns whether it is tight.
- **Collected for later**: link reference definitions (`refmap`),
  footnote definitions by label, example list labels; and, for the
  converter, each node's next sibling and, after the parse, each
  top-level node's last line that is not blank (`end_lines`, for the
  source map: DESIGN.md, "Source positions").
- **pfm's dialect** is a few branches: what may interrupt a paragraph
  (`in_md_paragraph`), a paragraph's continuation lines keeping their
  indentation, `$$` holding lines open as math, a div's closing fence
  held by a code block that closes later (`ends_ahead`, the one place
  the block parser looks ahead for an end), `#` list markers.
- **Fragments** (`Options::fragments`): the lines between them are
  skipped; at a fragment's end the parser does what a text's end does
  (an empty line, every block closed) and adds a `PartEnd` node, which
  nothing after it continues; lookahead stops at the fragment's end
  (`Parser::doc`). The tables collected for later stay one for all
  (DESIGN.md, "Fragments").
- **Nesting** is capped at 128 (`MAX_NESTING`): deeper container markers
  are text, so that nothing that walks the AST overflows the stack.

## 3. Conversion (`convert.rs`)

The `Converter` turns the tree into pandoc's blocks, one top-level block
at a time (`convert_each` hands each to a callback). Before the first,
document-wide passes: table captions paired with their tables (pfm),
automatic identifiers (pandoc's recipe in pfm, GitHub's otherwise), and
headings added as references (implicit_header_references). A heading's
inlines, parsed for its identifier, are kept for its content unless its
text has a `[` (a reference that may now resolve to a heading, a note).

Each node becomes its block: a paragraph's text goes to the inline
parser, a list's items are converted and made tight or loose, a table's
cells are read as inlines (pipe tables) or as documents of their own
(grid tables: a nested `Converter` whose references and notes are the
document's), attributes are added or wrap the block in a `Div`. Then
post-passes over the converted blocks: tex_math_gfm's ```` ```math ````
blocks as display math (after lists are made tight, as pandoc: only
where a code block was made), implicit_figures, east_asian_line_breaks,
native divs folded around what is between their tags, citations' note
numbers (`cite::NoteNumbers`).

A footnote reference is resolved when its paragraph is converted: the
note's blocks are converted then and there and put in the `Note` inline,
as pandoc's AST has them.

## 4. Inlines (`inline.rs`)

Two passes over a leaf's text, as the CommonMark appendix describes, but
without splicing a tree in place:

```mermaid
flowchart LR
    text["a paragraph's text"] --> run["run(): one pass, left to right:<br/>tokens (text, delimiters, brackets,<br/>finished inlines), a delimiter stack,<br/>two bracket stacks"]
    run -- "at each ] that closes a link,<br/>span or note: emphasis inside<br/>matched first" --> run
    run --> pe["process_emphasis():<br/>the delimiters left"]
    pe --> build["build(): one pass with<br/>a stack of frames (matches<br/>are on the delimiters)"]
    build --> builder["Builder: adjacent inlines<br/>meld as pandoc's #lt;#gt;"]
    builder --> out["Vec#lt;Inline#gt;"]
```

- **Tokens.** The parser stops only at bytes that may begin something
  (`specials`: a table made from the extensions); the text between is one
  token. Code spans, autolinks, raw HTML, entities, math, emoji, raw TeX
  and citations are finished inlines as soon as they are read.
- **Emphasis**, generalized as commonmark-hs does: each delimiter
  character has a spec (`FmtSpec`: may it match within a word, what one
  and two of it make, what an unmatched one is). `*` and `_` make
  emphasis, `~` strikeout and subscript, `^` superscript, `=` mark, and
  `'` and `"` smart quotes, all by the same flanking rules and rule of
  three. A match is recorded on its two delimiters (`opens`, `closes`);
  the tree is built after, so matching is linear.
- **Brackets** are two stacks, ordered by bracket number: the open `[`,
  `![` and `^[` (a link, image, span, inline note, or text), and the open
  `<span>` tags (native_spans). At a `]`, the innermost open bracket is
  tried as an inline note, a span, an inline link, then a reference; if
  it is one, emphasis inside is matched first, so emphasis never crosses
  a link's brackets.
- **build** walks the tokens with a stack of frames, opening and closing
  emphasis and brackets where their delimiters say; past 128 levels
  (`MAX_INLINE_NESTING`) they stay text.
- **The Builder** (`builder.rs`) joins what is made as pandoc's
  `Text.Pandoc.Builder` does (`Str`+`Str` is one `Str`, `Space`+`SoftBreak`
  is `SoftBreak`, `Emph`+`Emph` one `Emph`...), so that the AST is
  pandoc's exactly, not merely equivalent.

## 5. Writers

- **HTML** (`html.rs`): one `String`, written in one walk; footnotes are
  collected as they are met and written at the end. `markdown_to_html`
  feeds it one top-level block at a time. What pandoc's writer decides
  from context is a few flags on the writer, set and restored around a
  block: in a list of blocks pandoc makes sections of (the top level and
  divs' contents, `sectioned`: a heading's attribute order, a div that
  begins with a heading as a `section`, the blank line an empty section
  leaves, tracked as the open section's level), in a link (a link is a
  `span`), in a citation, in a bibliography entry, in an `incremental`
  div. Each decision looks at a block and its children only, so the walk
  stays linear (DESIGN.md, "The HTML writer on any AST").
- **JSON**: panir's types through serde. `markdown_to_json` writes the
  envelope, then each top-level block as it is converted, to any
  `io::Write`.
- **Markdown** (`markdown.rs`): pandoc's AST back to CommonMark with the
  given extensions, or to pfm. Its contract: read back with the same
  extensions, the text gives the same AST. Each block's text is checked:

```mermaid
flowchart TD
    b["a block's inlines"] --> st["choose emphasis delimiters<br/>(one strategy of up to 8)"]
    st --> esc["escape only where a character<br/>would mean something here<br/>(needs_escape)"]
    esc --> fill{"--wrap auto?"}
    fill -- yes --> filled["fill the lines<br/>(fill_lines)"]
    fill -- no --> check
    filled --> check{"read back<br/>(parse_with on the text):<br/>the same inlines?"}
    check -- yes --> done["the block's text"]
    check -- "no: the next strategy, then<br/>the same unfilled, then<br/>escaping generously" --> st
```

The attempts are bounded (at most 80 read-backs for a block nothing
writes exactly), so the writer is linear too. The text of a note is
written once for all the attempts of the block it is in. Tables are pipe
tables where one holds them and reads back, else grid tables drawn on a
canvas; both by `write_table.rs`, whose code the table model uses too
(`draw_pipe`, `grid_widths`), so that the writer and the model leave each
other's tables as they are. Where the AST leaves a choice, the writer
makes a formatter's (DESIGN.md, "The writer's style"): identifiers the
reader would make are left out (`generated_identifiers`, with the
reader's own `UniqueIds`), YAML is plain where it reads back
(`yaml_scalar`), and so on, each decided from the element alone.

## Streaming and memory

Constant memory is impossible for markdown (a reference may be defined
after its use), but the AST need not be whole:

```mermaid
sequenceDiagram
    participant API as markdown_to_html
    participant B as block parser
    participant C as converter
    participant W as HTML writer
    API->>B: the whole text
    B-->>API: the block tree (raw text, references, notes)
    loop each top-level block
        API->>C: convert it
        C-->>API: its blocks (AST)
        API->>W: write them
        Note over API: then the block's AST is dropped
    end
    API->>W: finish (the footnotes)
```

`parse`, which returns the whole AST, takes about 15× the input in
memory; `markdown_to_html`, about 4× (`bench/`).

`markdown_to_html_blocks` takes the same path: the converter hands each
top-level block's AST over with the lines it came from (the attribute
block before it, a table's caption, a native div's tags included), and
the HTML is cut where each one's ends.

## Source spans

`source_spans` takes a path of its own, beside the AST, never through it
(DESIGN.md, "Source spans"):

```mermaid
flowchart LR
    input["markdown text"] --> prepare["prepare<br/><i>lib.rs</i>"]
    prepare --> blocks["block parser,<br/>recording<br/><i>block.rs</i>"]
    blocks -- "markers, each block's<br/>start, end and lines" --> rec[("BlockRec<br/><i>spans.rs</i>")]
    blocks --> tree[("block tree")]
    tree --> walk["each block's text,<br/>as the converter reads it<br/><i>convert::inline_spans</i>"]
    walk --> inline["inline parser:<br/>tokens, emphasis matched,<br/>no inlines built<br/><i>inline::inline_spans</i>"]
    inline -- "offsets in<br/>the text" --> walk
    rec -- "a text's pieces" --> walk
    walk --> finish["back to the input<br/>(Origin), in order<br/><i>spans::finish</i>"]
    rec --> finish
    finish --> spans[("Vec#lt;Span#gt;")]
```

- **Recording** is an `Option` on each parser, `None` for every other
  entry point: where it is `None`, a recording site is a branch not taken.
  The block parser records at the places it matches markers (the main
  loop's `continue_block`, the block starts), never in its look-ahead
  (`lines_ahead_while`, `ends_ahead`), which calls the same code.
- **The inline parser** records a finished token's spans where it makes
  it (`atom`, with the token's index); a bracket keeps where it opens and
  closes and what follows it; emphasis is read off the matched delimiter
  runs by a walk that mirrors `build` (`record`).
- **Some kinds alone** (`source_spans_where`): a `keep` on the kind,
  asked of the block parser's spans as they are gathered and of the
  inline walk's after each block (`convert::keep_from`), so that what is
  not kept is held for one block at a time.
- **Offsets** go from a block's inline text to its text (`Node::content`),
  to the document (`spans::Pieces`: where each line added to the text
  began), to the prepared text, to the input (`spans::Origin`: the
  preparation's steps, as the stretches each replaced).

## TaskPaper

`pandadown::taskpaper` stands apart from the markdown pipeline and uses
only its HTML writer:

```mermaid
flowchart LR
    text["TaskPaper text"] --> model["Outline::parse<br/><i>mod.rs</i>:<br/>lines, items, tags,<br/>an indent stack"]
    model --> spans["spans<br/><i>spans.rs</i>"]
    model --> read["read<br/><i>pandoc.rs</i>"]
    read --> ast[("pandoc's AST")]
    ast --> html["HTML<br/><i>html.rs</i>"]
    ast --> write["write<br/><i>pandoc.rs</i>"]
    model --> edits["edits, counts<br/><i>edit.rs</i>"]
    q["a query"] --> parse["Query::parse<br/><i>query.rs</i>"]
    parse --> eval["evaluate<br/>(now from the caller,<br/><i>date.rs</i>)"]
    model --> eval
```

- **The model** is one pass over the lines: each line's kind, its trailing
  tags (scanned back from its end, on bytes), and its level by an indent
  stack, as the tree-sitter grammar's scanner keeps one (128 levels).
- **The reader** walks the items' children lists into blocks (a project a
  section `Div`, tasks in a row a list, a note a `Para`); the writer
  walks blocks back to lines, nesting headings by level where no `Div`
  says.
- **Queries**: a recursive-descent parser after birch-outline's PEG
  (one cache, for the predicate it reads twice), an AST, and an
  evaluator over the outline as birch's tree (node 0 the root). A step
  is evaluated from each context item as birch does, or, without a
  slice and from many items, in one pass with marks; a work budget
  (20 million items looked at) ends the rest.

## Linear time

Linear time on any input is a requirement, not an aim
(`tests/pathological.rs`, 118 inputs built to be slow, each timed at two
sizes). The ways the code keeps it, which new code must keep too:

| technique | examples |
|---|---|
| **a budget**: a scan that may fail is charged to a budget proportional to the text; spent, the construct is not read | raw TeX blocks and groups (`tex_budget`), backslash math (`tex_math::BackslashMath`), `$` math that finds no closer (`dollar_budget`), citations' brackets read again (`cite_budget`), grid tables' look-ahead (`table_budget`), their grid's area, pfm's look-ahead for the end of a block that holds a div's fence (`ahead_budget`), and tracing (a step budget), attributes tried inside a value (`final_attributes`) |
| **remember a failed search**: if a search from `i` fails, so does any search from inside what it read | HTML comments, CDATA... (`HtmlScanCache`), backticks (`backtick_runs`; a pipe table row's), wikilinks' `]` (`next_close`), domains and email names (`no_domain`, `no_email_before`) |
| **keep what a search would find** | each node's next sibling and last child that is not a footnote (`next_sibling`, `last_block`), the bracket stacks' reach (`OpenBracket::reach`), the next space (`next_space`), how far a paragraph's reference definitions were read (`refdef_cache`) |
| **one pass, in place** | where a pass takes inlines out of a list (abbreviations, east_asian_line_breaks): read at one index, kept at another, never `remove` in a loop |
| **bottoms** | emphasis: per closer kind, the openers below a failed closer are not tried again (`openers_bottom`, as the spec) |
| **caps** | nesting (128 blocks, 128 inlines), YAML (64), grid table cells in cells (8) |
| **bounded output** | what the output holds that the input does not spell out: what references copy (a note's blocks, a definition's destination: `inline::Expansion`, 16 times the document and 100 KB, then a reference is text), the cells that fill a pipe table's short rows (200,000), what YAML's aliases add (100,000 nodes and characters, pandoc's limit) |

The things that went wrong, so far: scanning a node's siblings from the
start (it may have thousands), searching from every position after a
search from an earlier one failed, scanning a stack past entries of
another kind, taking items out of the middle of a list one by one, and
converting something only to drop it (notes in notes: exponential). `examples/superlinear.rs`, a random search (atoms repeated
at two sizes, DESIGN.md "Linear time, again"), found nine of them; run it
after changing a parser.

## Tests and tools

| what | where | checks |
|---|---|---|
| conformance | `tests/conformance.rs`, `tests/expected/` | 2568 cases: the AST and HTML equal pandoc 3.14's (generated by `scripts/gen_expected.py`; `cargo test` needs no pandoc); every input reads the same without its final line ending |
| deviations | `tests/deviations.rs`, `DEVIATIONS.md` | a case of each deviation from pandoc that the specs' examples do not show (the spec's reading, which no pandoc output holds), and of readings that were wrong; `register`: `DEVIATIONS.md` against the tests both ways (every deviation example names an entry, every entry has an example) |
| CommonMark as pfm | `tests/pfm_vs_commonmark.rs`, `tests/pfm_vs_commonmark.txt` | CommonMark's spec, its regressions and commonmark-hs's extension specs (918 cases) read as pfm, the extensions aligned to each case: every case whose AST differs from CommonMark's is listed with the written rule (or the issue) that makes it differ |
| round trip | `tests/roundtrip.rs` | every test input written and read back gives the same AST, and writing again the same text (preserved and wrapped); random documents; what they found, as cases |
| streaming | `tests/streaming.rs` | `markdown_to_html` and `markdown_to_json` give what `parse` then writing gives |
| source map | `tests/source_map.rs`, `scripts/check_sourcepos.py` | `markdown_to_html_blocks`'s pieces join to `markdown_to_html`'s HTML; their lines in order, every line accounted for; the rules for pfm; against pandoc's sourcepos, every difference of a known kind |
| source spans | `tests/source_spans.rs`, `scripts/check_spans.py` | `source_spans` well formed and true to the AST kind by kind, `source_spans_where` the same filtered, on every test input and random documents; the markers' properties; the input's offsets through every change the reader makes; the rules, pinned; against pandoc's sourcepos, every difference of a known kind |
| table model | `tests/table_model.rs` (pandoc's test tables and the private corpus: ignored tests), `fuzz/fuzz_targets/table.rs` | every table read and written back as a grid (and a pipe) table: the same AST, a fixed point, a cell's change its own; the operations' rules; random tables and operations; the writer's tables written back by the model byte for byte, and the model's left as they are by the writer |
| robustness | `tests/robustness.rs` | deep nesting of every kind, odd bytes: no panic, no stack overflow in 1 MiB |
| linear time | `tests/pathological.rs` (`--ignored`, release), `examples/superlinear.rs` | 118 inputs at n and 8n (and since 2026-12-11 a metadata block of many keys), in their format and in pfm, through the writer, the source map and the source spans; a random search for more; TaskPaper's 12 (`linear_time_taskpaper`); the writer's style, 17 in pfm and commonmark_x (`linear_time_writer_style`); tables in the CommonMark flavours, 6 in five flavours (`linear_time_writer_tables`) |
| TaskPaper | `tests/taskpaper.rs`, `src/taskpaper/*.rs`, `fuzz/fuzz_targets/taskpaper.rs` | the grammar's 25 corpus cases (the same tree); the reader and writer round-trip on the corpus, the demo and 20,000 random outlines; spans, HTML pieces, queries against the model; birch's query and date tests; the edits |
| the command | `tests/cli.rs`, `tests/rebase.rs` | `-f json`, errors (`-t`'s too), byte order marks, rebase_relative_paths |
| units | `src/*.rs` | extensions, melding, YAML, tables, sorted generated tables |
| fuzzing | `fuzz/` (cargo-fuzz) | `read` (with the source map and the source spans), `roundtrip`, `json`, `table` (the table model, written and written again; the operations), `taskpaper` (all of it, with a query) |
| HTML writer | `tests/html_writer.rs`, `tests/data/html_writer.txt` | small ASTs of the shapes filters and other readers make: the HTML equals pandoc 3.14's (generated by `scripts/gen_html_writer.py`), but the deliberate differences (`tests/html_writer_known.txt`, which only shrinks) |
| the writer's spec | `tests/writer_spec.rs`, `tests/data/writer/*.md` | the markdown writer's text pinned byte for byte, per flavour: each example written, read back and written again; what reads back otherwise names an entry of DESIGN.md's "What the writer cannot write" or a known fault, and every entry has an example. `PANDADOWN_UPDATE_WRITER=1` rewrites the files |
| tables in the CommonMark flavours | `tests/table_writer.rs`, `tests/data/table_writer.txt` | 35 table shapes written in commonmark, commonmark_x, gfm, gfm-raw_html and commonmark-raw_html as pandoc 3.14 writes them (generated by `scripts/gen_table_writer.py`): pipe or HTML alike, an HTML table's text but for line breaks, a pipe table's AST read back; the deliberate differences pinned; fixed points, and random tables' (DESIGN.md, "Tables in the CommonMark flavours") |
| against pandoc | `scripts/difftest.py`, `scripts/check_writer.py`, `scripts/parse-diff`, `scripts/check_html.py` | random and real documents, AST against AST; the writer read back by pandoc; the HTML writer against pandoc's on any AST (panir's fuzzer, the filter collection's outputs, real documents) |
| against the spec | `scripts/cmjs_check.py` | random documents through commonmark.js, the reference implementation: where the spec decides, pandoc is no oracle |
| as pandoc's reader | `pandoc/pandadown.lua`, `scripts/test_lua_reader.py` | pandoc with pandadown as its reader gives pandoc's output |
| speed and memory | `bench/`, `examples/bench.rs` | against pulldown-cmark, comrak, markdown-rs and markdown-it |

## Generated tables

Data taken from others, generated by scripts and checked in (each is
binary-searched, and a unit test checks that each is sorted):

| table | from | script |
|---|---|---|
| `entities.rs` | HTML5's named character references (commonmark-hs) | — |
| `emoji_table.rs` | the `emojis` package's aliases | `scripts/gen_emoji.py` |
| `ascii_map.rs` | commonmark-extensions' ASCII identifiers | — |
| `unicode.rs` | the Unicode Character Database (word, space and punctuation characters; full case folding) | `scripts/gen_unicode.py` |
| `widths_table.rs` | doclayout's `unicodeWidth.inc` | `scripts/gen_widths.py` |
| `schemes.rs` | the URI schemes rebase_relative_paths leaves alone (commonmark-extensions) | — |
| `tex_commands.rs` | pandoc's LaTeX reader, asked about each command and environment of public LaTeX, KaTeX and MathJax documentation | `scripts/gen_tex_commands.py` |
| `abbreviations_table.rs` | pandoc's markdown (smart), asked about each word of public lists of abbreviations | `scripts/gen_abbreviations.py` |
| `html_attrs_table.rs` | pandoc's HTML writer, asked about each attribute of public indexes (HTML, ARIA, RDFa, SVG, MathML) | `scripts/gen_html_attrs.py` |
| `block_tags_table.rs` | pandoc's markdown, asked about each element of public vocabularies (HTML, SVG, MathML, DocBook, EPUB, XML) | `scripts/gen_block_tags.py` |
| `media_table.rs` | pandoc's HTML writer, asked for each extension of `/etc/mime.types` (video, audio or embedded) | `scripts/gen_media.py` |

Their licences are in [THIRD-PARTY-NOTICES.md](THIRD-PARTY-NOTICES.md).

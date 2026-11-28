# TaskPaper in pandadown

`pandadown::taskpaper` reads TaskPaper outlines: as a model an editor
keeps beside the text (the text stays the truth), as pandoc's AST and
back, and through TaskPaper 3's own search language. It also makes the
edits TaskPaper's users expect (mark done, archive, sort, format). Why it
is built this way: DESIGN.md, "TaskPaper (2026-11-27)".

| what | API |
|---|---|
| the model | `Outline::parse(text)`: its `items` (`Item`: kind, line, ranges of its indentation, marker, body, colon and tags, depth, parent, own and inherited state), `body`, `tag`, `tag_value`, `subtree`, `children`, `item_at_line`, `project_path` |
| spans for an editor | `spans(text)`: `Span { range, kind: SpanKind, state, inherited }` |
| pandoc's AST | `read(text)`, `write(&doc)`, `to_html(text)`, `to_html_blocks(text)` (pieces with their lines, as `markdown_to_html_blocks`) |
| Markdown | `to_markdown(text)`, `from_markdown(markdown)`, `markdown_ast(text)` (the tree `to_markdown` writes) |
| queries | `Query::parse(q)`, `query.evaluate(&outline, now)`, `with_ancestors(&outline, &matches)` |
| edits | `toggle_done`, `toggle_cancelled`, `toggle_note`, `sort_by_due`, `archive`, `format` (each gives `Edit`s; `Edit::apply`), `project_counts` |
| dates | `Date`, `DateTime` (the caller's "today" and "now": no clock in the library) |

On the command line, `-f taskpaper` and `-t taskpaper` go with every other
format: `pandadown -f taskpaper todo.taskpaper` (HTML), `-t json`, `-t
pfm`, `-t spans`; `pandadown -f gfm -t taskpaper` (markdown to an
outline); `-f taskpaper -t taskpaper` (the text normalised).

## The dialect

The dialect is that of Kolen's Zed extension,
[zed-taskpaper](https://github.com/ickc/zed-taskpaper): its tree-sitter
grammar (`src/scanner.c`) is the specification, and its test corpus is
pandadown's (`tests/data/taskpaper/corpus/`, all 25 cases the same tree).

- A **task** is a line that begins with `-` and then a space, a tab or
  the line's end (`- buy milk`, `-`).
- A **project** is any other line that ends with `:` once its trailing
  spaces, tabs and tags are taken off (`Home:`, `Groceries: @errand`,
  `Re: planning:`, `:`).
- A **note** is any other line that is not blank.
- **Tags** are `@name` or `@name(value)`, and count only as a run at the
  end of a line, each after a space or a tab (or at the start of the
  line): in `- mail bob@example.com` and `- a @done b` there is no tag. A
  name is ASCII letters and digits, `_`, `.`, `-`, and any character that
  is not ASCII; a value holds no `)`, and a value with a `(` in it
  (`@note(a(b))`) makes the run plain text.
- **`@done` and `@cancelled`** finish the item and everything under it,
  however deep (`@cancelled` wins over `@done`). The model gives each
  item's own state and its state with its ancestors'.
- **Nesting**: each tab or space of indentation is a level, as an indent
  stack (Python's): a line deeper than the one before is its child; one as
  deep as an open level is that level's; one between two open levels is
  the shallower one's. So in `A:` / `\t\t\t- deep` / `\tmiddle`, `middle`
  is at the top, beside `A:`, and a line under it with one tab is
  `middle`'s child. The first line is at the top however it is indented.
  At most 128 levels (0 to 127, `MAX_DEPTH`); a line deeper still is the
  deepest level's.
- Lines end at `\n`, `\r\n` or a lone `\r`, as pandadown's markdown
  reader counts them; a byte order mark at the start is not text. Blank
  lines (spaces and tabs only) are not items and do not end a level.

### How it differs from TaskPaper 3

On purpose, as zed-taskpaper's README says:

- a task begins with `-` only (TaskPaper 3 takes `+` and `*` too);
- tags count only at the end of a line (TaskPaper 3 reads `@tag` anywhere
  after whitespace);
- `@done` and `@cancelled` are inherited for dimming and for the edits'
  counts. A **query** still reads each item's own tags, as TaskPaper 3
  does: `//@done` finds the items that carry `@done`; `//@done//*` what
  is under them;
- one level per tab or space (TaskPaper 3 indents with tabs);
- a tag value cannot hold `)` (TaskPaper 3 escapes it, `\)`); a name's
  characters are the grammar's, not XML's.

## The model and the spans

Every range is bytes of the text as given (after a byte order mark),
always on characters' boundaries, as `source_spans` gives them.
`spans(text)` gives, for each item, its line (`project`, `task`, `note`:
from its indentation to its last character that is not a space or tab),
then inside it its `indent`, `task_marker` (`- `), `body`, `colon`, and
for each tag the `tag`, its `tag_name` (`@due`) and `tag_value`
(`2026-07-05`, inside the parentheses). Each span carries the item's
`state` (open, done, cancelled: its own or an ancestor's) and
`inherited` (an ancestor is finished: the grammar's `dim_` items), so an
editor dims a finished subtree as Zed does. `pandadown -f taskpaper -t
spans` prints them.

## The mapping to pandoc's AST

`read` makes, for

```
Home: @weekend
	- buy milk @done
	- water plants
		use the fertilizer
	Chores:
		- vacuum
```

this AST (pandoc's native notation):

```
[ Div ( "" , [ "project" ] , [] )
    [ Header 1 ( "" , [] , [] )
        [ Str "Home" , Space
        , Span ( "" , [ "tag" ] , [ ( "tag-name" , "weekend" ) ] ) [ Str "@weekend" ] ]
    , BulletList
        [ [ Plain
              [ Str "\9746" , Space , Str "buy" , Space , Str "milk" , Space
              , Span ( "" , [ "tag" ] , [ ( "tag-name" , "done" ) ] ) [ Str "@done" ] ] ]
        , [ Plain [ Str "\9744" , Space , Str "water" , Space , Str "plants" ]
          , Para [ Str "use" , Space , Str "the" , Space , Str "fertilizer" ] ]
        ]
    , Div ( "" , [ "project" ] , [] )
        [ Header 2 ( "" , [] , [] ) [ Str "Chores" ]
        , BulletList [ [ Plain [ Str "\9744" , Space , Str "vacuum" ] ] ] ]
    ]
]
```

- **A project** is a `Div` of class `project` (and `done` or `cancelled`
  when its own tag says so) that holds a `Header` of level depth + 1 (6
  at most), then its children's blocks. pandoc's HTML writer makes it a
  `<section class="project">`, so a stylesheet can dim a finished
  project's whole section.

  *Why not a `Header` alone* (then the children after it, as a document's
  sections): a heading cannot say where its section ends. In `A:` /
  `\tB:` / `\t\t- x` / `\t- y`, the task `y` is `A`'s, but after `B`'s
  heading it would read back as `B`'s; and past level 6 a child project
  would come back as a sibling. A `Div` per project is pandoc's own
  answer (`--section-divs`), and its writers that do not know the class
  still write the heading.
- **Under a task or a note**, a project is the same `Div`, inside the
  list item or the note's `Div`; its heading's level is still its depth
  + 1 (6 at most).
- **Tasks** next to each other are one `BulletList`; an item is a `Plain`
  that begins with pandoc's task box, `☐` (or `☒` when the task carries
  its own `@done`) and a space, as pandadown's markdown reader makes
  `- [ ] x`, then its children's blocks. pandoc's HTML writer gives a
  checkbox.
- **A note** is a `Para`; a note with children is a `Div` of class `note`
  holding its `Para`, then its children's blocks.
- **Text** is words and spaces (`Str`, `Space`; a run of spaces and tabs
  is one `Space`), with no markup: `*a*` stays `*a*`.
- **A tag** is `Span ("", ["tag"], [("tag-name", NAME), ("tag-value",
  VALUE)])` holding the tag's text, the convention of pandoc's org reader;
  `tag-value` only when the tag has parentheses (`@done()` has an empty
  one). In HTML: `<span class="tag" data-tag-name="due"
  data-tag-value="2026-07-05">@due(2026-07-05)</span>`.

`to_html_blocks(text)` gives the HTML in pieces with the lines each came
from, as `markdown_to_html_blocks` does for markdown: a piece for each
top-level project and note (with all under it), one for each run of
top-level tasks (one list), one for the end if anything is left; joined,
they are `to_html`'s HTML.

## The writer

`write(&doc)` writes an outline: tabs for indentation, one space between
words and before each tag, no trailing whitespace, a blank line before
each top-level project but the first, `\n` after every line.

- `read(write(read(x))) == read(x)` for every text: tested on the corpus,
  the demo and 20,000 random outlines (`tests/taskpaper.rs`), and by the
  `taskpaper` fuzz target; and `write(read(x))` is `x` normalised:
  every item at its depth in tabs, its words one space apart, its tags as
  they were written, the blank lines only before top-level projects.
  The writer's text is a fixed point.
- From another reader's AST: a `Header` is a project, nesting what
  follows it by its level (the headings in a list of blocks open and
  close sections as pandoc's do); a `Div` of class `project` that begins
  with a `Header` is a project and its contents its children; list items
  (bullet or ordered) are tasks, their first `Plain` or `Para` the task's
  text and the rest its children (a ticked box, `☒`, without a `@done`
  tag gets `@done`); `Para` and `Plain` are notes; a `Div` of class
  `note` is a note with children; other `Div`s, block quotes and figures
  are their contents at the same depth; a definition list's term is a
  note, its definitions under it; a code block's, a line block's, and a
  table's rows' text a note a line. Inline markup is written as its text
  (`stringify`); a tag `Span` as `@name(value)` from its attributes (if
  its name and value can be read back as a tag, else as its text).
  Raw blocks and horizontal rules write nothing.

What cannot come back the same, in `write(read(x))` (the AST still
does) or from other ASTs:

- whitespace: runs of spaces and tabs inside a line are one space;
  indentation is tabs, one per level (a line between two levels moves to
  its level); blank lines are dropped, but before top-level projects;
  line endings are `\n`;
- a text whose first line would begin with U+FEFF gets a byte order mark
  before it (else the reader would take it for one);
- from other ASTs: a paragraph that ends with `:` becomes a project, one
  that begins with `- ` or is `-` a task, and one whose last words look
  like tags (`see @home`) gets tags; markup, links, images, math and
  notes are their text; levels past 127 are the 127th's.

## To Markdown and back

When TaskPaper is not rich enough, an outline can move to Markdown and
come back (Kolen's request, 2026-11-27: "similar to ipynb to markdown
pairing"). `to_markdown(text)` gives pandadown's pandoc markdown (pfm) to
go on writing in; `from_markdown(markdown)` reads pfm and writes an
outline. On the command line, `pandadown -f taskpaper -t pfm` gives
`to_markdown`'s text exactly (a line stays a line unless `--wrap` is
given; another markdown format, `-t gfm`, gets the same tree in its
syntax), and `pandadown -f pfm-implicit_header_references -t taskpaper`
is `from_markdown`.

- a project is an ATX heading of level depth + 1, without its colon;
- a task is a task-list item, `- [ ]`, or `- [x]` when it carries its own
  `@done`;
- a note is a paragraph;
- what is under an item is inside it: under a heading, its section;
  under a task, the list item's blocks;
- tags stay where they are, as text at the end of the line, escaped only
  where Markdown would read something else (pfm reads `@name` as a
  citation: `\@due(2026-08-01)`), as is any other Markdown syntax in an
  item's text (`*`, `_`, `[`, `<`, a leading `#`, `>`, `1.`, `-`,
  backslashes): the escaping is pandadown's markdown writer's, which
  checks that its text reads back the same.

The demo, `tests/data/taskpaper/demo.taskpaper`:

```taskpaper
Inbox:
	- call the plumber @phone
	- renew passport @due(2026-08-01) @important
	a loose note attached to Inbox

Home: @weekend
	- buy milk @today @done
	- email Bob <bob@example.com> about the fence
	- water plants
		use the fertilizer this time
	Chores:
		- vacuum @done
		- laundry

Work:
	- send quarterly report @due(2026-07-07)
		draft is in ~/Documents/reports
		- collect numbers @done
		- write summary
	- book flights @waiting(finance approval)

Spring cleaning: @done(2026-04-12)
	- declutter garage
		donate the old bikes
		- drop off at charity shop
	- wash windows @waiting(weather)

Someday:
	- learn woodworking
	- build a boat @cancelled(too ambitious)
```

as Markdown:

```markdown
# Inbox

- [ ] call the plumber \@phone
- [ ] renew passport \@due(2026-08-01) \@important

a loose note attached to Inbox

# Home \@weekend

- [x] buy milk \@today \@done

- [ ] email Bob \<bob@example.com> about the fence

- [ ] water plants

  use the fertilizer this time

## Chores

- [x] vacuum \@done
- [ ] laundry

# Work

- [ ] send quarterly report \@due(2026-07-07)

  draft is in ~/Documents/reports

  - [x] collect numbers \@done
  - [ ] write summary

- [ ] book flights \@waiting(finance approval)

# Spring cleaning \@done(2026-04-12)

- [ ] declutter garage

  donate the old bikes

  - [ ] drop off at charity shop

- [ ] wash windows \@waiting(weather)

# Someday

- [ ] learn woodworking
- [ ] build a boat \@cancelled(too ambitious)
```

**The guarantee, one direction only**: for every TaskPaper text `x`,
`from_markdown(&to_markdown(x))` is `x` normalised: every item with its
kind, text, tags, order and nesting. Normalising drops what the writer
drops (`write(read(x))`: trailing whitespace; indentation made tabs, one
per level; runs of spaces and tabs inside a line, tags' values included,
one space; one space before each tag; blank lines, which come back by one
rule: one before each top-level project but the first; line endings
`\n`), and makes the text NFC with NUL as U+FFFD, as every markdown
reader of pandadown's does. Tested on the corpus, the demo, shapes that
plain Markdown cannot hold, and 20,000 random outlines of hostile text
(Markdown's syntax, `@` mid-text, e-mail addresses, empty tasks, items
that begin `[ ]`, `#`, `>`, `1.`, `-`, nesting to nine levels, projects
under tasks, notes with children, tags on projects) in
`tests/taskpaper.rs` (`through_markdown_and_back`), and by the fuzz
target.

Where plain Markdown has no shape for the outline, the element gets an
attribute, for that case only:

- a project whose section headings cannot close (deeper than six levels;
  or followed, under the same parent, by a task or a note that is not
  its own, as `- y` in `A:` / `\tB:` / `\t- y`): a fenced div,
  `::: {.project}` around its heading and what is under it;
- a note with children: `::: {.note}` around the paragraph and them (in
  a list item, the writer gives `<div class="note">` tags);
- a project whose name ends with what reads as a tag (`Foo @bar:`): its
  heading holds the whole line, colon included, with the class
  `taskpaper`: `# Foo \@bar: {.taskpaper}`.

A project under a task needs nothing: a heading inside the list item.
pfm is read without implicit_header_references: with it, a task's `[x]`
under a heading whose identifier is `x` would be a link.

**Markdown that was never TaskPaper** loses what TaskPaper cannot hold,
with no guarantee: headings are projects (nested by level, the text after
a heading its children); list items, bullet or numbered, are tasks (a
ticked box gets `@done`); paragraphs, a code block's lines, a line
block's lines, a table's rows, a block quote's and a div's contents are
notes; a definition list's term a note with its definitions under it;
emphasis, links, images, code and math are their text (`*a*` is `a`, a
link its text, `$x^2$` is `x^2`), notes and raw HTML or TeX are dropped,
as are horizontal rules. A heading or a line that ends with `@word`
gets a tag (`# About @me` is `About: @me`); a paragraph that ends with
`:` becomes a project, one that begins `- ` a task.

## Queries

TaskPaper 3's search language ("item paths"), parsed as birch-outline's
grammar (`item-path-parser.pegjs`, by TaskPaper's author) reads it and
evaluated as its `item-path.coffee` does, over the model. The results are
the matching items (their indices in `outline.items`) in the outline's
order; `with_ancestors` adds their ancestors, the rows to show for a
filter. `now` is the caller's: relative dates count from it.

```rust
use pandadown::taskpaper::{Date, DateTime, Outline, Query};

let outline = Outline::parse(text);
let now = DateTime::new(Date::new(2026, 11, 27).unwrap(), 9, 30, 0, 0).unwrap();
let due = Query::parse("//@due <=[d] today and not @done")?.evaluate(&outline, now)?;
```

**Predicates** compare an attribute, by a relation, after a modifier,
with a value: `@due <[d] today`. Each part has a default:

| query | means |
|---|---|
| `milk` | `@text contains[i] milk`: the line's text (after its indentation, its marker and tags included) holds `milk`, any case |
| `@done` | the item has a `@done` tag (with any value) |
| `@due = 2026-07-05` | the tag's value is that, any case |
| `@priority >[n] 2` | as numbers |
| `@due <[d] next week` | as dates (below) |
| `= [s] Milk` | the text is exactly `Milk` (a note; a task's text begins with its `- `) |
| `@type = task` | `@type` is `project`, `task` or `note`; `@text` the line |
| `not @done and (@today or @due <=[d] today)` | `and` binds tighter than `or`; `not`, any number of them |
| `count(*) = 0` | items with nothing under them (`count(path)`, from the item) |
| `*` | anything |

Relations: `=`, `!=`, `<`, `>`, `<=`, `>=`, `beginswith`, `contains`
(the default), `endswith`. Modifiers: `[i]` (the default: compared
without regard to case), `[s]` (as written), `[n]` (as numbers,
JavaScript's `parseFloat`), `[d]` (as dates). Values are unquoted words
(`find this string`) or quoted (`"or"`, `"a/b"`, with `\"` and JSON's
escapes); the words `and`, `or`, `not`, `union`, `except`, `intersect`
and the relations' names end an unquoted value.

**Paths** are steps between `/`, each an axis, a type (`project`, `task`,
`note`), a predicate and a slice: `project Inbox//task` is the tasks
anywhere under the project whose text holds `Inbox`; `/*` the top level;
`//@due` (or `@due`) every item with `@due`. A path that does not begin
with `/` starts with the descendants of the outline. Axes: `child::` (and
`/a/b`'s steps), `descendant::` (`//`), `descendant-or-self::` (`///`),
`parent::` (`..`), `ancestor::`, `ancestor-or-self::`,
`following-sibling::`, `preceding-sibling::`, `following::` (everything
after, as birch: descendants too), `preceding::` (everything before,
ancestors too), `self::`.

**Slices** keep some of a step's results, per item the step starts from:
`//task[0]` (the first), `[-1]` (the last), `[1:3]`, `[2:]`. **Sets**:
`a union b`, `a intersect b`, `a except b` (in that order of binding,
weakest first; `a except b except c` is `a except (b except c)`), and
parentheses with a slice: `(//@due union //@today)[0:5]`.

**Dates** in `[d]` comparisons, on both sides (a tag's value too):
`2026-07-05`, `2026-07`, `2026`, `2026-07-05 14:30`, `today`, `tomorrow`,
`yesterday`, `now`, `monday` (this week's, from Sunday), `next friday`,
`last month`, `this week`, `next isoweek`, `jul 7`, `next july 7`, times
`2pm`, `at 9am`, `14:30`, `2:15:32 pm`, and durations after them, `+1
week`, `-2d`, `+3h`, `1 month`: birch's `date-time-parser.pegjs`, read
as moment.js reads it (a month added to the 31st of January is the end
of February; `feb 30` runs into March). Also ISO 8601 with a `T`
(`2026-07-05T14:30`) and week dates (`2026-W27-3`). Times are local and
naive (no time zones, no daylight saving). A value that is no date never
compares.

**Errors** say where and what was expected, in words:

```
//task and @done      at character 8: expected a predicate or the end of the query, found 'and'
/ancestor-or-self::   at the end of the query: expected a type (project, task or note) or a predicate
(a                    at the end of the query: expected ')'
a union               at the end of the query: expected a path after union
```

with the error's `range` in the query, for an editor to underline.

### What is not supported, or differs from birch

- `matches` (regular expressions) needs the crate's `taskpaper-regex`
  feature, which an editor turns on (Panda does); without it, as in the
  `pandadown` command, it is an error that says so. With it, the pattern
  is the [`regex`](https://docs.rs/regex) crate's, not JavaScript's
  `RegExp` as in TaskPaper:
  - it is found anywhere in the text (`@text matches "^- call"` anchors
    it), in time linear in the text, whatever the pattern: so **no
    backreferences (`\1`) and no look-around (`(?=…)`, `(?<=…)`)**, which
    are refused in words when the query is read, as is a pattern that
    cannot be read or would compile to more than 1 MB;
  - the classes are Unicode's (`\d` is any digit, `\w` any letter);
  - `[i]` (the default) means case does not count, `[s]` that it does,
    with the pattern read as written (birch lower-cases the pattern's
    own text, so that `\S` becomes `\s` there: not followed); `[n]` and
    `[d]` are refused;
  - the pattern is what is written in the query, not a tag's value (an
    outline's text is never run as a pattern).
- `like` is an error that says so (it never matches in birch).
- `@id`: TaskPaper's ids are not in the text; it is never set. Tags named
  `id`, `text` and `type` are not attributes (birch reserves them).
- A missing attribute on the right of `beginswith`, `contains` or
  `endswith` matches nothing (birch looks for the word "undefined").
- birch's options `types` (other type names) and `attributeShortcuts`,
  and its keyword list for highlighting a query, are not there.
- Bounds, against hostile queries and big outlines: parentheses and
  `count(...)` nest at most 32 deep; an evaluation looks at no more than
  20 million items (each item an axis reaches, each predicate tested), or
  stops with an error saying the query is too costly. A step from many
  items at once without a slice is one pass over the outline; a
  `count(...)` of an absolute path is counted once. On 100,000 items,
  `//*/following::*` takes one pass; `//*/following::*[0:]` (a slice
  keeps each item's apart) is the error.
- birch's spec says `not @done except @done//*` finds 36 items of its
  test tree; that tree, as its code builds it, has 30 items that are not
  done and under nothing done, which is what pandadown finds
  (`query.rs`, `union_and_except_efficiently`).

## Edits

Pure functions, text in and `Edit`s (a byte range and its new text) out,
ported from zed-taskpaper's language server; the caller gives today's
date.

- `toggle_done(outline, item, today)`: `@done(YYYY-MM-DD)` added at the
  end of the line, or the `@done` taken off with the whitespace before
  it; `toggle_cancelled` the same for `@cancelled`, without a date.
- `toggle_note`: a task made a note (its `- ` off), a note a task.
- `sort_by_due`: an item's children (with their subtrees) in the order of
  their `@due` dates, the undated after in their order; blank lines after
  a child go with it.
- `archive`: every finished item that is not under another finished one,
  with its subtree, moved to the top of a top-level `Archive:` project
  (made at the end if there is none), marked `@project(A / B)` with the
  projects it was in, as TaskPaper 3 does. One edit, the whole text.
- `format`: trailing whitespace off, one space before each tag, leading
  whitespace tabs (one for each tab or space), whitespace-only lines
  empty. (One change from zed-taskpaper's: a note of tags alone, `@a @b`,
  got a space before its first tag, which indented it a level.)
- `project_counts`: for each project, its tasks open, done and cancelled
  (a task's state its own or an ancestor's).

## Limits, in short

- Nesting: 128 levels; queries: 32 levels of parentheses, 20 million
  items looked at.
- Time: linear in the text for the model, the spans, the reader, the
  HTML, the writer and the edits (`tests/pathological.rs`,
  `linear_time_taskpaper`); a 100,000-line outline (4.5 MB) is read to
  HTML in about 0.3 s, its spans in about 0.1 s.
- No inline markup in items; `matches` only with the `taskpaper-regex`
  feature; dates without time zones.

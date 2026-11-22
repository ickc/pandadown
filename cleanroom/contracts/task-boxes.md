# Contract: task-boxes

pfm's task_lists, as pandoc's markdown reads them: a box is read from an
item's inlines after parsing, in any list (ordered too) and in a
definition.

## What to write

`src/convert.rs`:

```rust
fn task_box(bs: &mut [Block])
```

`bs` is a list item's (or a definition's) blocks, as converted. If they
begin with a task box, replace the box's inlines with the box character.

## What the callers rely on

- `Converter::list` calls it on each item's blocks, and the definition
  list's conversion on each definition's blocks, in pfm with task_lists,
  unless the first paragraph begins with an escaped `\[` (that check is
  the caller's: a deliberate deviation, CommonMark's reading of the
  escape). The list's tightness is decided after (`compact-lists.md`).
- Only the first block, and only if it is a `Plain` or a `Para`, may
  change; nothing else. No panic.

## The behaviour

MANUAL: "Extension: task_lists". The spec `tests/data/pandoc/task_lists.md`
states it. The inline parser reads `[ ]` as `Str "["`, `Space`, `Str "]"`
and `[x]` as `Str "[x]"`. Observed
(`printf '...' | "$PANDOC" -f markdown -t native`):

```
- [ ] a⏎- [x] b⏎- [X] c⏎- [y] d⏎
  Plain [ Str "\9744" , Space , Str "a" ]   Plain [ Str "\9746" , Space , Str "b" ]
  Plain [ Str "\9746" , Space , Str "c" ]   Plain [ Str "[y]" , Space , Str "d" ]
1. [ ] a⏎2. [x]b⏎             Plain [ Str "\9744" , Space , Str "a" ]   Plain [ Str "[x]b" ]
- [ ]⏎                        Plain [ Str "\9744" ]
- [  ] a⏎                     Plain [ Str "\9744" , Space , Str "a" ]
- [ ]*e*⏎                     Plain [ Str "[" , Space , Str "]" , Emph [ Str "e" ] ]
- [x]⏎  b⏎                    Plain [ Str "[x]" , SoftBreak , Str "b" ]
- a⏎⏎  [ ] b⏎                 Para [ Str "a" ] , Para [ Str "[" , Space , Str "]" , Space , Str "b" ]
term⏎:   [x] d⏎               DefinitionList ... [ Plain [ Str "\9746" , Space , Str "d" ] ]
> - [x] q⏎                    BlockQuote [ BulletList [ [ Plain [ Str "\9746" , Space , Str "q" ] ] ] ]
```

So: `[ ]` (☐, U+2610) or `[x]`/`[X]` (☒, U+2612) at the very start of the
first block, followed by a `Space` or by nothing, is replaced by the box
character as one `Str`; the `Space` after it stays.

## How to check

- `cargo test --test conformance`: `pfm.task_lists`. Its last case, "In
  a definition", is listed in `tests/known_failures.txt`: the definition
  list now calls this site (the clean room's preparer added the call, as
  pandoc's reading showed); take it off the list when it passes.
- Fresh inputs: `printf -- '- [x]\n- [ ] *a*\n' | PANDOC="$PANDOC" scripts/parse-diff`.

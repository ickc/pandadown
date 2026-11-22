# Contract: compact-lists

In pfm a list is tight or loose as a whole, as in pandoc's markdown (not
per list from blank lines, as CommonMark decides).

## What to write

`src/convert.rs`:

```rust
fn tighten_items(items: &mut [Vec<Block>])
```

`items` are a list's items (bullet, ordered, task), each its blocks as
converted. Before this call, each paragraph in them is already a `Para`
or a `Plain` by pandoc's markdown's rule (kept, `md_plain`): a `Para`
when a blank line, a fenced code block or the end of the document follows
it, else `Plain` (in an item followed by a sublist, or before HTML that
ends it).

## What the callers rely on

- Called once per list, in pfm only, after the items' task boxes are
  read. Only `Para` and `Plain` blocks directly in the items change
  (not those inside nested blocks); nothing else.
- No panic (an empty list, an empty item); linear in the number of
  blocks.

## The behaviour

MANUAL: "Lists" ("Bullet lists": a “compact” list and a “loose” one).
The prose of `tests/data/pandoc/core.md`, "Plain and Para; tight and
loose lists", states the rule:

- if the last item's last block is a `Para` and no other block of any
  item is a `Para`, that last block becomes `Plain`;
- else, if any block of any item is a `Para`, every `Plain` of every item
  becomes a `Para`;
- else nothing changes.

Observed (`printf '...' | "$PANDOC" -f markdown -t native`, the items'
paragraphs in order):

```
- a⏎- b⏎⏎x⏎                    Plain a, Plain b            (b was a Para: a blank line followed)
- a⏎⏎- b⏎                      Para a, Para b
- a⏎- b⏎⏎  c⏎- d⏎              Para a, Para b, Para c, Para d
- a⏎  - b⏎- c⏎                 Plain a, Plain b, Plain c    (the sublist is a list of its own)
- a⏎⏎  ```⏎  x⏎  ```⏎- b⏎      Para a, Para b
1. a⏎2. b⏎⏎⏎# h⏎               Plain a, Plain b
```

## How to check

- `cargo test --test conformance`: about 70 cases fail without it
  (`pfm.core`, `pfm.example_lists`, `pfm.task_lists`, `pfm.fancy_lists`
  and others); also `cargo test --test deviations` (`as_pandoc`,
  `spec_over_pandoc`) and `cargo test --test roundtrip`.
- Fresh inputs: `printf -- '- a\n\n  b\n- c\n' | PANDOC="$PANDOC" scripts/parse-diff`.

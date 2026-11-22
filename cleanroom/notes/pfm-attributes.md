# pfm-attributes: notes

Command: `printf '[t]{%s}\n' ATTRS | pandoc -f markdown-latex_macros -t json`
(JSON: native output squeezed through `tr` hid spaces). The contract's
examples re-run: the same. Further:

Names:
- `#1a`, `#-a`, `#_a`, `#.a`, `#a.`, `#a:b.c`, `#é`, `#ⅻ`, `#a①`, `#1`:
  identifiers (letters and digits of any script, `-_:.`, any first);
  `#a/b`, `#a&amp;b`, `#a\.b`, `#`, `#a·b`, `#क्ष` (a virama, Mn): none.
- `.a-b_c:d.e`, `.é`, `.ʼa` (Lm), `.a①`: classes; `._a`, `.-a`, `.1`,
  `.ⅻ` (Nl), `.a/b`, `.a‿b`, `.क्ष`: none. A class begins with a letter
  (category L).
- `-`: the class `unnumbered`; `-x`: none.
- keys: `k_1`, `k-`, `K`, `k:`, `k.`, `é`, `ʼa`; `1k`, `_k`, `क्ष`,
  `a‿b`: none. `k` alone, `k =v`, `k= v`: none.

Values (bare and quoted alike unless said):
- every ASCII punctuation character after `\` is itself (`\&`, `\}`,
  `\"`, `\\`...: a 64-case sweep, both forms); `\ ` is a space; `\` before
  a letter, a digit or `é` stays (`a\1`, `a\é`, `"a\qb"`, `"a\nb"` kept
  as written).
- bare: to whitespace or `}` (`k=a}b` gives `a`, then text `b}`); `{`,
  `=`, quotes, `` ` ``, `<`, `>` are text; may be empty (`k=`, `k= .c`).
- quoted (`"` or `'`): not beginning with whitespace (`k=" lead"`: no
  attributes); a line ending is a space (`"a⏎  b"` gives `a   b`, `"a  ⏎b"`
  gives `a   b`; `"a\⏎b"` gives `a\ b`); spaces kept (`"a  b"`, `"a "`);
  `}` is text; empty allowed; entities read (`&#10;` a line ending,
  `&nbsp;` U+00A0); `"a\&amp;b"` gives `a&amp;b`.
- unclosed (`k="a`, `k='a`): a bare value from the quote (`"a`).
- pandoc reads no entity in a bare value (`k=a&amp;` stays); pfm does
  (the decided deviation, `core.md`).

Linearity: a quoted value's scan stops at the first unescaped quote of
its kind, so a later `="` opener ends an earlier scan: the scans add up
to the text once per kind of quote.

`scripts/parse-diff` on the battery (`pfm-attributes-battery.md`, beside
these notes: all the above): the same but the decided deviation (bare
entities) and two that come from `add_to_attr` (kept): `- -` gives
`unnumbered` once, and repeated keys or `id`s are merged (pandoc keeps
`k=1 k=2` both and takes the last `id`); span-wrapping's duplicate
`style`s and `.smallcaps .smallcaps` differ for the same reason.

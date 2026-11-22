# pandoc-identifiers: notes

Command: `printf '# %s\n' TEXT | pandoc -f markdown-latex_macros -t json`
(and `-f markdown+ascii_identifiers-latex_macros`), the `Header`'s
identifier. The contract's table re-run: the same.

Rules and what decided them:

- Lowercasing is per character, no context: `ΣΑΣ` gives `σασ`; `İa`
  gives `ia` (the full mapping's U+0307 is a mark, then dropped).
- Kept: Haskell's isAlphaNum (general categories L and N) and `_ - .`.
  Marks go: `q̃x` (q + U+0303) gives `qx`. Numbers of any kind stay:
  `x①` gives `x①`, `aⅫ` gives `aⅻ`, `a ٣` gives `a-٣`. Symbols go:
  `Ⓐb` gives `b` (So, though Alphabetic in Unicode). Format characters
  go: `x‍y` (ZWJ) gives `xy`; `a·b`, `a‿b`, `a‐b` give `ab`.
- Words are split on Haskell's isSpace: `a U+00A0 b`, `a U+3000 b`,
  `a U+2009 b` give `a-b`; `a U+2028 b`, `a U+0085 b` give `ab`. A word
  left empty goes with its space (`a—b – c` is `ab-c`), but `-` is kept
  as a character: `a - b` is `a---b`.
- Everything before the first letter (isAlpha: category L) goes: `Ⅻa`,
  `①a`, `١x`, `_.-a` give `a`, `x`; `.` alone gives none (`section`).
- ascii_identifiers: applied before the cut at the first letter
  (`中文 title` gives `title`, not `-title`). A sweep of 13,544 letters,
  numbers and marks (`pandoc-identifiers-sweep.py`, beside these notes:
  one heading `# x<c>y <tag>` each) against "the ASCII characters of the
  canonical decomposition (NFD)" disagreed only on `ı` (U+0131), which
  pandoc makes `i`. Compatibility decompositions are not used (`ﬁx`
  gives `x`, `a²b` `ab`, `Ａb` `b`). The kept `ASCII_MAP` (gfm's) lacks
  the letters with two marks (`ǖ`, `ḉ`, ... 115 below U+3000) that
  pandoc does map: so it is not used.
- The same sweep without ascii_identifiers agreed but on 6 letters new in
  Unicode 16 (`Ᲊ`, `Ꟍ`...), which pandoc's Haskell does not know as
  letters, nor do pandadown's Unicode 15 tables: no difference there.

Checked with `scripts/parse-diff` on a file of 36,000 headings (the
sweep's characters, the contract's texts and the cases above), in both
modes: the identifiers are the same, but where pandoc's markdown reader
keeps a text un-normalized (a base letter and a combining mark that NFC
composes), which is pandadown's NFC, kept code, not this site's.

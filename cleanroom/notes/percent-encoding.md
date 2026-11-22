# percent-encoding: notes

Command: `printf '...' | pandoc -f markdown-latex_macros -t native`, the
link targets.

- The contract's examples re-run: the same.
- Which whitespace: Haskell's `isSpace`, not Unicode's White_Space:
  `<x U+0085 y>`, `<x U+2028 y>`, `<x U+2029 y>`, `<x U+200B y>`,
  `<x U+180E y>` all keep the character (`"x\133y"`, `"x\8232y"`...);
  `U+000B` and `U+000C` give `%0B`, `%0C`; `U+1680`, `U+2000`, `U+200A`,
  `U+202F`, `U+205F`, `U+3000` (Zs) are encoded (`%E1%9A%80`...).
  So the set is `scan::is_unicode_space` (ASCII's six, U+00A0, Zs).
- Kept as they are: `\`, `~#?=&;`, `!$&'()*+,-./:;=?@_~`, controls
  (U+0001, DEL), U+FEFF, a soft hyphen, `%zz` (a `%` not followed by
  hex digits is not touched either).
- Encoded: `< > | " { } [ ] ^` and the backtick, each byte of the UTF-8
  as `%` and two upper-case hex digits.

`scripts/parse-diff` on the contract's inputs and the above: the same
(but for the figure, another site's, at the time).

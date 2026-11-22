# tab-expansion: notes

Rules, and the experiments that decided them (pandoc 3.14, `-f commonmark -t native`):

- A tab becomes spaces to the next multiple of the tab stop, counted from
  the line's start; the contract's examples (`    x\ty` gives `"x   y"`,
  `--tab-stop=2` gives `"a b"`, `--preserve-tabs` keeps the tab) all hold.
- A tab already at a stop goes to the next one: `'    abcd\tz'` gives
  `"abcd    z"` (four spaces).
- Columns are scalar values, counted *before* NFC: `'    e\xcc\x81\tz'`
  (e and a combining acute, two scalars) gives `"\233  z"`, two spaces,
  where a precomposed `é` gives three. So the expansion runs on the input
  as given, before normalization (the caller's order already).
- A lone `\r` ends a line: `'a\r\tb'` reads as `a`, `b` (the tab is
  indentation of a new line, not code).

The input is returned borrowed when it has no tab or `tab_stop` is 0;
otherwise one copy, from the start of the first tab's line.

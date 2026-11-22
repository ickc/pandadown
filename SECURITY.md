# Security

pandadown is meant to read untrusted input: no `unsafe` code, no panic,
no stack overflow, linear time, and no output out of proportion to its
input (DESIGN.md, "Safety"). A way to break any of these on some input,
or anything else that would harm someone who runs pandadown on a document
they did not write, is a vulnerability.

## Reporting a vulnerability

Please report it privately, not in a public issue:

[OWNER TO FILL IN: the contact for security reports, for example an
e-mail address, or GitHub's private vulnerability reporting once it is
turned on for this repository.]

It helps to include the smallest input that shows the problem, the
command or the library call, the format (`-f`), and what happened (the
time, the memory, the output's size, or the crash).

## Supported versions

pandadown is at 0.x: only the latest commit of `main` is supported, and
fixes go there.

## What is not a vulnerability here

- The HTML that pandadown writes is pandoc's HTML, with raw HTML passed
  through when the format reads it (`raw_html`, on by default in every
  format). It is not sanitized. Run HTML made from untrusted
  input through an HTML sanitizer.
- `pandoc/pandadown.lua` runs the `pandadown` command from pandoc; what
  pandoc does with the result (filters, `--citeproc`, its writers) is
  pandoc's. See pandoc's manual, "A note on security".

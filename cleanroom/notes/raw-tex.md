# raw-tex: notes

Tools (beside these notes, run from the room with pandoc first on PATH):
`raw-tex-show.py pandoc|pandadown LIT < raw-tex-cases.txt` prints each
case's raw TeX (`I:` inline, `B:` block) and text, for about 250 cases
(`====` between cases); `raw-tex-probe.py LIST 'w \NAME x y'` asks pandoc
about every command of a `tex_commands.rs` list (or a comma list) in a
template and groups them by what is raw; `raw-tex-fuzz.py SEED N
inline|block [SHOW]` compares random command soups (commands from every
list, braces, brackets, spaces, line endings, digits, units, `%`, `\\`,
specials) one document at a time.

## Commands in text (`raw-tex-cases.txt`, pandoc's outputs)

- Name: `\` and letters (Unicode's alphabetic: `\é`, `\fooé`); `\foo_bar`
  is `\foo`, `\foo2 x` is `\foo2` (a dimension, below), `\foo@bar` is
  `\foo` then a citation.
- A `*` after the name, after spaces too (`\foo *`, `\emph *x`); then
  the spaces (not a line ending) are the command's: `\foo b` is `\foo `,
  `\foo \nd` is `\foo ` (the line ending is not).
- ZERO_ARGS: nothing more (`\small[o]`, `\small{x}` are `\small`), but
  `\small* d` is `\small* `.
- ONE_ARG: options (`\footnote [o] {x}`), unless NO_OPTIONS, where a `[`
  is the argument (`\emph [o]{x}` is `\emph [`); then the argument after
  spaces and one line ending (`\emph\n{x}`, `\emph\nx`): a group; a
  command with all it takes (`\emph \textbf{x}`, `\emph \textbf x`,
  `\emph \x{y}`); a control symbol (`\emph \&`; `\\` with the spaces
  after it, `\b\\ v`; `\emph \\* y` leaves the `*`); one character, the
  first of a word (`\v is` is `\v i`, `\emph 12pt` is `\emph 1`,
  `\emph -3` is `\emph -`), not one of `#$%&~_^{}` (`\emph ~` and
  `\emph}` are no raw TeX at all, `\emph` at the end neither).
  Probing all of ONE_ARG with `w \NAME x y` split it: 86 take only a
  brace group (citations, acronyms, notes, `\url`, `\includegraphics`...:
  `\cite x` is none) — `BRACED_ARG`; 59 as above; `dimeval fpeval input
  inteval skipeval` take no letter and may have none (`\input x` is
  `\input `) — `ARG_NO_LETTER`; `si`, `unit` take the rest (not done).
  With `w \NAME~ y`: `G H U b c d f h k r t u v newtie textcircled
  textogonekcentered dimeval fpeval inteval skipeval input` are raw TeX
  alone when the argument is missing (`\b~` is `\b`, `\b ~` is `\b `,
  `\b*⏎^` is `\b*⏎`) — `ARG_OPTIONAL`; `xspace`, `expandafter` take `~`
  — `ARG_ANY` (`\xspace x` is `\xspace `).
- Others ("all groups"): options, each after spaces and one line ending,
  each taking the whitespace after it (`\foo[t]\nu` is `\foo[t]\n`,
  `\foo[3] [4] y` is `\foo[3] [4] `; not over a blank line); an option
  ends at the first `]` outside braces (`\foo[a[b]c]` is `\foo[a[b]`;
  `\foo[a{]}b]`, `\foo[a\]b]`, `\foo[a%]\nb]` whole); an unclosed option
  is not taken (`\foo[x c` is `\foo`). Then a dimension, after
  whitespace and a line ending (`\foo\n3pt`): `=` (`\foo =2`; not
  `\foo= 2`), `-` (not `+`), digits with one `.` part (`.5`, `1.2.3` is
  `1.2`, `2.` is `2`, `1,5` is `1`), a unit of `pt pc in bp cm mm dd cc
  sp em ex mu px` (not `nd nc fil true Q` nor `EM`), and no letter or
  digit after (`1x`, `3ptx`, `3pt1` are none). Then brace groups right
  after each other; the first may follow the command's spaces
  (`\foo {x}`) or an option's whitespace (`\foo[o]\n{x}`), not a line
  ending after the name (`\label\n{x}`), nor a space after a group or a
  dimension (`\foo{x} {y}`, `\foo 3pt {x}`); no option after a group
  (`\foo{x}[o]`). The groups end before one that does not close, which
  is text (`\foo{x c`, `\foo{%x} b`: `%` comments to the line's end;
  pandoc 3.15, pfm 1.1; pandoc 3.14 made no raw TeX at all there). In groups
  and options `\` takes the next character.
- `%` is whitespace where whitespace is skipped (`\b%\n 3pt` is
  `\b%\n 3`, `\emph%\n1`).
- Declarations take the rest of the text, to an unmatched `}`:
  `bf bfseries em it itshape rm scshape sl slshape tt ttfamily`
  (`\bf x⏎y z` is all raw; `{\bf x} y` stops at `}`; `*a \em b* c` eats
  `b* c`) — `DECLARATIONS` (probing ZERO_ARGS and font commands).
- `\verb`, `\Verb`: a `*`, then a delimiter (not a letter, digit, space
  or backslash: `\verb x`, `\verb1x1`, `\verb\x\` are text) to its next
  copy on the line (`\verb!x\ny!` is text).
- `\begin{name}` (spaces before the brace allowed, not a line ending):
  to `\end{name}` (spaces allowed), the same name nesting; braces do not
  count (`\begin{x}{\end{x}}` ends at the first), comments and `\verb`
  do, `\\end` is no end. If the nesting never closes, the first
  `\end{name}` ends it (`\begin{x}\begin{x}y\end{x}` is all;
  three begins and two ends: to the first end). `\end` alone, `\begin`
  without its end: text.
- Macro definitions (`MACRO_DEFS`), by shapes asked of pandoc:
  `\newcommand` family `[*] name [options] body` (`\newcommand{\a}[2][x]{b}{c}`
  stops before `{c}`; `\newcommand{\a} c` has the body `c`;
  `\newcommand* {\a}` and `\newcommand⏎{\a}` are none), `\newenvironment`
  family (`{x}[1]{a}{b}`; `{x}{a} c` takes `c`), `\def`/`\edef`/`\gdef`/
  `\xdef` `\name params {body}` (params without spaces: `\def\a #1 {b}`
  is none; `\def \a {b}` is one), `\let \a [=] token` (`\let\a\b `,
  `\let \a = \b `, `\let\a b`; no group), `\global` + a definition,
  `\newif\ifx `; xparse and copy commands take names, groups or control
  sequences (`\NewDocumentCommand\a{m}{b}`, `\NewCommandCopy\a\b `). A
  failed one is no raw TeX (`\newcommand c`, `\def c`, `\global x`),
  but the xparse, copy commands and `\newif` are then read as any other
  command (`\newif=` is `\newif`) — `DEF_OR_COMMAND`.
- Arguments of a command as an argument recurse: capped at 64 deep.

## Blocks

A line whose content is commands only (spaces between), none of them in
INLINE nor a declaration, no `\begin` of an INLINE_ENVS environment:
its end after the line ending of its last line (arguments and
environments may run over lines, blank ones too in a block: `\begin{figure}`
with a blank line). Text after the commands, or a command whose options
took the line ending, ends it there (pandoc ends the raw block mid-line:
the recorded deviation). Checked by the spec's cases.

## only_definitions

Commands of `MACRO_DEFS`, read by their shapes, with only whitespace
(blank lines too) around them; the unit test's three cases hold.

## Results

`raw-tex-cases.txt`: the same as pandoc but the recorded deviations
(an environment or `\section` that pandoc splits a paragraph at; a
group, option or argument over a blank line; a raw block that pandoc
ends mid-line), `\section 3pt` (text in pandoc).

Fuzz, `raw-tex-fuzz.py 1 600 inline`: 52 of 600 random command soups
differ, all in pandoc's command-specific readings not modelled here:
declarations that stop early at a command pandoc cannot read after them
(`\tt \citet⏎\{` is `\tt `), `\cites`/`\Textcites` (braced only, not in
ONE_ARG), `\texorpdfstring` (two arguments), `\footnotemark[o]`,
`\expandafter`'s, `\si`/`\unit`, `\rule`, `\IfNoValueT`... and
`raw-tex-fuzz.py 2 500 block`: 87 of 500, the same families. (Before
the derived lists: 296 of 600.) Realistic commands (`\emph{}`,
`\textbf{}`, `\cite[p]{k}`, `\ref`, `\label`, `\footnote`, `\hspace{}`,
`\newcommand`, environments) agree.

Linearity: every byte a scan reads is charged to the budget (the caller's:
a paragraph's, the document's block starts'); spent, nothing is raw TeX.
`pathological`'s TeX cases pass.

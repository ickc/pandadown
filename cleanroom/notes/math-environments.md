# math-environments: notes

Command: the contract's (`pandoc -f native -t html5 --math-method=mathjax`
on `RawBlock (Format "tex") "\\begin{NAME}x\\end{NAME}"`), for every
candidate at once: `math-environments-candidates.py` beside these notes
(126 names; run it with pandoc first on PATH).

Candidates, from my own knowledge of public lists (no page was fetched):
LaTeX's (`displaymath`, `math`, `equation`, `eqnarray`, `array`, and
non-math `tabular`, `picture`, `itemize`...), amsmath's (`align`,
`alignat`, `flalign`, `xalignat`, `xxalignat`, `gather`, `multline`,
`split`, `aligned`, `alignedat`, `gathered`, `cases`, the `matrix`
family, `smallmatrix`, `subarray`, `subequations`, starred forms),
amscd's `CD`, bussproofs' `prooftree`, mathtools' (`dcases`, `rcases`,
`drcases`, `multlined`, `lgathered`, `rgathered`, `spreadlines`,
`crampedsubarray`, `psmallmatrix`..., `matrix*`..., `cases*`), MathJax's
documented environments (the above, plus `numcases`, `subnumcases`,
`darray`, `dmatrix`, `empheq`), breqn's (`dmath`, `dgroup`, `dseries`),
`IEEEeqnarray`, and wrong-case or near names (`ALIGN`, `Equation`, `cd`,
`ali`).

pandoc shows as display math exactly these 28:
`equation equation* eqnarray eqnarray* array align align* alignat
alignat* gather gather* multline multline* split aligned alignedat
gathered cases matrix pmatrix bmatrix Bmatrix vmatrix Vmatrix
smallmatrix subarray CD prooftree`. Every other candidate is dropped.

How the name is read (`RawBlock (Format "tex") "TEXT"`, math or not):

| TEXT | math |
|---|---|
| `\begin{align}` | yes |
| `\begin{align` (no `}`, end of text) | yes |
| `\begin{align*` | yes; `\begin{equation**` no |
| `\begin{align}x\end{gather}` | yes (the end is not read) |
| `\begin{align x}`, `\begin{align\n}`, `\begin{align{}`, `\begin{align\x` | no |
| `\begin{alignx`, `\begin{alignx}`, `\begin{al`, `\begin{ali}` | no |
| `\n\begin{align}x`, ` \begin{align}` | no (must begin the text) |
| `\begin{ align}x`, `\begin {align}x` | no |

So the name is what follows `\begin{` up to the first `}`, or to the
end of the text if there is none; it must be one of the 28.

Checked: those 128 names in four shapes each (`\begin{N}x\end{N}`,
`\begin{N`, `\begin{N}`, ` \begin{N}`) and the odd shapes above, as raw
blocks and raw inlines of format `tex` and `latex`, through pandoc's HTML
writer (`--wrap=preserve`) and pandadown's (`-f json -t html`): the same
HTML. The list is sorted (a unit test) and binary-searched.

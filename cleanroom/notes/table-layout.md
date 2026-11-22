# table-layout: notes

Experiments with the contract's script (`table-layout-tbl.py`, beside
these notes; one body, `ALIGNS RHC ROWS`), through
`pandoc -f native -t html5`. The contract's table re-run: the same.
Further, the rows shown (`|` between rows):

| aligns rhc rows | pandoc |
|---|---|
| `D,D,D 2 'A'` | `th A, th (empty), td (empty)`: the header region is filled with `th` |
| `D,D,D 2 'A:2:1,B,C;D,E'` | `th A rs2, th B, td C` \| `th D, td E` |
| `D,D,D 1 'A,B:2:2;D,E'` | `th A, td B cs2 rs2` \| `th D` (E dropped: no column left) |
| `D,D,D 2 'A:1:3,B'` | `th A cs2, td B` (a header cell ends at column rhc) |
| `D,D,D 1 'A:1:0,B:1:-1,C'`, `0 'A:0:1,B:-2:1;C'` | spans below 1 are 1 |
| `D,D,D 0 'A,B:2:1,C;D:1:3'` | `D` cs1, then an empty cell: no span over a covered column |
| `D,D,D 0 'A:5:1;B'` | `A rs2`: the span ends with the part |
| `D,D,D 0 'A:1:2,B:2:1;C:1:3'` | `C cs2` (the free columns before the covered one) |
| `D,D,D 3 'A;B'`, `5 'A,B,C,D'` | all `th`; cells past the columns dropped |
| `L,C,R 0 'A,B:2:1;C:1:3'` | `C` left (its first column), the fill right |
| `L,C,R 2 'A:2:1;B:1:3,C'` | `th A rs2 left, th (empty) center, td right` \| `th B center, td C right` |
| `D,D,D 2 'A:1:3;B:2:1,C:1:2,D;E,F,G'` | `th A cs2, td` \| `th B rs2, th C, td D` \| `th E, td F` |
| no columns, one cell | an empty `<tr>` |

Model written from these: per column, how many rows a cell still
covers; each row lays its cells left to right into the free columns of
the header region `[0, rhc)`, then of the rest `[rhc, n)`; a cell's span
grows over following free columns of its region only, up to its own
span; its row span is cut at the part's end; free columns left get
empty cells (`th` in the header region); extra cells are dropped.

Then checked by a random comparison (`table-layout-fuzz.py SEED`,
beside these notes): 400 tables per seed of 0-5 columns, random
alignments, heads, 1-2 bodies with head rows and row header columns
(including negative and too large), feet, rows of 0-5 cells with row
and column spans in {-2..5}, written to pandoc JSON and through both
HTML writers (pandoc `--wrap=preserve`): seeds 1-11, 4,400 tables, no
difference. Time: rows × columns, plus each row's cells once.

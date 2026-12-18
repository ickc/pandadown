## Grid tables (extension)

With `grid_tables` (on in pfm), a table drawn with `+`, `-` and `|` is
a `Table`: each cell is traced from its corners along its borders, so a
cell may span rows and columns, and holds blocks (lists, paragraphs, code)
read as a document of their own, with the document's references and
notes. A line of `=` ends the header, and the table's last separator, if
it is of `=` and another is before it, begins the footer. Colons on the
first line, or on the header's separator, set the columns' alignments.
pfm reads them as pandoc does, with the `gridtables` package's
algorithm. Without table_width_attributes, a column's width is its
characters and one over 72 (pandoc's `--columns`) or the table's width less
two, if that is more; pfm has table_width_attributes on (see
`table_width_attributes.md`), and these examples are read as
`pfm-table_width_attributes`. They exercise the rules of pandoc's MANUAL ("Grid tables") on tables written here;
the expected outputs are `pandoc -f markdown-latex_macros`'s.

<!-- format: pfm-table_width_attributes -->

```````````````````````````````` example checked
: Tools in the shed.

+---------------+---------------+--------------------+
| Tool          | Weight        | Uses               |
+===============+===============+====================+
| Hammer        | 0.8 kg        | - driving nails    |
|               |               | - pulling nails    |
+---------------+---------------+--------------------+
| Trowel        | 0.3 kg        | - planting bulbs   |
|               |               | - mixing mortar    |
+---------------+---------------+--------------------+
.
<table style="width:73%;">
<caption>Tools in the shed.</caption>
<colgroup>
<col style="width: 22%" />
<col style="width: 22%" />
<col style="width: 29%" />
</colgroup>
<thead>
<tr>
<th><p>Tool</p></th>
<th><p>Weight</p></th>
<th><p>Uses</p></th>
</tr>
</thead>
<tbody>
<tr>
<td><p>Hammer</p></td>
<td><p>0.8 kg</p></td>
<td><ul>
<li>driving nails</li>
<li>pulling nails</li>
</ul></td>
</tr>
<tr>
<td><p>Trowel</p></td>
<td><p>0.3 kg</p></td>
<td><ul>
<li>planting bulbs</li>
<li>mixing mortar</li>
</ul></td>
</tr>
</tbody>
</table>
````````````````````````````````

Cells may span rows and columns:

```````````````````````````````` example checked
+---------------------+----------+
| Reading             | Harbour  |
+=============+=======+==========+
|             | low   | 0.4 m    |
| Tide height +-------+----------+
| 2020-2024   | mean  | 2.5 m    |
|             +-------+----------+
|             | high  | 4.9 m    |
+-------------+-------+----------+
.
<table style="width:45%;">
<colgroup>
<col style="width: 19%" />
<col style="width: 11%" />
<col style="width: 15%" />
</colgroup>
<thead>
<tr>
<th colspan="2">Reading</th>
<th>Harbour</th>
</tr>
</thead>
<tbody>
<tr>
<td rowspan="3">Tide height
2020-2024</td>
<td>low</td>
<td>0.4 m</td>
</tr>
<tr>
<td>mean</td>
<td>2.5 m</td>
</tr>
<tr>
<td>high</td>
<td>4.9 m</td>
</tr>
</tbody>
</table>
````````````````````````````````

Alignments, a table without a header, and a footer:

```````````````````````````````` example checked
+---------------+---------------+--------------------+
| Right         | Left          | Centered           |
+==============:+:==============+:==================:+
| Hammer        | 0.8 kg        | driving nails      |
+---------------+---------------+--------------------+

+--------------:+:--------------+:------------------:+
| Right         | Left          | Centered           |
+---------------+---------------+--------------------+

+---------------+---------------+--------------------+
| Tool          | Weight        | Uses               |
+===============+===============+====================+
| Hammer        | 0.8 kg        | - driving nails    |
|               |               | - pulling nails    |
+===============+===============+====================+
| Footer        |               |                    |
+===============+===============+====================+
.
<table style="width:73%;">
<colgroup>
<col style="width: 22%" />
<col style="width: 22%" />
<col style="width: 29%" />
</colgroup>
<thead>
<tr>
<th style="text-align: right;">Right</th>
<th style="text-align: left;">Left</th>
<th style="text-align: center;">Centered</th>
</tr>
</thead>
<tbody>
<tr>
<td style="text-align: right;">Hammer</td>
<td style="text-align: left;">0.8 kg</td>
<td style="text-align: center;">driving nails</td>
</tr>
</tbody>
</table>
<table style="width:73%;">
<colgroup>
<col style="width: 22%" />
<col style="width: 22%" />
<col style="width: 29%" />
</colgroup>
<tbody>
<tr>
<td style="text-align: right;">Right</td>
<td style="text-align: left;">Left</td>
<td style="text-align: center;">Centered</td>
</tr>
</tbody>
</table>
<table style="width:73%;">
<colgroup>
<col style="width: 22%" />
<col style="width: 22%" />
<col style="width: 29%" />
</colgroup>
<thead>
<tr>
<th><p>Tool</p></th>
<th><p>Weight</p></th>
<th><p>Uses</p></th>
</tr>
</thead>
<tbody>
<tr>
<td><p>Hammer</p></td>
<td><p>0.8 kg</p></td>
<td><ul>
<li>driving nails</li>
<li>pulling nails</li>
</ul></td>
</tr>
</tbody><tfoot>
<tr>
<td><p>Footer</p></td>
<td></td>
<td></td>
</tr>
</tfoot>

</table>
````````````````````````````````

A cell's text may use the document's references and notes:

```````````````````````````````` example checked
+-----+---------+
| [x] | y[^1]   |
+-----+---------+

[x]: /u
[^1]: A note.
.
<table style="width:22%;">
<colgroup>
<col style="width: 8%" />
<col style="width: 13%" />
</colgroup>
<tbody>
<tr>
<td><a href="/u">x</a></td>
<td>y<a href="#fn1" class="footnote-ref" id="fnref1" role="doc-noteref"><sup>1</sup></a></td>
</tr>
</tbody>
</table>
<section id="footnotes" class="footnotes footnotes-end-of-document" role="doc-endnotes">
<hr />
<ol>
<li id="fn1"><p>A note.<a href="#fnref1" class="footnote-back" role="doc-backlink">↩︎</a></p></li>
</ol>
</section>
````````````````````````````````

A heading in a cell gets its identifier where the table is, in document
order, unique with the document's (and a reference to it, with
implicit_header_references, reaches it from anywhere):

```````````````````````````````` example checked
# H

+-----+-----+
| a   | b   |
+=====+=====+
| # H | # A |
+-----+-----+

# H

See [A].
.
<h1 id="h">H</h1>
<table style="width:16%;">
<colgroup>
<col style="width: 8%" />
<col style="width: 8%" />
</colgroup>
<thead>
<tr>
<th><p>a</p></th>
<th><p>b</p></th>
</tr>
</thead>
<tbody>
<tr>
<td><h1 id="h-1">H</h1></td>
<td><h1 id="a">A</h1></td>
</tr>
</tbody>
</table>
<h1 id="h-2">H</h1>
<p>See <a href="#a">A</a>.</p>
````````````````````````````````

A `+` in a border marks a column's edge even inside a cell that spans
it: a column that no cell's side shows, and alignments under a cell that
spans columns, are read so (the pfm writer draws them so):

```````````````````````````````` example checked
+-----+---+---+
| 1 and 2 | 3 |
+-----+---+---+
| 4, 5, and 6 |
+-----+---+---+

+-------+-------+-----------+
| a             | b         |
+:======+======:+:=========:+
| 1     | 2     | 3         |
+-------+-------+-----------+
.
<table style="width:19%;">
<colgroup>
<col style="width: 8%" />
<col style="width: 5%" />
<col style="width: 5%" />
</colgroup>
<tbody>
<tr>
<td colspan="2">1 and 2</td>
<td>3</td>
</tr>
<tr>
<td colspan="3">4, 5, and 6</td>
</tr>
</tbody>
</table>
<table style="width:38%;">
<colgroup>
<col style="width: 11%" />
<col style="width: 11%" />
<col style="width: 16%" />
</colgroup>
<thead>
<tr>
<th colspan="2" style="text-align: left;">a</th>
<th style="text-align: center;">b</th>
</tr>
</thead>
<tbody>
<tr>
<td style="text-align: left;">1</td>
<td style="text-align: right;">2</td>
<td style="text-align: center;">3</td>
</tr>
</tbody>
</table>
````````````````````````````````

A part of a separator line that spans columns gives its alignment to every
column it spans (pandoc 3.13; before, to the first, and the parts after it
went to the columns after that one):

```````````````````````````````` example checked
+----+----+----+----+
| a  | b       | c  |
+:===+:=======:+===:+
| 1  | 2       | 3  |
+----+----+----+----+
| 4  | 5  | 6  | 7  |
+----+----+----+----+
.
<table style="width:27%;">
<colgroup>
<col style="width: 6%" />
<col style="width: 6%" />
<col style="width: 6%" />
<col style="width: 6%" />
</colgroup>
<thead>
<tr>
<th style="text-align: left;">a</th>
<th colspan="2" style="text-align: center;">b</th>
<th style="text-align: right;">c</th>
</tr>
</thead>
<tbody>
<tr>
<td style="text-align: left;">1</td>
<td colspan="2" style="text-align: center;">2</td>
<td style="text-align: right;">3</td>
</tr>
<tr>
<td style="text-align: left;">4</td>
<td style="text-align: center;">5</td>
<td style="text-align: center;">6</td>
<td style="text-align: right;">7</td>
</tr>
</tbody>
</table>
````````````````````````````````

A character of no width (a combining mark, a vowel sign) goes with the
character before it, so the cell `नमस्ते` is four columns wide and the
`|` after it is a border. gridtables (pandoc's) puts it with the
character after, so a mark against a border hides the border: pandoc reads
the header as one cell over both columns, `नमस्ते| b`. A deviation.

```````````````````````````````` example deviation native 33
+-----+---+
| नमस्ते| b |
+=====+===+
| x   | y |
+-----+---+
.
<table style="width:13%;">
<colgroup>
<col style="width: 8%" />
<col style="width: 5%" />
</colgroup>
<thead>
<tr>
<th>नमस्ते</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>x</td>
<td>y</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidth 8.333333333333333e-2 )
    , ( AlignDefault , ColWidth 5.555555555555555e-2 )
    ]
    (TableHead
       ( "" , [] , [] )
       [ Row
           ( "" , [] , [] )
           [ Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "\2344\2350\2360\2381\2340\2375" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "b" ] ]
           ]
       ])
    [ TableBody
        ( "" , [] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "x" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "y" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

Where borders drawn inside a cell that spans rows and columns trace a
cell of their own (here, one of no height under the header's line, where
the first cell is), that cell is none: a cell is read by its top left
corner, in order, and one where an earlier cell already is is dropped, so
a row has no more cells than the table has columns, as pandoc reads it:

```````````````````````````````` example checked format=pfm-table_width_attributes-smart
+-------------+-------+----------+
+=============+=======+==========+
| Tide height +-------+----------+
| 2020-2024   | mean  | 2.5 m    |
+---------------------+----------+
.
<table style="width:45%;">
<colgroup>
<col style="width: 19%" />
<col style="width: 11%" />
<col style="width: 15%" />
</colgroup>
<tbody>
<tr>
<td colspan="2" rowspan="2">Tide height +-------
2020-2024 | mean</td>
<td></td>
</tr>
<tr>
<td>2.5 m</td>
</tr>
</tbody>
</table>
````````````````````````````````

A cell traced past a line of `=` (whose `+` signs do not line up with
the borders above, so that no border ends the cell there) ends at that
line all the same: the header's cell is one row high, and the body's
row, which no cell covers, is of empty cells, as pandoc reads it (with
grid_tables_x too, at each line of `=`):

```````````````````````````````` example checked format=pfm-table_width_attributes-smart
+---------+------+
| a
+=======+=======+
+---------+------+
.
<table style="width:23%;">
<colgroup>
<col style="width: 13%" />
<col style="width: 9%" />
</colgroup>
<thead>
<tr>
<th colspan="2">a
-------+-------+</th>
</tr>
</thead>
<tbody>
<tr>
<td></td>
<td></td>
</tr>
</tbody>
</table>
````````````````````````````````

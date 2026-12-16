## Table width attributes (pfm's own extension)

With `table_width_attributes` (on in pfm; pandoc has no such extension),
a table's column widths and its row header columns come from attributes on
its caption (table_attributes), not from how the table is drawn. pandoc's
markdown gives a pipe table widths when a row is wider than 72 columns, and
a grid table always, from the lengths of its dashes over `--columns`: so
editing a cell, or drawing the table again, changes the AST. With this
extension, a table's text can be laid out anew and reads back the same.
Without it, pfm reads widths as pandoc does (`pipe_tables.md`,
`grid_tables.md`).

pandoc reads these attributes as attributes, and its widths from the
drawing; so pfm's writer, whose output pandoc must read back the same, is
checked for that apart from the widths, the row header columns and these
two attributes. These are deviations: each example's last section is the
AST pfm gives, as pandoc's native, and its HTML pandoc's for that AST.

### No widths from the drawing

A pipe table with a row wider than 72 columns has no widths: how wide a
table is drawn says nothing about its columns.

```````````````````````````````` example deviation native table_width_attributes
| a | b |
|---|-----|
| a row that is wide enough to pass the seventy-two columns | of pandoc's reader |
.
<table>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>a row that is wide enough to pass the seventy-two columns</td>
<td>of pandoc’s reader</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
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
               [ Plain [ Str "a" ] ]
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
                [ Plain
                    [ Str "a"
                    , Space
                    , Str "row"
                    , Space
                    , Str "that"
                    , Space
                    , Str "is"
                    , Space
                    , Str "wide"
                    , Space
                    , Str "enough"
                    , Space
                    , Str "to"
                    , Space
                    , Str "pass"
                    , Space
                    , Str "the"
                    , Space
                    , Str "seventy-two"
                    , Space
                    , Str "columns"
                    ]
                ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain
                    [ Str "of"
                    , Space
                    , Str "pandoc\8217s"
                    , Space
                    , Str "reader"
                    ]
                ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

Nor does a grid table, however its columns are drawn.

```````````````````````````````` example deviation native table_width_attributes
+---+-----------+
| a | b         |
+===+===========+
| x | - a list  |
+---+-----------+
.
<table>
<thead>
<tr>
<th><p>a</p></th>
<th><p>b</p></th>
</tr>
</thead>
<tbody>
<tr>
<td><p>x</p></td>
<td><ul>
<li>a list</li>
</ul></td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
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
               [ Para [ Str "a" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Para [ Str "b" ] ]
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
                [ Para [ Str "x" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ BulletList
                    [ [ Plain [ Str "a" , Space , Str "list" ] ] ]
                ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

### The `widths` attribute

A table's widths are its caption's `widths` attribute, one for each
column: a fraction, a decimal or a percentage, or `*` for a column without
a width. The attribute is taken off the table's attributes.

```````````````````````````````` example deviation native table_width_attributes
| a | b | c |
|---|---|---|
| x | y | z |

: {widths="1/3 * 25%"}
.
<table style="width:58%;">
<colgroup>
<col style="width: 33%" />
<col />
<col style="width: 25%" />
</colgroup>
<thead>
<tr>
<th>a</th>
<th>b</th>
<th>c</th>
</tr>
</thead>
<tbody>
<tr>
<td>x</td>
<td>y</td>
<td>z</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidth 0.3333333333333333 )
    , ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidth 0.25 )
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
               [ Plain [ Str "a" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "b" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "c" ] ]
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
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "z" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

Each is read as one division, so `1/3` is the float `1.0 / 3.0`, and a
decimal is as written.

```````````````````````````````` example deviation native table_width_attributes
+---+---+
| a | b |
+===+===+
| x | y |
+---+---+

: Fruits {#fruits .wide widths="0.3 0.7"}
.
<table id="fruits" class="wide">
<caption>Fruits</caption>
<colgroup>
<col style="width: 30%" />
<col style="width: 70%" />
</colgroup>
<thead>
<tr>
<th>a</th>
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
    ( "fruits" , [ "wide" ] , [] )
    (Caption Nothing [ Plain [ Str "Fruits" ] ])
    [ ( AlignDefault , ColWidth 0.3 )
    , ( AlignDefault , ColWidth 0.7 )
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
               [ Plain [ Str "a" ] ]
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

A `widths` attribute that doesn't give a width for each column, or gives
something else, is an attribute like any other, and the table has no
widths.

```````````````````````````````` example deviation native table_width_attributes
| a | b |
|---|---|
| x | y |

: {widths="1/2" note="kept"}
.
<table data-widths="1/2" data-note="kept">
<thead>
<tr>
<th>a</th>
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
    ( "" , [] , [ ( "widths" , "1/2" ) , ( "note" , "kept" ) ] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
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
               [ Plain [ Str "a" ] ]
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

```````````````````````````````` example deviation native table_width_attributes
| a | b |
|---|---|
| x | y |

: {widths="1/2 wide"}
.
<table data-widths="1/2 wide">
<thead>
<tr>
<th>a</th>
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
    ( "" , [] , [ ( "widths" , "1/2 wide" ) ] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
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
               [ Plain [ Str "a" ] ]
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

### Row header columns

`row-heads` is how many columns, from the first, hold each body row's
header cells (`RowHeadColumns`; in HTML, `<th>`): one number for every
body, or one for each.

```````````````````````````````` example deviation native table_width_attributes
+---------+------+-------+
| Planet  | Mass | Moons |
+=========+======+=======+
| Mercury | 0.33 | 0     |
+---------+------+-------+
| Earth   | 5.97 | 1     |
+---------+------+-------+

: Planets {row-heads=1}
.
<table>
<caption>Planets</caption>
<thead>
<tr>
<th>Planet</th>
<th>Mass</th>
<th>Moons</th>
</tr>
</thead>
<tbody>
<tr>
<th>Mercury</th>
<td>0.33</td>
<td>0</td>
</tr>
<tr>
<th>Earth</th>
<td>5.97</td>
<td>1</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [ Plain [ Str "Planets" ] ])
    [ ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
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
               [ Plain [ Str "Planet" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "Mass" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "Moons" ] ]
           ]
       ])
    [ TableBody
        ( "" , [] , [] )
        (RowHeadColumns 1)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Mercury" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "0.33" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "0" ] ]
            ]
        , Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Earth" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "5.97" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "1" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````


### Bodies' head rows

`body-heads` is how many of each body's first rows are its head rows
(`TableBody`'s intermediate head; in HTML, rows of `<th>` in the
`<tbody>`): one number for every body, or one for each. Bodies are
grid_tables_x's (`grid_tables_x.md`).

```````````````````````````````` example deviation native table_width_attributes
+---------+------+
| Planet  | Mass |
+=========+======+
| Inner   |      |
+---------+------+
| Mercury | 0.33 |
+=========+======+
| Outer   |      |
+---------+------+
| Jupiter | 1898 |
+---------+------+

: Planets {body-heads=1}
.
<table>
<caption>Planets</caption>
<thead>
<tr>
<th>Planet</th>
<th>Mass</th>
</tr>
</thead>
<tbody>
<tr>
<th>Inner</th>
<th></th>
</tr>

<tr>
<td>Mercury</td>
<td>0.33</td>
</tr>
</tbody>
<tbody>
<tr>
<th>Outer</th>
<th></th>
</tr>

<tr>
<td>Jupiter</td>
<td>1898</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [ Plain [ Str "Planets" ] ])
    [ ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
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
               [ Plain [ Str "Planet" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "Mass" ] ]
           ]
       ])
    [ TableBody
        ( "" , [] , [] )
        (RowHeadColumns 0)
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Inner" ] ]
            , Cell
                ( "" , [] , [] ) AlignDefault (RowSpan 1) (ColSpan 1) []
            ]
        ]
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Mercury" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "0.33" ] ]
            ]
        ]
    , TableBody
        ( "" , [] , [] )
        (RowHeadColumns 0)
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Outer" ] ]
            , Cell
                ( "" , [] , [] ) AlignDefault (RowSpan 1) (ColSpan 1) []
            ]
        ]
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Jupiter" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "1898" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

A value a body has too few rows for, or not a number for each body, is
an attribute:

```````````````````````````````` example deviation native table_width_attributes
| a |
|---|
| 1 |

: Caption {body-heads=2}
.
<table data-body-heads="2">
<caption>Caption</caption>
<thead>
<tr>
<th>a</th>
</tr>
</thead>
<tbody>
<tr>
<td>1</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [ ( "body-heads" , "2" ) ] )
    (Caption Nothing [ Plain [ Str "Caption" ] ])
    [ ( AlignDefault , ColWidthDefault ) ]
    (TableHead
       ( "" , [] , [] )
       [ Row
           ( "" , [] , [] )
           [ Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "a" ] ]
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
                [ Plain [ Str "1" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

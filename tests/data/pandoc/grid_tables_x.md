## Grid tables, extended (pfm's own extension)

With `grid_tables_x` (on in pfm; pandoc has no such extension), a grid
table (`grid_tables.md`) holds the rest of pandoc's table AST: several
bodies, and the attributes of the head, the bodies, the foot, the rows
and the cells, and a cell's own alignment. All of it is new syntax that
pandoc reads otherwise, so these examples are deviations: each one's
last section is the AST pfm gives, as pandoc's native, and its HTML
pandoc's for that AST. With the extension off, pfm reads grid tables as
pandoc does (`grid_tables.md` is read with it on: none of pandoc's own
examples changes).

Attributes are pandoc's `{...}`, written after the thing they are for,
as a heading's are:

- after the top border: the head's (the first body's, if there is no
  header);
- after a line of `=`: the part's that begins below it, a body or the
  foot;
- after a row's last `|`, on the row's first line: the row's;
- alone on a cell's first line: the cell's.

Between the border and the attributes there is a space or more, and
nothing after them. Anywhere else (after a line of `-`, the bottom
border, or a row's later line) they are not attributes, and the table is
read as pandoc reads it. The bodies' head rows are the caption's
`body-heads` (`table_width_attributes.md`).

### Bodies

A line of `=` ends the header, and the last one before the bottom border
(if that is of `=` too) begins the footer, as in pandoc's grid tables.
Every other line of `=` begins a body.

```````````````````````````````` example deviation native grid_tables_x
+-------+-------+
| Name  | Moons |
+=======+=======+
| Mars  | 2     |
+-------+-------+
| Earth | 1     |
+=======+=======+
| Io    | 0     |
+-------+-------+
.
<table>
<thead>
<tr>
<th>Name</th>
<th>Moons</th>
</tr>
</thead>
<tbody>
<tr>
<td>Mars</td>
<td>2</td>
</tr>
<tr>
<td>Earth</td>
<td>1</td>
</tr>
</tbody>
<tbody>
<tr>
<td>Io</td>
<td>0</td>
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
               [ Plain [ Str "Name" ] ]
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
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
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
                [ Plain [ Str "1" ] ]
            ]
        ]
    , TableBody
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
                [ Plain [ Str "Io" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "0" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

With a footer:

```````````````````````````````` example deviation native grid_tables_x
+-------+-------+
| Name  | Moons |
+=======+=======+
| Mars  | 2     |
+=======+=======+
| Io    | 0     |
+=======+=======+
| Total | 2     |
+=======+=======+
.
<table>
<thead>
<tr>
<th>Name</th>
<th>Moons</th>
</tr>
</thead>
<tbody>
<tr>
<td>Mars</td>
<td>2</td>
</tr>
</tbody>
<tbody>
<tr>
<td>Io</td>
<td>0</td>
</tr>
</tbody><tfoot>
<tr>
<td>Total</td>
<td>2</td>
</tr>
</tfoot>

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
               [ Plain [ Str "Name" ] ]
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
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
            ]
        ]
    , TableBody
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
                [ Plain [ Str "Io" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "0" ] ]
            ]
        ]
    ]
    (TableFoot
       ( "" , [] , [] )
       [ Row
           ( "" , [] , [] )
           [ Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "Total" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "2" ] ]
           ]
       ])
]
````````````````````````````````

A table without a header that has bodies or a footer begins with a row
of empty cells, so that its first line of `=` is the header's: a header
of one row of empty cells is none.

```````````````````````````````` example deviation native grid_tables_x
+---+---+
|   |   |
+===+===+
| a | b |
+===+===+
| c | d |
+---+---+
.
<table>
<tbody>
<tr>
<td>a</td>
<td>b</td>
</tr>
</tbody>
<tbody>
<tr>
<td>c</td>
<td>d</td>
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
    (TableHead ( "" , [] , [] ) [])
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
                [ Plain [ Str "a" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "b" ] ]
            ]
        ]
    , TableBody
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
                [ Plain [ Str "c" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "d" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

A cell traced past a line of `=` that begins a body (its `+` signs not
in line with the borders above) ends at it, as at the header's
(`grid_tables.md`): what it would cover below is empty cells.

```````````````````````````````` example deviation native grid_tables_x
+---------+------+
| a       | b    |
+=========+======+
| c
+=======+=======+
+---------+------+
| d       | e    |
+---------+------+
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
<td colspan="2">c
—––+—––+</td>
</tr>
</tbody>
<tbody>
<tr>
<td></td>
<td></td>
</tr>
<tr>
<td>d</td>
<td>e</td>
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
                (ColSpan 2)
                [ Plain
                    [ Str "c"
                    , SoftBreak
                    , Str "\8212\8211\8211+\8212\8211\8211+"
                    ]
                ]
            ]
        ]
    , TableBody
        ( "" , [] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] ) AlignDefault (RowSpan 1) (ColSpan 1) []
            , Cell
                ( "" , [] , [] ) AlignDefault (RowSpan 1) (ColSpan 1) []
            ]
        , Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "d" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "e" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

### The parts' attributes

After the top border, the head's; after a line of `=`, the part's that
begins below it.

```````````````````````````````` example deviation native grid_tables_x
+-------+-------+ {.head}
| Name  | Moons |
+=======+=======+ {#inner .rocky}
| Mars  | 2     |
+=======+=======+ {.moons data-n=1}
| Io    | 0     |
+=======+=======+ {.foot}
| Total | 2     |
+=======+=======+
.
<table>
<thead class="head">
<tr>
<th>Name</th>
<th>Moons</th>
</tr>
</thead>
<tbody id="inner" class="rocky">
<tr>
<td>Mars</td>
<td>2</td>
</tr>
</tbody>
<tbody class="moons" data-n="1">
<tr>
<td>Io</td>
<td>0</td>
</tr>
</tbody><tfoot class="foot">
<tr>
<td>Total</td>
<td>2</td>
</tr>
</tfoot>

</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
    ]
    (TableHead
       ( "" , [ "head" ] , [] )
       [ Row
           ( "" , [] , [] )
           [ Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "Name" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "Moons" ] ]
           ]
       ])
    [ TableBody
        ( "inner" , [ "rocky" ] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
            ]
        ]
    , TableBody
        ( "" , [ "moons" ] , [ ( "data-n" , "1" ) ] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Io" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "0" ] ]
            ]
        ]
    ]
    (TableFoot
       ( "" , [ "foot" ] , [] )
       [ Row
           ( "" , [] , [] )
           [ Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "Total" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "2" ] ]
           ]
       ])
]
````````````````````````````````

Without a header, the top border's attributes are the first body's:

```````````````````````````````` example deviation native grid_tables_x
+------+---+ {.only}
| Mars | 2 |
+------+---+
.
<table>
<tbody class="only">
<tr>
<td>Mars</td>
<td>2</td>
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
    (TableHead ( "" , [] , [] ) [])
    [ TableBody
        ( "" , [ "only" ] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

The head's attributes with no header row: a row of empty cells.

```````````````````````````````` example deviation native grid_tables_x
+------+---+ {.head}
|      |   |
+======+===+
| Mars | 2 |
+------+---+
.
<table>
<tbody>
<tr>
<td>Mars</td>
<td>2</td>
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
    (TableHead ( "" , [ "head" ] , [] ) [])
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
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

### A row's attributes

After the row's last `|`, on its first line:

```````````````````````````````` example deviation native grid_tables_x
+-------+-------+
| Name  | Moons | {.head-row}
+=======+=======+
| Mars  | 2     | {#mars .odd}
|       |       |
+-------+-------+
| Earth | 1     |
+-------+-------+
.
<table>
<thead>
<tr class="head-row">
<th>Name</th>
<th>Moons</th>
</tr>
</thead>
<tbody>
<tr id="mars" class="odd">
<td>Mars</td>
<td>2</td>
</tr>
<tr>
<td>Earth</td>
<td>1</td>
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
           ( "" , [ "head-row" ] , [] )
           [ Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "Name" ] ]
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
        (RowHeadColumns 0)
        []
        [ Row
            ( "mars" , [ "odd" ] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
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
                [ Plain [ Str "1" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

On a row's later line they are not attributes, and the table is read as
pandoc reads it (here, no table):

```````````````````````````````` example deviation native grid_tables_x
+-------+-------+
| Mars  | 2     |
|       |       | {.odd}
+-------+-------+
.
<table>
<tbody>
<tr>
<td>Mars</td>
<td>2</td>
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
    (TableHead ( "" , [] , [] ) [])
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
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

Nor after a line of `-` or the bottom border:

```````````````````````````````` example deviation native grid_tables_x
+-------+-------+
| Mars  | 2     |
+-------+-------+ {.x}
| Earth | 1     |
+-------+-------+
.
<table>
<tbody>
<tr>
<td>Mars</td>
<td>2</td>
</tr>
<tr>
<td>Earth</td>
<td>1</td>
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
    (TableHead ( "" , [] , [] ) [])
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
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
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
                [ Plain [ Str "1" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

```````````````````````````````` example deviation native grid_tables_x
+-------+-------+
| Mars  | 2     |
+-------+-------+ {.x}
.
<table>
<tbody>
<tr>
<td>Mars</td>
<td>2</td>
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
    (TableHead ( "" , [] , [] ) [])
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
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

A space or more comes before them; with none, the line is no border, and
pfm reads it as commonmark_x does (attributes on the `+` before them):

```````````````````````````````` example oracle=commonmark_x
+---+---+{.x}
| a | b |
+---+---+
.
<p>+—+—<span class="x" data-wrapper="1">+</span>
| a | b |
+—+—+</p>
````````````````````````````````

### A cell's attributes

A cell's first line, if it is only `{...}`, is the cell's attributes;
its blocks are what follows.

```````````````````````````````` example deviation native grid_tables_x
+-------------+-----------------+
| {#m .name}  | {data-unit=km}  |
| Mars        | 3389            |
+-------------+-----------------+
| Earth       | {.big}          |
|             |                 |
|             | - 6371          |
|             | - a list        |
+-------------+-----------------+
.
<table>
<tbody>
<tr>
<td id="m" class="name"><p>Mars</p></td>
<td data-unit="km"><p>3389</p></td>
</tr>
<tr>
<td><p>Earth</p></td>
<td class="big"><ul>
<li>6371</li>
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
    (TableHead ( "" , [] , [] ) [])
    [ TableBody
        ( "" , [] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "m" , [ "name" ] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Para [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [ ( "data-unit" , "km" ) ] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Para [ Str "3389" ] ]
            ]
        , Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Para [ Str "Earth" ] ]
            , Cell
                ( "" , [ "big" ] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ BulletList
                    [ [ Plain [ Str "6371" ] ]
                    , [ Plain [ Str "a" , Space , Str "list" ] ]
                    ]
                ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

`align=left`, `center` or `right` is the cell's own alignment, apart from
its column's: here a header cell over two columns, centered over columns
aligned left and right.

```````````````````````````````` example deviation native grid_tables_x
+--------+-----------------+
| Planet | {align=center}  |
|        | Moons           |
+:=======+:=======+=======:+
| Mars   | Phobos | 22 km  |
+--------+--------+--------+
.
<table>
<thead>
<tr>
<th style="text-align: left;">Planet</th>
<th colspan="2" style="text-align: center;">Moons</th>
</tr>
</thead>
<tbody>
<tr>
<td style="text-align: left;">Mars</td>
<td style="text-align: left;">Phobos</td>
<td style="text-align: right;">22 km</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [])
    [ ( AlignLeft , ColWidthDefault )
    , ( AlignLeft , ColWidthDefault )
    , ( AlignRight , ColWidthDefault )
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
               AlignCenter
               (RowSpan 1)
               (ColSpan 2)
               [ Plain [ Str "Moons" ] ]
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
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Phobos" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "22" , Space , Str "km" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

Another value of `align` is an attribute:

```````````````````````````````` example deviation native grid_tables_x
+------------------+
| {align=middle}   |
| x                |
+------------------+
.
<table>
<tbody>
<tr>
<td data-align="middle">x</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidthDefault ) ]
    (TableHead ( "" , [] , [] ) [])
    [ TableBody
        ( "" , [] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [ ( "align" , "middle" ) ] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "x" ] ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

Text after the attributes on the line, `{}`, or a line indented four
spaces or more is the cell's text, as in pandoc; that text is read as pfm
reads text, so attributes at its start attach to nothing (as in
commonmark_x) and `{}` is text:

```````````````````````````````` example deviation native grid_tables_x
+-------------+-----+---------------+
| {.x} text   | {}  |     {.code}   |
+-------------+-----+---------------+
.
<table>
<tbody>
<tr>
<td><p> text</p></td>
<td><p>{}</p></td>
<td><pre><code>{.code}</code></pre></td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
    ]
    (TableHead ( "" , [] , [] ) [])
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
                [ Para [ Space , Str "text" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Para [ Str "{}" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ CodeBlock ( "" , [] , [] ) "{.code}" ]
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

A second line of attributes is the cell's text, a block attribute line
(as in commonmark_x) with no block after it:

```````````````````````````````` example deviation native grid_tables_x
+--------+
| {.a}   |
| {.b}   |
+--------+
.
<table>
<tbody>
<tr>
<td class="a"></td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption Nothing [])
    [ ( AlignDefault , ColWidthDefault ) ]
    (TableHead ( "" , [] , [] ) [])
    [ TableBody
        ( "" , [] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [ "a" ] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                []
            ]
        ]
    ]
    (TableFoot ( "" , [] , [] ) [])
]
````````````````````````````````

### All of it

```````````````````````````````` example deviation native grid_tables_x
+--------+--------+---------+ {.head-class}
| Planet | {align=center}   |
|        | Moons            |
+========+========+=========+ {.inner}
| Mars   | 2      | rocky   | {.row-class}
+--------+--------+---------+
| Earth  | 1      | rocky   |
+========+========+=========+ {.outer}
| Saturn | 146    | gas     |
+========+========+=========+ {.foot-class}
| Total  | 149    |         |
+========+========+=========+

: Planets and moons {#tbl-planets short-caption="Planets"}
.
<table id="tbl-planets">
<caption>Planets and moons</caption>
<thead class="head-class">
<tr>
<th>Planet</th>
<th colspan="2" style="text-align: center;">Moons</th>
</tr>
</thead>
<tbody class="inner">
<tr class="row-class">
<td>Mars</td>
<td>2</td>
<td>rocky</td>
</tr>
<tr>
<td>Earth</td>
<td>1</td>
<td>rocky</td>
</tr>
</tbody>
<tbody class="outer">
<tr>
<td>Saturn</td>
<td>146</td>
<td>gas</td>
</tr>
</tbody><tfoot class="foot-class">
<tr>
<td>Total</td>
<td>149</td>
<td></td>
</tr>
</tfoot>

</table>
.
[ Table
    ( "tbl-planets" , [] , [] )
    (Caption
       (Just [ Str "Planets" ])
       [ Plain
           [ Str "Planets" , Space , Str "and" , Space , Str "moons" ]
       ])
    [ ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
    , ( AlignDefault , ColWidthDefault )
    ]
    (TableHead
       ( "" , [ "head-class" ] , [] )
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
               AlignCenter
               (RowSpan 1)
               (ColSpan 2)
               [ Plain [ Str "Moons" ] ]
           ]
       ])
    [ TableBody
        ( "" , [ "inner" ] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [ "row-class" ] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Mars" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "2" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "rocky" ] ]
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
                [ Plain [ Str "1" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "rocky" ] ]
            ]
        ]
    , TableBody
        ( "" , [ "outer" ] , [] )
        (RowHeadColumns 0)
        []
        [ Row
            ( "" , [] , [] )
            [ Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "Saturn" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "146" ] ]
            , Cell
                ( "" , [] , [] )
                AlignDefault
                (RowSpan 1)
                (ColSpan 1)
                [ Plain [ Str "gas" ] ]
            ]
        ]
    ]
    (TableFoot
       ( "" , [ "foot-class" ] , [] )
       [ Row
           ( "" , [] , [] )
           [ Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "Total" ] ]
           , Cell
               ( "" , [] , [] )
               AlignDefault
               (RowSpan 1)
               (ColSpan 1)
               [ Plain [ Str "149" ] ]
           , Cell
               ( "" , [] , [] ) AlignDefault (RowSpan 1) (ColSpan 1) []
           ]
       ])
]
````````````````````````````````

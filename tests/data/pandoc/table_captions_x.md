## Table captions, extended (pfm's own extension)

With `table_captions_x` (on in pfm; pandoc has no such extension), a
table's caption (`table_captions.md`) holds what pandoc's `Caption` does:
a short caption, and blocks. These are deviations: each example's last
section is the AST pfm gives, as pandoc's native, and its HTML pandoc's
for that AST.

### The short caption

`short-caption` among the caption's attributes (table_attributes) is the
short caption, read as inlines (pandoc's LaTeX writer gives it to
`\caption[...]`).

```````````````````````````````` example deviation native table_captions_x
| a | b |
|---|---|
| 1 | 2 |

: The planets of the solar system, by size {short-caption="Planets"}
.
<table>
<caption>The planets of the solar system, by size</caption>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>1</td>
<td>2</td>
</tr>
</tbody>
</table>
.
[ Table
    ( "" , [] , [] )
    (Caption
       (Just [ Str "Planets" ])
       [ Plain
           [ Str "The"
           , Space
           , Str "planets"
           , Space
           , Str "of"
           , Space
           , Str "the"
           , Space
           , Str "solar"
           , Space
           , Str "system,"
           , Space
           , Str "by"
           , Space
           , Str "size"
           ]
       ])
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
                [ Plain [ Str "1" ] ]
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

```````````````````````````````` example deviation native table_captions_x
| a |
|---|
| 1 |

: Long {#t short-caption="*The* planets"}
.
<table id="t">
<caption>Long</caption>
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
    ( "t" , [] , [] )
    (Caption
       (Just [ Emph [ Str "The" ] , Space , Str "planets" ])
       [ Plain [ Str "Long" ] ])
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

### Captions of several blocks

A `:` caption right after a table goes on in blocks indented as a
definition's are (`definition_lists.md`): to the column of its text. Its
paragraphs are then `Para`s. The table's attributes stay at the end of
its first paragraph.

```````````````````````````````` example deviation native table_captions_x
| a | b |
|---|---|
| 1 | 2 |

: The first paragraph. {#tbl}

  The second.

  - a list
  - in the caption

After the table.
.
<table id="tbl">
<caption><p>The first paragraph.</p>
<p>The second.</p>
<ul>
<li>a list</li>
<li>in the caption</li>
</ul></caption>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td>1</td>
<td>2</td>
</tr>
</tbody>
</table>
<p>After the table.</p>
.
[ Table
    ( "tbl" , [] , [] )
    (Caption
       Nothing
       [ Para
           [ Str "The"
           , Space
           , Str "first"
           , Space
           , Str "paragraph."
           ]
       , Para [ Str "The" , Space , Str "second." ]
       , BulletList
           [ [ Plain [ Str "a" , Space , Str "list" ] ]
           , [ Plain
                 [ Str "in"
                 , Space
                 , Str "the"
                 , Space
                 , Str "caption"
                 ]
             ]
           ]
       ])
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
                [ Plain [ Str "1" ] ]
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
, Para
    [ Str "After" , Space , Str "the" , Space , Str "table." ]
]
````````````````````````````````

A caption's first paragraph may be only attributes (the table's: a
caption's first line is no block attribute line); the caption is then
its other blocks. (`{}` is no attributes, as in commonmark_x: text.)

```````````````````````````````` example deviation native table_captions_x
| a |
|---|
| 1 |

: {#t}

  - a list
.
<table id="t">
<caption><ul>
<li>a list</li>
</ul></caption>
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
    ( "t" , [] , [] )
    (Caption
       Nothing
       [ BulletList [ [ Plain [ Str "a" , Space , Str "list" ] ] ]
       ])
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

Blocks not indented are not the caption's:

```````````````````````````````` example deviation native table_captions_x
| a |
|---|
| 1 |

: Caption

Not the caption.
.
<table>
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
<p>Not the caption.</p>
.
[ Table
    ( "" , [] , [] )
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
, Para
    [ Str "Not" , Space , Str "the" , Space , Str "caption." ]
]
````````````````````````````````

Only a `:` caption after its table has blocks; a `Table:` caption, or
one before the table, is a paragraph, as in pandoc.

```````````````````````````````` example deviation native table_captions_x
| a |
|---|
| 1 |

Table: Caption

  Not the caption.
.
<table>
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
<p>Not the caption.</p>
.
[ Table
    ( "" , [] , [] )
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
, Para
    [ Str "Not" , Space , Str "the" , Space , Str "caption." ]
]
````````````````````````````````

## Tables

One example of each of DESIGN.md's table rules ("The writer's style",
"Tables in the CommonMark flavours", "The source's table syntax");
`tests/table_writer.json` is the table writer's full set, against
pandoc's. The format is `tests/writer_spec.rs`'s; `--wrap=preserve`.

### A pipe table

Where every cell is one line, aligned, a space each side of each cell:

```````````````````````````````` example
| Left | Centre | Right |
|:-----|:------:|------:|
| a | b | c |
| *dd* | `e` | g h |
. pfm commonmark_x
| Left | Centre | Right |
|:-----|:------:|------:|
| a    | b      | c     |
| *dd* | `e`    | g h   |
. commonmark
| Left | Centre | Right |
|:-----|:------:|------:|
| a | b | c |
| *dd* | `e` | g h |
````````````````````````````````

### A grid table

pfm, where a pipe table won't do (a cell of two blocks), with the
caption and the table's attributes after it:

```````````````````````````````` example flavours=pfm
+------+------+
| a    | b    |
+======+======+
| - c  | d    |
| - e  |      |
+------+------+

: A caption {#t}
. pfm
+-----+---+
| a   | b |
+=====+===+
| - c | d |
| - e |   |
+-----+---+

: A caption {#t}
````````````````````````````````

The widths, with table_width_attributes, among the caption's attributes:

```````````````````````````````` example flavours=pfm
| a | b |
|---|---|
| c | d |

: A caption {widths="1/3 2/3"}
. pfm
| a | b |
|---|---|
| c | d |

: A caption {widths="1/3 2/3"}
````````````````````````````````

With table_captions_x, a caption of one paragraph after a line of
attributes alone keeps the paragraph a `Para`, after an empty first
paragraph:

```````````````````````````````` example flavours=pfm
| a |
|---|

: {#t}

  aaa
  bbb
. pfm
| a |
|---|

: {#t}

  aaa
  bbb
````````````````````````````````

A grid table whose borders inside a spanning cell would trace a cell
of their own: a row has no more cells than the table has columns, so
nothing is lost (#98; without smart, whose dashes would hide the
borders' text):

```````````````````````````````` example flavours=pfm-smart
+-------------+-------+----------+
+=============+=======+==========+
| Tide height +-------+----------+
| 2020-2024   | mean  | 2.5 m    |
+---------------------+----------+
. pfm-smart
+-+--------------------+-------+
| Tide height +------- |       |
| 2020-2024 \| mean    +-------+
|                      | 2.5 m |
+----------------------+-------+
````````````````````````````````

A line of `=` that ends the head and begins the foot (no body rows: as
in pandoc, the body is empty and the foot a row of empty cells) keeps
its attributes, which are the empty body's (#108):

```````````````````````````````` example flavours=pfm
+---+---+
| a | b |
+===+===+ {.x}
+===+===+
. pfm
+---+---+
| a | b |
+===+===+ {.x}
|   |   |
+===+===+
````````````````````````````````

### `table-syntax=grid` kept

With table_syntax, a table read from a grid table stays one, though a
pipe table would do; without, it is written as a pipe table:

```````````````````````````````` example flavours=pfm+table_syntax,pfm
+---+---+
| a | b |
+===+===+
| c | d |
+---+---+
. pfm+table_syntax
+---+---+
| a | b |
+===+===+
| c | d |
+---+---+
. pfm
| a | b |
|---|---|
| c | d |
````````````````````````````````

### An HTML table in the CommonMark flavours

A table that no pipe table holds (here a cell of two paragraphs) is
written as HTML where raw_html is on, and every table in commonmark,
which has no pipe tables. It reads back as a raw HTML block, as pandoc's
does:

```````````````````````````````` example json flavours=commonmark_x,gfm,commonmark cannot=16
[{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}],[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Para","c":[{"t":"Str","c":"c"}]},{"t":"Para","c":[{"t":"Str","c":"d"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"e"}]}]]]]]]],[["",[],[]],[]]]}]
. commonmark_x
<table>
<thead>
<tr>
<th>a</th>
<th>b</th>
</tr>
</thead>
<tbody>
<tr>
<td><p>c</p>
<p>d</p></td>
<td>e</td>
</tr>
</tbody>
</table>
. reads back
[{"t":"RawBlock","c":["html","<table>\n<thead>\n<tr>\n<th>a</th>\n<th>b</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td><p>c</p>\n<p>d</p></td>\n<td>e</td>\n</tr>\n</tbody>\n</table>\n"]}]
````````````````````````````````

Without raw_html, the pipe table, flattened (pandoc writes `[TABLE]`):

```````````````````````````````` example json flavours=gfm-raw_html cannot=16
[{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}],[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Para","c":[{"t":"Str","c":"c"}]},{"t":"Para","c":[{"t":"Str","c":"d"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"e"}]}]]]]]]],[["",[],[]],[]]]}]
. gfm-raw_html
| a   | b |
|-----|---|
| c d | e |
. reads back
[{"t":"Table","c":[["",[],[]],[null,[]],[[{"t":"AlignDefault"},{"t":"ColWidthDefault"}],[{"t":"AlignDefault"},{"t":"ColWidthDefault"}]],[["",[],[]],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"a"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"b"}]}]]]]]],[[["",[],[]],0,[],[[["",[],[]],[[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"c"},{"t":"Space"},{"t":"Str","c":"d"}]}]],[["",[],[]],{"t":"AlignDefault"},1,1,[{"t":"Plain","c":[{"t":"Str","c":"e"}]}]]]]]]],[["",[],[]],[]]]}]
````````````````````````````````

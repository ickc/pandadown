---
title: Fancy tables in pfm
---

Two tables that use all of pandoc's table AST, written in pfm's own
syntax, with no filter: cells spanning rows and columns, columns of row
heads, a table head and foot, several bodies with head rows of their
own, attributes on the table, its parts, rows and cells, a cell's own
alignment, column widths and a short caption. This page is meant to be
read, and copied from, as source (on GitHub, its "Code" view). To see
it as HTML:

``` sh
pandadown -f pfm docs/examples/fancy-table.md
```

The page is modelled on [pantable](https://github.com/ickc/pantable)'s
[fancy-table
example](https://github.com/ickc/pantable/blob/main/docs/examples/fancy-table.md),
where tables like these are CSV in code blocks, made into tables by
pantable's filter. It shows the same features, with tables of its own:

- the planets of the solar system, from MDN's learning area,
  [`html/tables/planets-data`](https://github.com/mdn/learning-area/blob/main/html/tables/planets-data/index.html)
  (CC0-1.0), whose figures come from NASA's Planetary Fact Sheet; drawn
  here from MDN's HTML, its alignment and widths ours;
- the programme of an imagined two-day meeting, made up for this page.

`tests/examples.rs` reads the page to its recorded AST, and checks that
the pfm writer's text (`-t pfm`) reads back the same.

## What each part uses

pandoc's own extensions, which pandoc reads too:

- **Cells spanning rows and columns**: a cell's borders drawn around
  several rows or columns (`grid_tables`).
- **Column alignment**: colons on the line of `=` under the head,
  `+:===:+` centred, `+===:+` right, `+:===+` left (`grid_tables`).
- **A table foot**: the last rows between two lines of `=`, the second
  of them the bottom border (`grid_tables`).
- **The caption**: a paragraph after the table, starting with a colon
  and a space (`table_captions`).
- **The table's attributes**: `{#programme .timetable lang="en"}` at the
  end of the caption (`table_attributes`).

pfm's own extensions, on in pfm (`DESIGN.md`, "Tables" and "The rest of
the table AST"; the specs in `tests/data/pandoc/`):

- **Columns of row heads**: `row-heads="3"` among the caption's
  attributes, one number for all bodies or one per body
  (`table_width_attributes`).
- **A body's head rows**: `body-heads="1"`, likewise; here each day's
  date (`table_width_attributes`).
- **Column widths**: `widths="1/7 2/7 2/7 2/7"`, one per column (a
  fraction, a decimal, a percentage, or `*` for none). Without it a
  table has no widths, however wide it is drawn
  (`table_width_attributes`).
- **Several bodies**: a full line of `=` between the head and the foot
  starts another body (`grid_tables_x`).
- **The head's attributes**: `{.rooms}` after the top border
  (`grid_tables_x`).
- **A body's or the foot's attributes**: `{.day-1}`, `{.day-2}`,
  `{.social}` after the line of `=` above it (`grid_tables_x`).
- **A row's attributes**: `{.date}`, `{.break}` after the row's last
  `|`, on its first line (`grid_tables_x`).
- **A cell's attributes**: `{#grid-workshop}` alone on the cell's first
  line (`grid_tables_x`).
- **A cell's own alignment**: `align="center"` among them, for a cell
  aligned unlike its column, as the talks and meals across all rooms
  are (`grid_tables_x`).
- **A short caption**: `short-caption="Programme"` among the caption's
  attributes, read as inlines (`table_captions_x`).

What plain pandoc (3.14, `-f markdown`) makes of this page: the planets
table is read with the same cells, spans and alignment, but with widths
from how it is drawn, no row heads, and `row-heads="3"` left as a table
attribute. The programme is not a table to pandoc: attributes after a
border are pfm's alone, so pandoc reads its lines as paragraphs.

What the pfm writer changes, reading back the same: it writes the
links inline, and draws each table to fit its cells.

## The planets

Cells spanning rows and columns, three columns of row heads (the
group, the subgroup, the planet), numbers aligned right:

+-------------------------+---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+
|                         | Name    | Mass       | Diameter | Density    | Gravity   | Length of | Distance     | Mean        | Number | Notes              |
|                         |         | (10^24^kg) | (km)     | (kg/m^3^)  | (m/s^2^)  | day       | from Sun     | temperature | of     |                    |
|                         |         |            |          |            |           | (hours)   | (10^6^km)    | (°C)        | moons  |                    |
+============+============+=========+===========:+=========:+===========:+==========:+==========:+=============:+============:+=======:+====================+
| Terrestrial planets     | Mercury | 0.330      | 4,879    | 5427       | 3.7       | 4222.6    | 57.9         | 167         | 0      | Closest to the Sun |
|                         +---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+
|                         | Venus   | 4.87       | 12,104   | 5243       | 8.9       | 2802.0    | 108.2        | 464         | 0      |                    |
|                         +---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+
|                         | Earth   | 5.97       | 12,756   | 5514       | 9.8       | 24.0      | 149.6        | 15          | 1      | Our world          |
|                         +---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+
|                         | Mars    | 0.642      | 6,792    | 3933       | 3.7       | 24.7      | 227.9        | -65         | 2      | The red planet     |
+------------+------------+---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+
| Jovian     | Gas giants | Jupiter | 1898       | 142,984  | 1326       | 23.1      | 9.9       | 778.6        | -110        | 67     | The largest planet |
| planets    |            +---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+
|            |            | Saturn  | 568        | 120,536  | 687        | 9.0       | 10.7      | 1433.5       | -140        | 62     |                    |
|            +------------+---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+
|            | Ice giants | Uranus  | 86.8       | 51,118   | 1271       | 8.7       | 17.2      | 2872.5       | -195        | 27     |                    |
|            |            +---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+
|            |            | Neptune | 102        | 49,528   | 1638       | 11.0      | 16.1      | 4495.1       | -200        | 14     |                    |
+------------+------------+---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+
| Dwarf planets           | Pluto   | 0.0146     | 2,370    | 2095       | 0.7       | 153.3     | 5906.4       | -225        | 5      | Declassified as a  |
|                         |         |            |          |            |           |           |              |             |        | planet in 2006,    |
|                         |         |            |          |            |           |           |              |             |        | but this [remains  |
|                         |         |            |          |            |           |           |              |             |        | controversial][].  |
+-------------------------+---------+------------+----------+------------+-----------+-----------+--------------+-------------+--------+--------------------+

: Data about the planets of our solar system (Planetary facts taken
from [Nasa's Planetary Fact Sheet - Metric][fact sheet]).
{#planets row-heads="3"}

## The programme

A head, two bodies (one a day, each with its date as a head row) and a
foot, each with attributes; talks and meals across all rooms, centred;
workshops over two hours; widths and a short caption:

+-------+-------------------+---------------------+-------------------+ {.rooms}
| Time  | Main hall         | Room 1              | Room 2            |
+:======+===================+=====================+===================+ {.day-1}
| Monday 4 May                                                        | {.date}
+-------+-------------------------------------------------------------+
| 09:00 | {#welcome align="center"}                                   |
|       | Welcome, and why tables are hard                            |
+-------+-------------------+---------------------+-------------------+
| 10:00 | Lightning talks   | {#grid-workshop}    | Reading group:    |
|       |                   | Workshop: drawing   | grids in the wild |
+-------+-------------------+ grids by hand       +-------------------+
| 11:00 | Panel: tables in  |                     | Hack time         |
|       | plain text        |                     |                   |
+-------+-------------------+---------------------+-------------------+
| 12:00 | {align="center"}                                            | {.break}
|       | Lunch                                                       |
+=======+=============================================================+ {.day-2}
| Tuesday 5 May                                                       | {.date}
+-------+-------------------+---------------------+-------------------+
| 09:00 | Tables in editors | {#span-workshop}    | Open space        |
+-------+-------------------+ Workshop: spans and |                   |
| 10:00 | Closing talk      | attributes          |                   |
+=======+===================+=====================+===================+ {.social}
| 19:00 | {align="center"}                                            |
|       | Dinner by the river                                         |
+=======+=============================================================+


: The programme of a two-day meeting on plain-text tables: one body per
day, each with a head row for its date.
{#programme .timetable lang="en" widths="1/7 2/7 2/7 2/7" row-heads="1" body-heads="1" short-caption="Programme"}

[remains controversial]: https://www.usatoday.com/story/tech/2014/10/02/pluto-planet-solar-system/16578959/
[fact sheet]: https://nssdc.gsfc.nasa.gov/planetary/factsheet/

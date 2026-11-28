//! A table as a model of cells that keep their source text, for an editor
//! that changes a table in a document without disturbing what it did not
//! change: [`tables`] and [`table_at`] read pipe and grid tables into a
//! [`Table`]; [`Table::to_grid`] writes one back as an aligned grid table,
//! [`Table::to_pipe`] as a pipe table when it fits one
//! ([`Table::pipe_misfit`] says why not); the operations (`insert_row`,
//! `merge`...) are pure functions of a table. DESIGN.md, "The table model".
//!
//! ```
//! use pandadown::{Extensions, Options};
//!
//! let input = "| a | b |\n|---|---|\n| 1 | 2 |\n";
//! let opts = Options::new(Extensions::from_format("pfm").unwrap());
//! let t = pandadown::table::table_at(input, 0, &opts).unwrap();
//! assert_eq!(t.cells[2].text, "1");
//! assert_eq!(&input[t.cells[2].lines[0].clone()], "1");
//! // the body's two cells merged, the text changed: a grid table, which
//! // replaces `input[t.range]`
//! let t = t.merge(1, 0, 1, 2).unwrap().set_text(1, 0, "*one*").unwrap();
//! assert_eq!(t.to_grid(), "+---+---+\n| a | b |\n+===+===+\n| *one* |\n+-------+");
//! ```

use std::ops::Range;

use panir::{Alignment, Block, Pandoc};

use crate::block::{self, Align, Kind};
use crate::write_table::{self, Extras, GridCell, line_width};
use crate::{Extension, Extensions, Options};

/// What syntax a table was read from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TableKind {
    Pipe,
    Grid,
}

/// A column: its alignment, and how many characters wide the source drew
/// it (a grid table's between its borders, a pipe table's delimiter's
/// dashes and colons; 0 for a column an operation made). The grid
/// writer keeps a column at least that wide.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Column {
    pub align: Alignment,
    pub width: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartKind {
    Head,
    Body,
    Foot,
}

/// A part of the table: its kind, how many rows it has (the table's rows
/// are its parts' in order), and its attributes (grid_tables_x: after the
/// top border or the line of `=` before it).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub kind: PartKind,
    pub rows: usize,
    pub attrs: Option<Text>,
}

/// A row: its attributes (grid_tables_x: after its first line) and its
/// lines in the input (none for a row an operation made).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Row {
    pub attrs: Option<Text>,
    pub range: Option<Range<usize>>,
}

/// Text of the source and where it is in the input (none for text an
/// operation made).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Text {
    pub text: String,
    pub range: Option<Range<usize>>,
}

/// A cell: where it is in the grid (its first row and column, counted over
/// the whole table, and how many it spans), its text, and where each line
/// of the text is in the input.
///
/// The text is the cell's source: a pipe table's cell, its one line
/// without the spaces around it; a grid table's, its lines without the
/// space after the `|` (where every line has one, as the reader takes it)
/// and without spaces at their ends, blank lines at its end left out. It
/// reads alone as the cell's blocks (a pipe table's, inlines), its first
/// line `{...}` its attributes (grid_tables_x). `align` is its own
/// alignment (`align=` in those attributes), the column's where it is
/// the default.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
    pub row_span: usize,
    pub col_span: usize,
    pub text: String,
    pub lines: Vec<Range<usize>>,
    pub align: Alignment,
}

impl Cell {
    /// An empty cell of one row and column.
    pub fn empty(row: usize, col: usize) -> Cell {
        Cell {
            row,
            col,
            row_span: 1,
            col_span: 1,
            text: String::new(),
            lines: Vec::new(),
            align: Alignment::AlignDefault,
        }
    }
}

/// A table's caption (table_captions), kept as written: its text, where it
/// is, whether it comes before the table, and what is between the two.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Caption {
    pub text: String,
    pub range: Range<usize>,
    pub before: bool,
    pub gap: String,
}

/// A table as cells that keep their source text. `cells` cover each place
/// of the grid (`rows` by `columns`) once, in order of their first row and
/// column; no cell crosses from one part into another.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Table {
    pub kind: TableKind,
    /// The extensions it was read with (the writers write for them).
    pub extensions: Extensions,
    pub columns: Vec<Column>,
    pub parts: Vec<Part>,
    pub rows: Vec<Row>,
    pub cells: Vec<Cell>,
    pub caption: Option<Caption>,
    /// What the writers' text replaces in the input: the table, and its
    /// caption and what is between them.
    pub range: Range<usize>,
    /// The table's own lines in the input.
    pub table_range: Range<usize>,
    /// What each of the table's lines after its first begins with: a
    /// container's markers (`> `, a list item's indentation) and the
    /// table's indentation.
    pub prefix: String,
    /// `\n`, or `\r\n` if the input ends the table's first line so.
    pub line_ending: String,
}

/// Why a table cannot be a pipe table ([`Table::pipe_misfit`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Misfit {
    /// A cell spans rows or columns.
    Merged { row: usize, col: usize },
    /// A cell's text has more than one line.
    Lines { row: usize, col: usize },
    /// A cell's text would not read as the same inlines in a pipe table
    /// (it is blocks, or has attributes).
    NotInline { row: usize, col: usize },
    /// The head has more than one row.
    HeadRows(usize),
    /// The table has a foot.
    Foot,
    /// The table has more than one body.
    Bodies(usize),
    /// A part or a row has attributes.
    Attributes,
}

/// Why an operation could not be done; the table is as it was.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TableError {
    /// A row or column past the table's.
    OutOfRange,
    /// A cell that spans rows or columns would be cut.
    Crosses,
    /// A cell would cross from one part into another, or a row would move
    /// out of its part.
    Parts,
    /// The table's last row or column.
    Empty,
}

// ------------------------------------------------------------ reading

/// Every table of the input (not those inside another's cells), in order,
/// as models: pipe tables and grid tables, read as [`crate::parse_with`]
/// reads them; but a grid table whose cells overlap (gridtables' reading
/// of a crooked one can make them), which no grid table's text shows.
pub fn tables(input: &str, opts: &Options) -> Vec<Table> {
    let p = crate::prepare(input, opts, false);
    let ext = opts.extensions.without(Extension::YamlMetadataBlock);
    let body = &p.text[p.body..];
    let tree = block::parse_recording(body, ext, &p.parts);
    let Some(rec) = &tree.rec else {
        return Vec::new();
    };
    let origin = crate::spans::Origin::new(input, &p.text, opts.tab_stop);
    let src = Src {
        input,
        body,
        rec,
        ext,
        at: p.body,
        origin: &origin,
    };
    let captions = crate::convert::table_captions(&tree, ext);
    let ends = tree.node_ends();
    let mut out = Vec::new();
    for (n, node) in tree.nodes.iter().enumerate() {
        let t = match &node.kind {
            Kind::Table(t) => src.pipe(n, t),
            Kind::GridTable { .. } => src.grid(n, &node.content),
            _ => None,
        };
        // (gridtables' reading of a crooked grid table can make cells
        // that overlap, which no grid table's text shows: no model)
        let Some(mut t) = t.filter(|t| t.valid().is_ok()) else {
            continue;
        };
        if let Some(&cap) = captions.get(&n) {
            let (s, e) = (src.back(rec.start[cap]), src.back(ends[cap]));
            let before = s < t.table_range.start;
            let gap = match before {
                true => &input[e..t.table_range.start],
                false => &input[t.table_range.end..s],
            };
            t.caption = Some(Caption {
                text: input[s..e].to_owned(),
                range: s..e,
                before,
                gap: gap.to_owned(),
            });
            t.range = s.min(t.table_range.start)..e.max(t.table_range.end);
        }
        out.push(t);
    }
    out.sort_by_key(|t| t.range.start);
    out
}

/// The table at a byte offset of the input (inside it or its caption, or
/// at either's end), as [`tables`] reads it.
pub fn table_at(input: &str, offset: usize, opts: &Options) -> Option<Table> {
    tables(input, opts)
        .into_iter()
        .find(|t| t.range.start <= offset && offset <= t.range.end)
}

/// Where the document's tables are read from.
struct Src<'a> {
    input: &'a str,
    /// the prepared text's body, which the block parser read, and where
    /// it begins in the prepared text
    body: &'a str,
    at: usize,
    rec: &'a crate::spans::BlockRec,
    ext: Extensions,
    origin: &'a crate::spans::Origin,
}

fn alignment(a: Align) -> Alignment {
    match a {
        Align::Default => Alignment::AlignDefault,
        Align::Left => Alignment::AlignLeft,
        Align::Right => Alignment::AlignRight,
        Align::Center => Alignment::AlignCenter,
    }
}

impl Src<'_> {
    /// An offset of the body in the input.
    fn back(&self, x: usize) -> usize {
        self.origin.back(self.input, self.at + x)
    }

    /// What a line begins with up to `x` (an offset of the body).
    fn prefix(&self, x: usize) -> String {
        let start = self.body[..x].rfind('\n').map_or(0, |i| i + 1);
        self.body[start..x].to_owned()
    }

    /// The input's line ending after `x` (an offset of the body, at the
    /// end of a line's text).
    fn line_ending(&self, x: usize) -> String {
        let e = self.body[x..].find('\n').map_or(self.body.len(), |i| x + i);
        match self.input[self.back(e)..].starts_with("\r\n") {
            true => "\r\n".into(),
            false => "\n".into(),
        }
    }

    fn table(&self, kind: TableKind, start: usize, end: usize, second: usize) -> Table {
        let range = self.back(start)..self.back(end);
        Table {
            kind,
            extensions: self.ext,
            columns: Vec::new(),
            parts: Vec::new(),
            rows: Vec::new(),
            cells: Vec::new(),
            caption: None,
            range: range.clone(),
            table_range: range,
            prefix: self.prefix(second),
            line_ending: self.line_ending(start),
        }
    }

    fn pipe(&self, n: usize, d: &block::TableData) -> Option<Table> {
        let rows: Vec<(usize, usize)> = self
            .rec
            .cells
            .get(&n)?
            .iter()
            .map(|r| (r.start, r.end))
            .collect();
        let &(ds, de) = self.rec.delims.get(&n)?;
        let &(start, _) = rows.first()?;
        let end = rows.iter().map(|r| r.1).max()?.max(de);
        let mut t = self.table(TableKind::Pipe, start, end, ds);
        let ncols = d.aligns.len();
        t.columns = d
            .aligns
            .iter()
            .zip(&d.dividers)
            .map(|(&a, &w)| Column {
                align: alignment(a),
                width: w,
            })
            .collect();
        let md = self.ext.is_pfm();
        for (r, &(s, e)) in rows.iter().enumerate() {
            let text = &self.body[s..e];
            let spans = block::pipe_cell_spans(text, md).unwrap_or_default();
            for c in 0..ncols {
                let mut cell = Cell::empty(r, c);
                if let Some(&(a, b)) = spans.get(c) {
                    let raw = &text[a..b];
                    let lead = raw.len() - raw.trim_start_matches([' ', '\t']).len();
                    let own = raw.trim_matches([' ', '\t']);
                    let at = s + a + lead;
                    cell.text = own.to_owned();
                    if !own.is_empty() {
                        cell.lines.push(self.back(at)..self.back(at + own.len()));
                    }
                }
                t.cells.push(cell);
            }
            t.rows.push(Row {
                attrs: None,
                range: Some(self.back(s)..self.back(e)),
            });
        }
        t.parts = vec![
            Part {
                kind: PartKind::Head,
                rows: 1,
                attrs: None,
            },
            Part {
                kind: PartKind::Body,
                rows: rows.len() - 1,
                attrs: None,
            },
        ];
        Some(t)
    }

    fn grid(&self, n: usize, content: &str) -> Option<Table> {
        let lines: Vec<&str> = content.lines().collect();
        let x = self.ext.has(Extension::GridTablesX);
        let (g, _) = crate::grid::parse_located(&lines, x)?;
        let at = g.at.as_ref()?;
        let mut starts = Vec::with_capacity(lines.len());
        let mut o = 0;
        for l in &lines {
            starts.push(o + at.indent);
            o += l.len() + 1;
        }
        let doc = |l: usize, b: usize| self.rec.text_at(n, starts[l] + b);
        let inp = |l: usize, b: usize| self.back(doc(l, b));
        let last = lines.len() - 1;
        let second = doc(1.min(last), 0);
        let mut t = self.table(TableKind::Grid, doc(0, 0), doc(last, at.lens[last]), second);
        t.columns = g
            .cols
            .iter()
            .map(|&(a, w)| Column {
                align: alignment(a),
                width: w,
            })
            .collect();
        let rl = &g.row_lines;
        let nrows = g.rows.len();
        // the parts
        let (head, breaks, foot) = crate::grid::parts(&g, x);
        let mut bounds = vec![(0, PartKind::Head)];
        bounds.push((head, PartKind::Body));
        bounds.extend(breaks.iter().map(|&b| (b, PartKind::Body)));
        bounds.push((foot, PartKind::Foot));
        bounds.push((nrows, PartKind::Foot));
        for w in bounds.windows(2) {
            let ((a, kind), (b, _)) = (w[0], w[1]);
            // (a table of a head alone keeps its one body, empty)
            let only = kind == PartKind::Body && head == nrows && t.parts.len() == 1;
            if b > a || only {
                t.parts.push(Part {
                    kind,
                    rows: b - a,
                    attrs: None,
                });
            }
        }
        // the rows
        for r in 0..nrows {
            let (l0, l1) = (rl[r] + 1, rl[r + 1]);
            t.rows.push(Row {
                attrs: None,
                range: (l0 < l1).then(|| inp(l0, 0)..inp(l1 - 1, at.lens[l1 - 1])),
            });
        }
        // the attributes after lines: the part that begins below the
        // line, or the row whose first line it is
        for (&l, &b) in &at.attrs {
            let text = Text {
                text: lines[l][at.indent + b..at.indent + at.lens[l]].to_owned(),
                range: Some(inp(l, b)..inp(l, at.lens[l])),
            };
            let mut first = 0;
            let mut part = None;
            for (k, p) in t.parts.iter().enumerate() {
                if rl[first] == l {
                    part = Some(k);
                    break;
                }
                first += p.rows;
            }
            match part {
                Some(k) => t.parts[k].attrs = Some(text),
                None => {
                    if let Some(r) = (0..nrows).find(|&r| rl[r] + 1 == l) {
                        t.rows[r].attrs = Some(text);
                    }
                }
            }
        }
        // the cells
        for (r, (row, places)) in g.rows.iter().zip(&at.places).enumerate() {
            for (c, &place) in row.iter().zip(places) {
                let (text, cl) = crate::grid::cell_text_located(&g, c, place);
                let own = text.trim_end_matches('\n');
                let n_lines = match own.is_empty() {
                    true => 0,
                    false => own.split('\n').count(),
                };
                let align = match x {
                    true => crate::table_x::cell_attrs(own).map(|a| a.1),
                    false => None,
                };
                t.cells.push(Cell {
                    row: r,
                    col: place.0,
                    row_span: c.row_span,
                    col_span: c.col_span,
                    text: own.to_owned(),
                    lines: cl
                        .iter()
                        .take(n_lines)
                        .map(|p| inp(p.line, p.byte)..inp(p.line, p.byte + p.len))
                        .collect(),
                    align: align.unwrap_or(Alignment::AlignDefault),
                });
            }
        }
        t.cells.sort_by_key(|c| (c.row, c.col));
        Some(t)
    }
}

// ------------------------------------------------------------ writing

impl Table {
    /// The table as an aligned grid table, with its caption where it was:
    /// the text that replaces [`Table::range`] in the input. Each column is
    /// as wide as its widest cell's widest line needs (with a space on each
    /// side), and at least as wide as [`Column::width`]; a cell spanning
    /// columns that needs more widens its last. Each row is as high as its
    /// tallest cell, a cell spanning rows adding what it lacks to its last.
    /// Alignments are colons on the head's line of `=` (on the top border
    /// without a head). A pipe table's cells are written as blocks that
    /// read as their inlines (a backslash before what would begin a block:
    /// `\#`, `1\.`). Without grid_tables_x, attributes are not written and
    /// bodies are one.
    pub fn to_grid(&self) -> String {
        if self.kind == TableKind::Pipe {
            return self.as_grid().to_grid();
        }
        let x = self.extensions.has(Extension::GridTablesX);
        let ncols = self.columns.len();
        let texts: Vec<&String> = self.cells.iter().map(|c| &c.text).collect();
        // the rows drawn: an empty head row first where bodies, a foot
        // or a first body's attributes after a line of `=` need one
        let plan = self.plan(x);
        let shift = usize::from(plan.empty_head);
        // (a cell out of the grid, which no reading makes, is left out)
        let mut cells: Vec<GridCell> = self
            .cells
            .iter()
            .zip(&texts)
            .filter(|(c, _)| c.row < self.rows.len() && c.col < ncols)
            .map(|(c, t)| GridCell {
                row: c.row + shift,
                col: c.col,
                row_span: c.row_span.max(1),
                col_span: c.col_span.max(1),
                lines: match t.is_empty() {
                    true => Vec::new(),
                    false => t.split('\n').map(str::to_owned).collect(),
                },
            })
            .collect();
        if plan.empty_head {
            cells.extend((0..ncols).map(|c| GridCell {
                row: 0,
                col: c,
                row_span: 1,
                col_span: 1,
                lines: Vec::new(),
            }));
        }
        let nrows = self.rows.len() + shift;
        let widths = grid_widths(&self.columns, &cells);
        let aligns: Vec<Alignment> = self.columns.iter().map(|c| c.align).collect();
        let mut extras = Extras::default();
        if x {
            extras.breaks = plan.breaks.iter().map(|b| b + shift).collect();
            for (start, attrs) in &plan.attrs {
                let (start, a) = (start + shift, attrs.text.clone());
                match start {
                    0 => extras.top = Some(a),
                    _ => extras.seps.push((start, a)),
                }
            }
            for (r, row) in self.rows.iter().enumerate() {
                if let Some(a) = &row.attrs {
                    extras.rows.push((r + shift, a.text.clone()));
                }
            }
        }
        let text = write_table::draw_grid(
            &widths,
            &aligns,
            nrows,
            &cells,
            plan.head + shift,
            plan.foot,
            &extras,
        );
        self.place(&text)
    }

    /// The table's text in its place: its later lines after the prefix,
    /// its line endings the input's, its caption where it was.
    fn place(&self, text: &str) -> String {
        let sep = format!("{}{}", self.line_ending, self.prefix);
        let table = text.split('\n').collect::<Vec<_>>().join(&sep);
        match &self.caption {
            Some(c) if c.before => format!("{}{}{table}", c.text, c.gap),
            Some(c) => format!("{table}{}{}", c.gap, c.text),
            None => table,
        }
    }

    /// The parts as the grid writer draws them: the head's rows, the
    /// rows that begin bodies after the first, the foot's rows, each part's
    /// attributes by the row it begins at, and whether an empty head row
    /// goes first.
    fn plan(&self, x: bool) -> Plan {
        let mut plan = Plan::default();
        let mut row = 0;
        let mut bodies = 0;
        for p in &self.parts {
            match p.kind {
                PartKind::Head => plan.head += p.rows,
                PartKind::Body => {
                    if bodies > 0 && p.rows > 0 && x {
                        plan.breaks.push(row);
                    }
                    bodies += usize::from(p.rows > 0);
                }
                PartKind::Foot => plan.foot += p.rows,
            }
            // (a part without rows has no line for them)
            if let Some(a) = &p.attrs
                && p.rows > 0
            {
                plan.attrs.push((row, a.clone()));
            }
            row += p.rows;
        }
        // a line of `=` is the head's first: without a head, one goes
        // where bodies or a foot need one
        // (the first body's attributes then go after that line)
        plan.empty_head = plan.head == 0 && (plan.foot > 0 || !plan.breaks.is_empty());
        plan
    }

    /// A pipe table's cells (their row and column) that will not read as
    /// the same inlines in a grid table, as [`Table::to_grid`] writes
    /// them: an image alone (implicit_figures makes it a figure), `---`
    /// alone with smart (an em dash in a pipe table, a rule in a grid
    /// table), raw HTML that begins an HTML block. None for a grid table.
    pub fn grid_misfits(&self) -> Vec<(usize, usize)> {
        match self.kind {
            TableKind::Grid => Vec::new(),
            TableKind::Pipe => self
                .cells
                .iter()
                .filter(|c| block_text_or(&c.text, self.extensions).is_none())
                .map(|c| (c.row, c.col))
                .collect(),
        }
    }

    /// Why the table cannot be written as a pipe table, if it cannot: a
    /// pipe table has one head row (or none: a row of empty cells), one
    /// body, no foot, no attributes but the caption's, and cells of one
    /// line of inlines that span nothing.
    pub fn pipe_misfit(&self) -> Option<Misfit> {
        let count = |k: PartKind| self.parts.iter().filter(move |p| p.kind == k);
        let head: usize = count(PartKind::Head).map(|p| p.rows).sum();
        if head > 1 {
            return Some(Misfit::HeadRows(head));
        }
        if count(PartKind::Foot).any(|p| p.rows > 0) {
            return Some(Misfit::Foot);
        }
        let bodies = count(PartKind::Body).filter(|p| p.rows > 0).count();
        if bodies > 1 {
            return Some(Misfit::Bodies(bodies));
        }
        if self.parts.iter().any(|p| p.attrs.is_some())
            || self.rows.iter().any(|r| r.attrs.is_some())
        {
            return Some(Misfit::Attributes);
        }
        for c in &self.cells {
            let (row, col) = (c.row, c.col);
            if c.row_span > 1 || c.col_span > 1 {
                return Some(Misfit::Merged { row, col });
            }
            if c.text.contains('\n') {
                return Some(Misfit::Lines { row, col });
            }
        }
        if self.kind == TableKind::Grid {
            for c in &self.cells {
                if !c.text.is_empty() && !reads_as_pipe_cell(&c.text, self.extensions) {
                    return Some(Misfit::NotInline {
                        row: c.row,
                        col: c.col,
                    });
                }
            }
        }
        None
    }

    /// The table as a pipe table, if it fits one ([`Table::pipe_misfit`]),
    /// with its caption where it was: a header row (of empty cells without
    /// a head), the delimiter row, the body's rows; each column as wide as
    /// its widest cell (and its [`Column::width`]), a space on each side.
    /// A `|` in a cell that would end it gets a backslash.
    pub fn to_pipe(&self) -> Result<String, Misfit> {
        if let Some(m) = self.pipe_misfit() {
            return Err(m);
        }
        let ncols = self.columns.len();
        let md = self.extensions.is_pfm();
        let texts: Vec<String> = self
            .cells
            .iter()
            .map(|c| match self.kind {
                TableKind::Grid => escape_pipes(&c.text, md),
                TableKind::Pipe => c.text.clone(),
            })
            .collect();
        let mut widths: Vec<usize> = self
            .columns
            .iter()
            .map(|c| c.width.saturating_sub(2).max(1))
            .collect();
        for (c, t) in self.cells.iter().zip(&texts) {
            if let Some(w) = widths.get_mut(c.col) {
                *w = (*w).max(line_width(t));
            }
        }
        let head = self
            .parts
            .iter()
            .any(|p| p.kind == PartKind::Head && p.rows > 0);
        let nrows = self.rows.len() + usize::from(!head);
        let mut grid = vec![vec![""; ncols]; nrows];
        for (c, t) in self.cells.iter().zip(&texts) {
            if let Some(slot) = grid
                .get_mut(c.row + usize::from(!head))
                .and_then(|r| r.get_mut(c.col))
            {
                *slot = t;
            }
        }
        let row = |cells: &[&str]| {
            let mut s = String::from("|");
            for (t, &w) in cells.iter().zip(&widths) {
                s.push(' ');
                s.push_str(t);
                s.extend(std::iter::repeat_n(' ', w - line_width(t).min(w)));
                s.push_str(" |");
            }
            s
        };
        let mut lines = vec![row(&grid[0])];
        let mut delim = String::from("|");
        for (col, &w) in self.columns.iter().zip(&widths) {
            let (l, r) = match col.align {
                Alignment::AlignLeft => (true, false),
                Alignment::AlignRight => (false, true),
                Alignment::AlignCenter => (true, true),
                Alignment::AlignDefault => (false, false),
            };
            delim.push(if l { ':' } else { '-' });
            delim.extend(std::iter::repeat_n('-', w));
            delim.push(if r { ':' } else { '-' });
            delim.push('|');
        }
        lines.push(delim);
        lines.extend(grid[1..].iter().map(|r| row(r)));
        Ok(self.place(&lines.join("\n")))
    }
}

#[derive(Default)]
struct Plan {
    head: usize,
    foot: usize,
    breaks: Vec<usize>,
    attrs: Vec<(usize, Text)>,
    empty_head: bool,
}

/// The columns' widths for the grid writer: each at least its source's,
/// what its one-column cells need, and what its alignment's colons need
/// (`:-:`); a cell spanning columns that needs more than they give widens
/// its last (the narrowest spans first).
fn grid_widths(columns: &[Column], cells: &[GridCell]) -> Vec<usize> {
    // (a dash at least, and room for an alignment's colons around one)
    let least = |a: Alignment| match a {
        Alignment::AlignDefault => 1,
        Alignment::AlignLeft | Alignment::AlignRight => 2,
        Alignment::AlignCenter => 3,
    };
    let mut w: Vec<usize> = columns
        .iter()
        .map(|c| c.width.max(least(c.align)))
        .collect();
    let mut order: Vec<&GridCell> = cells.iter().collect();
    order.sort_by_key(|c| c.col_span);
    for c in order {
        let need = write_table::need(&c.lines);
        let end = (c.col + c.col_span).min(w.len());
        if c.col >= end {
            continue;
        }
        let have: usize = w[c.col..end].iter().sum::<usize>() + (end - c.col - 1);
        if need > have {
            w[end - 1] += need - have;
        }
    }
    // a `|` or `+` of a spanning cell's text under a column's edge could
    // be read as a side (where a `+` is above it): the column before the
    // edge one wider, until none is (each step moves the edge past a
    // character, so this ends)
    let spanning: Vec<&GridCell> = cells.iter().filter(|c| c.col_span > 1).collect();
    loop {
        let mut wider = None;
        'cells: for c in &spanning {
            let end = (c.col + c.col_span).min(w.len());
            for j in c.col + 1..end {
                // the edge's place in the text, which begins two columns
                // after the cell's `|`
                let at: usize = w[c.col..j].iter().sum::<usize>() + (j - c.col) - 2;
                if c.lines
                    .iter()
                    .any(|l| char_at(l, at).is_some_and(|ch| ch == '|' || ch == '+'))
                {
                    wider = Some(j - 1);
                    break 'cells;
                }
            }
        }
        match wider {
            Some(k) => w[k] += 1,
            None => return w,
        }
    }
}

/// The character at a column of a cell's line (written after a space), if
/// one begins there.
fn char_at(line: &str, at: usize) -> Option<char> {
    let mut col = 0;
    for ch in line.chars() {
        let w = crate::widths::char_width(ch);
        if col == at && w > 0 {
            return Some(ch);
        }
        col += w;
        if col > at {
            return None;
        }
    }
    None
}

/// A pipe cell's text with a backslash before each `|` that would end it.
fn escape_pipes(text: &str, md: bool) -> String {
    let seps = block::pipe_separators(text, md);
    if seps.is_empty() {
        return text.to_owned();
    }
    let mut s = String::with_capacity(text.len() + seps.len());
    let mut from = 0;
    for p in seps {
        s.push_str(&text[from..p]);
        s.push('\\');
        from = p;
    }
    s.push_str(&text[from..]);
    s
}

/// A pipe table's cell (one line of inlines) as a grid table's: the text
/// itself where it reads as the same inlines there; else raw TeX after a
/// space (` \checkmark`: at a line's start it is a block); else with a
/// backslash before the character that begins a block (`\#`, `\-`, `1\.`,
/// `\{`), where that reads the same. (What neither helps, an HTML block
/// say, is left as it is.)
fn block_text(text: &str, ext: Extensions) -> String {
    block_text_or(text, ext).unwrap_or_else(|| text.to_owned())
}

/// As `block_text`; none where nothing reads the same.
fn block_text_or(text: &str, ext: Extensions) -> Option<String> {
    if text.is_empty() {
        return Some(String::new());
    }
    let want = pipe_cell(text, ext);
    if grid_cell(text, ext) == want {
        return Some(text.to_owned());
    }
    // raw TeX that begins a line is a block; after a space, inline
    let spaced = format!(" {text}");
    if text.starts_with('\\') && grid_cell(&spaced, ext) == want {
        return Some(spaced);
    }
    // the first ASCII punctuation, at the start or after letters and
    // digits (a list's number)
    let k = text
        .char_indices()
        .find(|&(_, c)| !c.is_ascii_alphanumeric())
        .filter(|&(_, c)| c.is_ascii_punctuation())
        .map(|(i, _)| i);
    if let Some(k) = k {
        let mut t = String::with_capacity(text.len() + 1);
        t.push_str(&text[..k]);
        t.push('\\');
        t.push_str(&text[k..]);
        if grid_cell(&t, ext) == want {
            return Some(t);
        }
    }
    None
}

/// Whether a grid cell's text reads as the same inlines in a pipe table's
/// cell (with its `|` escaped).
fn reads_as_pipe_cell(text: &str, ext: Extensions) -> bool {
    let md = ext.is_pfm();
    pipe_cell(&escape_pipes(text, md), ext) == grid_cell(text, ext)
}

/// A one-line text as a pipe table's cell reads it.
fn pipe_cell(text: &str, ext: Extensions) -> Option<Vec<Block>> {
    let doc = crate::parse(&format!("| x | {text} |\n|---|---|\n"), ext);
    let cell = match doc.blocks.as_slice() {
        [Block::Table(t)] => t.head.rows.first()?.cells.get(1)?.content.clone(),
        _ => return None,
    };
    Some(merged(cell))
}

/// A text as a one-cell grid table reads it.
fn grid_cell(text: &str, ext: Extensions) -> Option<Vec<Block>> {
    let lines: Vec<String> = text.split('\n').map(str::to_owned).collect();
    let w = write_table::need(&lines);
    let cell = GridCell {
        row: 0,
        col: 0,
        row_span: 1,
        col_span: 1,
        lines,
    };
    let t = write_table::draw_grid(
        &[w],
        &[Alignment::AlignDefault],
        1,
        &[cell],
        0,
        0,
        &Extras::default(),
    );
    let doc = crate::parse(&format!("{t}\n"), ext);
    let cell = match doc.blocks.as_slice() {
        [Block::Table(t)] => t
            .bodies
            .first()?
            .body
            .first()?
            .cells
            .first()?
            .content
            .clone(),
        _ => return None,
    };
    Some(merged(cell))
}

/// Blocks with adjacent `Str`s made one (a backslash's character is a
/// `Str` of its own).
fn merged(blocks: Vec<Block>) -> Vec<Block> {
    use panir::Inline;
    struct V;
    impl panir::VisitMut for V {
        fn visit_inlines(&mut self, xs: &mut Vec<Inline>) {
            panir::walk_inlines(self, xs);
            let mut out: Vec<Inline> = Vec::with_capacity(xs.len());
            for x in xs.drain(..) {
                match (out.last_mut(), x) {
                    (Some(Inline::Str(a)), Inline::Str(b)) => {
                        let mut s = a.to_string();
                        s.push_str(&b);
                        *a = s.into();
                    }
                    (_, x) => out.push(x),
                }
            }
            *xs = out;
        }
    }
    let mut doc = Pandoc::new(blocks);
    for b in &mut doc.blocks {
        panir::VisitMut::visit_block(&mut V, b);
    }
    doc.blocks
}

// --------------------------------------------------------- operations

/// A cell's place and span along rows (`cols` false) or columns.
fn axis(c: &mut Cell, cols: bool) -> (&mut usize, &mut usize) {
    match cols {
        false => (&mut c.row, &mut c.row_span),
        true => (&mut c.col, &mut c.col_span),
    }
}

/// A cell's own alignment: `align=` in its attributes (grid_tables_x).
fn own_align(text: &str, ext: Extensions) -> Alignment {
    match ext.has(Extension::GridTablesX) {
        true => crate::table_x::cell_attrs(text).map(|a| a.1),
        false => None,
    }
    .unwrap_or(Alignment::AlignDefault)
}

impl Table {
    /// The index in `cells` of the cell that covers a place of the grid.
    pub fn cell_covering(&self, row: usize, col: usize) -> Option<usize> {
        self.cells.iter().position(|c| {
            c.row <= row && row < c.row + c.row_span && c.col <= col && col < c.col + c.col_span
        })
    }

    /// The part a row is in: its index in `parts`, and the row it begins
    /// at.
    pub fn part_of(&self, row: usize) -> Option<(usize, usize)> {
        let mut start = 0;
        for (k, p) in self.parts.iter().enumerate() {
            if row < start + p.rows {
                return Some((k, start));
            }
            start += p.rows;
        }
        None
    }

    /// Every place covered by one cell, no cell out of the grid, none
    /// crossing from one part into another.
    fn valid(&self) -> Result<(), TableError> {
        let (nr, nc) = (self.rows.len(), self.columns.len());
        if self.parts.iter().map(|p| p.rows).sum::<usize>() != nr {
            return Err(TableError::Parts);
        }
        let mut seen = vec![false; nr * nc];
        for c in &self.cells {
            if c.row_span == 0
                || c.col_span == 0
                || c.row + c.row_span > nr
                || c.col + c.col_span > nc
            {
                return Err(TableError::OutOfRange);
            }
            if self.part_of(c.row) != self.part_of(c.row + c.row_span - 1) {
                return Err(TableError::Parts);
            }
            for r in c.row..c.row + c.row_span {
                for k in c.col..c.col + c.col_span {
                    if std::mem::replace(&mut seen[r * nc + k], true) {
                        return Err(TableError::Crosses);
                    }
                }
            }
        }
        match seen.iter().all(|&s| s) {
            true => Ok(()),
            false => Err(TableError::Crosses),
        }
    }

    fn done(mut self) -> Result<Table, TableError> {
        self.cells.sort_by_key(|c| (c.row, c.col));
        self.valid()?;
        Ok(self)
    }

    /// The table with a cell's text changed (the cell covering a place),
    /// its alignment read again from it.
    pub fn set_text(&self, row: usize, col: usize, text: &str) -> Result<Table, TableError> {
        let i = self.cell_covering(row, col).ok_or(TableError::OutOfRange)?;
        let mut t = self.clone();
        t.cells[i].text = text.to_owned();
        t.cells[i].lines.clear();
        t.cells[i].align = own_align(text, t.extensions);
        t.done()
    }

    /// The table as a grid table's model: a pipe table's cells' texts as
    /// blocks that read as their inlines (as [`Table::to_grid`] writes
    /// them).
    pub fn as_grid(&self) -> Table {
        let mut t = self.clone();
        if t.kind == TableKind::Pipe {
            for c in &mut t.cells {
                c.text = block_text(&c.text, t.extensions);
            }
            t.kind = TableKind::Grid;
        }
        t
    }

    fn insert(&self, at: usize, cols: bool) -> Result<Table, TableError> {
        let n = match cols {
            false => self.rows.len(),
            true => self.columns.len(),
        };
        if at > n {
            return Err(TableError::OutOfRange);
        }
        let mut t = self.clone();
        // a cell across the new line spans it too
        for c in &mut t.cells {
            let (p, s) = axis(c, cols);
            if *p >= at {
                *p += 1;
            } else if at < *p + *s {
                *s += 1;
            }
        }
        match cols {
            false => {
                t.rows.insert(at, Row::default());
                // (the part of the row it goes before, or the last)
                let k = self
                    .part_of(at)
                    .map_or(t.parts.len().saturating_sub(1), |p| p.0);
                match t.parts.get_mut(k) {
                    Some(p) => p.rows += 1,
                    None => t.parts.push(Part {
                        kind: PartKind::Body,
                        rows: 1,
                        attrs: None,
                    }),
                }
            }
            true => t.columns.insert(
                at,
                Column {
                    align: Alignment::AlignDefault,
                    width: 0,
                },
            ),
        }
        let other = match cols {
            false => t.columns.len(),
            true => t.rows.len(),
        };
        for k in 0..other {
            let (r, c) = if cols { (k, at) } else { (at, k) };
            if t.cell_covering(r, c).is_none() {
                t.cells.push(Cell::empty(r, c));
            }
        }
        t.done()
    }

    fn delete(&self, at: usize, cols: bool) -> Result<Table, TableError> {
        let n = match cols {
            false => self.rows.len(),
            true => self.columns.len(),
        };
        if at >= n {
            return Err(TableError::OutOfRange);
        }
        if n == 1 {
            return Err(TableError::Empty);
        }
        let mut t = self.clone();
        // a cell of the line alone goes; one across it spans one less
        t.cells.retain_mut(|c| {
            let (p, s) = axis(c, cols);
            if *p == at && *s == 1 {
                return false;
            }
            if *p > at {
                *p -= 1;
            } else if at < *p + *s {
                *s -= 1;
            }
            true
        });
        match cols {
            false => {
                t.rows.remove(at);
                if let Some((k, _)) = self.part_of(at) {
                    t.parts[k].rows -= 1;
                    if t.parts[k].rows == 0 {
                        t.parts.remove(k);
                    }
                }
            }
            true => {
                t.columns.remove(at);
            }
        }
        t.done()
    }

    /// The table with the lines reordered: `order[i]` is the line now at
    /// `i`. A cell that spans lines keeps them together and in order, or
    /// the order is refused.
    fn reorder(&self, order: &[usize], cols: bool) -> Result<Table, TableError> {
        let mut new = vec![0; order.len()];
        for (i, &o) in order.iter().enumerate() {
            new[o] = i;
        }
        let mut t = self.clone();
        for c in &mut t.cells {
            let (p, s) = axis(c, cols);
            if (0..*s).any(|k| new[*p + k] != new[*p] + k) {
                return Err(TableError::Crosses);
            }
            *p = new[*p];
        }
        match cols {
            false => t.rows = order.iter().map(|&o| self.rows[o].clone()).collect(),
            true => t.columns = order.iter().map(|&o| self.columns[o].clone()).collect(),
        }
        Ok(t)
    }

    fn move_line(&self, from: usize, to: usize, cols: bool) -> Result<Table, TableError> {
        let n = match cols {
            false => self.rows.len(),
            true => self.columns.len(),
        };
        if from >= n || to >= n {
            return Err(TableError::OutOfRange);
        }
        if !cols && self.part_of(from) != self.part_of(to) {
            return Err(TableError::Parts);
        }
        let mut order: Vec<usize> = (0..n).collect();
        let x = order.remove(from);
        order.insert(to, x);
        self.reorder(&order, cols)?.done()
    }

    /// The table with an empty row before row `at` (`at` the row count:
    /// after the last), in the part of the row it goes before (or the
    /// last). A cell that spans rows across the new one spans it too.
    pub fn insert_row(&self, at: usize) -> Result<Table, TableError> {
        self.insert(at, false)
    }

    /// The table with an empty column before column `at` (or after the
    /// last), aligned by default. A cell that spans columns across the
    /// new one spans it too.
    pub fn insert_column(&self, at: usize) -> Result<Table, TableError> {
        self.insert(at, true)
    }

    /// The table without row `row`, and without the cells in it alone. A
    /// cell that spans rows across it spans one less, its text kept (one
    /// that begins in it now begins in the row after). A part left without
    /// rows goes, its attributes with it. Not the last row.
    pub fn delete_row(&self, row: usize) -> Result<Table, TableError> {
        self.delete(row, false)
    }

    /// The table without column `col`, as [`Table::delete_row`].
    pub fn delete_column(&self, col: usize) -> Result<Table, TableError> {
        self.delete(col, true)
    }

    /// The table with row `from` moved to be row `to`, within its part
    /// (else [`TableError::Parts`]). Refused if it would cut a cell that
    /// spans rows ([`TableError::Crosses`]): such a cell's rows move
    /// together or not at all.
    pub fn move_row(&self, from: usize, to: usize) -> Result<Table, TableError> {
        self.move_line(from, to, false)
    }

    /// The table with column `from` moved to be column `to`, as
    /// [`Table::move_row`].
    pub fn move_column(&self, from: usize, to: usize) -> Result<Table, TableError> {
        self.move_line(from, to, true)
    }

    /// The table with row `row` moved into the head (as its last row), the
    /// foot (as its first) or a body (from the head, the first body's
    /// first; from the foot, the last body's last), the part made if there
    /// is none, a part left without rows taken away. Refused where a cell
    /// spanning rows would be cut or cross parts.
    pub fn move_row_to(&self, row: usize, kind: PartKind) -> Result<Table, TableError> {
        let (k, _) = self.part_of(row).ok_or(TableError::OutOfRange)?;
        let from = self.parts[k].kind;
        if from == kind {
            return Ok(self.clone());
        }
        let n = self.rows.len();
        let rows_of = |kind: PartKind| -> usize {
            self.parts
                .iter()
                .filter(|p| p.kind == kind)
                .map(|p| p.rows)
                .sum()
        };
        let (head, foot) = (rows_of(PartKind::Head), rows_of(PartKind::Foot));
        // where it goes among the other rows
        let to = match (from, kind) {
            (_, PartKind::Head) => head,
            (_, PartKind::Foot) => n - 1 - foot,
            (PartKind::Head, _) => head - 1,
            _ => n - foot,
        };
        let mut order: Vec<usize> = (0..n).collect();
        order.remove(row);
        order.insert(to, row);
        let mut t = self.reorder(&order, false)?;
        // the parts: one row less in its own, one more in the other
        t.parts[k].rows -= 1;
        let blank = |kind| Part {
            kind,
            rows: 0,
            attrs: None,
        };
        let target = match (from, kind) {
            (_, PartKind::Head) => {
                if t.parts.first().map(|p| p.kind) != Some(PartKind::Head) {
                    t.parts.insert(0, blank(PartKind::Head));
                }
                0
            }
            (_, PartKind::Foot) => {
                if t.parts.last().map(|p| p.kind) != Some(PartKind::Foot) {
                    t.parts.push(blank(PartKind::Foot));
                }
                t.parts.len() - 1
            }
            (PartKind::Head, _) => match t.parts.iter().position(|p| p.kind == PartKind::Body) {
                Some(b) => b,
                None => {
                    t.parts.insert(1, blank(PartKind::Body));
                    1
                }
            },
            _ => match t.parts.iter().rposition(|p| p.kind == PartKind::Body) {
                Some(b) => b,
                None => {
                    let at = t.parts.len() - 1;
                    t.parts.insert(at, blank(PartKind::Body));
                    at
                }
            },
        };
        t.parts[target].rows += 1;
        t.parts.retain(|p| p.rows > 0);
        t.done()
    }

    /// The table with the cells of a rectangle (`rows` by `cols` from
    /// `row`, `col`) merged into one: its text the texts that are not
    /// empty, in reading order (row by row, left to right), each a
    /// paragraph of its own (a blank line between). Refused where a cell
    /// that spans rows or columns is partly in it ([`TableError::Crosses`])
    /// or where it crosses parts ([`TableError::Parts`]). A pipe table's
    /// texts are made blocks first ([`Table::as_grid`]).
    pub fn merge(
        &self,
        row: usize,
        col: usize,
        rows: usize,
        cols: usize,
    ) -> Result<Table, TableError> {
        let (nr, nc) = (self.rows.len(), self.columns.len());
        if rows == 0 || cols == 0 || row + rows > nr || col + cols > nc {
            return Err(TableError::OutOfRange);
        }
        if self.part_of(row) != self.part_of(row + rows - 1) {
            return Err(TableError::Parts);
        }
        let mut t = self.as_grid();
        let inside = |c: &Cell| {
            c.row >= row
                && c.row + c.row_span <= row + rows
                && c.col >= col
                && c.col + c.col_span <= col + cols
        };
        let meets = |c: &Cell| {
            c.row < row + rows
                && row < c.row + c.row_span
                && c.col < col + cols
                && col < c.col + c.col_span
        };
        if t.cells.iter().any(|c| meets(c) && !inside(c)) {
            return Err(TableError::Crosses);
        }
        let (taken, kept): (Vec<Cell>, Vec<Cell>) = t.cells.into_iter().partition(|c| inside(c));
        let texts: Vec<&Cell> = taken.iter().filter(|c| !c.text.is_empty()).collect();
        let mut cell = Cell {
            row,
            col,
            row_span: rows,
            col_span: cols,
            text: texts
                .iter()
                .map(|c| c.text.as_str())
                .collect::<Vec<_>>()
                .join("\n\n"),
            lines: match texts.as_slice() {
                [one] => one.lines.clone(),
                _ => Vec::new(),
            },
            align: Alignment::AlignDefault,
        };
        cell.align = own_align(&cell.text, t.extensions);
        t.cells = kept;
        t.cells.push(cell);
        t.done()
    }

    /// The table with the cell that covers a place split into cells of one
    /// row and column: its text in the first (its top left), the others
    /// empty.
    pub fn split(&self, row: usize, col: usize) -> Result<Table, TableError> {
        let i = self.cell_covering(row, col).ok_or(TableError::OutOfRange)?;
        let mut t = self.clone();
        let c = t.cells[i].clone();
        for r in c.row..c.row + c.row_span {
            for k in c.col..c.col + c.col_span {
                if (r, k) != (c.row, c.col) {
                    t.cells.push(Cell::empty(r, k));
                }
            }
        }
        t.cells[i].row_span = 1;
        t.cells[i].col_span = 1;
        t.done()
    }

    /// The table with column `col` aligned so.
    pub fn set_align(&self, col: usize, align: Alignment) -> Result<Table, TableError> {
        let mut t = self.clone();
        t.columns.get_mut(col).ok_or(TableError::OutOfRange)?.align = align;
        Ok(t)
    }
}

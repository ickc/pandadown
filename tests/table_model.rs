//! The table model (`pandadown::table`): each table of a document read as
//! cells that keep their source text, and written back as a grid table
//! (or a pipe table, where it fits one), on the test inputs, on pandoc's
//! own test tables and on random tables:
//!
//! - written in its place, the document reads as the same AST;
//! - the writer's layout is a fixed point: what it writes is read and
//!   written again byte for byte;
//! - a cell's text changed in the model changes no other cell's text;
//! - the operations keep every cell's text but what they delete.
//!
//! DESIGN.md, "The table model".

use std::fs;

use pandadown::panir::{self, Pandoc};
use pandadown::table::{self, PartKind, Table, TableError, TableKind};
use pandadown::{Extensions, Options};
use serde::Deserialize;

#[path = "common/expected.rs"]
mod expected;
#[path = "common/random_table.rs"]
mod random_table;

#[derive(Deserialize)]
struct Suite {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    format: String,
    markdown: String,
}

fn test_inputs() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for p in expected::files() {
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
        out.extend(suite.cases.into_iter().map(|c| (c.format, c.markdown)));
    }
    out
}

/// The document with adjacent `Str`s merged (a backslash's character is a
/// `Str` of its own: the same text).
fn merge_strs(mut doc: Pandoc) -> Pandoc {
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
    for b in &mut doc.blocks {
        panir::VisitMut::visit_block(&mut V, b);
    }
    doc
}

/// The document's tables' widths taken out (`ColWidthDefault`).
fn without_widths(mut doc: Pandoc) -> Pandoc {
    struct V;
    impl panir::VisitMut for V {
        fn visit_block(&mut self, b: &mut panir::Block) {
            if let panir::Block::Table(t) = b {
                for c in &mut t.col_specs {
                    c.width = panir::ColWidth::ColWidthDefault;
                }
            }
            panir::walk_block(self, b);
        }
    }
    for b in &mut doc.blocks {
        panir::VisitMut::visit_block(&mut V, b);
    }
    doc
}

fn read(text: &str, ext: Extensions) -> Pandoc {
    merge_strs(pandadown::parse_with(text, &Options::new(ext)))
}

fn replaced(doc: &str, t: &Table, with: &str) -> String {
    format!("{}{with}{}", &doc[..t.range.start], &doc[t.range.end..])
}

/// The table at the same place in another text (the first that begins
/// where `t` begins).
fn again(text: &str, t: &Table, ext: Extensions) -> Option<Table> {
    table::tables(text, &Options::new(ext))
        .into_iter()
        .find(|u| u.range.start == t.range.start)
}

/// What can go wrong with a table, by name.
#[derive(Debug, Default)]
struct Tally {
    tables: usize,
    grid: usize,
    pipe: usize,
    fits: usize,
    edits: usize,
    /// (what failed, the document, and why)
    bad: Vec<(&'static str, String, String)>,
    /// written as a grid, the AST differs only in widths: (grid tables,
    /// pipe tables)
    widths: (usize, usize),
    /// the known limits met (`limit`)
    limits: usize,
}

impl Tally {
    fn fail(&mut self, what: &'static str, doc: &str, why: String) {
        self.bad.push((what, doc.to_owned(), why));
    }

    fn report(&self, name: &str) {
        eprintln!(
            "{name}: {} tables ({} grid, {} pipe), {} fit a pipe table, {} cells edited; \
             widths alone differ in {} grid and {} pipe tables; {} known limits; {} failures",
            self.tables,
            self.grid,
            self.pipe,
            self.fits,
            self.edits,
            self.widths.0,
            self.widths.1,
            self.limits,
            self.bad.len()
        );
        // (private documents: what failed, not their text)
        if std::env::var("PANDADOWN_QUIET").is_ok() {
            let mut kinds: Vec<&str> = self.bad.iter().map(|b| b.0).collect();
            kinds.sort();
            kinds.dedup();
            for k in kinds {
                let n = self.bad.iter().filter(|b| b.0 == k).count();
                eprintln!("-- {k}: {n}");
            }
            return;
        }
        for (what, doc, why) in self.bad.iter().take(10) {
            eprintln!("-- {what}: {why}\n{doc:?}");
        }
    }
}

/// The properties, for every table of `doc`.
fn check(doc: &str, ext: Extensions, tally: &mut Tally) {
    let ast = read(doc, ext);
    for t in table::tables(doc, &Options::new(ext)) {
        tally.tables += 1;
        match t.kind {
            TableKind::Grid => tally.grid += 1,
            TableKind::Pipe => tally.pipe += 1,
        }
        check_one(doc, ext, &ast, &t, tally);
    }
}

/// What the writers cannot keep (DESIGN.md, "The table model"): a pipe
/// table's cell whose text begins or ends with white space other than a
/// space or a tab (a no-break space), which a grid table's cell loses;
/// one that `Table::grid_misfits` names (an image alone, `---` alone).
fn limit(t: &Table) -> Option<&'static str> {
    if !t.grid_misfits().is_empty() {
        return Some("a pipe cell that reads otherwise in a grid table");
    }
    let edge = |c: Option<char>| c.is_some_and(|c| c.is_whitespace() && c != ' ' && c != '\t');
    let space = t.kind == TableKind::Pipe
        && t.cells
            .iter()
            .any(|c| edge(c.text.chars().next()) || edge(c.text.chars().next_back()));
    space.then_some("white space at a pipe cell's edge")
}

fn check_one(doc: &str, ext: Extensions, ast: &Pandoc, t: &Table, tally: &mut Tally) {
    if limit(t).is_some() {
        tally.limits += 1;
        return;
    }
    // written as a grid table, in its place: the same AST
    let grid = t.to_grid();
    let new = replaced(doc, t, &grid);
    let back = read(&new, ext);
    if &back != ast {
        if without_widths(back.clone()) == without_widths(ast.clone()) {
            match t.kind {
                TableKind::Grid => tally.widths.0 += 1,
                TableKind::Pipe => tally.widths.1 += 1,
            }
        } else {
            tally.fail("same AST (grid)", doc, format!("written as\n{new}"));
            return;
        }
    }
    // the layout is a fixed point
    let Some(u) = again(&new, t, ext) else {
        tally.fail("read again", doc, format!("no table in\n{new}"));
        return;
    };
    if u.to_grid() != grid {
        tally.fail(
            "fixed point",
            doc,
            format!("written as\n{grid}\nthen as\n{}", u.to_grid()),
        );
        return;
    }
    if u.range != (t.range.start..t.range.start + grid.len()) {
        tally.fail("range", doc, format!("{:?} in\n{new}", u.range));
    }
    // each cell's text changed alone: no other cell's changes
    for i in 0..u.cells.len() {
        let mut v = u.clone();
        v.cells[i].text = "changed *x*".into();
        let changed = replaced(&new, &u, &v.to_grid());
        let Some(w) = again(&changed, &u, ext) else {
            tally.fail("edit", doc, format!("no table in\n{changed}"));
            return;
        };
        tally.edits += 1;
        let texts = |t: &Table| -> Vec<(usize, usize, String)> {
            t.cells
                .iter()
                .map(|c| (c.row, c.col, c.text.clone()))
                .collect()
        };
        let mut want = texts(&u);
        want[i].2 = "changed *x*".into();
        if texts(&w) != want {
            tally.fail("edit", doc, format!("cell {i} changed:\n{changed}"));
            return;
        }
    }
    // a pipe table where it fits one: the same AST, and a fixed point
    if let Ok(pipe) = t.to_pipe() {
        tally.fits += 1;
        let new = replaced(doc, t, &pipe);
        let back = read(&new, ext);
        if without_widths(back) != without_widths(ast.clone()) {
            tally.fail("same AST (pipe)", doc, format!("written as\n{new}"));
            return;
        }
        match again(&new, t, ext).map(|u| u.to_pipe()) {
            Some(Ok(p)) if p == pipe => {}
            other => tally.fail("pipe fixed point", doc, format!("{pipe}\nthen {other:?}")),
        }
    }
}

/// Every table of every test input, in pfm (and pfm without grid_tables_x
/// and table_captions_x, pandoc's reading of grid tables).
#[test]
fn test_inputs_tables() {
    let inputs = test_inputs();
    for (name, ext) in [
        ("pfm", Extensions::from_format("pfm").unwrap()),
        (
            "pfm-grid_tables_x-table_captions_x",
            Extensions::from_format("pfm-grid_tables_x-table_captions_x").unwrap(),
        ),
        // (widths from the drawing, as pandoc reads them: realigned, they
        // change where a column is widened; counted, not failed)
        (
            "pfm-table_width_attributes",
            Extensions::from_format("pfm-table_width_attributes").unwrap(),
        ),
    ] {
        let mut tally = Tally::default();
        for (_, text) in &inputs {
            check(text, ext, &mut tally);
        }
        tally.report(name);
        assert!(tally.bad.is_empty(), "{name}: {} failed", tally.bad.len());
    }
}

// ------------------------------------------------------- operations

use random_table::{ALIGNS, Rng, TEXTS, pfm, random_table};

fn one(text: &str) -> Table {
    let ts = table::tables(text, &Options::new(pfm()));
    assert_eq!(ts.len(), 1, "{text}");
    ts.into_iter().next().unwrap()
}

/// The cells as (row, col, rows, cols, text).
fn layout(t: &Table) -> Vec<(usize, usize, usize, usize, &str)> {
    t.cells
        .iter()
        .map(|c| (c.row, c.col, c.row_span, c.col_span, c.text.as_str()))
        .collect()
}

/// A table of two head rows and three body rows, `a` spanning two rows,
/// `d` two columns.
const SAMPLE: &str = "\
+---+---+---+
| a | b | c |
|   +---+---+
|   | d     |
+===+===+===+
| e | f | g |
+---+---+---+
| h | i | j |
+---+---+---+
| k | l | m |
+---+---+---+
";

#[test]
fn reading() {
    let t = one(SAMPLE);
    assert_eq!(t.kind, TableKind::Grid);
    assert_eq!(
        t.parts.iter().map(|p| (p.kind, p.rows)).collect::<Vec<_>>(),
        [(PartKind::Head, 2), (PartKind::Body, 3)]
    );
    assert_eq!(
        layout(&t)[..4],
        [
            (0, 0, 2, 1, "a"),
            (0, 1, 1, 1, "b"),
            (0, 2, 1, 1, "c"),
            (1, 1, 1, 2, "d"),
        ]
    );
    // each line of a cell's text, where it is
    let d = &t.cells[3];
    assert_eq!(&SAMPLE[d.lines[0].clone()], "d");
    // the layout is the writer's: written back byte for byte
    assert_eq!(t.to_grid() + "\n", SAMPLE);
    // a pipe table: one line of inlines a cell, escapes kept (a `|` in
    // code too ends a cell, as in commonmark_x, unless escaped)
    let p = one("| a | b \\| c |\n|:--|--:|\n| `x\\|y` | *e* |\n");
    assert_eq!(p.kind, TableKind::Pipe);
    assert_eq!(
        layout(&p),
        [
            (0, 0, 1, 1, "a"),
            (0, 1, 1, 1, "b \\| c"),
            (1, 0, 1, 1, "`x\\|y`"),
            (1, 1, 1, 1, "*e*"),
        ]
    );
    assert_eq!(
        p.to_grid(),
        "+-------+--------+\n| a     | b \\| c |\n+:======+=======:+\n| `x|y` | *e*    |\n+-------+--------+"
    );
    assert_eq!(
        p.to_pipe().unwrap(),
        "| a      | b \\| c |\n|:-------|-------:|\n| `x\\|y` | *e*    |"
    );
    let p = one("| a | b |\n|---|---|\n| `x|y` | *e* |\n");
    assert_eq!(layout(&p)[2..], [(1, 0, 1, 1, "`x"), (1, 1, 1, 1, "y`")]);
}

/// Where a pipe table's cell would begin a block in a grid table's, a
/// backslash keeps it inline.
#[test]
fn pipe_cells_as_blocks() {
    let p = one("| a | b |\n|---|---|\n| # x | 1. y |\n| - z | > q |\n");
    let g = p.as_grid();
    let texts: Vec<&str> = g.cells.iter().map(|c| c.text.as_str()).collect();
    assert_eq!(texts, ["a", "b", "\\# x", "1\\. y", "\\- z", "\\> q"]);
    let doc = |s: &str| merge_strs(pandadown::parse(s, pfm()));
    assert_eq!(
        doc(&p.to_grid()),
        doc("| a | b |\n|---|---|\n| # x | 1. y |\n| - z | > q |\n")
    );
    // raw TeX alone: after a space (at a line's start it is a block)
    let p = one("| a |\n|---|\n| \\checkmark |\n");
    assert_eq!(p.as_grid().cells[1].text, " \\checkmark");
    assert_eq!(doc(&p.to_grid()), doc("| a |\n|---|\n| \\checkmark |\n"));
    assert!(p.grid_misfits().is_empty());
    // what nothing keeps inline, named: an image alone (a figure in a grid
    // table's cell), `---` alone (smart's em dash; a rule there)
    let p = one("| a | b | c |\n|---|---|---|\n| ![i](u) | --- | x |\n");
    assert_eq!(p.grid_misfits(), [(1, 0), (1, 1)]);
}

#[test]
fn pipe_misfits() {
    use pandadown::table::Misfit;
    let t = one(SAMPLE);
    assert_eq!(t.pipe_misfit(), Some(Misfit::HeadRows(2)));
    let t = one("+---+---+\n| a | b |\n+===+===+\n| c     |\n+---+---+\n");
    assert_eq!(t.pipe_misfit(), Some(Misfit::Merged { row: 1, col: 0 }));
    let t = one("+---+\n| a |\n| b |\n+---+\n");
    assert_eq!(t.pipe_misfit(), Some(Misfit::Lines { row: 0, col: 0 }));
    let t = one("+-----+\n| # a |\n+-----+\n");
    assert_eq!(t.pipe_misfit(), Some(Misfit::NotInline { row: 0, col: 0 }));
    let t = one("+---+\n| a |\n+===+\n| b |\n+===+\n| c |\n+===+\n");
    assert_eq!(t.pipe_misfit(), Some(Misfit::Foot));
    // no head (a pipe table's row of empty cells is a head, as in
    // commonmark_x), or a grid table's head of empty cells (none)
    let t = one("+---+---+\n| a | b |\n+---+---+\n");
    assert_eq!(t.pipe_misfit(), Some(Misfit::NoHead));
    let t = one("+---+---+\n|   |   |\n+===+===+\n| a | b |\n+---+---+\n");
    assert_eq!(t.pipe_misfit(), Some(Misfit::NoHead));
    // a pipe table's head of empty cells: no grid table's
    let t = one("|   |   |\n|---|---|\n| a | b |\n");
    assert_eq!(t.grid_misfits(), [(0, 0), (0, 1)]);
}

/// Each operation, and what it does with a cell that spans what it cuts.
#[test]
fn operations() {
    let t = one(SAMPLE);
    // a row inserted inside `a`'s rows: `a` spans it too
    let u = t.insert_row(1).unwrap();
    assert_eq!(
        layout(&u)[..4],
        [
            (0, 0, 3, 1, "a"),
            (0, 1, 1, 1, "b"),
            (0, 2, 1, 1, "c"),
            (1, 1, 1, 1, ""),
        ]
    );
    assert_eq!(u.parts[0].rows, 3);
    // a column inserted inside `d`'s columns: `d` spans it too
    let u = t.insert_column(2).unwrap();
    assert!(layout(&u).contains(&(1, 1, 1, 3, "d")));
    assert!(layout(&u).contains(&(0, 2, 1, 1, "")));
    // the row `a` begins in deleted: `a` stays, one row shorter
    let u = t.delete_row(0).unwrap();
    assert_eq!(layout(&u)[..2], [(0, 0, 1, 1, "a"), (0, 1, 1, 2, "d")]);
    // a column under `d` deleted: `d` one column narrower
    let u = t.delete_column(2).unwrap();
    assert_eq!(
        layout(&u)[..3],
        [(0, 0, 2, 1, "a"), (0, 1, 1, 1, "b"), (1, 1, 1, 1, "d")]
    );
    // moving a row: within its part, and not through a merged cell
    assert_eq!(t.move_row(0, 1), Err(TableError::Crosses));
    assert_eq!(
        t.move_row(2, 3).map(|u| u.cells[4].text.clone()),
        Ok("h".into())
    );
    assert_eq!(t.move_row(2, 0), Err(TableError::Parts));
    assert_eq!(t.move_column(2, 1), Err(TableError::Crosses));
    let u = t.move_column(0, 2).unwrap();
    assert_eq!(
        layout(&u)[..3],
        [(0, 0, 1, 1, "b"), (0, 1, 1, 1, "c"), (0, 2, 2, 1, "a")]
    );
    // merging: the texts in reading order, a paragraph each
    let u = t.merge(2, 0, 2, 2).unwrap();
    assert!(layout(&u).contains(&(2, 0, 2, 2, "e\n\nf\n\nh\n\ni")));
    assert_eq!(
        t.merge(2, 2, 1, 1).map(|u| u.cells.len()),
        Ok(t.cells.len())
    );
    assert_eq!(t.merge(1, 1, 1, 1), Err(TableError::Crosses));
    assert_eq!(t.merge(0, 1, 2, 1), Err(TableError::Crosses));
    assert_eq!(t.merge(1, 0, 2, 1), Err(TableError::Parts));
    // splitting: the text in the top left
    let u = t.split(1, 0).unwrap();
    assert_eq!(layout(&u)[..2], [(0, 0, 1, 1, "a"), (0, 1, 1, 1, "b")]);
    assert!(layout(&u).contains(&(1, 0, 1, 1, "")));
    // alignment
    let u = t.set_align(1, panir::Alignment::AlignRight).unwrap();
    assert!(u.to_grid().contains("+===+==:+===+"));
    // rows between parts: the head's last into the body, a body row into
    // the foot and the head
    let u = t.move_row_to(4, PartKind::Foot).unwrap();
    assert_eq!(
        u.parts.iter().map(|p| (p.kind, p.rows)).collect::<Vec<_>>(),
        [
            (PartKind::Head, 2),
            (PartKind::Body, 2),
            (PartKind::Foot, 1)
        ]
    );
    let u = t.move_row_to(3, PartKind::Head).unwrap();
    assert_eq!(layout(&u)[4], (2, 0, 1, 1, "h"));
    assert_eq!(u.parts[0].rows, 3);
    assert_eq!(t.move_row_to(1, PartKind::Body), Err(TableError::Parts));
    let u = t
        .split(0, 0)
        .unwrap()
        .move_row_to(1, PartKind::Body)
        .unwrap();
    assert_eq!(u.parts[0].rows, 1);
    // what cannot be
    assert_eq!(t.insert_row(9), Err(TableError::OutOfRange));
    assert_eq!(
        one("+---+\n| a |\n+---+\n").delete_row(0),
        Err(TableError::Empty)
    );
    // each result written and read back is itself
    for u in [
        t.insert_row(1),
        t.insert_column(2),
        t.delete_row(0),
        t.merge(2, 0, 2, 2),
        t.move_row_to(4, PartKind::Foot),
    ] {
        let u = u.unwrap();
        let v = one(&(u.to_grid() + "\n"));
        assert_eq!(layout(&v), layout(&u), "{}", u.to_grid());
    }
}

// ------------------------------------------------------- random tables

/// The layout a table's text reads back as: its cells, and its parts'
/// and rows' attributes (an empty head row first where the writer needs
/// one).
type Shape = (
    Vec<(usize, usize, usize, usize, String)>,
    Vec<(PartKind, usize, Option<String>)>,
    Vec<Option<String>>,
);

fn shape(t: &Table) -> Shape {
    let rows =
        |k: PartKind| -> usize { t.parts.iter().filter(|p| p.kind == k).map(|p| p.rows).sum() };
    let bodies = t
        .parts
        .iter()
        .filter(|p| p.kind == PartKind::Body && p.rows > 0)
        .count();
    let shift = usize::from(rows(PartKind::Head) == 0 && (rows(PartKind::Foot) > 0 || bodies > 1));
    let mut cells: Vec<_> = (0..shift * t.columns.len())
        .map(|c| (0, c, 1, 1, String::new()))
        .collect();
    cells.extend(
        t.cells
            .iter()
            .map(|c| (c.row + shift, c.col, c.row_span, c.col_span, c.text.clone())),
    );
    let mut parts: Vec<_> = (0..shift).map(|_| (PartKind::Head, 1, None)).collect();
    parts.extend(
        t.parts
            .iter()
            .filter(|p| p.rows > 0)
            .map(|p| (p.kind, p.rows, p.attrs.as_ref().map(|a| a.text.clone()))),
    );
    let mut rows: Vec<_> = (0..shift).map(|_| None).collect();
    rows.extend(
        t.rows
            .iter()
            .map(|r| r.attrs.as_ref().map(|a| a.text.clone())),
    );
    (cells, parts, rows)
}

/// The table written, in a document of its own (in a block quote, if its
/// prefix says so), read back.
fn written(t: &Table) -> (String, Option<Table>) {
    let doc = format!("{}{}\n", t.prefix, t.to_grid());
    let mut ts = table::tables(&doc, &Options::new(t.extensions));
    let u = (ts.len() == 1).then(|| ts.remove(0));
    (doc, u)
}

fn random_check(t: &Table, rng: &mut Rng) -> Result<(), String> {
    if t.kind == TableKind::Pipe {
        // as a grid table: its texts made blocks, it reads as the pipe
        // table does
        // (an operation may have made it one no pipe table can be)
        let g = t.as_grid();
        if let (Ok(pipe), true) = (t.to_pipe(), t.grid_misfits().is_empty()) {
            let pipe = format!("{}{pipe}\n", t.prefix);
            let (doc, _) = written(&g);
            if read(&pipe, t.extensions) != read(&doc, t.extensions) {
                return Err(format!("a pipe table:\n{pipe}\nas a grid table:\n{doc}"));
            }
        }
        return random_check(&g, rng);
    }
    let (doc, u) = written(t);
    let Some(u) = u else {
        return Err(format!("not one table:\n{doc}"));
    };
    if shape(&u) != shape(t) {
        return Err(format!(
            "read back otherwise:\n{doc}\n{:?}\n{:?}",
            shape(&u),
            shape(t)
        ));
    }
    let grid = t.to_grid();
    if u.to_grid() != grid {
        return Err(format!("not a fixed point:\n{grid}\n{}", u.to_grid()));
    }
    // a cell's text changed alone
    let i = rng.below(u.cells.len());
    let mut v = u.clone();
    v.cells[i].text = TEXTS[rng.below(TEXTS.len())].to_owned();
    let (doc2, w) = written(&v);
    if w.as_ref().map(shape) != Some(shape(&v)) {
        return Err(format!("cell {i} changed, read back otherwise:\n{doc2}"));
    }
    // a pipe table where it fits one reads as the grid table does
    if let Ok(pipe) = t.to_pipe() {
        let p = format!("{}{pipe}\n", t.prefix);
        if read(&p, t.extensions) != read(&doc, t.extensions) {
            return Err(format!("as a pipe table:\n{p}\nas a grid table:\n{doc}"));
        }
    }
    Ok(())
}

/// The non-empty texts of a table's cells, sorted.
fn texts(t: &Table) -> Vec<String> {
    let mut v: Vec<String> = t
        .cells
        .iter()
        .filter(|c| !c.text.is_empty())
        .map(|c| c.text.clone())
        .collect();
    v.sort();
    v
}

/// A random operation: what it is, and its result.
fn random_op(t: &Table, rng: &mut Rng) -> (&'static str, Result<Table, TableError>) {
    let (nr, nc) = (t.rows.len(), t.columns.len());
    let (r, c) = (rng.below(nr + 1), rng.below(nc + 1));
    match rng.below(10) {
        0 => ("insert_row", t.insert_row(r)),
        1 => ("insert_column", t.insert_column(c)),
        2 => ("delete_row", t.delete_row(r)),
        3 => ("delete_column", t.delete_column(c)),
        4 => ("move_row", t.move_row(r, rng.below(nr))),
        5 => ("move_column", t.move_column(c, rng.below(nc))),
        6 => (
            "merge",
            t.merge(r, c, 1 + rng.below(nr.max(1)), 1 + rng.below(nc.max(1))),
        ),
        7 => ("split", t.split(r, c)),
        8 => ("set_align", t.set_align(c, ALIGNS[rng.below(4)])),
        _ => {
            let k = [PartKind::Head, PartKind::Body, PartKind::Foot][rng.below(3)];
            ("move_row_to", t.move_row_to(r, k))
        }
    }
}

/// Random tables: read back as written, a fixed point, a cell's change
/// its own, a pipe table where one fits read alike; random operations on
/// them keep every text (but a deleted row's or column's) and give tables
/// that read back as they are. `PANDADOWN_RANDOM=n` for more (default
/// 2000).
#[test]
fn random_tables() {
    let n: usize = std::env::var("PANDADOWN_RANDOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2000);
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    let mut bad = Vec::new();
    let (mut ops, mut done, mut fits) = (0, 0, 0);
    for _ in 0..n {
        let mut t = random_table(&mut rng);
        fits += usize::from(t.to_pipe().is_ok());
        if let Err(e) = random_check(&t, &mut rng) {
            bad.push(e);
            continue;
        }
        for _ in 0..1 + rng.below(4) {
            let (name, u) = random_op(&t, &mut rng);
            ops += 1;
            let Ok(u) = u else { continue };
            done += 1;
            let deletes = name.starts_with("delete");
            let joined = name == "merge";
            // (a merge makes a pipe table's texts blocks first)
            let a = match joined {
                true => texts(&t.as_grid()),
                false => texts(&t),
            };
            let b = texts(&u);
            let kept = match (deletes, joined) {
                (true, _) => b.iter().all(|x| a.contains(x)),
                (_, true) => {
                    let all = |v: &[String]| {
                        let mut s: Vec<String> = v
                            .iter()
                            .flat_map(|x| x.split("\n\n"))
                            .map(str::to_owned)
                            .collect();
                        s.sort();
                        s
                    };
                    all(&a) == all(&b)
                }
                _ => a == b,
            };
            if !kept {
                bad.push(format!(
                    "{name} lost text:\n{}\n{}",
                    t.to_grid(),
                    u.to_grid()
                ));
                break;
            }
            if let Err(e) = random_check(&u, &mut rng) {
                bad.push(format!("after {name}: {e}"));
                break;
            }
            t = u;
        }
    }
    eprintln!("{n} random tables ({fits} fit a pipe table), {ops} operations, {done} done");
    for b in bad.iter().take(5) {
        eprintln!("--\n{b}");
    }
    assert!(bad.is_empty(), "{} failed", bad.len());
}

/// pandoc's own test tables (as `examples/table_roundtrip` takes them:
/// each table of pandoc's JSON of its test files, written as pfm), and
/// the properties on that text. The JSON files are made from pandoc's
/// tests (GPL: fetched, never committed): `PANDADOWN_TABLE_JSON=DIR`.
#[test]
#[ignore]
fn pandoc_test_tables() {
    fn tables(bs: &[panir::Block], out: &mut Vec<panir::Block>) {
        for b in bs {
            match b {
                panir::Block::Table(_) => out.push(b.clone()),
                panir::Block::Div(d) => tables(&d.content, out),
                panir::Block::BlockQuote(x) => tables(x, out),
                panir::Block::Figure(f) => tables(&f.content, out),
                _ => {}
            }
        }
    }
    let dir = std::env::var("PANDADOWN_TABLE_JSON").expect("PANDADOWN_TABLE_JSON=DIR");
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    for (name, ext) in [
        ("pfm", pfm()),
        (
            "pfm-table_width_attributes",
            Extensions::from_format("pfm-table_width_attributes").unwrap(),
        ),
    ] {
        let mut tally = Tally::default();
        let mut written = 0;
        for f in &files {
            let doc = panir::from_str(&fs::read_to_string(f).unwrap()).unwrap();
            let mut ts = Vec::new();
            tables(&doc.blocks, &mut ts);
            for t in ts {
                let text = pandadown::to_markdown(&Pandoc::new(vec![t]), ext);
                written += 1;
                check(&text, ext, &mut tally);
            }
        }
        eprintln!("{written} tables written by pfm's writer");
        tally.report(name);
        assert!(tally.bad.is_empty(), "{name}: {} failed", tally.bad.len());
    }
}

/// Real documents, read in place (`PANDADOWN_REAL=DIR:DIR...`, their
/// `.md` and `.txt` files, symbolic links not followed): every table's
/// properties, counts only (`PANDADOWN_QUIET` keeps the text out of the
/// report).
#[test]
#[ignore]
fn real_documents() {
    fn walk(d: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
        let Ok(rd) = fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            let p = e.path();
            if ft.is_dir() {
                walk(&p, out);
            } else if ft.is_file() && p.extension().is_some_and(|x| x == "md" || x == "txt") {
                out.push(p);
            }
        }
    }
    let dirs = std::env::var("PANDADOWN_REAL").expect("PANDADOWN_REAL=DIR:DIR...");
    let mut files = Vec::new();
    for d in dirs.split(':') {
        walk(std::path::Path::new(d), &mut files);
    }
    let mut tally = Tally::default();
    let mut read = 0;
    for f in &files {
        let Ok(text) = fs::read_to_string(f) else {
            continue;
        };
        read += 1;
        check(&text, pfm(), &mut tally);
    }
    eprintln!("{read} files");
    tally.report("pfm");
    assert!(tally.bad.is_empty(), "{} failed", tally.bad.len());
}

// ------------------------------------------------- the writer's tables

/// The markdown writer draws tables as the model does (the same code,
/// `write_table`): every table of the writer's text, read as a model, is
/// written back by the model byte for byte; and the reverse, a table the
/// model wrote after an edit (a row added, a column centred) is left as
/// it is by the writer (where the model keeps no column wider than its
/// cells need). On every table of the test inputs, in pfm and the
/// CommonMark family.
#[test]
fn writer_and_model_agree() {
    let inputs = test_inputs();
    let (mut tables, mut edited) = (0, 0);
    let mut bad = Vec::new();
    for fmt in ["pfm", "commonmark_x", "gfm"] {
        let ext = Extensions::from_format(fmt).unwrap();
        let opts = Options::new(ext);
        for (_, text) in &inputs {
            if !text.contains('|') {
                continue;
            }
            let written = pandadown::to_markdown(&pandadown::parse(text, ext), ext);
            for t in table::tables(&written, &opts) {
                tables += 1;
                let drawn = &written[t.range.clone()];
                let model = match t.kind {
                    TableKind::Pipe => t.to_pipe().unwrap_or_default(),
                    TableKind::Grid => t.to_grid(),
                };
                if model != drawn {
                    bad.push(format!("{fmt}: the model rewrote\n{drawn}\n-- as\n{model}"));
                    continue;
                }
                // an edit in the model, then the writer
                let Ok(mut e) = t
                    .insert_row(t.rows.len())
                    .and_then(|e| e.set_align(0, panir::Alignment::AlignCenter))
                else {
                    continue;
                };
                // (the model keeps a column as wide as its source drew it,
                // so that an edit moves no other column; the writer knows
                // no drawn width: compared where none is kept)
                for c in &mut e.columns {
                    c.width = 0;
                }
                let model = match e.kind {
                    TableKind::Pipe => e.to_pipe().unwrap_or_default(),
                    TableKind::Grid => e.to_grid(),
                };
                let doc = replaced(&written, &t, &model);
                let again = pandadown::to_markdown(&pandadown::parse(&doc, ext), ext);
                edited += 1;
                if again != doc {
                    bad.push(format!(
                        "{fmt}: the writer rewrote\n{model}\n-- in\n{again}"
                    ));
                }
            }
        }
    }
    eprintln!(
        "writer and model: {tables} tables, {edited} edited, {} differ",
        bad.len()
    );
    assert!(bad.is_empty(), "{}", bad[..bad.len().min(5)].join("\n\n"));
}

/// A grid table whose borders trace a cell where an earlier one already
/// is: the reader drops that cell, as pandoc does, so its text is in no
/// cell; the model, which writes the table back, leaves the table alone
/// (an edit would lose the text).
#[test]
fn a_grid_table_with_a_dropped_cell_is_not_modelled() {
    let crooked = "+---+---+---+\n| a | b | c 中\n+-------+---+\n| d |中e | f||\n+---+---+---+\n";
    let ext = Extensions::from_format("pfm").unwrap();
    assert!(table::tables(crooked, &Options::new(ext)).is_empty());
    // a well-formed one is
    let fine = "+---+---+\n| a | b |\n+---+---+\n";
    assert_eq!(table::tables(fine, &Options::new(ext)).len(), 1);
}

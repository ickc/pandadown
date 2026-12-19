//! pfm's grid tables (markdown's `grid_tables`): a port of the
//! `gridtables` package (0.1.1.0, MIT, © Posit Software) that pandoc
//! reads them with. Cells are traced from their corners along their
//! borders, so they may span rows and columns; a line of `=` ends the
//! header (and, as the table's last separator, begins the footer); colons
//! on the first line or on the header's line set alignments. A step budget
//! bounds the tracing (pandoc's is unbounded); the spec is
//! `tests/data/pandoc/grid_tables.md`.
//!
//! grid_tables_x (pfm's): more lines of `=` between the header and the
//! footer begin bodies, and `{...}` after the top border, a line of `=`
//! or a row's first line gives the attributes of the part that begins
//! below it, or of the row (`tests/data/pandoc/grid_tables_x.md`).

use std::collections::{BTreeMap, BTreeSet, HashMap};

use crate::attrs::{Attributes, parse_attributes};
use crate::block::Align;
use crate::widths::{char_width, wide};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum G {
    C(char),
    /// padding after a wide character
    Wp,
    /// past the end of a short line
    Missing,
}

/// A grid table, as `gridtables`' `ArrayTable`: its rows of cells (the
/// cells that begin in each row), the header's and the footer's rows,
/// and each column's alignment and width in characters.
#[derive(Debug)]
pub(crate) struct GridTable {
    pub rows: Vec<Vec<GridCell>>,
    pub head: Option<usize>,
    pub foot: Option<usize>,
    pub cols: Vec<(Align, usize)>,
    /// the rows each line of `=` but the bottom border comes before
    pub seps: Vec<usize>,
    /// grid_tables_x: the attributes after the lines
    pub attrs: LineAttrs,
    /// the line each row begins after (its top border), and the bottom
    /// border's line last
    pub row_lines: Vec<usize>,
    /// where things are (`parse_located` only)
    pub at: Option<Box<Located>>,
    /// a traced cell was dropped, where an earlier one already is (as
    /// pandoc reads it): its text is in no cell, so the table model, which
    /// writes the table back, leaves such a table alone
    pub dropped: bool,
}

/// Where a grid table's pieces are, in its lines (`parse_located`): the
/// table's indentation, each line's length (trimmed, its attributes
/// included), and the byte offset in each line where each column of the
/// grid begins; the attributes taken off lines, by line, from their `{`.
#[derive(Debug, Default)]
pub(crate) struct Located {
    pub indent: usize,
    pub lens: Vec<usize>,
    pub pos: Vec<Vec<usize>>,
    pub attrs: BTreeMap<usize, usize>,
    /// each row's cells' places, as `GridTable::rows`
    pub places: Vec<Vec<Place>>,
}

impl Located {
    /// Where grid column `c` of line `l` begins, as a byte offset of the
    /// line (the end of its grid, before any attributes, past the last).
    pub fn byte(&self, l: usize, c: usize) -> usize {
        let p = &self.pos[l];
        p.get(c).or(p.last()).copied().unwrap_or(0)
    }
}

/// grid_tables_x: the attributes after the top border, after each line of
/// `=` (by the row it comes before) and after each row's first line.
#[derive(Debug, Default)]
pub(crate) struct LineAttrs {
    pub top: Option<Attributes>,
    pub seps: BTreeMap<usize, Attributes>,
    pub rows: BTreeMap<usize, Attributes>,
}

#[derive(Debug, Clone)]
pub(crate) struct GridCell {
    pub lines: Vec<String>,
    pub row_span: usize,
    pub col_span: usize,
}

/// Where a cell is (`parse_located`): the column it begins in, and its
/// borders' lines and grid columns (top, left, bottom, right), none for a
/// place no cell was traced over (an empty cell).
pub(crate) type Place = (usize, Option<(usize, usize, usize, usize)>);

struct Grid {
    g: Vec<Vec<G>>,
    /// (`parse_located` only) where each column begins in its line
    pos: Vec<Vec<usize>>,
    /// the zero-width characters (combining marks and the like) after the
    /// character at a place: they go with it
    marks: HashMap<(usize, usize), String>,
    rows: usize,
    cols: usize,
    /// steps left
    budget: usize,
}

impl Grid {
    fn at(&self, r: usize, c: usize) -> G {
        self.g[r][c]
    }

    fn in_range(&self, r: usize, c: usize) -> bool {
        r < self.rows && c < self.cols
    }

    fn step(&mut self) -> Option<()> {
        self.budget = self.budget.checked_sub(1)?;
        Some(())
    }
}

/// A part of a separator line: its alignment, and the borders it spans
/// (every column between them takes the alignment, as pandoc 3.13 has it).
struct ColSpec {
    align: Align,
    left: usize,
    right: usize,
}

/// The first line of a grid table: `+`, then parts of `-` (or `=`) with
/// optional colons, each ending with `+`.
fn first_line(s: &str) -> bool {
    let s = s.trim_end_matches([' ', '\t']);
    let b = s.as_bytes();
    if b.first() != Some(&b'+') || b.len() < 3 {
        return false;
    }
    let mut i = 1;
    while i < b.len() {
        if b[i] == b':' {
            i += 1;
        }
        let d = i;
        while b.get(i) == Some(&b'-') {
            i += 1;
        }
        if i == d {
            return false;
        }
        if b.get(i) == Some(&b':') {
            i += 1;
        }
        if b.get(i) != Some(&b'+') {
            return false;
        }
        i += 1;
    }
    true
}

/// grid_tables_x: `{...}` after a line's first `width` columns (and a
/// space or more), to the line's end: the line without it, and the
/// attributes. The line ends in `+` or `|` there.
fn split_attrs(line: &str, width: usize) -> Option<(&str, Attributes)> {
    let mut col = 0;
    let mut end = None;
    for (i, c) in line.char_indices() {
        if col == width {
            end = Some(i);
            break;
        }
        col += char_width(c);
    }
    let end = end?;
    let (grid, rest) = line.split_at(end);
    if !grid.ends_with(['+', '|']) || !rest.starts_with(' ') {
        return None;
    }
    let t = rest.trim_start_matches(' ');
    let (attrs, e) = parse_attributes(t, 0)?;
    (e == t.len() && !attrs.is_empty()).then_some((grid, attrs))
}

/// The first line's border (without attributes, with grid_tables_x).
fn border(s: &str, x: bool) -> Option<&str> {
    let s = s.trim_end_matches([' ', '\t']);
    if first_line(s) {
        return Some(s);
    }
    let i = s.find(' ').filter(|_| x)?;
    let b = &s[..i];
    (first_line(b) && split_attrs(s, i).is_some()).then_some(b)
}

/// A grid table at the start of `lines`, after up to 3 spaces of
/// indentation (the same on every line): the table and how many lines it
/// takes. With grid_tables_x (`x`), attributes after lines.
pub(crate) fn parse(lines: &[&str], x: bool) -> Option<(GridTable, usize)> {
    parse_with::<false>(lines, x)
}

/// As `parse`, keeping where each piece is (`GridTable::at`).
pub(crate) fn parse_located(lines: &[&str], x: bool) -> Option<(GridTable, usize)> {
    parse_with::<true>(lines, x)
}

/// (`LOCATE`: whether to keep where things are; a constant, so that the
/// reader's own path is as it was without it)
fn parse_with<const LOCATE: bool>(lines: &[&str], x: bool) -> Option<(GridTable, usize)> {
    let first = *lines.first()?;
    let indent = first.len() - first.trim_start_matches(' ').len();
    if indent > 3 {
        return None;
    }
    let width = border(&first[indent..], x)?.len();
    let mut table_lines = vec![first[indent..].trim_end().to_owned()];
    for l in &lines[1..] {
        // (by bytes: `indent` may fall inside a character of this line)
        let ok = l
            .as_bytes()
            .get(..indent)
            .is_some_and(|b| b.iter().all(|c| *c == b' '));
        let rest = if ok { &l[indent..] } else { "" };
        if !rest.starts_with(['+', '|']) {
            break;
        }
        table_lines.push(rest.trim_end().to_owned());
    }
    if table_lines.len() < 2 {
        return None;
    }
    let n = table_lines.len();
    if x {
        let mut attrs = Vec::with_capacity(n);
        let mut grid = Vec::with_capacity(n);
        for l in &table_lines {
            match split_attrs(l, width) {
                Some((g, a)) => {
                    grid.push(g.to_owned());
                    attrs.push(Some(a));
                }
                None => {
                    grid.push(l.clone());
                    attrs.push(None);
                }
            }
        }
        if attrs.iter().any(Option::is_some) {
            // attributes where none may be: the table as pandoc reads it
            let from: BTreeMap<usize, usize> = match LOCATE {
                false => BTreeMap::new(),
                true => attrs
                    .iter()
                    .enumerate()
                    .filter(|(_, a)| a.is_some())
                    .map(|(i, _)| {
                        let rest = &table_lines[i][grid[i].len()..];
                        let spaces = rest.len() - rest.trim_start_matches(' ').len();
                        (i, grid[i].len() + spaces)
                    })
                    .collect(),
            };
            if let Some(Some(mut t)) = trace_lines::<LOCATE>(&grid, attrs, x) {
                if let Some(at) = &mut t.at {
                    at.attrs = from;
                    at.indent = indent;
                    at.lens = table_lines.iter().map(String::len).collect();
                }
                return Some((t, n));
            }
        }
    }
    let mut t = trace_lines::<LOCATE>(&table_lines, vec![None; n], x).flatten()?;
    if let Some(at) = &mut t.at {
        at.indent = indent;
        at.lens = table_lines.iter().map(String::len).collect();
    }
    Some((t, n))
}

/// The lines as a grid of columns: a wide character takes two, and a
/// zero-width one none, going with the character before it (gridtables
/// puts it with the one after, so a mark against a border hides the
/// border: a deviation). One that begins a line takes a column.
fn to_grid<const LOCATE: bool>(lines: &[String]) -> Option<Grid> {
    let mut marks: HashMap<(usize, usize), String> = HashMap::new();
    let mut pos: Vec<Vec<usize>> = Vec::new();
    let gl: Vec<Vec<G>> = lines
        .iter()
        .enumerate()
        .map(|(r, l)| {
            let mut v = Vec::new();
            let mut p = Vec::new();
            // the place of the last character
            let mut last = None;
            for (i, c) in l.char_indices() {
                if char_width(c) == 0
                    && let Some(k) = last
                {
                    marks.entry((r, k)).or_default().push(c);
                    continue;
                }
                last = Some(v.len());
                v.push(G::C(c));
                if LOCATE {
                    p.push(i);
                }
                if wide(c) {
                    v.push(G::Wp);
                    if LOCATE {
                        // (the column after a wide character's first
                        // begins after it)
                        p.push(i + c.len_utf8());
                    }
                }
            }
            if LOCATE {
                // (and the line's end, for any column past it)
                p.push(l.len());
                pos.push(p);
            }
            v
        })
        .collect();
    let cols = gl.iter().map(Vec::len).max().unwrap_or(0);
    // every line is made as wide as the widest: a table's lines are all
    // about as wide, so that is about the text. Many short lines and one
    // long are no table, and would take their product in memory.
    let text: usize = gl.iter().map(Vec::len).sum();
    if gl.len().saturating_mul(cols) > 16 * text + 4096 {
        return None;
    }
    let g: Vec<Vec<G>> = gl
        .into_iter()
        .map(|mut v| {
            v.resize(cols, G::Missing);
            v
        })
        .collect();
    let rows = g.len();
    Some(Grid {
        g,
        pos,
        marks,
        rows,
        cols,
        budget: 0,
    })
}

/// A separator line of `c` (`-` or `=`): its columns.
fn col_specs_in_line(c: char, g: &Grid, i: usize) -> Option<Vec<ColSpec>> {
    if g.at(i, 0) != G::C('+') {
        return None;
    }
    let last = g.cols - 1;
    let mut acc = Vec::new();
    let mut j = 1;
    loop {
        if j >= last {
            return Some(acc);
        }
        // the end of this column: its `+`, or a `:` before it
        let mut k = j + 1;
        let (end, right) = loop {
            if k >= g.cols {
                return None;
            }
            match g.at(i, k) {
                G::C('+') => break (k, false),
                G::C(':') => {
                    if k + 1 < g.cols && g.at(i, k + 1) == G::C('+') {
                        break (k + 1, true);
                    }
                    return None;
                }
                G::C(x) if x == c => k += 1,
                _ => return None,
            }
        };
        let left = g.at(i, j) == G::C(':');
        let align = match (left, right) {
            (false, false) => Align::Default,
            (true, false) => Align::Left,
            (false, true) => Align::Right,
            (true, true) => Align::Center,
        };
        acc.push(ColSpec {
            align,
            left: j - 1,
            right: end,
        });
        j = end + 1;
    }
}

struct Trace {
    row_seps: BTreeSet<usize>,
    col_seps: BTreeSet<usize>,
    corners: BTreeSet<(usize, usize)>,
    /// cells by (top, left): their lines, right and bottom
    cells: BTreeMap<(usize, usize), (Vec<String>, usize, usize)>,
}

type Scan = ((usize, usize), BTreeSet<usize>, BTreeSet<usize>);

/// The table, or `Some(None)` if it has attributes where none may be.
fn trace_lines<const LOCATE: bool>(
    lines: &[String],
    attrs: Vec<Option<Attributes>>,
    x: bool,
) -> Option<Option<GridTable>> {
    trace(to_grid::<LOCATE>(lines)?, attrs, LOCATE, x)
}

/// The table traced on a grid (`locate`: keep where things are; `x`:
/// grid_tables_x).
fn trace(
    mut g: Grid,
    attrs: Vec<Option<Attributes>>,
    locate: bool,
    x: bool,
) -> Option<Option<GridTable>> {
    g.budget = 64 * g.rows.max(1) * g.cols.max(1) + 1024;
    let specs1 = col_specs_in_line('-', &g, 0);
    let part_seps: Vec<(usize, Vec<ColSpec>)> = (0..g.rows)
        .filter_map(|i| col_specs_in_line('=', &g, i).map(|s| (i, s)))
        .collect();
    // separator lines become plain: `=` and `:` to `-`
    for &r in std::iter::once(&0).chain(part_seps.iter().map(|(r, _)| r)) {
        for c in 0..g.cols {
            if matches!(g.g[r][c], G::C('=') | G::C(':')) {
                g.g[r][c] = G::C('-');
            }
        }
    }
    let mut t = Trace {
        row_seps: BTreeSet::from([0]),
        col_seps: BTreeSet::from([0]),
        corners: BTreeSet::from([(0, 0)]),
        cells: BTreeMap::new(),
    };
    while let Some(start) = t.corners.pop_first() {
        g.step()?;
        let Some(((bottom, right), rs, cs)) = scan_right(&mut g, start) else {
            continue;
        };
        let (top, left) = start;
        let content = get_lines(&g, start, (bottom, right));
        t.row_seps.extend(rs);
        t.col_seps.extend(cs);
        t.corners.insert((top, right));
        t.corners.insert((bottom, left));
        t.cells.insert(start, (content, right, bottom));
    }
    if t.cells.is_empty() {
        return None;
    }
    let pos = std::mem::take(&mut g.pos);
    let mut places = locate.then(Vec::new);
    let mut table = table(t, part_seps, specs1, attrs, places.as_mut(), x);
    if let (Some(t), Some(places)) = (&mut table, places) {
        t.at = Some(Box::new(Located {
            pos,
            places,
            ..Located::default()
        }));
    }
    Some(table)
}

fn scan_right(g: &mut Grid, start: (usize, usize)) -> Option<Scan> {
    // `gridtables`' recursion, as a loop: a `+` whose column does not
    // close a cell is passed, and if nothing further right does, the
    // last cell of the row is tried after each such `+`, the last first
    let (top, left) = start;
    let mut col_seps = BTreeSet::new();
    let mut passed = Vec::new();
    let mut j = left + 1;
    loop {
        g.step()?;
        if !g.in_range(top, j) {
            break;
        }
        match g.at(top, j) {
            G::C('-') => j += 1,
            G::C('+') => {
                col_seps.insert(j);
                if let Some((end, rs, cs)) = scan_down(g, start, j) {
                    col_seps.extend(cs);
                    return Some((end, rs, col_seps));
                }
                passed.push(j);
                j += 1;
            }
            _ => break,
        }
    }
    for &j in passed.iter().rev() {
        if let Some(r) = last_cell_in_row(g, start, j + 1) {
            return Some(r);
        }
    }
    None
}

fn scan_down(g: &mut Grid, start: (usize, usize), right: usize) -> Option<Scan> {
    let top = start.0;
    let mut row_seps = BTreeSet::new();
    let mut i = top + 1;
    loop {
        g.step()?;
        if !g.in_range(i, right) {
            return None;
        }
        match g.at(i, right) {
            G::C('+') => {
                row_seps.insert(i);
                match scan_left(g, start, (i, right)) {
                    None => i += 1,
                    Some((rs, cs)) => {
                        row_seps.extend(rs);
                        return Some(((i, right), row_seps, cs));
                    }
                }
            }
            G::C('|') => i += 1,
            _ => {
                // all but the last column must be closed
                if right == g.cols - 1 {
                    i += 1;
                } else {
                    return None;
                }
            }
        }
    }
}

fn scan_left(
    g: &mut Grid,
    start: (usize, usize),
    end: (usize, usize),
) -> Option<(BTreeSet<usize>, BTreeSet<usize>)> {
    let left = start.1;
    let (bottom, right) = end;
    if g.at(bottom, left) != G::C('+') {
        return None;
    }
    let mut col_seps = BTreeSet::new();
    for j in (left + 1..right).rev() {
        g.step()?;
        match g.at(bottom, j) {
            G::C('+') => {
                col_seps.insert(j);
            }
            G::C('-') => {}
            _ => return None,
        }
    }
    let rs = scan_up(g, start, end)?;
    Some((rs, col_seps))
}

fn scan_up(g: &mut Grid, start: (usize, usize), end: (usize, usize)) -> Option<BTreeSet<usize>> {
    let (top, left) = start;
    let bottom = end.0;
    let mut row_seps = BTreeSet::new();
    for i in (top + 1..bottom).rev() {
        g.step()?;
        match g.at(i, left) {
            G::C('+') => {
                row_seps.insert(i);
            }
            G::C('|') => {}
            _ => return None,
        }
    }
    Some(row_seps)
}

fn last_cell_in_row(g: &mut Grid, start: (usize, usize), right: usize) -> Option<Scan> {
    if g.in_range(start.0, right) && g.at(start.0, right) == G::Missing {
        scan_rest_of_lines(g, start)
    } else {
        None
    }
}

fn scan_rest_of_lines(g: &mut Grid, start: (usize, usize)) -> Option<Scan> {
    let last_col = g.cols - 1;
    for i in start.0 + 1..g.rows {
        if scan_right_rest_of_line(g, start, i)? {
            return Some((
                (i, last_col),
                BTreeSet::from([i]),
                BTreeSet::from([last_col]),
            ));
        }
    }
    None
}

/// Whether row `bottom` closes a last cell from `start`'s column: `Some`
/// unless the budget runs out.
fn scan_right_rest_of_line(g: &mut Grid, start: (usize, usize), bottom: usize) -> Option<bool> {
    let left = start.1;
    if g.at(bottom, left) != G::C('+') {
        return Some(false);
    }
    for j in left + 1..g.cols {
        g.step()?;
        match g.at(bottom, j) {
            G::C('+') | G::C('-') | G::Missing => {}
            _ => return Some(false),
        }
    }
    Some(true)
}

fn get_lines(
    g: &Grid,
    (top, left): (usize, usize),
    (bottom, right): (usize, usize),
) -> Vec<String> {
    (top + 1..bottom)
        .map(|r| {
            (left + 1..right).fold(String::new(), |mut s, c| {
                if let G::C(ch) = g.at(r, c) {
                    s.push(ch);
                    if let Some(m) = g.marks.get(&(r, c)) {
                        s.push_str(m);
                    }
                }
                s
            })
        })
        .collect()
}

fn table(
    t: Trace,
    part_seps: Vec<(usize, Vec<ColSpec>)>,
    specs1: Option<Vec<ColSpec>>,
    line_attrs: Vec<Option<Attributes>>,
    places: Option<&mut Vec<Vec<Place>>>,
    x: bool,
) -> Option<GridTable> {
    let row_seps: Vec<usize> = t.row_seps.iter().copied().collect();
    let col_seps: Vec<usize> = t.col_seps.iter().copied().collect();
    let row_index: BTreeMap<usize, usize> =
        row_seps.iter().enumerate().map(|(i, &r)| (r, i)).collect();
    let col_index: BTreeMap<usize, usize> =
        col_seps.iter().enumerate().map(|(i, &c)| (c, i)).collect();
    let widths: Vec<usize> = col_seps.windows(2).map(|w| w[1] - w[0] - 1).collect();
    let specs = match part_seps.first() {
        Some((_, specs)) => specs.as_slice(),
        None => specs1.as_deref().unwrap_or_default(),
    };
    let cols = col_seps
        .windows(2)
        .zip(&widths)
        .map(|(w, &width)| {
            let align = specs
                .iter()
                .find(|s| s.left <= w[0] && w[1] <= s.right)
                .map_or(Align::Default, |s| s.align);
            (align, width)
        })
        .collect();
    let last_line = row_seps.last().copied();
    let head = part_seps
        .first()
        .and_then(|(r, _)| row_index.get(r).copied());
    let foot = match part_seps.as_slice() {
        [.., (a, _), (b, _)] if Some(*b) == last_line => row_index.get(a).map(|i| i + 1),
        _ => None,
    };
    let seps: Vec<usize> = part_seps
        .iter()
        .filter(|(r, _)| Some(*r) != last_line)
        .filter_map(|(r, _)| row_index.get(r).copied())
        .collect();
    // the attributes: after the top border, a line of `=` but the last,
    // or a row's first line
    let mut attrs = LineAttrs::default();
    let sep_lines: BTreeSet<usize> = part_seps.iter().map(|(r, _)| *r).collect();
    for (i, a) in line_attrs.into_iter().enumerate() {
        let Some(a) = a else { continue };
        let sep = sep_lines.contains(&i);
        if i == 0 {
            attrs.top = Some(a);
        } else if sep && Some(i) != last_line && row_index.contains_key(&i) {
            attrs.seps.insert(row_index[&i], a);
        } else if !row_index.contains_key(&i) && row_index.contains_key(&(i - 1)) {
            attrs.rows.insert(row_index[&(i - 1)], a);
        } else {
            return None;
        }
    }
    let nrows = row_seps.len().saturating_sub(1);
    let ncols = col_seps.len().saturating_sub(1);
    // the rows that begin a part (after the head, a body with
    // grid_tables_x, the foot): a cell traced past a line of `=` whose
    // borders do not line up with its own ends there (#115), as pandoc
    // reads it, and what it would have covered after is empty cells
    let mut cuts: BTreeSet<usize> = head.into_iter().collect();
    cuts.extend(foot.map(|f| f - 1));
    if x {
        cuts.extend(seps.iter().copied());
    }
    // which grid positions a cell covers
    let mut filled = vec![vec![false; ncols]; nrows];
    let mut starts: BTreeMap<(usize, usize), GridCell> = BTreeMap::new();
    let mut rects = BTreeMap::new();
    let mut dropped = false;
    for (&(top, left), (lines, right, bottom)) in &t.cells {
        let (Some(&r), Some(&c), Some(&r2), Some(&c2)) = (
            row_index.get(&top),
            col_index.get(&left),
            row_index.get(bottom),
            col_index.get(right),
        ) else {
            continue;
        };
        if r >= nrows || c >= ncols {
            continue;
        }
        // (its place keeps the lines it was traced over: its text's)
        let r2 = cuts.range(r + 1..r2).next().copied().unwrap_or(r2);
        // a cell where an earlier one (by its top left corner) is already
        // is none, as pandoc reads it: so a row has no more cells than
        // the table has columns (a cell of no height inside a spanning
        // one, its borders drawn across it)
        let covered = |row: &Vec<bool>| row.iter().take(c2.min(ncols)).skip(c).any(|&f| f);
        if filled.iter().take(r2.min(nrows)).skip(r).any(covered) {
            dropped = true;
            continue;
        }
        for row in filled.iter_mut().take(r2.min(nrows)).skip(r) {
            for f in row.iter_mut().take(c2.min(ncols)).skip(c) {
                *f = true;
            }
        }
        starts.insert(
            (r, c),
            GridCell {
                lines: lines.clone(),
                row_span: r2 - r,
                col_span: c2 - c,
            },
        );
        if places.is_some() {
            rects.insert((r, c), (top, left, *bottom, *right));
        }
    }
    // an empty cell where nothing was traced
    for (r, row) in filled.iter().enumerate() {
        for (c, &f) in row.iter().enumerate() {
            if !f {
                starts.entry((r, c)).or_insert(GridCell {
                    lines: Vec::new(),
                    row_span: 1,
                    col_span: 1,
                });
            }
        }
    }
    let mut rows = vec![Vec::new(); nrows];
    if let Some(places) = places {
        *places = vec![Vec::new(); nrows];
        for &(r, c) in starts.keys() {
            places[r].push((c, rects.get(&(r, c)).copied()));
        }
    }
    for ((r, _), cell) in starts {
        rows[r].push(cell);
    }
    Some(GridTable {
        rows,
        head,
        foot,
        cols,
        seps,
        attrs,
        row_lines: row_seps,
        at: None,
        dropped,
    })
}

/// A cell's text, as pandoc gives it to its block parser: each line
/// without spaces at its end, without one space at its start if all
/// lines have it.
pub(crate) fn cell_text(lines: &[String]) -> String {
    let lines: Vec<&str> = lines.iter().map(|l| l.trim_end()).collect();
    let drop = lines.iter().all(|l| l.is_empty() || l.starts_with(' '));
    let mut s = String::new();
    for l in lines {
        s.push_str(if drop && !l.is_empty() { &l[1..] } else { l });
        s.push('\n');
    }
    s.push('\n');
    s
}

/// The table's parts as rows: how many the head has, the rows that begin
/// bodies after the first (grid_tables_x, `x`), and the row the foot
/// begins at (the row count if there is none).
pub(crate) fn parts(t: &GridTable, x: bool) -> (usize, Vec<usize>, usize) {
    let nrows = t.rows.len();
    let head_len = t.head.unwrap_or(0).min(nrows);
    let foot_start = match t.foot {
        Some(f) => f.saturating_sub(1).clamp(head_len, nrows),
        None => nrows,
    };
    let breaks = match x {
        true => t
            .seps
            .iter()
            .copied()
            .filter(|&s| s > head_len && s < foot_start)
            .collect(),
        false => Vec::new(),
    };
    (head_len, breaks, foot_start)
}

/// Where a line of a cell's text (`cell_text`) is: its offset in the
/// text, the table's line it is on, the byte in that line where it begins
/// (`Located`'s lines, without the table's indentation), its length.
#[derive(Clone, Copy, Debug)]
pub(crate) struct CellLine {
    pub text: usize,
    pub line: usize,
    pub byte: usize,
    pub len: usize,
}

/// A cell's text, as `cell_text` makes it, and where each of its lines
/// is (a table read with `parse_located`; none for an empty cell that no
/// border traced).
pub(crate) fn cell_text_located(
    t: &GridTable,
    c: &GridCell,
    place: Place,
) -> (String, Vec<CellLine>) {
    let text = cell_text(&c.lines);
    let (Some(at), Some((top, left, _, _))) = (&t.at, place.1) else {
        return (text, Vec::new());
    };
    let trimmed: Vec<&str> = c.lines.iter().map(|l| l.trim_end()).collect();
    let drop = trimmed.iter().all(|l| l.is_empty() || l.starts_with(' '));
    let mut out = Vec::with_capacity(trimmed.len());
    let mut o = 0;
    for (i, l) in trimmed.iter().enumerate() {
        let line = top + 1 + i;
        let d = usize::from(drop && !l.is_empty());
        out.push(CellLine {
            text: o,
            line,
            byte: at.byte(line, left + 1) + d,
            len: l.len() - d,
        });
        o += l.len() - d + 1;
    }
    (text, out)
}

/// A grid table's columns' relative widths, the reader's line length being
/// `columns`.
///
/// The clean room's site `grid-widths`: cleanroom/contracts/grid-widths.md.
pub(crate) fn widths(t: &GridTable, columns: usize) -> Vec<f64> {
    // each column counts its dashes and one border; the drawing's total is
    // those, plus one per column, less two. The line length is the
    // denominator unless the drawing is wider (pandoc's output: see
    // cleanroom/notes/grid-widths.md). Never zero: a table of one
    // zero-width column at zero columns is pandadown's only.
    let n = t.cols.len();
    let total = t.cols.iter().map(|&(_, w)| w + 1).sum::<usize>() + n;
    let denom = columns.max(total.saturating_sub(2)).max(1) as f64;
    t.cols
        .iter()
        .map(|&(_, w)| (w + 1) as f64 / denom)
        .collect()
}

/// Whether a line could begin a grid table (with grid_tables_x, `x`, its
/// border may have attributes after it).
pub(crate) fn starts(line: &str, x: bool) -> bool {
    let t = line.trim_start_matches(' ');
    line.len() - t.len() <= 3 && border(t, x).is_some()
}

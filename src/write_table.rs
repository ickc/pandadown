//! The markdown writer's grid tables in pfm (pandoc's `grid_tables`),
//! drawn on a canvas, so that cells may span rows and columns. Widths are
//! not drawn: with table_width_attributes they are an attribute.

use panir::Alignment;

use crate::widths::{char_width, columns};

/// A cell to draw: where it starts, how far it spans, and its lines.
pub(crate) struct GridCell {
    pub row: usize,
    pub col: usize,
    pub row_span: usize,
    pub col_span: usize,
    pub lines: Vec<String>,
}

/// grid_tables_x: the rows that begin bodies (a line of `=` before each),
/// and the attributes after the top border, after the line before a row
/// (a line of `=`), and after a row's first line.
#[derive(Default)]
pub(crate) struct Extras {
    pub breaks: Vec<usize>,
    pub top: Option<String>,
    pub seps: Vec<(usize, String)>,
    pub rows: Vec<(usize, String)>,
}

/// Draw a grid table: `cols` characters between the `|`s, `rows` rows,
/// the first `head` of them the header and the last `foot` the footer.
pub(crate) fn draw_grid(
    cols: &[usize],
    aligns: &[Alignment],
    rows: usize,
    cells: &[GridCell],
    head: usize,
    foot: usize,
    extras: &Extras,
) -> String {
    // each row's height: its one-row cells' lines; a cell spanning rows
    // gets what it lacks in its last row
    let mut heights = vec![1usize; rows];
    for c in cells.iter().filter(|c| c.row_span == 1) {
        heights[c.row] = heights[c.row].max(c.lines.len());
    }
    for c in cells.iter().filter(|c| c.row_span > 1) {
        let end = (c.row + c.row_span).min(rows);
        let have: usize = heights[c.row..end].iter().sum::<usize>() + (end - c.row - 1);
        if have < c.lines.len() {
            heights[end - 1] += c.lines.len() - have;
        }
    }
    let mut ys = vec![0];
    for h in &heights {
        ys.push(ys.last().copied().unwrap_or(0) + h + 1);
    }
    let mut xs = vec![0];
    for w in cols {
        xs.push(xs.last().copied().unwrap_or(0) + w + 1);
    }
    let height = ys[rows] + 1;
    let width = xs[cols.len()] + 1;
    // the canvas: a wide character takes its cell and the next (`None`);
    // a character of no width (a combining mark, a control) goes after the
    // one before it, in `extra`, as `columns` counts it
    let mut canvas: Vec<Vec<Option<char>>> = vec![vec![Some(' '); width]; height];
    let mut extra: std::collections::HashMap<(usize, usize), String> =
        std::collections::HashMap::new();
    let put = |canvas: &mut Vec<Vec<Option<char>>>, y: usize, x: usize, c: char| {
        let cur = canvas[y][x];
        let keep =
            cur == Some('+') || (c != '+' && matches!(cur, Some('-' | '|')) && cur != Some(c));
        if !keep {
            canvas[y][x] = Some(c);
        }
    };
    for c in cells {
        let (top, bottom) = (ys[c.row], ys[(c.row + c.row_span).min(rows)]);
        let (left, right) = (xs[c.col], xs[(c.col + c.col_span).min(cols.len())]);
        for x in left..=right {
            for y in [top, bottom] {
                put(
                    &mut canvas,
                    y,
                    x,
                    if x == left || x == right { '+' } else { '-' },
                );
            }
        }
        for y in top + 1..bottom {
            for x in [left, right] {
                put(&mut canvas, y, x, '|');
            }
        }
        let room = right - left - 1;
        let pad = usize::from(room >= need(&c.lines));
        for (i, line) in c.lines.iter().enumerate() {
            let y = top + 1 + i;
            let mut x = left + 1 + pad;
            // (a character of no width that begins the line goes with the
            // space before it, as the reader reads it)
            let mut last = (pad > 0).then_some(left + 1);
            for ch in line.chars() {
                match (char_width(ch), last) {
                    (0, Some(at)) => extra.entry((y, at)).or_default().push(ch),
                    (w, _) => {
                        canvas[y][x] = Some(ch);
                        last = Some(x);
                        if w == 2 {
                            canvas[y][x + 1] = None;
                        }
                        x += w.max(1);
                    }
                }
            }
        }
    }
    // the header's and the footer's lines of `=`
    let mut eq_lines = Vec::new();
    if head > 0 {
        eq_lines.push(ys[head]);
    }
    if foot > 0 {
        eq_lines.push(ys[rows - foot]);
        eq_lines.push(ys[rows]);
    }
    for &b in extras.breaks.iter().filter(|&&b| b > 0 && b < rows) {
        eq_lines.push(ys[b]);
    }
    for &y in &eq_lines {
        for ch in canvas[y].iter_mut().filter(|ch| **ch == Some('-')) {
            *ch = Some('=');
        }
    }
    // a column edge that no cell shows: a `+` on the top border (by the
    // cells' sides: a `|` in a cell's text is no side)
    for (k, &x) in xs.iter().enumerate().take(cols.len()).skip(1) {
        let shown = cells
            .iter()
            .any(|c| c.col == k || (c.col + c.col_span).min(cols.len()) == k);
        if !shown {
            canvas[0][x] = Some('+');
        }
    }
    // a row's top that no cell shows (every place of the row is a cell's
    // from a row above): a `+` on the left border, which the reader takes
    // as a row's line as it takes the top border's for a column
    for r in 1..rows {
        let shown = cells
            .iter()
            .any(|c| c.row == r || (c.row + c.row_span).min(rows) == r);
        if !shown {
            canvas[ys[r]][0] = Some('+');
        }
    }
    // alignments: colons on the header's line, or else the first, which
    // then shows every column's edges (a spanning cell's too), as pandoc
    // writes it: a colon belongs to the column between two `+`
    let y = if head > 0 { ys[head] } else { 0 };
    if aligns.iter().any(|a| *a != Alignment::AlignDefault) {
        for &x in &xs[1..cols.len()] {
            canvas[y][x] = Some('+');
        }
    }
    for (c, a) in aligns.iter().enumerate() {
        let (l, r) = (xs[c] + 1, xs[c + 1] - 1);
        let (left, right) = match a {
            Alignment::AlignLeft => (true, false),
            Alignment::AlignRight => (false, true),
            Alignment::AlignCenter => (true, true),
            Alignment::AlignDefault => (false, false),
        };
        if left && matches!(canvas[y][l], Some('-' | '=')) {
            canvas[y][l] = Some(':');
        }
        if right && matches!(canvas[y][r], Some('-' | '=')) {
            canvas[y][r] = Some(':');
        }
    }
    let mut lines: Vec<String> = canvas
        .iter()
        .enumerate()
        .map(|(y, row)| {
            let mut s = String::new();
            for (x, ch) in row.iter().enumerate() {
                s.extend(ch);
                if let Some(e) = extra.get(&(y, x)) {
                    s.push_str(e);
                }
            }
            s
        })
        .collect();
    let mut after = |y: usize, a: &str| {
        lines[y].push(' ');
        lines[y].push_str(a);
    };
    if let Some(a) = &extras.top {
        after(0, a);
    }
    for (r, a) in &extras.seps {
        after(ys[(*r).min(rows)], a);
    }
    for (r, a) in &extras.rows {
        after(ys[(*r).min(rows)] + 1, a);
    }
    lines.join("\n")
}

/// How wide a cell's text is, with a space on each side.
pub(crate) fn need(lines: &[String]) -> usize {
    text_width(lines) + 2
}

/// How wide a cell's text is, each line after the space before it (a
/// character of no width that begins a line goes with that space).
pub(crate) fn text_width(lines: &[String]) -> usize {
    lines.iter().map(|l| line_width(l)).max().unwrap_or(0)
}

/// How wide a line of a cell is, after the space before it.
pub(crate) fn line_width(l: &str) -> usize {
    match l.chars().next() {
        Some(c) if char_width(c) == 0 => columns(l) - 1,
        _ => columns(l),
    }
}

#[cfg(test)]
mod tests {
    use crate::{Extensions, parse_format, to_markdown};

    /// Columns that no cell's side shows, and alignments under a cell
    /// that spans columns, are drawn so that they read back.
    #[test]
    fn column_edges() {
        let ext = Extensions::from_format("pfm").unwrap();
        for t in [
            "+-----+---+---+\n| 1 and 2 | 3 |\n+-----+---+---+\n| 4, 5, and 6 |\n+-----+---+---+\n",
            "+-------+-------+-----------+\n| a             | b         |\n+:======+======:+:=========:+\n| 1     | 2     | 3         |\n+-------+-------+-----------+\n",
            // characters of no width (controls, a combining mark) go with
            // the one before them (found by fuzzing: they overflowed)
            "+-------+\n| a\u{3}\u{7f}b |\n+-------+\n| e\u{301} |\n+-------+\n",
        ] {
            let doc = parse_format(t, "pfm").unwrap();
            let text = to_markdown(&doc, ext);
            assert_eq!(parse_format(&text, "pfm").unwrap(), doc, "{text}");
        }
    }
}

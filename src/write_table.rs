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

/// The least width of a column for its alignment's colons around a dash
/// (`:-`, `:-:`).
pub(crate) fn least_width(a: Alignment) -> usize {
    match a {
        Alignment::AlignDefault => 1,
        Alignment::AlignLeft | Alignment::AlignRight => 2,
        Alignment::AlignCenter => 3,
    }
}

/// The columns' widths for a grid table, the writer's and the table
/// model's alike: each at least `least`, what its one-column cells need,
/// and a cell spanning columns that needs more than they give widens its
/// last (the narrowest spans first). Then a `|` or `+` of a spanning
/// cell's text under a column's edge could be read as a side (where a `+`
/// is above it): the column before that edge is widened until none is,
/// edge by edge from the left (widening a column moves only the edges
/// right of it). Linear: each edge looks at its cells' lines from the
/// edge's place on, and stops where none has a `|` or `+`; the next edge
/// begins past that place.
pub(crate) fn grid_widths(least: &[usize], cells: &[GridCell]) -> Vec<usize> {
    let mut w: Vec<usize> = least.to_vec();
    let mut order: Vec<&GridCell> = cells.iter().collect();
    order.sort_by_key(|c| c.col_span);
    for c in order {
        let need = need(&c.lines);
        let end = (c.col + c.col_span).min(w.len());
        if c.col >= end {
            continue;
        }
        let have: usize = w[c.col..end].iter().sum::<usize>() + (end - c.col - 1);
        if need > have {
            w[end - 1] += need - have;
        }
    }
    // the spanning cells' lines with a `|` or `+`: for each, the columns
    // of the line (after the space before it) where one begins, as flags,
    // longest lines first
    struct Spanning {
        col: usize,
        end: usize,
        lines: Vec<Vec<bool>>,
    }
    let mut spanning: Vec<Spanning> = Vec::new();
    for c in cells.iter().filter(|c| c.col_span > 1) {
        let mut lines: Vec<Vec<bool>> = c
            .lines
            .iter()
            .filter(|l| l.contains(['|', '+']))
            .map(|l| {
                let mut flags = Vec::new();
                for ch in l.chars() {
                    let cw = char_width(ch);
                    if cw > 0 {
                        flags.push(ch == '|' || ch == '+');
                        flags.extend(std::iter::repeat_n(false, cw - 1));
                    }
                }
                flags
            })
            .collect();
        if lines.is_empty() {
            continue;
        }
        lines.sort_by_key(|f| std::cmp::Reverse(f.len()));
        spanning.push(Spanning {
            col: c.col,
            end: (c.col + c.col_span).min(w.len()),
            lines,
        });
    }
    if spanning.is_empty() {
        return w;
    }
    // each column's left edge, made as the edges are looked at (the widths
    // left of the edge being looked at are final)
    let mut xs = vec![0; w.len() + 1];
    // the cells by the edges they cross
    let mut by_edge: Vec<Vec<usize>> = vec![Vec::new(); w.len()];
    for (i, s) in spanning.iter().enumerate() {
        for edge in by_edge.iter_mut().take(s.end).skip(s.col + 1) {
            edge.push(i);
        }
    }
    for k in 1..w.len() {
        xs[k] = xs[k - 1] + w[k - 1] + 1;
        if by_edge[k].is_empty() {
            continue;
        }
        let mut delta = 0;
        'widen: loop {
            for &i in &by_edge[k] {
                let s = &spanning[i];
                // the edge's place in the text, which begins two columns
                // after the cell's `|`
                let at = xs[k] - xs[s.col] - 2 + delta;
                for line in s.lines.iter().take_while(|l| l.len() > at) {
                    if line[at] {
                        delta += 1;
                        continue 'widen;
                    }
                }
            }
            break;
        }
        w[k - 1] += delta;
        xs[k] += delta;
    }
    w
}

/// A pipe table's columns' widths: each as wide as its widest cell, and
/// at least `least`.
pub(crate) fn pipe_widths(least: &[usize], rows: &[Vec<&str>]) -> Vec<usize> {
    let mut w = least.to_vec();
    for r in rows {
        for (x, t) in w.iter_mut().zip(r) {
            *x = (*x).max(line_width(t));
        }
    }
    w
}

/// A pipe table, aligned: the first row the header, then the delimiter
/// row, then the rest; each column `widths` wide, a space on each side,
/// its alignment's colons in the delimiter row. The writer's and the table
/// model's alike.
pub(crate) fn draw_pipe(widths: &[usize], aligns: &[Alignment], rows: &[Vec<&str>]) -> String {
    let row = |cells: &[&str], out: &mut String| {
        out.push('|');
        for (t, &w) in cells.iter().zip(widths) {
            out.push(' ');
            out.push_str(t);
            out.extend(std::iter::repeat_n(' ', w - line_width(t).min(w)));
            out.push_str(" |");
        }
    };
    let mut out = String::new();
    if let Some(head) = rows.first() {
        row(head, &mut out);
        out.push('\n');
    }
    out.push('|');
    for (a, &w) in aligns.iter().zip(widths) {
        let (l, r) = match a {
            Alignment::AlignLeft => (true, false),
            Alignment::AlignRight => (false, true),
            Alignment::AlignCenter => (true, true),
            Alignment::AlignDefault => (false, false),
        };
        out.push(if l { ':' } else { '-' });
        out.extend(std::iter::repeat_n('-', w));
        out.push(if r { ':' } else { '-' });
        out.push('|');
    }
    for r in rows.iter().skip(1) {
        out.push('\n');
        row(r, &mut out);
    }
    out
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
    // (printable ASCII, nearly every cell: a column each)
    if l.bytes().all(|b| (0x20..0x7f).contains(&b)) {
        return l.len();
    }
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

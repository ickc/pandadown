//! Random tables for the tests: models of grid tables (and of pipe
//! tables) with cells merged, of several blocks, of wide characters and
//! marks, with `|` and `+` in their text, attributes after their lines.

use pandadown::Extensions;
use pandadown::panir;
use pandadown::table::{PartKind, Table, TableKind};

pub fn pfm() -> Extensions {
    Extensions::from_format("pfm").unwrap()
}

pub struct Rng(pub u64);

impl Rng {
    pub fn below(&mut self, k: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % k.max(1) as u64) as usize
    }
}

/// Cells' texts: empty, inlines, blocks, wide characters and marks, `|`
/// and `+` (alone, in code, escaped), what would begin a block.
pub const TEXTS: &[&str] = &[
    "",
    "",
    "",
    "a",
    "word",
    "two words here",
    "*em*",
    "**strong** and `code`",
    "中文",
    "x\u{301}y",
    "\u{301}lead",
    "😀 emoji",
    "a | b",
    "a + b",
    "+",
    "|",
    "`x|y`",
    "`a\\|b`",
    "a \\| b",
    "$a|b$",
    "x\\",
    "- one\n- two",
    "first\n\nsecond",
    "```\ncode | x\n```",
    "{.c align=right}\ntext",
    "{#id}",
    "# heading",
    "> quote",
    "1. one",
    " lead space",
    "line\nnext",
    "[link](u)",
    "<b>x</b>",
    "+---+",
    "| x |",
    "---",
    "a\n\n\nb",
    "Table: x",
    "[^1]",
    "    indented code",
];

/// A pipe table's cells' texts: one line of inlines, a `|` escaped (in
/// code or math too, where a `|` ends the cell as elsewhere), and what
/// would begin a block in a grid table's cell.
pub const PIPE_TEXTS: &[&str] = &[
    "",
    "a",
    "two words",
    "*em*",
    "中文",
    "a \\| b",
    "`x\\|y`",
    "$a\\|b$",
    "# x",
    "- y",
    "+ a",
    "* b",
    "1. z",
    "2) w",
    "(a) v",
    "{.c}",
    "> q",
    "***",
    ": x",
    "Table: x",
    "[^1]",
    "[a]: /u",
    "x\\",
    "~~~",
    "<b>x</b>",
];

pub const ALIGNS: [panir::Alignment; 4] = [
    panir::Alignment::AlignDefault,
    panir::Alignment::AlignLeft,
    panir::Alignment::AlignRight,
    panir::Alignment::AlignCenter,
];

/// A random grid table's model: 1 to 4 columns, 1 to 6 rows in a head,
/// bodies and a foot, cells merged at random, attributes after lines.
pub fn random_table(rng: &mut Rng) -> Table {
    use pandadown::table::{Cell, Column, Part, Row, Text};
    // a third of them as a pipe table could be: a head row or none, one
    // body, cells of one line of inlines, as a grid table's or a pipe
    // table's
    let simple = rng.below(3) == 0;
    let kind = match simple && rng.below(2) == 0 {
        true => TableKind::Pipe,
        false => TableKind::Grid,
    };
    let pool: &[&str] = match kind {
        TableKind::Pipe => PIPE_TEXTS,
        TableKind::Grid if simple => &TEXTS[..20],
        TableKind::Grid => TEXTS,
    };
    let ncols = 1 + rng.below(4);
    let nrows = 1 + rng.below(6);
    let head = rng.below(if simple { 2 } else { 3 }).min(nrows - 1);
    let foot = match simple {
        true => 0,
        false => rng.below(2).min(nrows - head - 1),
    };
    let body = nrows - head - foot;
    let mut parts = Vec::new();
    let attrs = |rng: &mut Rng, s: &str| {
        (!simple && rng.below(4) == 0).then(|| Text {
            text: s.to_owned(),
            range: None,
        })
    };
    if head > 0 {
        parts.push(Part {
            kind: PartKind::Head,
            rows: head,
            attrs: attrs(rng, "{.h}"),
        });
    }
    let split = if !simple && body > 1 && rng.below(3) == 0 {
        1 + rng.below(body - 1)
    } else {
        body
    };
    for rows in [split, body - split] {
        if rows > 0 {
            parts.push(Part {
                kind: PartKind::Body,
                rows,
                attrs: attrs(rng, "{.b}"),
            });
        }
    }
    if foot > 0 {
        parts.push(Part {
            kind: PartKind::Foot,
            rows: foot,
            attrs: attrs(rng, "{.f}"),
        });
    }
    let mut cells = Vec::new();
    for r in 0..nrows {
        for c in 0..ncols {
            let mut cell = Cell::empty(r, c);
            cell.text = pool[rng.below(pool.len())].to_owned();
            cells.push(cell);
        }
    }
    let rows: Vec<Row> = (0..nrows)
        .map(|_| Row {
            attrs: attrs(rng, "{#r}"),
            range: None,
        })
        .collect();
    let columns = (0..ncols)
        .map(|_| Column {
            align: ALIGNS[rng.below(4)],
            width: rng.below(8),
        })
        .collect();
    let quote = rng.below(4) == 0;
    let mut t = Table {
        kind,
        extensions: pfm(),
        columns,
        parts,
        rows,
        cells,
        caption: None,
        range: 0..0,
        table_range: 0..0,
        prefix: if quote { "> ".into() } else { String::new() },
        line_ending: "\n".into(),
    };
    for _ in 0..if simple { 0 } else { rng.below(3) } {
        let (r, c) = (rng.below(nrows), rng.below(ncols));
        let (h, w) = (1 + rng.below(nrows - r), 1 + rng.below(ncols - c));
        if let Ok(u) = t.merge(r, c, h, w) {
            t = u;
        }
    }
    t
}

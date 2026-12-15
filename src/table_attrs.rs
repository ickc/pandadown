//! table_width_attributes (pfm): a table's column widths, row header
//! columns and bodies' head rows as attributes, `widths="1/3 * 0.25"`,
//! `row-heads=1` and `body-heads=1`, in place of widths measured from how
//! the table is drawn.
//!
//! A width is a fraction (`1/3`), a decimal (`0.25`) or a percentage
//! (`25%`), and `*` is a column without a width. Each is read as one
//! division (`1/3` as `1.0 / 3.0`), so a width written as the fraction with
//! the smallest denominator that gives its float, or as the float's
//! shortest decimal, reads back as the same float.

use panir::{ColWidth, Table};

/// The attribute that holds the widths.
pub(crate) const WIDTHS: &str = "widths";
/// The attribute that holds the row header columns.
pub(crate) const ROW_HEADS: &str = "row-heads";
/// The attribute that holds the bodies' head rows.
pub(crate) const BODY_HEADS: &str = "body-heads";

/// table_syntax (pfm): the attribute that records the syntax a table was
/// read from, `pipe` or `grid` (pandoc's four formats' names: `simple`
/// and `multiline` too, which pfm does not read).
pub(crate) const TABLE_SYNTAX: &str = "table-syntax";

/// table_syntax: the table was read from `syntax`. The attribute goes last;
/// an author's own `table-syntax` is replaced (the source's syntax is the
/// fact, and the writer never writes the attribute).
pub(crate) fn mark_syntax(t: &mut Table, syntax: &str) {
    t.attr.attributes.retain(|(k, _)| k != TABLE_SYNTAX);
    t.attr.attributes.push((TABLE_SYNTAX.into(), syntax.into()));
}

/// table_syntax: the table, and the tables in it (in its cells and its
/// caption), with no `table-syntax`.
pub(crate) fn unmark(t: &mut Table) {
    struct V;
    impl panir::VisitMut for V {
        fn visit_block(&mut self, b: &mut panir::Block) {
            if let panir::Block::Table(t) = b {
                t.attr.attributes.retain(|(k, _)| k != TABLE_SYNTAX);
            }
            panir::walk_block(self, b);
        }
    }
    let mut b = panir::Block::Table(Box::new(std::mem::take(t)));
    panir::VisitMut::visit_block(&mut V, &mut b);
    if let panir::Block::Table(u) = b {
        *t = *u;
    }
}

/// table_syntax: was the table read from a grid table (its first
/// `table-syntax` attribute, as pandoc looks one up)?
pub(crate) fn is_grid(t: &Table) -> bool {
    t.attr
        .attributes
        .iter()
        .find(|(k, _)| k == TABLE_SYNTAX)
        .is_some_and(|(_, v)| v == "grid")
}

/// The largest denominator tried for a width written as a fraction.
const MAX_DENOMINATOR: u32 = 1000;

/// One width, or `None` if `s` is none.
fn parse_width(s: &str) -> Option<ColWidth> {
    if s == "*" {
        return Some(ColWidth::ColWidthDefault);
    }
    let num = |t: &str| -> Option<f64> {
        // digits and a point only: no signs, exponents, `inf` or `NaN`
        let ok = !t.is_empty()
            && t.bytes().all(|b| b.is_ascii_digit() || b == b'.')
            && t.bytes().filter(|&b| b == b'.').count() <= 1
            && t != ".";
        ok.then(|| t.parse().ok()).flatten()
    };
    let w = if let Some(p) = s.strip_suffix('%') {
        num(p)? / 100.0
    } else if let Some((p, q)) = s.split_once('/') {
        num(p)? / num(q)?
    } else {
        num(s)?
    };
    (w.is_finite() && w > 0.0).then_some(ColWidth::ColWidth(w))
}

/// The widths of `n` columns, or `None` if `s` isn't that.
pub(crate) fn parse_widths(s: &str, n: usize) -> Option<Vec<ColWidth>> {
    let ws: Vec<ColWidth> = s
        .split_whitespace()
        .map(parse_width)
        .collect::<Option<_>>()?;
    (ws.len() == n).then_some(ws)
}

/// A width as it is written: the fraction with the smallest denominator
/// (up to 1000) that gives exactly `w`, if it is shorter than the
/// shortest decimal that does; else that decimal.
fn format_width(w: f64) -> String {
    let decimal = format!("{w}");
    for q in 1..=MAX_DENOMINATOR {
        let p = (w * q as f64).round();
        if p >= 1.0 && p / q as f64 == w {
            let fraction = if q == 1 {
                format!("{p}")
            } else {
                format!("{p}/{q}")
            };
            if fraction.len() < decimal.len() {
                return fraction;
            }
            break;
        }
    }
    decimal
}

/// The `widths` attribute's value, or `None` if no column has a width.
pub(crate) fn format_widths(t: &Table) -> Option<String> {
    let has = t
        .col_specs
        .iter()
        .any(|c| matches!(c.width, ColWidth::ColWidth(_)));
    has.then(|| {
        t.col_specs
            .iter()
            .map(|c| match c.width {
                ColWidth::ColWidth(w) => format_width(w),
                ColWidth::ColWidthDefault => "*".to_owned(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    })
}

/// Each body's row header columns (or head rows): one number for them
/// all, or one for each of `bodies`.
pub(crate) fn parse_row_heads(s: &str, bodies: usize) -> Option<Vec<i64>> {
    let ns: Vec<i64> = s
        .split_whitespace()
        .map(|t| {
            t.bytes()
                .all(|b| b.is_ascii_digit())
                .then(|| t.parse().ok())
                .flatten()
        })
        .collect::<Option<_>>()?;
    match ns.as_slice() {
        [n] => Some(vec![*n; bodies]),
        _ if ns.len() == bodies && bodies > 0 => Some(ns),
        _ => None,
    }
}

/// The `row-heads` attribute's value, or `None` if no body has any.
pub(crate) fn format_row_heads(t: &Table) -> Option<String> {
    format_counts(t.bodies.iter().map(|b| b.row_head_columns).collect())
}

/// The `body-heads` attribute's value, or `None` if no body has any.
pub(crate) fn format_body_heads(t: &Table) -> Option<String> {
    format_counts(t.bodies.iter().map(|b| b.head.len() as i64).collect())
}

/// One number for all bodies, or one for each; `None` if all are 0.
fn format_counts(ns: Vec<i64>) -> Option<String> {
    if ns.iter().all(|&n| n == 0) {
        return None;
    }
    Some(if ns.iter().all(|&n| n == ns[0]) {
        ns[0].to_string()
    } else {
        ns.iter().map(i64::to_string).collect::<Vec<_>>().join(" ")
    })
}

/// Read: the widths, row header columns and bodies' head rows from the
/// table's attributes (each taken off them, if it is valid: no more head
/// rows than a body has), and no widths for the columns without.
pub(crate) fn apply(t: &mut Table) {
    for c in &mut t.col_specs {
        c.width = ColWidth::ColWidthDefault;
    }
    let n = t.col_specs.len();
    let bodies = t.bodies.len();
    let mut kept = Vec::new();
    for (k, v) in std::mem::take(&mut t.attr.attributes) {
        match k.as_str() {
            WIDTHS => match parse_widths(&v, n) {
                Some(ws) => {
                    for (c, w) in t.col_specs.iter_mut().zip(ws) {
                        c.width = w;
                    }
                }
                None => kept.push((k, v)),
            },
            ROW_HEADS => match parse_row_heads(&v, bodies) {
                Some(ns) => {
                    for (b, n) in t.bodies.iter_mut().zip(ns) {
                        b.row_head_columns = n;
                    }
                }
                None => kept.push((k, v)),
            },
            BODY_HEADS => match parse_row_heads(&v, bodies).filter(|ns| {
                t.bodies
                    .iter()
                    .zip(ns)
                    .all(|(b, &n)| b.head.is_empty() && n as usize <= b.body.len())
            }) {
                Some(ns) => {
                    for (b, n) in t.bodies.iter_mut().zip(ns) {
                        let rest = b.body.split_off(n as usize);
                        b.head = std::mem::replace(&mut b.body, rest);
                    }
                }
                None => kept.push((k, v)),
            },
            _ => kept.push((k, v)),
        }
    }
    t.attr.attributes = kept;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths_read_back() {
        for w in [
            1.0 / 3.0,
            0.25,
            0.3,
            19.0 / 72.0,
            0.1 + 0.2,
            1e-9,
            2.5,
            1.0,
            0.123456789,
        ] {
            let s = format_width(w);
            assert_eq!(parse_width(&s), Some(ColWidth::ColWidth(w)), "{w} as {s}");
        }
        assert_eq!(format_width(1.0 / 3.0), "1/3");
        assert_eq!(format_width(0.25), "1/4");
        assert_eq!(format_width(0.5), "0.5");
        assert_eq!(format_width(0.3), "0.3");
        assert_eq!(format_width(19.0 / 72.0), "19/72");
        assert_eq!(parse_width("25%"), Some(ColWidth::ColWidth(0.25)));
        for bad in ["", "-1", "0", "1e3", "inf", "NaN", "1/0", "a", ".", "1/2/3"] {
            assert_eq!(parse_width(bad), None, "{bad}");
        }
        assert_eq!(parse_widths("1/3 * 0.5", 3).map(|v| v.len()), Some(3));
        assert_eq!(parse_widths("1/3 *", 3), None);
    }

    #[test]
    fn row_heads() {
        assert_eq!(parse_row_heads("1", 2), Some(vec![1, 1]));
        assert_eq!(parse_row_heads("1 0", 2), Some(vec![1, 0]));
        assert_eq!(parse_row_heads("1 0", 3), None);
        assert_eq!(parse_row_heads("-1", 1), None);
    }
}

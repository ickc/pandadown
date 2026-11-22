//! grid_tables_x's cell attributes and table_captions_x's short caption
//! (pfm's own; specs `tests/data/pandoc/grid_tables_x.md` and
//! `table_captions_x.md`).

use panir::{Alignment, Attr};

use crate::attrs::{parse_attributes, to_attr};

/// The key of a cell's own alignment.
pub(crate) const ALIGN: &str = "align";
/// The caption's attribute that holds the short caption.
pub(crate) const SHORT_CAPTION: &str = "short-caption";

fn alignment(s: &str) -> Option<Alignment> {
    Some(match s {
        "left" => Alignment::AlignLeft,
        "center" => Alignment::AlignCenter,
        "right" => Alignment::AlignRight,
        _ => return None,
    })
}

/// An alignment as `align`'s value (none for the default).
pub(crate) fn align_name(a: Alignment) -> Option<&'static str> {
    match a {
        Alignment::AlignLeft => Some("left"),
        Alignment::AlignCenter => Some("center"),
        Alignment::AlignRight => Some("right"),
        Alignment::AlignDefault => None,
    }
}

/// A cell's attributes: its first line, if that is only `{...}` (indented
/// less than 4); `align=left|center|right` is the cell's alignment. The
/// attributes, the alignment, and the text after the line.
pub(crate) fn cell_attrs(text: &str) -> Option<(Attr, Alignment, &str)> {
    let (first, rest) = text.split_once('\n').unwrap_or((text, ""));
    let line = first.trim_end();
    let t = line.trim_start_matches(' ');
    if line.len() - t.len() > 3 {
        return None;
    }
    let (attrs, end) = parse_attributes(t, 0, true)?;
    if end != t.len() || attrs.is_empty() {
        return None;
    }
    let mut align = None;
    let mut kept = Vec::with_capacity(attrs.len());
    for (k, v) in attrs {
        match alignment(&v) {
            Some(a) if k == ALIGN && align.is_none() => align = Some(a),
            _ => kept.push((k, v)),
        }
    }
    Some((
        to_attr(&kept),
        align.unwrap_or(Alignment::AlignDefault),
        rest,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cells() {
        let (a, al, rest) = cell_attrs("{#c .x align=right}\ntext\n").unwrap();
        assert_eq!(
            (&*a.identifier, al, rest),
            ("c", Alignment::AlignRight, "text\n")
        );
        let (a, al, _) = cell_attrs("{align=middle}").unwrap();
        assert_eq!(al, Alignment::AlignDefault);
        assert_eq!(a.attributes.len(), 1);
        assert!(cell_attrs("{.x} text").is_none());
        assert!(cell_attrs("{}").is_none());
        assert!(cell_attrs("    {.x}").is_none());
        assert!(cell_attrs("text").is_none());
    }
}

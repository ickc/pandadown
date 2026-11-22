//! Characters' widths in a monospace font, as doclayout's `charWidth`
//! counts them (pandoc's tables): 2 for a wide (East Asian) character, 0
//! for a combining mark or a control, 1 for the rest ("ambiguous" ones
//! included).

include!("widths_table.rs");

fn in_ranges(ranges: &[(u32, u32)], c: char) -> bool {
    let c = c as u32;
    ranges
        .binary_search_by(|&(lo, hi)| {
            if hi < c {
                std::cmp::Ordering::Less
            } else if lo > c {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// A wide (2-column) character.
pub(crate) fn wide(c: char) -> bool {
    (c as u32) >= 0x1100 && in_ranges(WIDE, c)
}

/// A zero-width character: a combining mark or a control.
pub(crate) fn zero(c: char) -> bool {
    ((c as u32) < 0x20 || (c as u32) >= 0x7F) && in_ranges(ZERO, c)
}

/// A character's width: 0, 1 or 2 (doclayout's `charWidth`).
pub(crate) fn char_width(c: char) -> usize {
    if wide(c) {
        2
    } else if zero(c) {
        0
    } else {
        1
    }
}

/// Columns a text takes (doclayout's `realLength`, but for emoji
/// sequences: a joiner or a variation selector between emoji counts 0
/// here, where doclayout makes the sequence 2 wide). A combining mark that
/// begins the text counts 1, as in doclayout.
pub(crate) fn columns(s: &str) -> usize {
    // (printable ASCII, nearly every word: a column each)
    if s.bytes().all(|b| (0x20..0x7f).contains(&b)) {
        return s.len();
    }
    let mut chars = s.chars();
    let first = chars.next().map_or(0, |c| char_width(c).max(1));
    first + chars.map(char_width).sum::<usize>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn widths() {
        assert_eq!(columns("abc"), 3);
        assert_eq!(columns("中文"), 4);
        assert_eq!(columns("e\u{301}"), 1);
        assert_eq!(columns("\u{301}e"), 2);
        assert_eq!(columns("±①"), 2);
        assert_eq!(char_width('\u{200D}'), 0);
        assert_eq!(char_width('😀'), 2);
    }
}

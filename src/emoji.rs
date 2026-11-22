//! Emoji aliases (the `emoji` extension and identifiers).

use crate::emoji_table::{ALIAS, EMOJI};

/// The first alias of an emoji.
pub(crate) fn alias(emoji: &str) -> Option<&'static str> {
    ALIAS
        .binary_search_by(|(e, _)| e.as_bytes().cmp(emoji.as_bytes()))
        .ok()
        .map(|i| ALIAS[i].1)
}

/// The longest emoji at the start of `s`: its length and first alias.
pub(crate) fn longest_prefix(s: &str) -> Option<(usize, &'static str)> {
    // emoji are at most a dozen or so code points; try longest first
    let ends: Vec<usize> = s
        .char_indices()
        .skip(1)
        .map(|(i, _)| i)
        .chain([s.len()])
        .take(16)
        .collect();
    ends.iter()
        .rev()
        .find_map(|&e| alias(&s[..e]).map(|a| (e, a)))
}

/// The emoji for an alias (`smile`, `+1`).
pub(crate) fn lookup(alias: &str) -> Option<&'static str> {
    EMOJI
        .binary_search_by(|(a, _)| a.as_bytes().cmp(alias.as_bytes()))
        .ok()
        .map(|i| EMOJI[i].1)
}

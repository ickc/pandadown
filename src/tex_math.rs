//! pfm's math text: backslash math (`\\(...\\)` and `\\[...\\]` with
//! tex_math_single_backslash, the doubled forms with
//! tex_math_double_backslash), its text as `$` math's can be (pfm 1.1):
//! display math's as written, as commonmark_x keeps `$$` math's; inline
//! math's without whitespace at its ends, which `$` math cannot begin or
//! end with (`inline_text`). Nothing is added: pandoc's markdown trims
//! spaces, keeps one line ending at each end and adds a space after a
//! final `\\` (DEVIATIONS.md, 71).

use panir::MathType;

/// Backslash math in one text (a paragraph's inlines, a heading's...):
/// made once per text, asked at each backslash.
pub(crate) struct BackslashMath {
    /// bytes the scans may still read: a scan that fails may read far, and
    /// openers may be many (each closed math's scan is read once, the text
    /// at most; the rest is for those that fail)
    budget: usize,
    /// where each closer (`\)`, `\]`, `\\)`, `\\]`) last occurs in the
    /// text, found at the first need: an opener after it cannot close
    last: [Option<Option<usize>>; 4],
}

const CLOSERS: [&str; 4] = ["\\)", "\\]", "\\\\)", "\\\\]"];

impl BackslashMath {
    /// For a text of `len` bytes.
    ///
    /// The clean room's site `backslash-math`: cleanroom/contracts/backslash-math.md.
    pub(crate) fn new(len: usize) -> BackslashMath {
        BackslashMath {
            budget: len.saturating_mul(2).saturating_add(4096),
            last: [None; 4],
        }
    }

    /// Backslash math that begins at `s[pos]` (a backslash), with the
    /// single-backslash forms if `single`, the double ones if `double`: its
    /// type, its text and where it ends (after the closer).
    ///
    /// The clean room's site `backslash-math`: cleanroom/contracts/backslash-math.md.
    pub(crate) fn at<'s>(
        &mut self,
        s: &'s str,
        pos: usize,
        single: bool,
        double: bool,
    ) -> Option<(MathType, &'s str, usize)> {
        let rest = &s.as_bytes()[pos..];
        // the doubled forms first: `\\(` is not `\` then `(`
        let (k, opener_len) = match rest {
            [b'\\', b'\\', b'(', ..] if double => (2, 3),
            [b'\\', b'\\', b'[', ..] if double => (3, 3),
            [b'\\', b'(', ..] if single => (0, 2),
            [b'\\', b'[', ..] if single => (1, 2),
            _ => return None,
        };
        let start = pos + opener_len;
        let last = *self.last[k].get_or_insert_with(|| s.rfind(CLOSERS[k]));
        if last.is_none_or(|l| l < start) {
            return None;
        }
        let end = self.scan(s, start, CLOSERS[k])?;
        // (the closer right after the opener: no math)
        if end == start {
            return None;
        }
        let ty = match k % 2 {
            0 => MathType::InlineMath,
            _ => MathType::DisplayMath,
        };
        let text = match ty {
            MathType::InlineMath => inline_text(&s[start..end]),
            MathType::DisplayMath => &s[start..end],
        };
        Some((ty, text, end + CLOSERS[k].len()))
    }

    /// From `s[i]`, where `closer` closes, as TeX reads: not inside a brace
    /// group, nor in a `%` comment (to its line's end, which it needs), nor
    /// as the character a backslash takes. None if it does not close, or
    /// the budget ran out.
    fn scan(&mut self, s: &str, start: usize, closer: &str) -> Option<usize> {
        let b = s.as_bytes();
        let limit = start.saturating_add(self.budget).min(b.len());
        let mut depth = 0usize;
        let mut i = start;
        let found = loop {
            if i >= limit {
                break None;
            }
            if depth == 0 && b[i..].starts_with(closer.as_bytes()) {
                break Some(i);
            }
            match b[i] {
                // (the next byte: a character's other bytes, if any, are no
                // ASCII and match nothing)
                b'\\' => i += 2,
                b'{' => {
                    depth += 1;
                    i += 1;
                }
                b'}' => {
                    depth = depth.saturating_sub(1);
                    i += 1;
                }
                b'%' => match b[i..limit].iter().position(|&c| c == b'\n') {
                    Some(k) => i += k + 1,
                    None => {
                        i = limit;
                        break None;
                    }
                },
                _ => i += 1,
            }
        };
        self.budget = self.budget.saturating_sub(i.min(b.len()) - start);
        found
    }
}

/// Inline math's text: without the spaces, tabs and line endings at its
/// ends, but the first after a final backslash (which it takes, in TeX).
///
/// The clean room's site `backslash-math`: cleanroom/contracts/backslash-math.md.
fn inline_text(t: &str) -> &str {
    let ws = [' ', '\t', '\n'];
    let t = t.trim_start_matches(ws);
    let trimmed = t.trim_end_matches(ws);
    if trimmed.ends_with('\\') && trimmed.len() < t.len() {
        // (the whitespace characters are one byte each)
        &t[..trimmed.len() + 1]
    } else {
        trimmed
    }
}

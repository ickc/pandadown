//! Lists of inlines that join as pandoc's `Text.Pandoc.Builder` joins them.
//!
//! pandoc's readers build `Inlines` with `<>`, which melds the elements that
//! meet: two `Str`s become one, `Space` and `SoftBreak` become `SoftBreak`,
//! two `Emph`s become one (their contents appended, not melded), and so on.
//! [`Inlines::push`] applies the same rules, so the AST comes out as pandoc's
//! does. (The rules are pandoc-types', BSD-3-Clause.)

use panir::Inline;

#[derive(Default, Debug, Clone, PartialEq)]
pub(crate) struct Inlines(pub Vec<Inline>);

impl Inlines {
    pub fn new() -> Self {
        Inlines(Vec::new())
    }

    /// Append one inline, melding it with the last as `<>` would.
    pub fn push(&mut self, x: Inline) {
        match self.0.last_mut() {
            Some(last) => {
                if let Some(x) = meld(last, x) {
                    self.0.push(x);
                }
            }
            None => self.0.push(x),
        }
    }

    /// Append a string as `Text.Pandoc.Builder.str`: one `Str`.
    pub fn push_str(&mut self, s: &str) {
        if s.is_empty() {
            return;
        }
        if let Some(Inline::Str(a)) = self.0.last_mut() {
            a.push_str(s);
        } else {
            self.0.push(Inline::Str(s.into()));
        }
    }

    /// Append a string as `Text.Pandoc.Builder.text`: runs of spaces, tabs
    /// and newlines become `Space` (or `SoftBreak`, with a newline).
    pub fn push_text(&mut self, s: &str) {
        let is_space = |b: u8| matches!(b, b' ' | b'\t' | b'\n' | b'\r');
        let bytes = s.as_bytes();
        let mut i = 0;
        while i < bytes.len() {
            let space = is_space(bytes[i]);
            let mut j = i + 1;
            while j < bytes.len() && is_space(bytes[j]) == space {
                j += 1;
            }
            if space {
                if bytes[i..j].iter().any(|&b| b == b'\n' || b == b'\r') {
                    self.push(Inline::SoftBreak);
                } else {
                    self.push(Inline::Space);
                }
            } else {
                self.push_str(&s[i..j]);
            }
            i = j;
        }
    }

    pub fn into_vec(self) -> Vec<Inline> {
        self.0
    }
}

/// `last <> x` where they meet: `None` if `x` melded into `last`, else `x`
/// back. (The decision looks at references, so `x` moves at most once.)
pub(crate) fn meld(last: &mut Inline, x: Inline) -> Option<Inline> {
    use Inline::*;
    enum How {
        Drop,
        Soft,
        Hard,
        Concat,
        Append,
    }
    let how = match (&*last, &x) {
        (Space, Space)
        | (SoftBreak, Space)
        | (LineBreak, Space)
        | (LineBreak, SoftBreak)
        | (SoftBreak, SoftBreak) => How::Drop,
        (Space, SoftBreak) => How::Soft,
        (Space | SoftBreak, LineBreak) => How::Hard,
        (Str(_), Str(_)) => How::Concat,
        (Emph(_), Emph(_))
        | (Underline(_), Underline(_))
        | (Strong(_), Strong(_))
        | (Subscript(_), Subscript(_))
        | (Superscript(_), Superscript(_))
        | (Strikeout(_), Strikeout(_)) => How::Append,
        _ => return Some(x),
    };
    match how {
        How::Drop => {}
        How::Soft => *last = SoftBreak,
        How::Hard => *last = LineBreak,
        How::Concat => {
            if let (Str(a), Str(b)) = (last, x) {
                a.push_str(&b);
            }
        }
        How::Append => match (last, x) {
            (Emph(a), Emph(b))
            | (Underline(a), Underline(b))
            | (Strong(a), Strong(b))
            | (Subscript(a), Subscript(b))
            | (Superscript(a), Superscript(b))
            | (Strikeout(a), Strikeout(b)) => a.extend(b),
            _ => unreachable!("checked above"),
        },
    }
    None
}

/// `Text.Pandoc.Builder.text` onto the end of `v`, not melding with what is
/// there (adjacent pieces of one text never meld with each other).
pub(crate) fn text_pieces(v: &mut Vec<Inline>, s: &str) {
    let is_space = |b: u8| matches!(b, b' ' | b'\t' | b'\n' | b'\r');
    let bytes = s.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let space = is_space(bytes[i]);
        let mut j = i + 1;
        while j < bytes.len() && is_space(bytes[j]) == space {
            j += 1;
        }
        v.push(if !space {
            Inline::Str(s[i..j].into())
        } else if bytes[i..j].iter().any(|&b| b == b'\n' || b == b'\r') {
            Inline::SoftBreak
        } else {
            Inline::Space
        });
        i = j;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use panir::Inline::*;

    #[test]
    fn melds() {
        let mut x = Inlines::new();
        x.push_text("a  b\n c");
        x.push(Emph(vec![Str("d".into())]));
        x.push(Emph(vec![Str("e".into())]));
        x.push_str("f");
        x.push_text(" ");
        x.push(SoftBreak);
        assert_eq!(
            x.into_vec(),
            vec![
                Str("a".into()),
                Space,
                Str("b".into()),
                SoftBreak,
                Str("c".into()),
                Emph(vec![Str("d".into()), Str("e".into())]),
                Str("f".into()),
                SoftBreak,
            ]
        );
    }
}

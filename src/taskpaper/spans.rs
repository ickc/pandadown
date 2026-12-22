//! Where each piece of TaskPaper's syntax is, for an editor to style the
//! text: the manner of [`crate::source_spans`], with this module's kinds.

use std::ops::Range;

use super::{Kind, Outline, State};

/// What a [`Span`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SpanKind {
    // ---- a line, from its indentation to its last character that is not
    // a space or a tab
    Project,
    Task,
    Note,
    // ---- inside it
    /// The tabs and spaces it begins with.
    Indent,
    /// A task's `-` and the space or tab after it.
    TaskMarker,
    /// The text (a task's after its marker, a project's name, a note's),
    /// without the tags.
    Body,
    /// A project's `:`.
    Colon,
    /// A tag, `@due(2026-07-05)`.
    Tag,
    /// A tag's `@` and name, `@due`, inside its `Tag`.
    TagName,
    /// A tag's value, `2026-07-05`, inside its parentheses and its `Tag`
    /// (none for `@done()`).
    TagValue,
}

impl SpanKind {
    /// Is it a line (rather than a piece of one)?
    pub fn is_line(self) -> bool {
        matches!(self, SpanKind::Project | SpanKind::Task | SpanKind::Note)
    }

    /// The kind's name in snake case, as `pandadown -f taskpaper -t spans`
    /// prints it.
    pub fn name(self) -> &'static str {
        match self {
            SpanKind::Project => "project",
            SpanKind::Task => "task",
            SpanKind::Note => "note",
            SpanKind::Indent => "indent",
            SpanKind::TaskMarker => "task_marker",
            SpanKind::Body => "body",
            SpanKind::Colon => "colon",
            SpanKind::Tag => "tag",
            SpanKind::TagName => "tag_name",
            SpanKind::TagValue => "tag_value",
        }
    }
}

/// A stretch of the text, in bytes (on character boundaries), what it is,
/// and the state of its line's item.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub range: Range<usize>,
    pub kind: SpanKind,
    /// The item's state: `Done` or `Cancelled` by a tag of its own or an
    /// ancestor's (to dim it); the same on all of a line's spans.
    pub state: State,
    /// An ancestor is done or cancelled (the item is under it, whatever
    /// its own tags; the tree-sitter grammar's `dim_` items).
    pub inherited: bool,
}

/// Each line's span, then its pieces': in the text's order, a line before
/// what is inside it, a tag before its name and value. Two spans nest or
/// are apart; empty ones are left out (an empty task's body, a value of
/// `()`). Blank lines have none.
///
/// ```
/// use pandadown::taskpaper::{SpanKind, State, spans};
///
/// let text = "- milk @done\n";
/// let got: Vec<(&str, SpanKind, State)> =
///     spans(text).iter().map(|s| (&text[s.range.clone()], s.kind, s.state)).collect();
/// assert_eq!(got, [
///     ("- milk @done", SpanKind::Task, State::Done),
///     ("- ", SpanKind::TaskMarker, State::Done),
///     ("milk", SpanKind::Body, State::Done),
///     ("@done", SpanKind::Tag, State::Done),
///     ("@done", SpanKind::TagName, State::Done),
/// ]);
/// ```
pub fn spans(text: &str) -> Vec<Span> {
    let o = Outline::parse(text);
    let mut out = Vec::new();
    for it in &o.items {
        let inherited = it.parent.is_some_and(|p| o.items[p].state != State::Open);
        let mut push = |range: Range<usize>, kind: SpanKind| {
            if !range.is_empty() {
                out.push(Span {
                    range,
                    kind,
                    state: it.state,
                    inherited,
                });
            }
        };
        push(
            it.range.clone(),
            match it.kind {
                Kind::Project => SpanKind::Project,
                Kind::Task => SpanKind::Task,
                Kind::Note => SpanKind::Note,
            },
        );
        push(it.indent.clone(), SpanKind::Indent);
        if let Some(m) = &it.marker {
            push(m.clone(), SpanKind::TaskMarker);
        }
        push(it.body.clone(), SpanKind::Body);
        if let Some(c) = &it.colon {
            push(c.clone(), SpanKind::Colon);
        }
        for t in &it.tags {
            push(t.range.clone(), SpanKind::Tag);
            push(t.range.start..t.name.end, SpanKind::TagName);
            if let Some(v) = &t.value {
                push(v.clone(), SpanKind::TagValue);
            }
        }
    }
    out
}

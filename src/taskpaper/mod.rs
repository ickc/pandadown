//! TaskPaper: outlines of projects, tasks and notes, in the dialect of
//! Kolen's Zed extension (`ickc/zed-taskpaper`), as a model an editor can
//! use beside the text, a reader to pandoc's AST and a writer from it,
//! TaskPaper 3's queries, and edits.
//!
//! ```
//! use pandadown::taskpaper::{Kind, Outline, State};
//!
//! let text = "Home:\n\t- buy milk @done\n\t- water plants @due(2026-07-05)\n";
//! let outline = Outline::parse(text);
//! assert_eq!(outline.items[0].kind, Kind::Project);
//! assert_eq!(outline.body(1), "buy milk");
//! assert_eq!(outline.items[1].state, State::Done);
//! assert_eq!(outline.tag_value(2, "due"), Some("2026-07-05"));
//! ```
//!
//! - **The model** ([`Outline`]): each line that is not blank is an
//!   [`Item`], with its kind, its nesting, where its parts are (byte ranges
//!   of the text) and its state.
//! - **Spans** ([`spans`]): where each piece of syntax is, for an editor to
//!   style the text, in the manner of [`crate::source_spans`].
//! - **pandoc's AST** ([`read`], [`write`](fn@write), [`to_html`], [`to_html_blocks`]);
//!   **Markdown** ([`to_markdown`], [`from_markdown`]: an outline through
//!   Markdown and back is the outline).
//! - **Queries** ([`Query`]): TaskPaper 3's item paths.
//! - **Edits** ([`toggle_done`], [`toggle_cancelled`], [`archive`],
//!   [`sort_by_due`], [`toggle_note`], [`format`](fn@format)) and counts
//!   ([`project_counts`]): text in, [`Edit`]s out.
//!
//! The dialect (`docs/taskpaper.md` says more):
//!
//! - a **task** is a line that begins with `-` and then a space, a tab or
//!   its end; a **project** is any other line that ends with `:` once its
//!   trailing whitespace and tags are taken off; a **note** is any other
//!   line that is not blank;
//! - **tags** (`@name`, `@name(value)`) count only as a run at the end of a
//!   line, each after whitespace; `@done` and `@cancelled` finish the item
//!   and everything under it;
//! - **nesting**: one level for each tab or space of indentation, as
//!   Python's indentation: deeper than the line before is a child, as deep
//!   as an open level is that level, between two levels is the shallower
//!   one. At most [`MAX_DEPTH`] levels; deeper lines are the deepest's
//!   siblings.
//!
//! A line ends at `\n`, `\r\n` or a lone `\r`, as pandadown's markdown
//! reader counts them; a byte order mark at the start is not text. Any text
//! is an outline: parsing never fails, never panics, and takes time linear
//! in the text's length.

#![forbid(unsafe_code)]

mod date;
mod edit;
mod pandoc;
mod query;
mod spans;

use std::ops::Range;

pub use date::{Date, DateTime};
pub use edit::{
    Counts, Edit, archive, format, project_counts, sort_by_due, toggle_cancelled, toggle_done,
    toggle_note,
};
pub use pandoc::{from_markdown, markdown_ast, read, to_html, to_html_blocks, to_markdown, write};
pub use query::{Query, QueryError, with_ancestors};
pub use spans::{Span, SpanKind, spans};

/// The deepest level an item can be at (the top level is 0): as the
/// tree-sitter grammar's scanner, whose stack holds 128 levels. A line
/// indented deeper than one more than this is the deepest level's.
pub const MAX_DEPTH: usize = 127;

/// What a line is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Project,
    Task,
    Note,
}

impl Kind {
    /// `project`, `task` or `note` (TaskPaper's `@type`).
    pub fn name(self) -> &'static str {
        match self {
            Kind::Project => "project",
            Kind::Task => "task",
            Kind::Note => "note",
        }
    }
}

/// Whether an item is finished: by a `@done` or `@cancelled` tag of its own
/// or of an ancestor's (`@cancelled` wins over `@done`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum State {
    Open,
    Done,
    Cancelled,
}

/// A tag at the end of a line: `@name` or `@name(value)`. The ranges are
/// bytes of the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tag {
    /// The whole tag, from its `@` to its `)` (or the name's end).
    pub range: Range<usize>,
    /// The name, without the `@`.
    pub name: Range<usize>,
    /// The value, inside the parentheses (empty for `@name()`); `None`
    /// without parentheses.
    pub value: Option<Range<usize>>,
}

/// A line that is not blank. Ranges are bytes of the text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    pub kind: Kind,
    /// The line's number, from 0 (blank lines counted).
    pub line: usize,
    /// The line, from its indentation to its last character that is not a
    /// space or a tab.
    pub range: Range<usize>,
    /// The indentation: the tabs and spaces it begins with (each is a
    /// level, but see [`Item::depth`]).
    pub indent: Range<usize>,
    /// A task's `-` and the space or tab after it.
    pub marker: Option<Range<usize>>,
    /// The text: a task's after its marker, a project's name before its
    /// colon, a note's; without the whitespace around it and the tags.
    /// Empty (where it would begin) if there is none.
    pub body: Range<usize>,
    /// A project's `:`.
    pub colon: Option<Range<usize>>,
    /// The tags at the end of the line, in order.
    pub tags: Vec<Tag>,
    /// How deep it is in the outline: 0 at the top.
    pub depth: usize,
    /// The item it is under.
    pub parent: Option<usize>,
    /// Its own `@done` or `@cancelled` (`@cancelled` wins).
    pub own_state: State,
    /// Its state: its own, or an ancestor's (`@cancelled` wins).
    pub state: State,
}

/// A TaskPaper text read as an outline: its lines, and an [`Item`] for each
/// that is not blank, in order.
#[derive(Clone, Debug)]
pub struct Outline<'a> {
    pub text: &'a str,
    /// Each line's range, without its line ending (blank lines too).
    pub lines: Vec<Range<usize>>,
    pub items: Vec<Item>,
}

/// A character of a tag's name: as the grammar's scanner (ASCII letters
/// and digits, `_`, `.`, `-`, and anything not ASCII).
pub(crate) fn is_tag_name_char(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_' || c == '.' || c == '-' || !c.is_ascii()
}

fn is_inline_ws(c: char) -> bool {
    c == ' ' || c == '\t'
}

/// The trailing tags of `content` (a line without its indentation and
/// line ending): where its body ends once trailing whitespace and the run
/// of tags are taken off, and the tags (offsets in `content`). The rules
/// of `body_end_without_tags` in the grammar's scanner, on bytes: every
/// byte of a character that is not ASCII is a name's, as the character
/// is, so the places it stops at are characters' boundaries.
pub(crate) fn split_trailing_tags(content: &str) -> (usize, Vec<Tag>) {
    let b = content.as_bytes();
    let name = |c: u8| c.is_ascii_alphanumeric() || matches!(c, b'_' | b'.' | b'-') || c >= 0x80;
    let ws = |c: u8| c == b' ' || c == b'\t';
    let mut end = b.len();
    while end > 0 && ws(b[end - 1]) {
        end -= 1;
    }
    // each tag's `@`, last first
    let mut starts: Vec<usize> = Vec::new();
    loop {
        let mut e = end;
        if e > 0 && b[e - 1] == b')' {
            // a value: back to its `(`, which no `)` may come before
            match b[..e - 1].iter().rposition(|&c| c == b'(' || c == b')') {
                Some(p) if b[p] == b'(' => e = p,
                _ => break,
            }
        }
        let mut j = e;
        while j > 0 && name(b[j - 1]) {
            j -= 1;
        }
        if j == e || j == 0 || b[j - 1] != b'@' {
            break;
        }
        if j >= 2 && !ws(b[j - 2]) {
            break;
        }
        starts.push(j - 1);
        end = j - 1;
        while end > 0 && ws(b[end - 1]) {
            end -= 1;
        }
    }
    let tags = starts
        .iter()
        .rev()
        .map(|&at| {
            let mut j = at + 1;
            while j < b.len() && name(b[j]) {
                j += 1;
            }
            if j < b.len() && b[j] == b'(' {
                let k = j + b[j..]
                    .iter()
                    .position(|&c| c == b')')
                    .unwrap_or(b.len() - j);
                Tag {
                    range: at..(k + 1).min(b.len()),
                    name: at + 1..j,
                    value: Some(j + 1..k),
                }
            } else {
                Tag {
                    range: at..j,
                    name: at + 1..j,
                    value: None,
                }
            }
        })
        .collect();
    (end, tags)
}

/// Each line's range in `text`, without its line ending (`\n`, `\r\n` or
/// a lone `\r`), after a byte order mark. A text that ends with a line
/// ending has no empty line after it.
fn line_ranges(text: &str) -> Vec<Range<usize>> {
    let b = text.as_bytes();
    let mut start = if text.starts_with('\u{feff}') { 3 } else { 0 };
    let mut lines = Vec::new();
    let mut i = start;
    while i < b.len() {
        match b[i] {
            b'\n' => {
                lines.push(start..i);
                i += 1;
                start = i;
            }
            b'\r' => {
                lines.push(start..i);
                i += if b.get(i + 1) == Some(&b'\n') { 2 } else { 1 };
                start = i;
            }
            _ => i += 1,
        }
    }
    if start < b.len() {
        lines.push(start..b.len());
    }
    lines
}

fn trim_range(text: &str, r: Range<usize>) -> Range<usize> {
    let s = &text[r.clone()];
    let start = r.start + (s.len() - s.trim_start_matches(is_inline_ws).len());
    let end = r.start + s.trim_end_matches(is_inline_ws).len();
    if start >= end {
        start..start
    } else {
        start..end
    }
}

impl<'a> Outline<'a> {
    /// Read a text as an outline.
    pub fn parse(text: &'a str) -> Outline<'a> {
        let lines = line_ranges(text);
        let mut items: Vec<Item> = Vec::new();
        // the open levels: each one's indentation (in characters) and the
        // item whose children are at it; the top level's is 0, under no
        // item
        let mut levels: Vec<(usize, Option<usize>)> = vec![(0, None)];
        for (line, r) in lines.iter().enumerate() {
            let s = &text[r.clone()];
            let content = s.trim_start_matches(is_inline_ws);
            if content.is_empty() {
                continue;
            }
            // tabs and spaces are one byte each
            let indent = s.len() - content.len();
            let at = r.start + indent;
            let (body_end, mut tags) = split_trailing_tags(content);
            for t in &mut tags {
                t.range = t.range.start + at..t.range.end + at;
                t.name = t.name.start + at..t.name.end + at;
                t.value = t.value.as_ref().map(|v| v.start + at..v.end + at);
            }
            let body_all = at..at + body_end;
            let is_task = content == "-" || content.starts_with("- ") || content.starts_with("-\t");
            let (kind, marker, body, colon) = if is_task {
                // (`-` and a space or a tab, but not past the line's last
                // character)
                let last = at + content.trim_end_matches(is_inline_ws).len();
                let m = at..(at + 2).min(last);
                let body = trim_range(text, m.end..body_all.end.max(m.end));
                (Kind::Task, Some(m), body, None)
            } else if text[body_all.clone()].ends_with(':') {
                let colon = body_all.end - 1..body_all.end;
                let body = trim_range(text, at..colon.start);
                (Kind::Project, None, body, Some(colon))
            } else {
                (Kind::Note, None, trim_range(text, body_all), None)
            };

            // its level: as the grammar's scanner (an indent stack)
            if let Some(prev) = items.len().checked_sub(1) {
                let top = levels.last().map_or(0, |l| l.0);
                if indent > top {
                    if levels.len() <= MAX_DEPTH {
                        levels.push((indent, Some(prev)));
                    }
                } else if indent < top {
                    while levels.len() > 1 && levels.last().is_some_and(|l| l.0 > indent) {
                        levels.pop();
                    }
                }
            }
            let parent = levels.last().and_then(|l| l.1);
            let depth = levels.len() - 1;

            let named = |n: &str| tags.iter().any(|t| &text[t.name.clone()] == n);
            let own_state = if named("cancelled") {
                State::Cancelled
            } else if named("done") {
                State::Done
            } else {
                State::Open
            };
            let state = match (parent.map_or(State::Open, |p| items[p].state), own_state) {
                (State::Cancelled, _) | (_, State::Cancelled) => State::Cancelled,
                (State::Done, _) | (_, State::Done) => State::Done,
                _ => State::Open,
            };
            items.push(Item {
                kind,
                line,
                range: r.start..r.start + s.trim_end_matches(is_inline_ws).len(),
                indent: r.start..at,
                marker,
                body,
                colon,
                tags,
                depth,
                parent,
                own_state,
                state,
            });
        }
        Outline { text, lines, items }
    }

    /// Item `i`'s text (its [`Item::body`]).
    pub fn body(&self, i: usize) -> &'a str {
        &self.text[self.items[i].body.clone()]
    }

    /// A tag's name, without its `@`.
    pub fn tag_name(&self, tag: &Tag) -> &'a str {
        &self.text[tag.name.clone()]
    }

    /// A tag's value: `""` for `@name` and `@name()`.
    pub fn tag_value_of(&self, tag: &Tag) -> &'a str {
        tag.value.as_ref().map_or("", |v| &self.text[v.clone()])
    }

    /// Item `i`'s first tag named `name`.
    pub fn tag(&self, i: usize, name: &str) -> Option<&Tag> {
        self.items[i]
            .tags
            .iter()
            .find(|t| &self.text[t.name.clone()] == name)
    }

    /// The value of item `i`'s first tag named `name` (`""` if it has
    /// none).
    pub fn tag_value(&self, i: usize, name: &str) -> Option<&'a str> {
        self.tag(i, name).map(|t| self.tag_value_of(t))
    }

    /// The items under item `i` (its descendants), which follow it.
    pub fn subtree(&self, i: usize) -> Range<usize> {
        let depth = self.items[i].depth;
        let mut end = i + 1;
        while end < self.items.len() && self.items[end].depth > depth {
            end += 1;
        }
        i + 1..end
    }

    /// Item `i`'s children, in order.
    pub fn children(&self, i: usize) -> impl Iterator<Item = usize> + '_ {
        self.subtree(i)
            .filter(move |&j| self.items[j].parent == Some(i))
    }

    /// The item on line `line` (from 0), if it is not blank.
    pub fn item_at_line(&self, line: usize) -> Option<usize> {
        self.items.binary_search_by_key(&line, |it| it.line).ok()
    }

    /// The names of the projects item `i` is in, outermost first.
    pub fn project_path(&self, i: usize) -> Vec<&'a str> {
        let mut path = Vec::new();
        let mut cur = self.items[i].parent;
        while let Some(p) = cur {
            if self.items[p].kind == Kind::Project {
                path.push(self.body(p));
            }
            cur = self.items[p].parent;
        }
        path.reverse();
        path
    }

    /// The line ending after line `line` (`""` after the last line if the
    /// text does not end with one).
    pub fn line_ending(&self, line: usize) -> &'a str {
        let end = self.lines[line].end;
        let b = self.text.as_bytes();
        match b.get(end) {
            Some(b'\r') if b.get(end + 1) == Some(&b'\n') => "\r\n",
            Some(b'\r') => "\r",
            Some(b'\n') => "\n",
            _ => "",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kinds_and_tags() {
        let doc = Outline::parse(
            "Home: @weekend\n\t- milk @due(2026-07-05) @done\n\tsee bob@example.com\n",
        );
        assert_eq!(doc.items.len(), 3);
        assert_eq!(doc.items[0].kind, Kind::Project);
        assert_eq!(doc.body(0), "Home");
        assert_eq!(doc.items[0].tags.len(), 1);
        assert_eq!(doc.items[1].kind, Kind::Task);
        assert_eq!(doc.body(1), "milk");
        assert_eq!(doc.tag_value(1, "due"), Some("2026-07-05"));
        assert_eq!(doc.items[1].state, State::Done);
        assert_eq!(doc.items[2].kind, Kind::Note);
        assert!(doc.items[2].tags.is_empty(), "an email address is no tag");
    }

    #[test]
    fn inheritance() {
        let doc = Outline::parse("P: @done\n\t- a\n\t\t- b\n- c @cancelled\n\t- d\n- e\n");
        let states: Vec<State> = doc.items.iter().map(|it| it.state).collect();
        use State::*;
        assert_eq!(states, [Done, Done, Done, Cancelled, Cancelled, Open]);
        assert_eq!(doc.items[1].own_state, Open);
    }

    #[test]
    fn mid_line_done_is_not_a_tag() {
        let doc = Outline::parse("- a @done b\n\t- child\n");
        assert!(doc.items[0].tags.is_empty());
        assert_eq!(doc.items[1].state, State::Open);
    }

    #[test]
    fn subtree_and_path() {
        let doc = Outline::parse("A:\n\tB:\n\t\t- t\n- top\n");
        assert_eq!(doc.subtree(0), 1..3);
        assert_eq!(doc.project_path(2), vec!["A", "B"]);
        assert_eq!(doc.children(0).collect::<Vec<_>>(), [1]);
    }

    #[test]
    fn line_endings() {
        for nl in ["\n", "\r\n", "\r"] {
            let text = format!("Home: @weekend{nl}\t- milk @done{nl}{nl}x");
            let doc = Outline::parse(&text);
            assert_eq!(doc.lines.len(), 4);
            assert_eq!(doc.body(0), "Home");
            assert_eq!(doc.items[1].state, State::Done);
            assert_eq!(doc.items[2].line, 3);
            assert_eq!(doc.line_ending(0), nl);
            assert_eq!(doc.line_ending(3), "");
        }
    }

    #[test]
    fn trailing_whitespace_and_colon_in_value() {
        let doc = Outline::parse("Errands: \n\t- meet @at(10:30)  \n");
        assert_eq!(doc.items[0].kind, Kind::Project);
        assert_eq!(doc.tag_value(1, "at"), Some("10:30"));
        assert_eq!(doc.body(1), "meet");
        assert_eq!(&doc.text[doc.items[1].range.clone()], "\t- meet @at(10:30)");
    }

    /// As the grammar's scanner: a line between two open levels is the
    /// shallower one's; the first line is at the top however indented.
    #[test]
    fn levels_as_an_indent_stack() {
        let doc = Outline::parse("A:\n\t\t\t- deep\n\tmiddle\n\tunder middle\n");
        let depths: Vec<usize> = doc.items.iter().map(|it| it.depth).collect();
        assert_eq!(depths, [0, 1, 0, 1]);
        assert_eq!(doc.items[3].parent, Some(2));
        let doc = Outline::parse("\tA\n\tB\n");
        assert_eq!(doc.items[1].parent, Some(0));
    }

    #[test]
    fn depth_is_capped() {
        let text: String = (0..300).map(|i| "\t".repeat(i) + "- x\n").collect();
        let doc = Outline::parse(&text);
        assert_eq!(doc.items.iter().map(|it| it.depth).max(), Some(MAX_DEPTH));
    }

    #[test]
    fn empty_task_and_tags_only() {
        let doc = Outline::parse("-\n- @done\n-\t\n@a @b(c)\n:\n");
        assert_eq!(doc.items[0].kind, Kind::Task);
        assert_eq!(doc.body(0), "");
        assert_eq!(doc.items[1].body, 4..4);
        assert_eq!(doc.items[1].state, State::Done);
        assert_eq!(doc.items[2].kind, Kind::Task);
        assert_eq!(doc.items[3].kind, Kind::Note);
        assert_eq!(doc.items[3].tags.len(), 2);
        assert_eq!(doc.items[4].kind, Kind::Project);
        assert_eq!(doc.body(4), "");
    }
}

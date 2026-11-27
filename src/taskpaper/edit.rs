//! Edits as pure functions, text in and edits out: ported from the code
//! actions and the formatter of `ickc/zed-taskpaper`'s language server
//! (`actions.rs`), and its counts (`analysis.rs`). The caller gives
//! today's date.

use std::ops::Range;

use super::{Date, Kind, Outline, State};

/// A change to the text: the bytes of `range` replaced by `text`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    pub range: Range<usize>,
    pub text: String,
}

impl Edit {
    /// The text with the edits made (in order, apart from each other).
    pub fn apply(text: &str, edits: &[Edit]) -> String {
        let mut out = String::with_capacity(text.len());
        let mut at = 0;
        for e in edits {
            out.push_str(&text[at..e.range.start]);
            out.push_str(&e.text);
            at = e.range.end;
        }
        out.push_str(&text[at..]);
        out
    }
}

/// Item `i`'s line made `new` (its line ending kept).
fn line_edit(o: &Outline, i: usize, new: String) -> Edit {
    Edit {
        range: o.lines[o.items[i].line].clone(),
        text: new,
    }
}

/// Add or remove a tag at the end of item `i`'s line: removed with the
/// whitespace before it; added after one space, with a value if given.
fn toggle(o: &Outline, i: usize, name: &str, value: Option<String>) -> Edit {
    let line = &o.text[o.lines[o.items[i].line].clone()];
    let base = o.lines[o.items[i].line].start;
    match o.tag(i, name) {
        Some(tag) => {
            let mut start = tag.range.start - base;
            while start > 0 && matches!(line.as_bytes()[start - 1], b' ' | b'\t') {
                start -= 1;
            }
            let new = format!(
                "{}{}",
                &line[..start],
                line[tag.range.end - base..].trim_end()
            );
            line_edit(o, i, new)
        }
        None => {
            let tag = match value {
                Some(v) => format!(" @{name}({v})"),
                None => format!(" @{name}"),
            };
            line_edit(o, i, format!("{}{tag}", line.trim_end()))
        }
    }
}

/// Mark item `i` `@done(today)`, or take its `@done` off.
///
/// ```
/// use pandadown::taskpaper::{Date, Edit, Outline, toggle_done};
///
/// let text = "- milk\n";
/// let o = Outline::parse(text);
/// let e = toggle_done(&o, 0, Date::new(2026, 11, 27).unwrap());
/// assert_eq!(Edit::apply(text, &[e]), "- milk @done(2026-11-27)\n");
/// ```
pub fn toggle_done(o: &Outline, i: usize, today: Date) -> Edit {
    toggle(o, i, "done", Some(today.to_string()))
}

/// Mark item `i` `@cancelled`, or take its `@cancelled` off.
pub fn toggle_cancelled(o: &Outline, i: usize) -> Edit {
    toggle(o, i, "cancelled", None)
}

/// A task made a note (its `- ` taken off), a note made a task; `None` for
/// a project.
pub fn toggle_note(o: &Outline, i: usize) -> Option<Edit> {
    let it = &o.items[i];
    let indent = &o.text[it.indent.clone()];
    let content = &o.text[it.indent.end..o.lines[it.line].end];
    let new = match it.kind {
        Kind::Task => content
            .strip_prefix("- ")
            .or_else(|| content.strip_prefix("-\t"))
            .unwrap_or(content.strip_prefix('-').unwrap_or(content))
            .to_owned(),
        Kind::Note => format!("- {content}"),
        Kind::Project => return None,
    };
    Some(line_edit(o, i, format!("{indent}{new}")))
}

/// The lines of item `i` and its subtree: its line and its last
/// descendant's (blank lines between them included).
fn block_lines(o: &Outline, i: usize) -> (usize, usize) {
    let sub = o.subtree(i);
    let last = if sub.is_empty() {
        o.items[i].line
    } else {
        o.items[sub.end - 1].line
    };
    (o.items[i].line, last)
}

/// The line ending the text uses (its first line's), `\n` if none.
fn eol<'a>(o: &Outline<'a>) -> &'a str {
    (0..o.lines.len())
        .map(|l| o.line_ending(l))
        .find(|e| !e.is_empty())
        .unwrap_or("\n")
}

/// Item `i`'s children (with their subtrees) in the order of their `@due`
/// dates (`YYYY-MM-DD` at the start of the value); those without one
/// after, in their order. `None` if there is nothing to sort or they are
/// in order already. The blank lines after a child go with it.
pub fn sort_by_due(o: &Outline, i: usize) -> Option<Edit> {
    let children: Vec<usize> = o.children(i).collect();
    if children.len() < 2 {
        return None;
    }
    let mut blocks: Vec<(Option<Date>, usize, usize)> = children
        .iter()
        .map(|&j| {
            let due = o.tag_value(j, "due").and_then(Date::parse_prefix);
            let (first, last) = block_lines(o, j);
            (due, first, last)
        })
        .collect();
    for k in 0..blocks.len() - 1 {
        blocks[k].2 = blocks[k + 1].1 - 1;
    }
    let sorted = blocks
        .windows(2)
        .all(|w| matches!((w[0].0, w[1].0), (Some(a), Some(b)) if a <= b) || w[1].0.is_none());
    if sorted {
        return None;
    }
    let region = o.lines[blocks[0].1].start..o.lines[blocks[blocks.len() - 1].2].end;
    blocks.sort_by_key(|&(due, first, _)| (due.is_none(), due, first));
    let lines: Vec<&str> = blocks
        .iter()
        .flat_map(|&(_, first, last)| (first..=last).map(|l| &o.text[o.lines[l].clone()]))
        .collect();
    Some(Edit {
        range: region,
        text: lines.join(eol(o)),
    })
}

/// Is item `i` in the top-level `Archive:` project?
fn in_archive(o: &Outline, i: usize) -> bool {
    let mut cur = Some(i);
    while let Some(j) = cur {
        let it = &o.items[j];
        if it.kind == Kind::Project && it.parent.is_none() && o.body(j) == "Archive" {
            return true;
        }
        cur = it.parent;
    }
    false
}

/// A line of a subtree based at `old` characters of indentation moved to
/// `new` levels: its leading whitespace made tabs. Blank lines stay.
fn reindent(line: &str, old: usize, new: usize) -> String {
    if line.trim().is_empty() {
        return line.to_owned();
    }
    let rest = line.trim_start_matches([' ', '\t']);
    let indent = line.len() - rest.len();
    format!("{}{rest}", "\t".repeat(indent.saturating_sub(old) + new))
}

/// Every finished item that is not under another finished one, with its
/// subtree, moved to the top of a top-level `Archive:` project (made at the
/// end if there is none), each marked `@project(A / B)` with the projects
/// it was in, as TaskPaper 3 does. `None` if nothing is finished. The edit
/// replaces the whole text (after a byte order mark).
pub fn archive(o: &Outline) -> Option<Edit> {
    let targets: Vec<usize> = (0..o.items.len())
        .filter(|&i| {
            let it = &o.items[i];
            it.state != State::Open
                && it.parent.is_none_or(|p| o.items[p].state == State::Open)
                && !in_archive(o, i)
        })
        .collect();
    if targets.is_empty() {
        return None;
    }
    let mut moved = vec![false; o.lines.len()];
    let mut blocks: Vec<Vec<String>> = Vec::new();
    for &i in &targets {
        let it = &o.items[i];
        let (first, last) = block_lines(o, i);
        let base = it.indent.len();
        let mut block: Vec<String> = (first..=last)
            .map(|l| {
                moved[l] = true;
                reindent(&o.text[o.lines[l].clone()], base, 1)
            })
            .collect();
        let path = o.project_path(i);
        if !path.is_empty() {
            block[0] = format!("{} @project({})", block[0].trim_end(), path.join(" / "));
        }
        blocks.push(block);
    }
    let archive_line = o
        .items
        .iter()
        .enumerate()
        .find(|&(i, it)| it.kind == Kind::Project && it.parent.is_none() && o.body(i) == "Archive")
        .map(|(_, it)| it.line);
    let mut out: Vec<String> = Vec::new();
    for (l, r) in o.lines.iter().enumerate() {
        if moved[l] {
            continue;
        }
        out.push(o.text[r.clone()].to_owned());
        if Some(l) == archive_line {
            out.extend(blocks.iter().flatten().cloned());
        }
    }
    if archive_line.is_none() {
        out.push("Archive:".to_owned());
        out.extend(blocks.iter().flatten().cloned());
    }
    let nl = eol(o);
    let start = if o.text.starts_with('\u{feff}') { 3 } else { 0 };
    let ended = o.lines.last().is_some_and(|l| l.end < o.text.len());
    let mut text = out.join(nl);
    if ended {
        text.push_str(nl);
    }
    Some(Edit {
        range: start..o.text.len(),
        text,
    })
}

/// The formatter: trailing whitespace taken off, one space between the
/// text and each tag, leading whitespace made tabs (one for each tab or
/// space: each is a level), whitespace-only lines made empty. One edit for
/// each line that changes, in order.
///
/// One change from zed-taskpaper's formatter: a note of tags alone
/// (`@a @b`) gets no space before its first tag, which would have
/// indented it a level.
pub fn format(o: &Outline) -> Vec<Edit> {
    let mut edits = Vec::new();
    let mut items = o.items.iter().peekable();
    for (l, r) in o.lines.iter().enumerate() {
        let line = &o.text[r.clone()];
        let Some(it) = items.next_if(|it| it.line == l) else {
            if !line.is_empty() {
                edits.push(Edit {
                    range: r.clone(),
                    text: String::new(),
                });
            }
            continue;
        };
        let indent = "\t".repeat(it.indent.len());
        let mut new = match (it.kind, &it.marker, &it.colon) {
            (Kind::Task, Some(m), _) => {
                let body = &o.text[m.end..it.body.end.max(m.end)];
                if body.is_empty() {
                    format!("{indent}-")
                } else {
                    format!("{indent}- {body}")
                }
            }
            (Kind::Project, _, Some(c)) => format!("{indent}{}", &o.text[it.indent.end..c.end]),
            _ => format!("{indent}{}", &o.text[it.body.clone()]),
        };
        for (k, tag) in it.tags.iter().enumerate() {
            if k > 0 || new.len() > indent.len() {
                new.push(' ');
            }
            new.push_str(&o.text[tag.range.clone()]);
        }
        if new != line {
            edits.push(Edit {
                range: r.clone(),
                text: new,
            });
        }
    }
    edits
}

/// A project's tasks (in its subtree) by state.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub open: usize,
    pub done: usize,
    pub cancelled: usize,
}

/// Each project (its index) and the tasks under it, open, done and
/// cancelled (a task's state is its own or an ancestor's), in order.
pub fn project_counts(o: &Outline) -> Vec<(usize, Counts)> {
    let mut counts: Vec<Counts> = vec![Counts::default(); o.items.len()];
    for (i, it) in o.items.iter().enumerate() {
        if it.kind != Kind::Task {
            continue;
        }
        let mut cur = Some(i);
        while let Some(j) = cur {
            let c = &mut counts[j];
            match it.state {
                State::Open => c.open += 1,
                State::Done => c.done += 1,
                State::Cancelled => c.cancelled += 1,
            }
            cur = o.items[j].parent;
        }
    }
    o.items
        .iter()
        .enumerate()
        .filter(|(_, it)| it.kind == Kind::Project)
        .map(|(i, _)| (i, counts[i]))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn archived(text: &str) -> Option<String> {
        let o = Outline::parse(text);
        archive(&o).map(|e| Edit::apply(text, &[e]))
    }

    #[test]
    fn archive_moves_subtree_with_breadcrumb() {
        assert_eq!(
            archived(
                "Home:\n\t- keep\n\t- done one @done\n\t\tsub note\nArchive:\n\t- older @done @project(Home)\n"
            )
            .unwrap(),
            "Home:\n\t- keep\nArchive:\n\t- done one @done @project(Home)\n\t\tsub note\n\t- older @done @project(Home)\n"
        );
    }

    #[test]
    fn archive_creates_project_and_deep_reindent() {
        assert_eq!(
            archived("A:\n\tB:\n\t\t- x @done\n\t\t\t- child\n").unwrap(),
            "A:\n\tB:\nArchive:\n\t- x @done @project(A / B)\n\t\t- child\n"
        );
        assert_eq!(
            archived("A:\r\n\t- x @done").unwrap(),
            "A:\r\nArchive:\r\n\t- x @done @project(A)"
        );
    }

    #[test]
    fn archive_only_the_topmost() {
        assert_eq!(
            archived("- a @done\n\t- b @done\n").unwrap(),
            "Archive:\n\t- a @done\n\t\t- b @done\n"
        );
        assert!(archived("- open\n").is_none());
    }

    #[test]
    fn sort_keeps_blank_lines_between_children() {
        let text = "P:\n\t- b @due(2026-07-09)\n\n\t- a @due(2026-07-01)\n\t- c\n";
        let o = Outline::parse(text);
        let e = sort_by_due(&o, 0).unwrap();
        assert_eq!(
            Edit::apply(text, &[e]),
            "P:\n\t- a @due(2026-07-01)\n\t- b @due(2026-07-09)\n\n\t- c\n"
        );
        let o = Outline::parse("P:\n\t- a @due(2026-07-01)\n\t- b\n");
        assert!(sort_by_due(&o, 0).is_none());
    }

    #[test]
    fn toggles() {
        let today = Date::new(2026, 11, 27).unwrap();
        let t = |text: &str, f: &dyn Fn(&Outline) -> Edit| {
            let o = Outline::parse(text);
            Edit::apply(text, &[f(&o)])
        };
        assert_eq!(
            t("- a @due(x)  \n", &|o| toggle_done(o, 0, today)),
            "- a @due(x) @done(2026-11-27)\n"
        );
        assert_eq!(
            t("- a @done @x\r\n", &|o| toggle_done(o, 0, today)),
            "- a @x\r\n"
        );
        assert_eq!(t("- a\t@cancelled\n", &|o| toggle_cancelled(o, 0)), "- a\n");
        assert_eq!(t("\t- a\n", &|o| toggle_note(o, 0).unwrap()), "\ta\n");
        assert_eq!(t("\ta\n", &|o| toggle_note(o, 0).unwrap()), "\t- a\n");
        assert!(toggle_note(&Outline::parse("P:"), 0).is_none());
    }

    #[test]
    fn format_normalizes() {
        let text = "P:  \n  - task   @due(x)  @done\n \n@a  @b\n-  @done\n- \n";
        let o = Outline::parse(text);
        let edits = format(&o);
        let texts: Vec<&str> = edits.iter().map(|e| e.text.as_str()).collect();
        assert_eq!(
            texts,
            [
                "P:",
                "\t\t- task @due(x) @done",
                "",
                "@a @b",
                "- @done",
                "-"
            ]
        );
        let once = Edit::apply(text, &edits);
        assert!(format(&Outline::parse(&once)).is_empty());
        assert!(format(&Outline::parse("- @done\n-\n")).is_empty());
    }

    #[test]
    fn counts() {
        let o = Outline::parse("P:\n\t- a\n\t- b @done\n\tQ: @cancelled\n\t\t- c\nR:\n");
        assert_eq!(
            project_counts(&o),
            [
                (
                    0,
                    Counts {
                        open: 1,
                        done: 1,
                        cancelled: 1
                    }
                ),
                (
                    3,
                    Counts {
                        open: 0,
                        done: 0,
                        cancelled: 1
                    }
                ),
                (5, Counts::default()),
            ]
        );
    }
}

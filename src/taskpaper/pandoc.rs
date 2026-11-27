//! TaskPaper to pandoc's AST and back.
//!
//! The reader:
//!
//! - a **project**: a `Div ("", ["project"], [])` (and `done` or
//!   `cancelled` when its own tag says so) holding a `Header` of level
//!   depth + 1 (6 at most), then its children's blocks. Under a task or a
//!   note too: the same `Div`, in the item. (A `Header` alone would lose
//!   where a project ends: in `A:` / `B:` / `- x under A`, the task would
//!   read back as `B`'s; and past level 6, a child project as a sibling.)
//! - **tasks** next to each other: one `BulletList`, an item a `Plain`
//!   beginning with pandoc's task box (`☐`, `☒` when the task has its own
//!   `@done`) and a space, then its children's blocks;
//! - a **note**: a `Para`; with children, a `Div ("", ["note"], [])`
//!   holding its `Para`, then its children's blocks;
//! - an item's text: words (`Str`) and spaces (`Space`; a run of spaces
//!   and tabs is one), no markup; a **tag**: `Span ("", ["tag"],
//!   [("tag-name", NAME), ("tag-value", VALUE)])` holding the tag's text
//!   (`tag-value` only when the tag has parentheses), as pandoc's org
//!   reader writes tags.
//!
//! The writer reads that back, and any other AST as best it can (`Header`
//! to a project nested by level, list items to tasks, `Para` and `Plain` to
//! notes, the rest to its text, a line a note): docs/taskpaper.md has the
//! rules and what cannot come back the same.

use panir::{Attr, Block, Div, Header, Inline, Pandoc, Span};

use super::{Kind, MAX_DEPTH, Outline, State, is_tag_name_char};
use crate::HtmlBlock;

const BOX: &str = "\u{2610}";
const TICKED: &str = "\u{2612}";

/// The words of `s`, split at spaces and tabs.
fn words(s: &str, out: &mut Vec<Inline>) {
    for w in s.split([' ', '\t']).filter(|w| !w.is_empty()) {
        if !out.is_empty() {
            out.push(Inline::Space);
        }
        out.push(Inline::Str(w.into()));
    }
}

/// An item's text and tags, as inlines: each tag a `Span` (`spans`), or
/// its text.
fn line_inlines(o: &Outline, i: usize, spans: bool, out: &mut Vec<Inline>) {
    words(o.body(i), out);
    tags(o, i, spans, out);
}

/// A project whose name ends with what reads as a tag (`Foo @bar:`):
/// its heading holds the line as written, colon and all, and has the
/// class `taskpaper` (else the writer would take `@bar` for a tag).
fn literal(o: &Outline, i: usize) -> bool {
    let body = o.body(i);
    o.items[i].kind == Kind::Project && super::split_trailing_tags(body).0 < body.len()
}

/// A project's heading: its name and tags, or its line as written.
fn heading(o: &Outline, i: usize, spans: bool, level: usize) -> Block {
    let it = &o.items[i];
    let mut content = Vec::new();
    let mut attr = Attr::default();
    match &it.colon {
        Some(_) if literal(o, i) => {
            words(&format!("{}:", o.body(i)), &mut content);
            tags(o, i, spans, &mut content);
            attr.classes.push("taskpaper".into());
        }
        _ => line_inlines(o, i, spans, &mut content),
    }
    Block::Header(Box::new(Header {
        level: level.min(6) as i64,
        attr,
        content,
    }))
}

fn tags(o: &Outline, i: usize, spans: bool, out: &mut Vec<Inline>) {
    for t in &o.items[i].tags {
        if !out.is_empty() {
            out.push(Inline::Space);
        }
        if !spans {
            let mut w = Vec::new();
            words(&o.text[t.range.clone()], &mut w);
            out.extend(w);
            continue;
        }
        let mut attributes = vec![("tag-name".into(), o.tag_name(t).into())];
        if t.value.is_some() {
            attributes.push(("tag-value".into(), o.tag_value_of(t).into()));
        }
        let mut content = Vec::new();
        words(&o.text[t.range.clone()], &mut content);
        out.push(Inline::Span(Box::new(Span {
            attr: Attr {
                classes: vec!["tag".into()],
                attributes,
                ..Attr::default()
            },
            content,
        })));
    }
}

fn state_classes(classes: &mut Vec<panir::Text>, s: State) {
    match s {
        State::Done => classes.push("done".into()),
        State::Cancelled => classes.push("cancelled".into()),
        State::Open => {}
    }
}

struct Reader<'a, 'o> {
    o: &'a Outline<'o>,
    children: Vec<Vec<usize>>,
}

impl Reader<'_, '_> {
    /// Items that are siblings, as blocks: tasks in a row one list.
    fn blocks(&self, items: &[usize]) -> Vec<Block> {
        let mut out = Vec::new();
        let mut run: Vec<Vec<Block>> = Vec::new();
        for &i in items {
            if self.o.items[i].kind == Kind::Task {
                run.push(self.task(i));
            } else {
                if !run.is_empty() {
                    out.push(Block::BulletList(std::mem::take(&mut run)));
                }
                out.push(self.item(i));
            }
        }
        if !run.is_empty() {
            out.push(Block::BulletList(run));
        }
        out
    }

    fn task(&self, i: usize) -> Vec<Block> {
        let it = &self.o.items[i];
        let ticked = self.o.tag(i, "done").is_some();
        let mut line = vec![Inline::Str(if ticked { TICKED } else { BOX }.into())];
        let mut rest = Vec::new();
        line_inlines(self.o, i, true, &mut rest);
        if !rest.is_empty() {
            line.push(Inline::Space);
            line.extend(rest);
        }
        let _ = it;
        let mut item = vec![Block::Plain(line)];
        item.extend(self.blocks(&self.children[i]));
        item
    }

    /// A project or a note.
    fn item(&self, i: usize) -> Block {
        let it = &self.o.items[i];
        let mut line = Vec::new();
        line_inlines(self.o, i, true, &mut line);
        let kids = &self.children[i];
        match it.kind {
            Kind::Project => {
                let mut classes = vec!["project".into()];
                state_classes(&mut classes, it.own_state);
                let mut content = vec![heading(self.o, i, true, it.depth + 1)];
                content.extend(self.blocks(kids));
                Block::Div(Box::new(Div {
                    attr: Attr {
                        classes,
                        ..Attr::default()
                    },
                    content,
                }))
            }
            _ if kids.is_empty() => Block::Para(line),
            _ => {
                let mut content = vec![Block::Para(line)];
                content.extend(self.blocks(kids));
                Block::Div(Box::new(Div {
                    attr: Attr {
                        classes: vec!["note".into()],
                        ..Attr::default()
                    },
                    content,
                }))
            }
        }
    }
}

/// The outline's top-level items and each item's children.
fn tree(o: &Outline) -> (Vec<usize>, Vec<Vec<usize>>) {
    let mut top = Vec::new();
    let mut children = vec![Vec::new(); o.items.len()];
    for (i, it) in o.items.iter().enumerate() {
        match it.parent {
            Some(p) => children[p].push(i),
            None => top.push(i),
        }
    }
    (top, children)
}

/// Read a TaskPaper text into pandoc's AST (the module's notes have the
/// mapping).
///
/// ```
/// use pandadown::taskpaper;
///
/// let doc = taskpaper::read("Home:\n\t- milk @done\n");
/// assert_eq!(
///     pandadown::to_html(&doc),
///     "<section class=\"project\">\n<h1>Home</h1>\n<ul class=\"task-list\">\n\
///      <li><label><input type=\"checkbox\" checked=\"\" />milk \
///      <span class=\"tag\" data-tag-name=\"done\">@done</span></label></li>\n</ul>\n</section>\n"
/// );
/// assert_eq!(taskpaper::write(&doc), "Home:\n\t- milk @done\n");
/// ```
pub fn read(text: &str) -> Pandoc {
    let o = Outline::parse(text);
    let (top, children) = tree(&o);
    let r = Reader { o: &o, children };
    Pandoc::new(r.blocks(&top))
}

/// The HTML of a TaskPaper text (as [`read`], then [`crate::to_html`]).
pub fn to_html(text: &str) -> String {
    crate::to_html(&read(text))
}

/// [`to_html`]'s HTML in pieces, each with the lines it came from, as
/// [`crate::markdown_to_html_blocks`] gives them: one for each top-level
/// project and note, one for each run of top-level tasks (a list), and one
/// for the end if anything is left. A piece's lines run from its first
/// item's to its last descendant's (counted from 1); the pieces joined
/// are `to_html`'s HTML.
pub fn to_html_blocks(text: &str) -> Vec<HtmlBlock> {
    let o = Outline::parse(text);
    let (top, children) = tree(&o);
    let r = Reader { o: &o, children };
    let last_line = |i: usize| {
        let sub = o.subtree(i);
        o.items[if sub.is_empty() { i } else { sub.end - 1 }].line + 1
    };
    // the top-level groups: a project or note alone, tasks in a row
    let mut groups: Vec<&[usize]> = Vec::new();
    let mut k = 0;
    while k < top.len() {
        let mut end = k + 1;
        if o.items[top[k]].kind == Kind::Task {
            while end < top.len() && o.items[top[end]].kind == Kind::Task {
                end += 1;
            }
        }
        groups.push(&top[k..end]);
        k = end;
    }
    let mut w = crate::html::Writer::new();
    let mut ends = Vec::new();
    for g in groups {
        w.top_blocks(&r.blocks(g));
        let first = o.items[g[0]].line + 1;
        ends.push((w.len(), (first, last_line(g[g.len() - 1]))));
    }
    let html = w.finish();
    let mut blocks = Vec::with_capacity(ends.len() + 1);
    let mut start = 0;
    for (end, lines) in ends {
        blocks.push(HtmlBlock {
            html: html[start..end].to_owned(),
            lines: Some(lines),
        });
        start = end;
    }
    if start < html.len() {
        blocks.push(HtmlBlock {
            html: html[start..].to_owned(),
            lines: None,
        });
    }
    blocks
}

// ---------------------------------------------------------------- markdown

/// The AST [`to_markdown`] writes: tags as their text; a project a bare
/// heading where headings can say where it ends, else the reader's `Div`.
struct Md<'a, 'o> {
    o: &'a Outline<'o>,
    children: Vec<Vec<usize>>,
    /// a project written as a heading alone
    bare: Vec<bool>,
}

impl Md<'_, '_> {
    fn new<'a, 'o>(o: &'a Outline<'o>) -> (Md<'a, 'o>, Vec<usize>) {
        let (top, children) = tree(o);
        let n = o.items.len();
        let mut bare = vec![false; n];
        for i in (0..n).rev() {
            let it = &o.items[i];
            if it.kind != Kind::Project || it.depth >= 6 {
                continue;
            }
            // the end of the blocks its heading is among: those of its
            // nearest ancestor that is no project (or the document's)
            let mut scope_end = n;
            let mut p = it.parent;
            while let Some(k) = p {
                if o.items[k].kind != Kind::Project {
                    scope_end = o.subtree(k).end;
                    break;
                }
                p = o.items[k].parent;
            }
            // what follows its subtree there must be a heading that closes
            // its section
            let next = o.subtree(i).end;
            bare[i] = next >= scope_end
                || (o.items[next].kind == Kind::Project
                    && bare[next]
                    && o.items[next].depth <= it.depth);
        }
        (Md { o, children, bare }, top)
    }

    fn blocks(&self, items: &[usize], out: &mut Vec<Block>) {
        let mut run: Vec<Vec<Block>> = Vec::new();
        for &i in items {
            let it = &self.o.items[i];
            if it.kind == Kind::Task {
                let mut line = vec![Inline::Str(
                    if self.o.tag(i, "done").is_some() {
                        TICKED
                    } else {
                        BOX
                    }
                    .into(),
                )];
                let mut rest = Vec::new();
                line_inlines(self.o, i, false, &mut rest);
                if !rest.is_empty() {
                    line.push(Inline::Space);
                    line.extend(rest);
                }
                let mut item = vec![Block::Plain(line)];
                self.blocks(&self.children[i], &mut item);
                run.push(item);
                continue;
            }
            if !run.is_empty() {
                out.push(Block::BulletList(std::mem::take(&mut run)));
            }
            let kids = &self.children[i];
            let (head, class) = match it.kind {
                Kind::Project => (heading(self.o, i, false, it.depth + 1), "project"),
                _ => {
                    let mut line = Vec::new();
                    line_inlines(self.o, i, false, &mut line);
                    (Block::Para(line), "note")
                }
            };
            if self.bare[i] || (it.kind == Kind::Note && kids.is_empty()) {
                out.push(head);
                self.blocks(kids, out);
            } else {
                let mut content = vec![head];
                self.blocks(kids, &mut content);
                out.push(Block::Div(Box::new(Div {
                    attr: Attr {
                        classes: vec![class.into()],
                        ..Attr::default()
                    },
                    content,
                })));
            }
        }
        if !run.is_empty() {
            out.push(Block::BulletList(run));
        }
    }
}

/// The AST that [`to_markdown`] writes (for another markdown format, or
/// pandoc): as [`read`]'s, but tags are their text, and a project is a
/// heading alone wherever the headings that follow say where it ends
/// (in a `Div` of class `project` only where they cannot: a project
/// deeper than six levels, or followed, under the same parent, by what
/// is not a project as deep or deeper); a note with children is still a
/// `Div` of class `note`.
///
/// The text is made NFC, and NUL U+FFFD, first, as pandadown's markdown
/// reader would make them.
pub fn markdown_ast(text: &str) -> Pandoc {
    let text = crate::normalize(text);
    let o = Outline::parse(&text);
    let (md, top) = Md::new(&o);
    let mut blocks = Vec::new();
    md.blocks(&top, &mut blocks);
    Pandoc::new(blocks)
}

/// A TaskPaper text as Markdown (pfm, pandadown's pandoc markdown) to go
/// on writing in: projects headings, tasks task-list items (`- [x]` when
/// done), notes paragraphs, what is under an item inside it, tags the
/// same text at the end of the line (escaped where Markdown would read
/// something else, `\@due(2026-08-01)`). [`from_markdown`] gives the
/// outline back: `from_markdown(&to_markdown(x))` is `write(&read(x))`
/// but for runs of whitespace inside a tag's value, which are one space.
///
/// ```
/// use pandadown::taskpaper::{from_markdown, to_markdown};
///
/// let text = "Home: @weekend\n\t- buy milk @done\n\t- call *Bob*\n";
/// let md = to_markdown(text);
/// assert_eq!(md, "# Home \\@weekend\n\n- [x] buy milk \\@done\n- [ ] call \\*Bob\\*\n");
/// assert_eq!(from_markdown(&md), text);
/// ```
pub fn to_markdown(text: &str) -> String {
    let mut md = crate::to_markdown(&markdown_ast(text), pfm());
    // (a reader takes a U+FEFF at the start for a byte order mark)
    if md.starts_with('\u{feff}') {
        md.insert(0, '\u{feff}');
    }
    md
}

/// Markdown (pfm) to TaskPaper: pandadown's pfm reader, then [`write`](fn@write).
pub fn from_markdown(markdown: &str) -> String {
    write(&crate::parse(markdown, pfm()))
}

/// pfm without implicit_header_references: else a task's `[x]` under a
/// heading whose identifier is `x` would be a link to it.
fn pfm() -> crate::Extensions {
    crate::Extensions::from_format("pfm-implicit_header_references")
        .unwrap_or(crate::Extensions::COMMONMARK_X)
}

// ------------------------------------------------------------------ writer

fn has_class(a: &Attr, c: &str) -> bool {
    a.classes.iter().any(|x| x == c)
}

/// A tag span's text, if it is one that reads back as a tag:
/// `@name(value)` from its attributes.
fn tag_text(s: &Span) -> Option<String> {
    if !has_class(&s.attr, "tag") {
        return None;
    }
    let get = |k: &str| {
        s.attr
            .attributes
            .iter()
            .find(|(n, _)| n == k)
            .map(|(_, v)| v.as_str())
    };
    let name = get("tag-name")?;
    if name.is_empty() || !name.chars().all(is_tag_name_char) {
        return None;
    }
    match get("tag-value") {
        None => Some(format!("@{name}")),
        Some(v) if !v.contains(['(', ')', '\n', '\r']) => Some(format!("@{name}({v})")),
        Some(_) => None,
    }
}

/// The text of inlines on one line.
fn plain(xs: &[Inline]) -> String {
    let mut s = String::new();
    for x in xs {
        match x {
            Inline::Span(sp) if tag_text(sp).is_some() => {
                s.push_str(&tag_text(sp).unwrap_or_default())
            }
            x => s.push_str(&panir::stringify(x)),
        }
    }
    s.replace(['\n', '\r'], " ")
}

/// A line's text and its trailing tags, from inlines: the tags are the
/// tag spans at the end (spaces between them).
fn split_line(xs: &[Inline]) -> (String, Vec<String>) {
    let mut end = xs.len();
    let mut tags = Vec::new();
    let mut k = xs.len();
    while k > 0 {
        k -= 1;
        match &xs[k] {
            Inline::Space | Inline::SoftBreak | Inline::LineBreak => {}
            Inline::Span(s) => match tag_text(s) {
                Some(t) => {
                    tags.push(t);
                    end = k;
                }
                None => break,
            },
            _ => break,
        }
    }
    tags.reverse();
    let mut body = collapse(&plain(&xs[..end]));
    if tags.is_empty() {
        // tags as text (Markdown's): the run at the end, as the model
        // reads it
        let (keep, found) = super::split_trailing_tags(&body);
        tags = found
            .iter()
            .map(|t| body[t.range.clone()].to_owned())
            .collect();
        body.truncate(keep);
    }
    (body, tags)
}

/// Words one space apart.
fn collapse(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for w in s.split([' ', '\t']).filter(|w| !w.is_empty()) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(w);
    }
    out
}

struct Writer {
    out: String,
    /// a line written yet (a blank line goes before a top-level project
    /// after the first line)
    any: bool,
}

impl Writer {
    fn line(&mut self, depth: usize, text: &str, project_at_top: bool) {
        if project_at_top && self.any {
            self.out.push('\n');
        }
        self.out
            .extend(std::iter::repeat_n('\t', depth.min(MAX_DEPTH)));
        self.out.push_str(text);
        self.out.push('\n');
        self.any = true;
    }

    fn with_tags(mut s: String, tags: &[String]) -> String {
        for t in tags {
            if !s.is_empty() {
                s.push(' ');
            }
            s.push_str(t);
        }
        s
    }

    /// A heading's project (with the class `taskpaper`, its line as it is).
    fn project(&mut self, depth: usize, h: &Header) {
        if has_class(&h.attr, "taskpaper") {
            self.line(depth, &collapse(&plain(&h.content)), depth == 0);
            return;
        }
        let (body, tags) = split_line(&h.content);
        self.line(depth, &Self::with_tags(body + ":", &tags), depth == 0);
    }

    /// A note's line; nothing if it would be blank.
    fn note(&mut self, depth: usize, xs: &[Inline]) -> bool {
        let (body, tags) = split_line(xs);
        let s = Self::with_tags(body, &tags);
        if s.is_empty() {
            return false;
        }
        self.line(depth, &s, false);
        true
    }

    fn task(&mut self, depth: usize, xs: &[Inline]) {
        let (ticked, xs) = match xs {
            [Inline::Str(b), Inline::Space, rest @ ..] if b == BOX || b == TICKED => {
                (b == TICKED, rest)
            }
            [Inline::Str(b)] if b == BOX || b == TICKED => (b == TICKED, &[][..]),
            _ => (false, xs),
        };
        let (body, mut tags) = split_line(xs);
        if ticked && !tags.iter().any(|t| t == "@done" || t.starts_with("@done(")) {
            tags.push("@done".into());
        }
        let head = if body.is_empty() {
            "-".to_owned()
        } else {
            format!("- {body}")
        };
        let mut s = head;
        for t in &tags {
            s.push(' ');
            s.push_str(t);
        }
        self.line(depth, &s, false);
    }

    fn text_lines(&mut self, depth: usize, text: &str) {
        for l in text.lines() {
            let l = l.trim_matches([' ', '\t']);
            if !l.is_empty() {
                self.note(depth, &[Inline::Str(l.into())]);
            }
        }
    }

    fn items(&mut self, depth: usize, items: &[Vec<Block>]) {
        for item in items {
            match item.split_first() {
                Some((Block::Plain(xs) | Block::Para(xs), rest)) => {
                    self.task(depth, xs);
                    self.blocks(depth + 1, rest);
                }
                _ => {
                    self.task(depth, &[]);
                    self.blocks(depth + 1, item);
                }
            }
        }
    }

    /// Blocks at `depth`: headings that are not in a project's div nest
    /// what follows them by their levels.
    fn blocks(&mut self, depth: usize, bs: &[Block]) {
        let mut levels: Vec<i64> = Vec::new();
        for b in bs {
            if let Block::Header(h) = b {
                while levels.last().is_some_and(|&l| l >= h.level) {
                    levels.pop();
                }
                self.project(depth + levels.len(), h);
                levels.push(h.level);
                continue;
            }
            let d = depth + levels.len();
            match b {
                Block::Div(div) if has_class(&div.attr, "project") => {
                    match div.content.split_first() {
                        Some((Block::Header(h), rest)) => {
                            self.project(d, h);
                            self.blocks(d + 1, rest);
                        }
                        _ => self.blocks(d, &div.content),
                    }
                }
                Block::Div(div) if has_class(&div.attr, "note") => {
                    match div.content.split_first() {
                        Some((Block::Para(xs) | Block::Plain(xs), rest)) => {
                            let wrote = self.note(d, xs);
                            self.blocks(if wrote { d + 1 } else { d }, rest);
                        }
                        _ => self.blocks(d, &div.content),
                    }
                }
                Block::Div(div) => self.blocks(d, &div.content),
                Block::BlockQuote(bs) => self.blocks(d, bs),
                Block::Figure(f) => {
                    self.blocks(d, &f.caption.content);
                    self.blocks(d, &f.content);
                }
                Block::Plain(xs) | Block::Para(xs) => {
                    self.note(d, xs);
                }
                Block::LineBlock(lines) => {
                    for xs in lines {
                        self.note(d, xs);
                    }
                }
                Block::BulletList(items) => self.items(d, items),
                Block::OrderedList(l) => self.items(d, &l.content),
                Block::DefinitionList(defs) => {
                    for (term, ds) in defs {
                        let wrote = self.note(d, term);
                        for bs in ds {
                            self.blocks(if wrote { d + 1 } else { d }, bs);
                        }
                    }
                }
                Block::CodeBlock(c) => self.text_lines(d, &c.text),
                Block::Table(t) => {
                    self.blocks(d, &t.caption.content);
                    let rows = t
                        .head
                        .rows
                        .iter()
                        .chain(t.bodies.iter().flat_map(|b| b.head.iter().chain(&b.body)))
                        .chain(&t.foot.rows);
                    for r in rows {
                        let cells: Vec<String> = r.cells.iter().map(panir::stringify).collect();
                        self.text_lines(d, &cells.join(" "));
                    }
                }
                Block::Header(_) | Block::RawBlock(_) | Block::HorizontalRule => {}
            }
        }
    }
}

/// Write pandoc's AST as TaskPaper: tabs for indentation, one space
/// before each tag, a blank line before each top-level project but the
/// first, a line ending after every line. The AST [`read`] makes comes
/// back the same. (A text that would begin with U+FEFF, which a reader
/// takes for a byte order mark, gets one before it.)
pub fn write(doc: &Pandoc) -> String {
    let mut w = Writer {
        out: String::new(),
        any: false,
    };
    w.blocks(0, &doc.blocks);
    if w.out.starts_with('\u{feff}') {
        w.out.insert(0, '\u{feff}');
    }
    w.out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mapping() {
        let doc = read("A:\n\tB: @done\n\t\t- x\n\t- y under A\n\tnote\n\t\t- z @due(1)\n");
        let json = panir::to_string(&doc);
        assert!(json.contains(r#"[["",["project","done"],[]]"#), "{json}");
        assert!(
            json.contains(r#"{"t":"Header","c":[2,["",[],[]],[{"t":"Str","c":"B"}"#),
            "{json}"
        );
        assert!(json.contains(r#"[["",["note"],[]]"#), "{json}");
        assert!(
            json.contains(r#"["",["tag"],[["tag-name","due"],["tag-value","1"]]]"#),
            "{json}"
        );
        assert_eq!(
            write(&doc),
            "A:\n\tB: @done\n\t\t- x\n\t- y under A\n\tnote\n\t\t- z @due(1)\n"
        );
    }

    #[test]
    fn other_asts() {
        let md = "# One\n\n- [x] done\n- [ ] open\n\n## Two\n\ntext\n\n# Three\n\n```\ncode\n```\n";
        let doc = crate::parse(md, crate::Extensions::GFM);
        assert_eq!(
            write(&doc),
            "One:\n\t- done @done\n\t- open\n\tTwo:\n\t\ttext\n\nThree:\n\tcode\n"
        );
    }

    #[test]
    fn html_pieces() {
        let text = "- a\n- b\n\nP:\n\t- c\n\nnote\n";
        let pieces = to_html_blocks(text);
        let lines: Vec<_> = pieces.iter().map(|p| p.lines).collect();
        assert_eq!(lines, [Some((1, 2)), Some((4, 5)), Some((7, 7)), None]);
        let joined: String = pieces.iter().map(|p| p.html.as_str()).collect();
        assert_eq!(joined, to_html(text));
    }
}

//! pfm's citations (pandoc's markdown `citations`): keys, the citations in
//! brackets, and the note numbers (`citationNoteNum`). The inline parser
//! (`inline.rs`) finds them; the spec is `tests/data/pandoc/citations.md`.

use panir::{Block, Citation, CitationMode, Cite, Inline, MetaValue};

use crate::builder::Inlines;

use crate::scan;

/// A citation key at `pos` (`@` or `-@`): whether the author is suppressed,
/// the key, and where it ends.
///
/// The clean room's site `citations`: cleanroom/contracts/citations.md.
pub(crate) fn key(s: &str, pos: usize) -> Option<(bool, String, usize)> {
    key_with(s, pos, &|i| braced_end(s, i))
}

/// `key`, with `close(i)`: the `}` that ends a braced key whose `{` is at
/// `i` (`braced_end`, or a table of them for many keys in one text).
pub(crate) fn key_with(
    s: &str,
    pos: usize,
    close: &dyn Fn(usize) -> Option<usize>,
) -> Option<(bool, String, usize)> {
    let b = s.as_bytes();
    let suppress = b.get(pos) == Some(&b'-');
    let at = pos + usize::from(suppress);
    if b.get(at) != Some(&b'@') {
        return None;
    }
    let start = at + 1;
    if b.get(start) == Some(&b'{') {
        return close(start).map(|end| (suppress, s[start + 1..end].to_owned(), end + 1));
    }
    // a letter, a digit (any script's), `_` or `*` first; then letters,
    // digits and `_`, and punctuation of `:.#$%&-+?<>~/` that one of those
    // follows (or a `/` follows a `:` or `/`: URLs are keys)
    let key_char = |c: char| scan::is_alnum(c) || c == '_';
    let mut chars = s[start..].char_indices().peekable();
    match chars.next() {
        Some((_, c)) if key_char(c) || c == '*' => {}
        _ => return None,
    }
    let mut end = s[start..]
        .chars()
        .next()
        .map_or(start, |c| start + c.len_utf8());
    while let Some((k, c)) = chars.next() {
        let next = chars.peek().map(|&(_, n)| n);
        let ok = key_char(c)
            || ":.#$%&-+?<>~/".contains(c) && next.is_some_and(key_char)
            || matches!(c, ':' | '/') && next == Some('/');
        if !ok {
            break;
        }
        end = start + k + c.len_utf8();
    }
    Some((suppress, s[start..end].to_owned(), end))
}

/// The `}` that closes the `{` at `s[i]`, for a key `{key}`: braces nest
/// in it, it holds no whitespace (and no escape: a backslash is a
/// character), and the outer braces are not the key's. Any length, as
/// pandoc's markdown (one text with many keys: `brace_ends`, so that many
/// `@{` without a closing brace stay linear).
fn braced_end(s: &str, i: usize) -> Option<usize> {
    let mut depth = 0usize;
    for (k, &c) in s.as_bytes()[i..].iter().enumerate() {
        match c {
            b'{' => depth += 1,
            b'}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i + k);
                }
            }
            c if c.is_ascii_whitespace() => return None,
            _ => {}
        }
    }
    None
}

/// Each `{`'s closing `}` in `s` as `braced_end` finds it, in one pass:
/// whitespace closes no brace, so it empties the stack.
pub(crate) fn brace_ends(s: &str) -> std::collections::HashMap<usize, usize> {
    let mut ends = std::collections::HashMap::new();
    let mut open = Vec::new();
    for (k, &c) in s.as_bytes().iter().enumerate() {
        match c {
            b'{' => open.push(k),
            b'}' => {
                if let Some(o) = open.pop() {
                    ends.insert(o, k);
                }
            }
            c if c.is_ascii_whitespace() => open.clear(),
            _ => {}
        }
    }
    ends
}

/// Whether the character `c` just before an `@` keeps it from starting a
/// citation (so that an email address is none).
///
/// The clean room's site `citations`: cleanroom/contracts/citations.md.
pub(crate) fn after_word(c: Option<char>) -> bool {
    // a letter or a digit of any script, or a period
    c.is_some_and(|c| c == '.' || scan::is_alnum(c))
}

/// A key without brackets as a citation: author-in-text, or
/// author-suppressed (`-@`), its text `@key` (`-@key`).
///
/// The clean room's site `citations`: cleanroom/contracts/citations.md.
pub(crate) fn bare(suppress: bool, key: String) -> Inline {
    // (a suppressed one's text is `@key` too, as pandoc gives it)
    let content = vec![Inline::Str(format!("@{key}").into())];
    let mode = match suppress {
        true => CitationMode::SuppressAuthor,
        false => CitationMode::AuthorInText,
    };
    Inline::Cite(Box::new(Cite {
        citations: vec![Citation {
            id: key.into(),
            prefix: Vec::new(),
            suffix: Vec::new(),
            mode,
            note_num: 0,
            hash: 0,
        }],
        content,
    }))
}

/// The citations in brackets, from the brackets' contents as the inline
/// parser read them (bare keys as `bare` citations); None if it is no list
/// of citations.
///
/// The clean room's site `citations`: cleanroom/contracts/citations.md.
pub(crate) fn items(xs: Vec<Inline>) -> Option<Vec<Citation>> {
    split_items(xs).into_iter().map(item).collect()
}

/// An author-in-text citation's brackets after it, from their contents as
/// the inline parser read them: its suffix and any citations after a `;`;
/// None if they are not such brackets.
///
/// The clean room's site `citations`: cleanroom/contracts/citations.md.
pub(crate) fn textual_suffix(xs: Vec<Inline>) -> Option<(Vec<Inline>, Vec<Citation>)> {
    let mut groups = split_items(xs).into_iter();
    // the first part, keys and all, is the suffix; each part after a `;`
    // must be a citation
    let suffix = affix_after(groups.next().unwrap_or_default());
    let more = groups.map(item).collect::<Option<Vec<_>>>()?;
    Some((suffix, more))
}

/// A citation's own inlines (the `Cite`'s content) from its source text.
///
/// The clean room's site `citations`: cleanroom/contracts/citations.md.
pub(crate) fn text(source: &str) -> Vec<Inline> {
    // the source as words: a run of spaces and tabs a `Space`, with a line
    // ending a `SoftBreak`
    let mut out = Vec::new();
    crate::builder::text_pieces(&mut out, source);
    out
}

/// A `;` written `\;` or as an entity (`&#59;`) in citations' brackets, as
/// the inline parser gives it: it separates no citations, and is a `;`
/// once they are split. (A noncharacter: one in the input, in citations'
/// brackets, would read as `;`, a price for a character no text holds.)
pub(crate) const TEXT_SEMICOLON: &str = "\u{fdd2}";

/// `TEXT_SEMICOLON` back to `;`, everywhere in the inlines.
struct Semicolons;

impl panir::VisitMut for Semicolons {
    fn visit_inline(&mut self, x: &mut Inline) {
        match x {
            Inline::Str(t) if t.contains(TEXT_SEMICOLON) => {
                *t = t.replace(TEXT_SEMICOLON, ";").into();
            }
            _ => panir::walk_inline(self, x),
        }
    }
}

/// Brackets' contents split at each `;` that is in the text at their top
/// level (not inside emphasis, a link, a quotation, code..., nor in
/// brackets that are text, `[x; y]`, which pandoc reads whole). A `;`
/// written `\;` or as an entity separates nothing (`TEXT_SEMICOLON`).
fn split_items(xs: Vec<Inline>) -> Vec<Vec<Inline>> {
    let mut groups = split_at_semicolons(xs);
    for g in &mut groups {
        panir::VisitMut::visit_inlines(&mut Semicolons, g);
    }
    groups
}

fn split_at_semicolons(xs: Vec<Inline>) -> Vec<Vec<Inline>> {
    let mut groups = vec![Vec::new()];
    let mut depth = 0usize;
    for x in xs {
        let Inline::Str(t) = &x else {
            groups.last_mut().expect("one group at least").push(x);
            continue;
        };
        if !t.contains(';') {
            depth = bracket_depth(depth, t);
            groups.last_mut().expect("one group at least").push(x);
            continue;
        }
        let mut piece = String::new();
        for c in t.chars() {
            match c {
                ';' if depth == 0 => {
                    let group = groups.last_mut().expect("one group at least");
                    if !piece.is_empty() {
                        group.push(Inline::Str(std::mem::take(&mut piece).into()));
                    }
                    groups.push(Vec::new());
                }
                _ => {
                    depth = bracket_depth(depth, c.encode_utf8(&mut [0; 4]));
                    piece.push(c);
                }
            }
        }
        if !piece.is_empty() {
            groups
                .last_mut()
                .expect("one group at least")
                .push(Inline::Str(piece.into()));
        }
    }
    groups
}

/// The depth of brackets that are text, after `t`.
fn bracket_depth(mut depth: usize, t: &str) -> usize {
    for c in t.bytes() {
        match c {
            b'[' => depth += 1,
            b']' => depth = depth.saturating_sub(1),
            _ => {}
        }
    }
    depth
}

/// One citation of brackets: its first key at the top level (a bare
/// citation of the parser's), the inlines before it its prefix, the ones
/// after its suffix. None if it has no key.
fn item(mut xs: Vec<Inline>) -> Option<Citation> {
    let k = xs.iter().position(|x| matches!(x, Inline::Cite(_)))?;
    let after = xs.split_off(k + 1);
    let Some(Inline::Cite(cite)) = xs.pop() else {
        unreachable!("the key, just found")
    };
    let mut c = cite.citations.into_iter().next()?;
    if c.mode == CitationMode::AuthorInText {
        c.mode = CitationMode::NormalCitation;
    }
    c.prefix = trim_spaces(xs);
    c.suffix = affix_after(after);
    Some(c)
}

fn is_space(x: &Inline) -> bool {
    matches!(x, Inline::Space | Inline::SoftBreak)
}

/// Without spaces and line endings at either end.
fn trim_spaces(mut xs: Vec<Inline>) -> Vec<Inline> {
    while xs.last().is_some_and(is_space) {
        xs.pop();
    }
    let lead = xs.iter().take_while(|x| is_space(x)).count();
    xs.drain(..lead);
    xs
}

/// A suffix: without spaces and line endings at its end, those at its
/// start one `Space`.
fn affix_after(xs: Vec<Inline>) -> Vec<Inline> {
    let spaced = xs.first().is_some_and(is_space);
    let mut xs = trim_spaces(xs);
    if spaced && !xs.is_empty() {
        xs.insert(0, Inline::Space);
    }
    xs
}

/// pfm's note numbers: each citation's `note_num` (`citationNoteNum` in
/// pandoc's JSON), counted through the metadata, then the body's blocks
/// as they are converted, one top-level block at a time.
///
/// The count goes up by one at each note (outside notes: a note's
/// citations take its number) and at each citation (a `Cite`: one for all
/// it holds); see `cite` for the order inside one, and
/// cleanroom/notes/note-numbers.md for the experiments.
#[derive(Default, Clone)]
pub(crate) struct NoteNumbers {
    count: i64,
}

impl NoteNumbers {
    /// Number the citations and notes in the metadata (before the body's).
    ///
    /// The clean room's site `note-numbers`: cleanroom/contracts/note-numbers.md.
    pub(crate) fn meta(&mut self, meta: &mut panir::Meta) {
        // (in the order of the keys as the map keeps them: sorted)
        for v in meta.values_mut() {
            self.meta_value(v);
        }
    }

    fn meta_value(&mut self, v: &mut MetaValue) {
        match v {
            MetaValue::MetaMap(m) => m.iter_mut().for_each(|(_, v)| self.meta_value(v)),
            MetaValue::MetaList(vs) => vs.iter_mut().for_each(|v| self.meta_value(v)),
            MetaValue::MetaInlines(xs) => self.inlines(xs, None),
            MetaValue::MetaBlocks(bs) => bs.iter_mut().for_each(|b| self.block(b, None)),
            MetaValue::MetaBool(_) | MetaValue::MetaString(_) => {}
        }
    }

    /// Number the citations in these blocks, the next top-level blocks of the
    /// body, in document order.
    ///
    /// The clean room's site `note-numbers`: cleanroom/contracts/note-numbers.md.
    pub(crate) fn blocks(&mut self, bs: &mut [Block]) {
        for b in bs {
            self.block(b, None);
        }
    }

    /// A block, in a note numbered `note` (None: outside notes).
    fn block(&mut self, b: &mut Block, note: Option<i64>) {
        match b {
            Block::Plain(xs) | Block::Para(xs) => self.inlines(xs, note),
            Block::Header(h) => self.inlines(&mut h.content, note),
            Block::LineBlock(lines) => lines.iter_mut().for_each(|l| self.inlines(l, note)),
            Block::BlockQuote(bs) => bs.iter_mut().for_each(|b| self.block(b, note)),
            Block::Div(d) => d.content.iter_mut().for_each(|b| self.block(b, note)),
            Block::BulletList(items) => {
                items.iter_mut().flatten().for_each(|b| self.block(b, note))
            }
            Block::OrderedList(l) => l
                .content
                .iter_mut()
                .flatten()
                .for_each(|b| self.block(b, note)),
            Block::DefinitionList(items) => {
                for (term, defs) in items {
                    self.inlines(term, note);
                    defs.iter_mut().flatten().for_each(|b| self.block(b, note));
                }
            }
            Block::Table(t) => {
                let t = &mut **t;
                t.caption
                    .content
                    .iter_mut()
                    .for_each(|b| self.block(b, note));
                let bodies = t
                    .bodies
                    .iter_mut()
                    .flat_map(|b| b.head.iter_mut().chain(b.body.iter_mut()));
                let rows = t
                    .head
                    .rows
                    .iter_mut()
                    .chain(bodies)
                    .chain(t.foot.rows.iter_mut());
                for c in rows.flat_map(|r| r.cells.iter_mut()) {
                    c.content.iter_mut().for_each(|b| self.block(b, note));
                }
            }
            // an implicit figure: its image's description is a copy of its
            // caption, which pandoc read (and counted) once
            Block::Figure(f) => {
                let before = self.count;
                f.caption
                    .content
                    .iter_mut()
                    .for_each(|b| self.block(b, note));
                let after = self.count;
                self.count = before;
                f.content.iter_mut().for_each(|b| self.block(b, note));
                self.count = after;
            }
            Block::CodeBlock(_) | Block::RawBlock(_) | Block::HorizontalRule => {}
        }
    }

    fn inlines(&mut self, xs: &mut Vec<Inline>, note: Option<i64>) {
        let mut numbered = false;
        for x in xs.iter_mut() {
            match x {
                // a bare reference to an example defined later: a citation
                // to count, then its number
                Inline::Cite(c)
                    if c.citations.len() == 1
                        && c.citations[0].hash < 0
                        && c.citations[0].hash > i64::MIN =>
                {
                    let n = -c.citations[0].hash;
                    if note.is_none() {
                        self.count += 1;
                    }
                    *x = Inline::Str(n.to_string().into());
                    numbered = true;
                }
                Inline::Cite(c) => self.cite(c, note),
                Inline::Note(bs) => {
                    // (a note in a note counts for nothing: pfm keeps none
                    // of pandoc's numbers there)
                    let n = note.unwrap_or_else(|| {
                        self.count += 1;
                        self.count
                    });
                    bs.iter_mut().for_each(|b| self.block(b, Some(n)));
                }
                // (in document order, an inline link's text too: pandoc's
                // markdown forgets what was counted in one, DEVIATIONS.md, 58)
                Inline::Link(l) => self.inlines(&mut l.content, note),
                Inline::Image(i) => self.inlines(&mut i.content, note),
                Inline::Span(s) => self.inlines(&mut s.content, note),
                Inline::Quoted(q) => self.inlines(&mut q.content, note),
                Inline::Emph(ys)
                | Inline::Underline(ys)
                | Inline::Strong(ys)
                | Inline::Strikeout(ys)
                | Inline::Superscript(ys)
                | Inline::Subscript(ys)
                | Inline::SmallCaps(ys) => self.inlines(ys, note),
                _ => {}
            }
        }
        // an example's number joins the `Str`s around it
        if numbered {
            let mut out = Inlines::new();
            std::mem::take(xs).into_iter().for_each(|x| out.push(x));
            *xs = out.into_vec();
        }
    }

    /// A `Cite`'s numbers. In a note, the note's. Else the count goes up by
    /// one for the whole `Cite`; a bracketed one's citations each take the
    /// count after their prefix and suffix are counted (a key or a note
    /// there counts); an author-in-text one's first citation takes the
    /// count before its brackets, the ones in them as a bracketed one's,
    /// and what they counted is forgotten after it.
    fn cite(&mut self, c: &mut Cite, note: Option<i64>) {
        if let Some(n) = note {
            for x in &mut c.citations {
                self.inlines(&mut x.prefix, note);
                self.inlines(&mut x.suffix, note);
                x.note_num = n;
            }
            return;
        }
        self.count += 1;
        // (an author-in-text citation's text begins with its key, `@a`;
        // a bracketed one's with `[`)
        let textual = matches!(c.content.first(), Some(Inline::Str(t)) if t.starts_with('@'));
        let before = self.count;
        for (k, x) in c.citations.iter_mut().enumerate() {
            if textual && k == 0 {
                x.note_num = self.count;
            }
            self.inlines(&mut x.prefix, None);
            self.inlines(&mut x.suffix, None);
            if !(textual && k == 0) {
                x.note_num = self.count;
            }
        }
        if textual {
            self.count = before;
        }
    }
}

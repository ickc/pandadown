//! From the block tree to pandoc's AST: inlines are parsed here, once the
//! whole document (so every reference, footnote and heading) is known.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};

use panir::{
    Alignment, Attr, Block, Caption, Cell, CodeBlock, ColSpec, ColWidth, Div, Header, Inline,
    ListAttributes, ListNumberDelim, ListNumberStyle, OrderedList, RawBlock, Row, Table, TableBody,
    TableFoot, TableHead,
};

use crate::attrs::{self, Attributes};
use crate::block::{self, Align, BlockTree, Kind, LinkDef, ListType, NumDelim, NumStyle};
use crate::ext::{Extension, Extensions};
use crate::inline;
use crate::scan::{self, CharClass, char_class};

/// Where the lines of the text came from (rebase_relative_paths).
pub(crate) struct Sources<'a> {
    files: &'a [crate::Source],
    /// lines before the text that was parsed (a metadata block)
    offset: usize,
}

impl<'a> Sources<'a> {
    pub fn new(files: &'a [crate::Source], offset: usize) -> Self {
        Sources { files, offset }
    }

    /// The directory of the file a line is from, unless it is `.` or none.
    fn dir(&self, line: usize) -> Option<&'a str> {
        let line = line + self.offset;
        let path = &self.files.iter().rev().find(|s| s.first_line <= line)?.path;
        let dir = match path.rfind('/') {
            Some(0) => "/",
            Some(i) => &path[..i],
            None => return None,
        };
        (!dir.is_empty() && dir != ".").then_some(dir)
    }

    /// A link destination rebased on the directory of its line, as
    /// commonmark-extensions' `rebasePath`.
    fn rebase(&self, path: &str, line: usize) -> String {
        let windows_abs = {
            let b = path.as_bytes();
            path.starts_with("\\\\")
                || (b.len() >= 3
                    && b[0].is_ascii_alphabetic()
                    && b[1] == b':'
                    && matches!(b[2], b'/' | b'\\'))
        };
        if path.is_empty()
            || path.starts_with('#')
            || path.starts_with('/')
            || windows_abs
            || is_uri(path)
        {
            return path.to_owned();
        }
        match self.dir(line) {
            Some(d) => format!("{d}/{path}"),
            None => path.to_owned(),
        }
    }
}

/// A URI with a known scheme (and nothing a URI cannot have).
fn is_uri(s: &str) -> bool {
    let Some((scheme, rest)) = s.split_once(':') else {
        return false;
    };
    let ok_scheme = scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    if !ok_scheme
        || crate::schemes::SCHEMES
            .binary_search(&scheme.to_ascii_lowercase().as_str())
            .is_err()
    {
        return false;
    }
    let b = rest.as_bytes();
    let mut i = 0;
    while i < b.len() {
        let c = b[i];
        if c == b'%' {
            if !(i + 2 < b.len()
                && b.get(i + 1).is_some_and(u8::is_ascii_hexdigit)
                && b.get(i + 2).is_some_and(u8::is_ascii_hexdigit))
            {
                return false;
            }
            i += 3;
            continue;
        }
        if c.is_ascii() && !(c.is_ascii_alphanumeric() || b"-._~:/?#[]@!$&'()*+,;=".contains(&c)) {
            return false;
        }
        i += 1;
    }
    true
}

/// Convert the document one top-level block at a time (so that a writer
/// need not hold the whole AST). Each call of `f` has the blocks and the
/// lines of the text they came from, first and last (DESIGN.md, "Source
/// positions"): a top-level node's, from its first line to its last that
/// is not blank; with the attribute block just before it, and a table
/// with its caption (pfm), before or after it; with native_divs, a `<div>`
/// and what it holds up to its `</div>`.
pub(crate) fn convert_each(
    tree: &BlockTree,
    ext: Extensions,
    columns: usize,
    sources: &Sources,
    mut f: impl FnMut(Vec<Block>, (usize, usize)),
) {
    let mut c = Converter::new(tree, ext, columns, sources);
    if ext.is_pfm() && ext.has(Extension::TableCaptions) {
        c.find_captions();
    }
    if ext.is_pfm() && ext.has(Extension::AutoIdentifiers) {
        c.assign_pandoc_identifiers();
    } else if !ext.is_pfm() && ext.has(Extension::GfmAutoIdentifiers) {
        c.assign_identifiers();
    }
    if ext.has(Extension::ImplicitHeaderReferences) {
        c.add_heading_references();
    }
    let mut divs = ext.has(Extension::NativeDivs).then(|| Divs::new(0));
    // the lines: where an attribute block just before begins, where the
    // blocks not given to `f` yet begin (a `<div>` held open), and where
    // the last block given ends
    let mut attr_start = None;
    let mut first = None;
    let mut last = 0;
    for &n in tree.children(0) {
        let node = &tree.nodes[n];
        let mut lines = (node.start_line, node.end_line.max(node.start_line));
        if let Kind::AttrBlock(_) = node.kind {
            attr_start = attr_start.or(Some(lines.0));
            continue;
        }
        if let Kind::PartEnd = node.kind {
            // (Options::fragments: what a fragment holds open ends with
            // it, as the end of a text ends it)
            attr_start = None;
            if let Some(d) = &mut divs {
                let mut out = Vec::new();
                d.finish(&mut out);
                if !out.is_empty() {
                    f(out, (first.take().unwrap_or(last), last));
                }
                *d = Divs::new(0);
            }
            continue;
        }
        if let Some(s) = attr_start.take() {
            lines.0 = s;
        }
        if let Kind::Table(_) | Kind::GridTable { .. } = node.kind
            && let Some(&cap) = c.captions.get(&n)
        {
            let cap = &tree.nodes[cap];
            lines.0 = lines.0.min(cap.start_line);
            lines.1 = lines.1.max(cap.end_line);
        }
        let mut blocks = Vec::new();
        c.made_code.set(false);
        c.block(n, &mut blocks);
        if blocks.is_empty() {
            continue;
        }
        first = first.or(Some(lines.0));
        last = lines.1;
        // (only where a code block was made: the walk is over every inline)
        if ext.has(Extension::TexMathGfm) && c.made_code.get() {
            gfm_math(&mut blocks);
        }
        if ext.has(Extension::ImplicitFigures) {
            implicit_figures(&mut blocks, ext.is_pfm());
        }
        if ext.has(Extension::EastAsianLineBreaks) {
            east_asian_line_breaks(&mut blocks);
        }
        if let Some(d) = &mut divs {
            let mut out = Vec::new();
            for b in blocks {
                d.feed(b, &mut out);
            }
            blocks = out;
        }
        if !blocks.is_empty() {
            f(blocks, (first.take().unwrap_or(lines.0), last));
        }
    }
    if let Some(d) = &mut divs {
        let mut out = Vec::new();
        d.finish(&mut out);
        if !out.is_empty() {
            f(out, (first.unwrap_or(last), last));
        }
    }
}

/// The source spans of the document's inline text (a tree read with
/// `block::parse_recording`), in the document's offsets: each block's text
/// read as `convert_each` reads it (the same text, references, notes and
/// line), once, in document order. A footnote's definition is read where
/// it is, whether a reference uses it or not, as a note: what a reference
/// to a note means there is decided as the converter decides it. A grid
/// table's cells are read as the converter reads them, each a document of
/// its own (`grid_spans`). Only the spans whose kind `keep` takes are
/// kept, each block's as soon as they are made. DESIGN.md, "Source spans".
pub(crate) fn inline_spans(
    tree: &BlockTree,
    ext: Extensions,
    keep: &dyn Fn(crate::spans::SpanKind) -> bool,
    out: &mut Vec<crate::spans::Raw>,
) {
    if tree.rec.is_none() {
        return;
    }
    let sources = Sources::new(&[], 0);
    let mut c = Converter::new(tree, ext, 72, &sources);
    if ext.is_pfm() && ext.has(Extension::TableCaptions) {
        c.find_captions();
    }
    if ext.has(Extension::ImplicitHeaderReferences) {
        c.add_heading_references();
    }
    let ctx = SpanCtx {
        in_note: std::cell::Cell::new(None),
        expansion: inline::Expansion::new(tree.text_len),
        keep,
    };
    tree_spans(&ctx, &c, None, out);
}

/// Each table's caption (table_captions in pfm), by node: the paragraph
/// or the `:` container (table_captions_x) the converter takes it from.
pub(crate) fn table_captions(tree: &BlockTree, ext: Extensions) -> HashMap<usize, usize> {
    if !(ext.is_pfm() && ext.has(Extension::TableCaptions)) {
        return HashMap::new();
    }
    let sources = Sources::new(&[], 0);
    let mut c = Converter::new(tree, ext, 72, &sources);
    c.find_captions();
    c.captions
}

/// What reading the spans of a document and of its cells shares.
struct SpanCtx<'k> {
    /// the note being read (its definition's node in the document)
    in_note: std::cell::Cell<Option<usize>>,
    expansion: inline::Expansion,
    /// the kinds of span kept (`source_spans_where`)
    keep: &'k dyn Fn(crate::spans::SpanKind) -> bool,
}

/// Of `out`, from `*from` on, only the spans whose kind `keep` takes, in
/// order; `*from` is then its end.
fn keep_from(
    out: &mut Vec<crate::spans::Raw>,
    from: &mut usize,
    keep: &dyn Fn(crate::spans::SpanKind) -> bool,
) {
    let mut w = *from;
    for r in *from..out.len() {
        if keep(out[r].kind) {
            out[w] = out[r];
            w += 1;
        }
    }
    out.truncate(w);
    *from = w;
}

/// The spans of the inline text of `c`'s tree (the document's, or a grid
/// table cell's, whose converter has the document's as its parent), in
/// that tree's offsets; `note`: the note it is in.
fn tree_spans(
    ctx: &SpanCtx<'_>,
    c: &Converter<'_>,
    note: Option<usize>,
    out: &mut Vec<crate::spans::Raw>,
) {
    let tree = c.tree;
    let Some(rec) = &tree.rec else {
        return;
    };
    let ext = c.ext;
    let root = c.root().tree;
    let in_note = &ctx.in_note;
    // the note being read, as `footnote` decides: a reference in a note
    // to another note is one (but in pfm), to the note itself is text
    let footnote = |label: &str| {
        let &n = root.footnotes.get(&scan::normalize_label(label))?;
        match in_note.get() {
            None => Some(Vec::new()),
            Some(m) => (!ext.is_pfm() && m != n).then(Vec::new),
        }
    };
    // a text's spans, each offset of the text mapped to the document's
    // (`map(t, end)`: where pieces of the text meet, an end is the piece's
    // before, a start the piece's after)
    let read = |text: &str, line: usize, map: &dyn Fn(usize, bool) -> usize| {
        let ctx = inline::Ctx {
            ext,
            refmap: c.refmap(),
            footnote: &footnote,
            rebase: None,
            line,
            examples: &root.examples,
            expansion: &ctx.expansion,
        };
        let mut spans = inline::inline_spans(text, &ctx);
        for x in &mut spans {
            (x.start, x.end, x.depth) = (map(x.start, false), map(x.end, true), x.depth + 1);
        }
        spans
    };
    let trimmed = |s: &str| {
        let ws = |c| matches!(c, ' ' | '\t' | '\n' | '\r');
        let t = s.trim_matches(ws);
        (s.len() - s.trim_start_matches(ws).len(), t.len())
    };
    // (the node, and the note it is in; a note is the document's: a
    // cell's own definitions are none of its references')
    let mut stack = vec![(0, note)];
    // (a node's spans are all made while it is read: the node before's
    // are filtered as the next begins, so that what is not kept is held
    // for one block at a time)
    let mut kept = out.len();
    while let Some((n, note)) = stack.pop() {
        keep_from(out, &mut kept, ctx.keep);
        let node = &tree.nodes[n];
        let note = match node.kind {
            Kind::FootnoteDef => Some(n),
            _ => note,
        };
        in_note.set(note);
        let kids = tree.children(n);
        // a caption's first paragraph is its text (its table's, or no
        // table's: then it is a paragraph of `: ` and its text)
        let caption = matches!(node.kind, Kind::Caption { .. });
        for (i, &k) in kids.iter().enumerate().rev() {
            if !(caption && i == 0 && matches!(tree.nodes[k].kind, Kind::Paragraph)) {
                stack.push((k, note));
            }
        }
        // (a block's text keeps its line endings: no span ends where a
        // line's piece begins)
        let content = |lead: usize| move |t: usize, _| rec.text_at(n, lead + t);
        match &node.kind {
            Kind::Paragraph if c.caption_paras.contains(&n) => {
                let Some(text) = caption_text(&node.content) else {
                    continue;
                };
                let from = node.content.len() - text.len();
                let (lead, len) = trimmed(text);
                let text = &text[lead..lead + len];
                let text = caption_attributes(text, ext).map_or(text, |(t, _)| t);
                out.extend(read(text, node.start_line, &content(from + lead)));
            }
            Kind::Caption { .. } if c.caption_paras.contains(&n) => {
                let Some(&p) = kids.first() else { continue };
                let para = &tree.nodes[p];
                if !matches!(para.kind, Kind::Paragraph) {
                    continue;
                }
                let (lead, len) = trimmed(&para.content);
                let text = &para.content[lead..lead + len];
                let text = caption_attributes(text, ext).map_or(text, |(t, _)| t);
                out.extend(read(text, para.start_line, &move |t, _| {
                    rec.text_at(p, lead + t)
                }));
            }
            Kind::Caption { .. } => {
                let Some(&p) = kids.first() else { continue };
                let para = &tree.nodes[p];
                if !matches!(para.kind, Kind::Paragraph) {
                    continue;
                }
                // (as `block`: `: ` and the text; the `: ` is the `:`
                // marker and the spaces after it, no construct's)
                let (lead, len) = trimmed(&para.content);
                let text = format!(": {}", &para.content[lead..lead + len]);
                out.extend(read(&text, para.start_line, &move |t, _| {
                    rec.text_at(p, lead + t.saturating_sub(2))
                }));
            }
            Kind::Paragraph | Kind::DefItem { .. } => {
                let (lead, len) = trimmed(&node.content);
                let text = &node.content[lead..lead + len];
                let spans = read(text, node.start_line, &content(lead));
                // pfm: a task box, which the converter finds in the inlines
                // (`task_box`): `[ ]` or `[x]` that begins an item's (a
                // definition's) first paragraph, made of nothing else
                let parent = &tree.nodes[node.parent];
                let at = rec.text_at(n, lead);
                if ext.is_pfm()
                    && ext.has(Extension::TaskLists)
                    && matches!(parent.kind, Kind::Item(_) | Kind::Definition { .. })
                    && tree.children(node.parent).first() == Some(&n)
                    && let Some(len) = task_box_len(text)
                    && !spans.iter().any(|x| x.start == at)
                {
                    let end = rec.text_at(n, lead + len);
                    out.push(crate::spans::Raw::new(
                        at,
                        end,
                        crate::spans::SpanKind::TaskMarker,
                        1,
                    ));
                }
                out.extend(spans);
            }
            Kind::Heading { .. } => {
                let (lead, _) = trimmed(&node.content);
                out.extend(read(c.heading_text(n), node.start_line, &content(lead)));
            }
            Kind::LineBlock => {
                for l in line_block_texts(&node.content) {
                    let mut map = crate::spans::Pieces::default();
                    for &(t, c, exact) in &l.pieces {
                        map.push(t, c, exact);
                    }
                    // (a line's text is its lines joined without their
                    // line endings: an end where two meet is the first's)
                    let at = |t: usize, end: bool| match end {
                        true => rec.text_at(n, map.end_at(t)),
                        false => rec.text_at(n, map.at(t)),
                    };
                    // (a backslash that ends the line is a backslash: the
                    // one added after it makes it an escape, of nothing in
                    // the source)
                    let spans = read(&l.text, node.start_line + l.line, &at);
                    let added = rec.text_at(n, map.end_at(l.own)).saturating_sub(1);
                    out.extend(spans.into_iter().filter(|x| {
                        !(l.own < l.text.len()
                            && x.kind == crate::spans::SpanKind::Escape
                            && x.start == added)
                    }));
                }
            }
            Kind::GridTable { .. } => grid_spans(ctx, c, n, note, out),
            Kind::Table(t) => {
                let Some(rows) = rec.cells.get(&n) else {
                    continue;
                };
                let texts = std::iter::once(&t.header).chain(&t.rows);
                for (cells, row) in texts.zip(rows) {
                    for (text, &at) in cells.iter().zip(&row.cells) {
                        // (CommonMark's tables take `\|`'s backslash away:
                        // every `|` in a cell's text had one before it)
                        let bars: Vec<usize> = match ext.is_pfm() {
                            true => Vec::new(),
                            false => text.match_indices('|').map(|(i, _)| i).collect(),
                        };
                        let map = |t: usize, _| at + t + bars.partition_point(|&b| b < t);
                        out.extend(read(text, node.start_line, &map));
                    }
                }
            }
            _ => {}
        }
    }
    keep_from(out, &mut kept, ctx.keep);
}

/// A grid table's spans (node `n` of `c`'s tree), in that tree's offsets:
/// its parts, rows and borders, its line attributes, and each cell's text
/// read as the converter reads it (`Converter::cell_blocks`), the cell's
/// spans split by its lines (`LineMap`).
fn grid_spans(
    ctx: &SpanCtx<'_>,
    c: &Converter<'_>,
    n: usize,
    note: Option<usize>,
    out: &mut Vec<crate::spans::Raw>,
) {
    use crate::spans::{LineMap, Raw, SpanKind};
    let Some(rec) = &c.tree.rec else {
        return;
    };
    let node = &c.tree.nodes[n];
    let lines: Vec<&str> = node.content.lines().collect();
    let x = c.ext.has(Extension::GridTablesX);
    let Some((t, _)) = crate::grid::parse_located(&lines, x) else {
        return;
    };
    let Some(at) = &t.at else {
        return;
    };
    // where each line begins in the node's text
    let mut starts = Vec::with_capacity(lines.len());
    let mut o = 0;
    for l in &lines {
        starts.push(o + at.indent);
        o += l.len() + 1;
    }
    // (an offset of the table's line `l`, without its indentation, in the
    // tree's offsets)
    let doc = |l: usize, b: usize| rec.text_at(n, starts[l] + b);
    // the parts, and the rows: whole lines (from the first's start to
    // the last's end)
    let rl = &t.row_lines;
    let nrows = t.rows.len();
    let (head, breaks, foot) = crate::grid::parts(&t, x);
    let mut bands = Vec::new();
    if head > 0 {
        bands.push((0, head, SpanKind::TableHead, 1));
    }
    let mut b0 = head;
    for &b in breaks.iter().chain(std::iter::once(&foot)) {
        if b > b0 {
            bands.push((b0, b, SpanKind::TableBody, 1));
        }
        b0 = b;
    }
    if foot < nrows {
        bands.push((foot, nrows, SpanKind::TableFoot, 1));
    }
    bands.extend((0..nrows).map(|r| (r, r + 1, SpanKind::TableRow, 2)));
    for (a, b, kind, depth) in bands {
        let (l0, l1) = (rl[a] + 1, rl[b]);
        if l0 < l1 {
            let (s, e) = (doc(l0, 0), doc(l1 - 1, at.lens[l1 - 1]));
            if s < e {
                out.push(Raw::new(s, e, kind, depth));
            }
        }
    }
    let mut push = |l: usize, s: usize, e: usize, kind: SpanKind, depth: u32| {
        if s < e {
            out.push(Raw::new(doc(l, s), doc(l, e), kind, depth));
        }
    };
    // the attributes after lines
    for (&l, &b) in &at.attrs {
        push(l, b, at.lens[l], SpanKind::Attributes, 1);
    }
    // the borders: each traced cell's sides, by line, as grid columns
    let mut sides: Vec<Vec<usize>> = vec![Vec::new(); lines.len()];
    for &(top, left, bottom, right) in at.places.iter().flatten().filter_map(|p| p.1.as_ref()) {
        for l in [top, bottom] {
            sides[l].extend(left..=right);
        }
        for side in sides.iter_mut().take(bottom).skip(top + 1) {
            side.extend([left, right]);
        }
    }
    for (l, cols) in sides.iter_mut().enumerate() {
        cols.sort_unstable();
        cols.dedup();
        let line = &lines[l][at.indent..];
        let ch = |c: usize| line[at.byte(l, c)..].chars().next();
        // a run of `+-=:` (its first column and the one after its last)
        let mut run: Option<(usize, usize)> = None;
        let mut runs = Vec::new();
        for &col in cols.iter() {
            match ch(col) {
                Some('|') => push(
                    l,
                    at.byte(l, col),
                    at.byte(l, col) + 1,
                    SpanKind::TablePipe,
                    3,
                ),
                Some('+' | '-' | '=' | ':') => match &mut run {
                    Some((_, e)) if *e == col => *e = col + 1,
                    _ => runs.extend(run.replace((col, col + 1))),
                },
                _ => {}
            }
        }
        runs.extend(run);
        for (a, b) in runs {
            push(l, at.byte(l, a), at.byte(l, b), SpanKind::TableBorder, 3);
        }
    }
    // the cells; one that overlaps a cell before it (gridtables' reading
    // of a crooked table can make them: the AST has their text twice) has
    // none, as its spans would cross the other's
    let mut taken: Vec<Vec<(usize, usize)>> = vec![Vec::new(); lines.len()];
    let cells = t
        .rows
        .iter()
        .zip(&at.places)
        .flat_map(|(r, p)| r.iter().zip(p));
    for (cell, &place) in cells {
        let (text, cl) = crate::grid::cell_text_located(&t, cell, place);
        let Some((top, left, bottom, right)) = place.1 else {
            continue;
        };
        let rows = top + 1..bottom;
        if rows
            .clone()
            .any(|l| taken[l].iter().any(|&(a, e)| a < right && left < e))
        {
            continue;
        }
        for l in rows {
            taken[l].push((left, right));
        }
        if cl.is_empty() {
            continue;
        }
        let map = LineMap(
            cl.iter()
                .map(|p| (p.text, p.len, starts[p.line] + p.byte))
                .collect(),
        );
        let mut pieces = Vec::new();
        for p in &cl {
            map.split(
                &Raw::new(p.text, p.text + p.len, SpanKind::TableCell, 0),
                3,
                &mut pieces,
            );
        }
        // (the cell is one element over its lines)
        let k = pieces.len();
        for (i, p) in pieces.iter_mut().enumerate() {
            (p.cont, p.more) = (i > 0, i + 1 < k);
        }
        let (body, from) = match x.then(|| crate::table_x::cell_attrs(&text)).flatten() {
            Some((_, _, rest)) => {
                // the attributes' line, without the spaces around it
                let line = text.lines().next().unwrap_or("").trim_end();
                let lead = line.len() - line.trim_start_matches(' ').len();
                map.split(
                    &Raw::new(lead, line.len(), SpanKind::Attributes, 0),
                    4,
                    &mut pieces,
                );
                (rest, text.len() - rest.len())
            }
            None => (text.as_str(), 0),
        };
        let mut raw = Vec::new();
        cell_spans(ctx, c, body, note, &mut raw);
        for r in &mut raw {
            (r.start, r.end) = (r.start + from, r.end + from);
            map.split(r, 4, &mut pieces);
        }
        for p in &mut pieces {
            (p.start, p.end) = (rec.text_at(n, p.start), rec.text_at(n, p.end));
        }
        out.extend(pieces);
    }
}

/// A grid table cell's spans (its text read as `Converter::cell_blocks`
/// reads it: a document of its own, in `c`'s), in the text's offsets.
fn cell_spans(
    ctx: &SpanCtx<'_>,
    c: &Converter<'_>,
    text: &str,
    note: Option<usize>,
    out: &mut Vec<crate::spans::Raw>,
) {
    let ext = c.cell_ext();
    let tree = block::parse_recording(text, ext, &[]);
    out.extend(tree.element_spans());
    if let Some(r) = &tree.rec {
        out.extend_from_slice(&r.spans);
    }
    let cc = c.cell_converter(&tree, ext);
    tree_spans(ctx, &cc, note, out);
}

/// A line of a line block, as the text read as inlines.
struct LineText {
    text: String,
    /// the line it begins on, from the block's first (0)
    line: usize,
    /// where its pieces came from in the block's text: (offset in `text`,
    /// offset in the block's, exact: the no-break spaces of an indentation
    /// map to the spaces they stand for)
    pieces: Vec<(usize, usize, bool)>,
    /// its length before a backslash was added to escape one at its end
    own: usize,
}

/// A line block's lines (its text, `Node::content`) as the texts read as
/// inlines.
///
/// The clean room's site `line-blocks`: cleanroom/contracts/line-blocks.md.
fn line_block_texts(content: &str) -> Vec<LineText> {
    let mut out = Vec::new();
    // the current line's text, its first source line, its pieces
    let mut text = String::new();
    let mut at: Option<usize> = None;
    let mut pieces = Vec::new();
    let flush = |text: &mut String, at: Option<usize>, pieces: &mut Vec<_>, out: &mut Vec<_>| {
        let Some(line) = at else { return };
        // spaces at the line's end go; a backslash there is a backslash
        // (in a line block, not a hard break): escaped if it is not
        let end = text.trim_end_matches(' ').len();
        text.truncate(end);
        let own = text.len();
        let backslashes = text.len() - text.trim_end_matches('\\').len();
        if backslashes % 2 == 1 {
            text.push('\\');
        }
        out.push(LineText {
            text: std::mem::take(text),
            line,
            pieces: std::mem::take(pieces),
            own,
        });
    };
    let mut from = 0;
    for (i, line) in content.split('\n').enumerate() {
        if let Some(rest) = line.strip_prefix('|') {
            flush(&mut text, at, &mut pieces, &mut out);
            at = Some(i);
            // one space after the `|` is the marker's; the spaces after
            // it indent the line, kept as no-break spaces
            let rest = rest.strip_prefix(' ').unwrap_or(rest);
            let body = rest.trim_start_matches(' ');
            // (a line of spaces is empty: no indentation is made for it)
            if !body.is_empty() {
                let indent = from + line.len() - rest.len();
                pieces.push((0, indent, false));
                text.extend(std::iter::repeat_n('\u{a0}', rest.len() - body.len()));
                pieces.push((text.len(), from + line.len() - body.len(), true));
                text.push_str(body);
            }
        } else if at.is_some() {
            // a line that begins with a space goes on the line before:
            // only the line ending goes, the spaces on both sides stay
            // (pandoc's code spans and raw HTML show them). (After a line
            // of spaces pandoc ends the block, and this is a paragraph:
            // the block parser's to decide; here it is the line's text.)
            pieces.push((text.len(), from, true));
            text.push_str(line);
        }
        from += line.len() + 1;
    }
    flush(&mut text, at, &mut pieces, &mut out);
    out
}

/// pfm's task box at the start of a text, as `task_box` finds it in the
/// inlines (`[`, spaces, `]`, or `[x]`, before a space or the end): its
/// length.
fn task_box_len(text: &str) -> Option<usize> {
    let b = text.as_bytes();
    let len = if b.starts_with(b"[x]") || b.starts_with(b"[X]") {
        3
    } else {
        let spaces = b.iter().skip(1).take_while(|&&c| c == b' ').count();
        if b.first() != Some(&b'[') || spaces == 0 || b.get(1 + spaces) != Some(&b']') {
            return None;
        }
        spaces + 2
    };
    matches!(b.get(len), None | Some(b' ')).then_some(len)
}

/// table_attributes: a caption's `{...}` at its end, taken off its text:
/// the text before them, and the attributes.
fn caption_attributes(text: &str, ext: Extensions) -> Option<(&str, Attributes)> {
    if !(ext.has(Extension::TableAttributes) && text.ends_with('}')) {
        return None;
    }
    let i = text.rfind('{')?;
    let (a, end) = attrs::parse_attributes(text, i, ext.is_pfm())?;
    (end == text.len()).then(|| (text[..i].trim_end(), a))
}

/// native_divs: an HTML block that is just `<div ...>` and a later one
/// that is just `</div>`, among the same blocks, are a `Div` around the
/// blocks between (CommonMark reads the tags as raw HTML blocks when blank
/// lines separate them from what they hold). Fed one block at a time, so
/// that the top level still streams.
pub(crate) struct Divs {
    depth: usize,
    /// the `<div>`s open, outermost first: each one's attributes and the
    /// blocks it holds so far
    open: Vec<(Attr, Vec<Block>)>,
}

/// What an HTML block is to native_divs.
enum DivTag {
    Open(Attr),
    Close,
}

/// An HTML block that is one `div` tag and nothing else (spaces and line
/// endings around it aside): an opening tag (not self-closing) or a closing
/// one, the name in any case.
fn div_tag(b: &Block) -> Option<DivTag> {
    let Block::RawBlock(r) = b else { return None };
    if r.format != "html" {
        return None;
    }
    let t = r.text.trim_matches(|c: char| c.is_ascii_whitespace());
    let bytes = t.as_bytes();
    if scan::scan_closing_tag(bytes, 0) == Some(bytes.len()) {
        let name = t[2..t.len() - 1].trim_end_matches(|c: char| c.is_ascii_whitespace());
        return name.eq_ignore_ascii_case("div").then_some(DivTag::Close);
    }
    if scan::scan_open_tag(bytes, 0) == Some(bytes.len()) && !t.ends_with("/>") {
        let (name, attr) = attrs::html_open_tag(t);
        return (name == "div").then_some(DivTag::Open(attr));
    }
    None
}

impl Divs {
    /// For blocks `depth` deep (the top level's are 0).
    ///
    /// The clean room's site `native-divs`: cleanroom/contracts/native-divs.md.
    pub(crate) fn new(depth: usize) -> Divs {
        Divs {
            depth,
            open: Vec::new(),
        }
    }

    /// The next block among these: what is final goes to `out`.
    ///
    /// The clean room's site `native-divs`: cleanroom/contracts/native-divs.md.
    pub(crate) fn feed(&mut self, b: Block, out: &mut Vec<Block>) {
        match div_tag(&b) {
            // (not past the nesting cap: the blocks inside would be deeper
            // than the parser allows; the tag stays raw HTML)
            Some(DivTag::Open(attr)) if self.depth + self.open.len() < block::MAX_NESTING => {
                self.open.push((attr, Vec::new()));
            }
            Some(DivTag::Close) if !self.open.is_empty() => {
                let (attr, mut content) = self.open.pop().expect("one is open");
                // a paragraph that the `</div>` interrupted was made
                // `Plain`; pandoc's markdown reads it as a `Para`
                if let Some(last @ Block::Plain(_)) = content.last_mut()
                    && let Block::Plain(xs) = last
                {
                    *last = Block::Para(std::mem::take(xs));
                }
                self.put(Block::Div(Box::new(Div { attr, content })), out);
            }
            _ => self.put(b, out),
        }
    }

    /// A finished block into the innermost open div, or out if none is.
    fn put(&mut self, b: Block, out: &mut Vec<Block>) {
        match self.open.last_mut() {
            Some((_, content)) => content.push(b),
            None => out.push(b),
        }
    }

    /// After the last block: what is left goes to `out`.
    ///
    /// The clean room's site `native-divs`: cleanroom/contracts/native-divs.md.
    pub(crate) fn finish(&mut self, out: &mut Vec<Block>) {
        // a `<div>` still open is closed here, the innermost first
        while let Some((attr, content)) = self.open.pop() {
            self.put(Block::Div(Box::new(Div { attr, content })), out);
        }
    }
}

fn fold_divs(bs: Vec<Block>, depth: usize) -> Vec<Block> {
    let mut d = Divs::new(depth);
    let mut out = Vec::new();
    for b in bs {
        d.feed(b, &mut out);
    }
    d.finish(&mut out);
    out
}

/// A pipe table's column widths; `pfm`: markdown's, `columns`: the
/// reader's line length.
///
/// The clean room's site `pipe-tables`: cleanroom/contracts/pipe-tables.md.
fn pipe_widths(t: &crate::block::TableData, pfm: bool, columns: usize) -> Vec<ColWidth> {
    let n = t.aligns.len();
    let total: usize = t.dividers.iter().sum();
    // markdown's: relative widths, from the divider line, only for a table
    // wider than the line (its widest row or its divider line, with a
    // column for each `|`); CommonMark's tables have none
    let wide = t.widest.max(total) + n + 1 > columns;
    if !pfm || !wide || total == 0 {
        return vec![ColWidth::ColWidthDefault; n];
    }
    t.dividers
        .iter()
        .map(|&d| ColWidth::ColWidth(d as f64 / total as f64))
        .collect()
}

/// east_asian_line_breaks: a soft break between two wide characters (as
/// in Chinese or Japanese) goes away.
fn east_asian_line_breaks(bs: &mut [Block]) {
    use crate::widths::wide;
    struct V;
    impl panir::VisitMut for V {
        fn visit_inlines(&mut self, xs: &mut Vec<Inline>) {
            panir::walk_inlines(self, xs);
            let text = |x: &Inline| crate::html::inline_text(std::slice::from_ref(x));
            // (one pass, in place: read at `r`, kept at `w`)
            let mut w = xs.len().min(1);
            for r in 1..xs.len() {
                let gone = r + 1 < xs.len()
                    && matches!(xs[r], Inline::SoftBreak)
                    && text(&xs[w - 1]).chars().next_back().is_some_and(wide)
                    && text(&xs[r + 1]).chars().next().is_some_and(wide);
                if !gone {
                    xs.swap(w, r);
                    w += 1;
                }
            }
            xs.truncate(w);
        }
    }
    for b in bs {
        panir::VisitMut::visit_block(&mut V, b);
    }
}

/// implicit_figures: an image alone in a paragraph, with a description,
/// becomes a figure (pfm: markdown's reading, `pfm`).
///
/// The clean room's site `implicit-figures`: cleanroom/contracts/implicit-figures.md.
fn implicit_figures(bs: &mut [Block], pfm: bool) {
    for b in bs {
        // markdown makes a figure of a `Plain` too (a tight list's item, a
        // definition, a paragraph before HTML); commonmark-extensions only
        // of a `Para`
        let para = matches!(b, Block::Para(_));
        match b {
            Block::Para(xs) | Block::Plain(xs) if para || pfm => {
                if lone_image(xs)
                    && let Some(Inline::Image(img)) = std::mem::take(xs).pop()
                {
                    *b = figure(*img, pfm);
                }
            }
            Block::BlockQuote(bs) => implicit_figures(bs, pfm),
            Block::Div(d) => implicit_figures(&mut d.content, pfm),
            Block::BulletList(items) => items.iter_mut().for_each(|it| implicit_figures(it, pfm)),
            Block::OrderedList(l) => l
                .content
                .iter_mut()
                .for_each(|it| implicit_figures(it, pfm)),
            Block::DefinitionList(items) => {
                for (_, defs) in items {
                    defs.iter_mut().for_each(|d| implicit_figures(d, pfm));
                }
            }
            // Not tables: a grid table's cells are given to this function
            // when they are converted (each a document of its own), and a
            // pipe table's cell is inlines, never a figure. Not notes
            // either (no inline is looked into): a note's blocks are given
            // to it when the note is converted, and an inline note's text is
            // no paragraph.
            _ => {}
        }
    }
}

/// Whether a paragraph's inlines are an image alone, with a description:
/// with implicit_figures, a figure.
fn lone_image(xs: &[Inline]) -> bool {
    matches!(xs, [Inline::Image(img)] if !img.content.is_empty())
}

/// An image alone in a paragraph as a figure: its identifier the figure's,
/// its description the caption. Markdown's reading (`pfm`) also takes the
/// first `alt` attribute for the image's description and the first
/// `latex-placement` for the figure's, and drops the others of each.
fn figure(mut img: panir::Image, pfm: bool) -> Block {
    let caption = Caption {
        short: None,
        content: vec![Block::Plain(img.content.clone())],
    };
    let mut fig_attr = Attr {
        identifier: std::mem::take(&mut img.attr.identifier),
        ..Attr::default()
    };
    if pfm {
        let first = |k: &str| {
            img.attr
                .attributes
                .iter()
                .find(|(x, _)| x == k)
                .map(|(_, v)| v.clone())
        };
        if let Some(alt) = first("alt") {
            img.content.clear();
            crate::builder::text_pieces(&mut img.content, &alt);
        }
        if let Some(p) = first("latex-placement") {
            fig_attr.attributes.push(("latex-placement".into(), p));
        }
        img.attr
            .attributes
            .retain(|(k, _)| k != "alt" && k != "latex-placement");
    }
    Block::Figure(Box::new(panir::Figure {
        attr: fig_attr,
        caption,
        content: vec![Block::Plain(vec![Inline::Image(Box::new(img))])],
    }))
}

/// tex_math_gfm: a ```` ```math ```` block (with no other attributes) is
/// display math, a `Para`: found after the blocks are made, as pandoc
/// does, so that in a tight list it is still a `Para`. (Its inline form,
/// `` $`x`$ ``, is the inline parser's.)
fn gfm_math(bs: &mut [Block]) {
    struct V;
    impl panir::VisitMut for V {
        fn visit_block(&mut self, b: &mut Block) {
            panir::walk_block(self, b);
            if let Block::CodeBlock(c) = b
                && c.attr.identifier.is_empty()
                && c.attr.classes == ["math"]
                && c.attr.attributes.is_empty()
            {
                let text = std::mem::take(&mut c.text);
                *b = Block::Para(vec![Inline::Math(Box::new(panir::Math {
                    math_type: panir::MathType::DisplayMath,
                    text,
                }))]);
            }
        }
    }
    for b in bs {
        panir::VisitMut::visit_block(&mut V, b);
    }
}

struct Converter<'a> {
    tree: &'a BlockTree,
    ext: Extensions,
    /// the reader's line length (pandoc's `--columns`): tables' widths
    /// without table_width_attributes
    columns: usize,
    sources: &'a Sources<'a>,
    /// the reference map with headings added (implicit_header_references)
    refmap: Option<HashMap<String, LinkDef>>,
    /// automatic identifiers, by heading node
    heading_ids: HashMap<usize, String>,
    /// a heading's inlines from the parse its identifier was made from,
    /// kept for its content where that parse is the same
    /// (`same_inlines`), taken when the heading is converted
    heading_inlines: RefCell<HashMap<usize, Vec<Inline>>>,
    /// footnotes being rendered (a note that refers to itself is text)
    notes_in_progress: RefCell<HashSet<usize>>,
    /// table_captions (pfm): each table's caption paragraph
    captions: HashMap<usize, usize>,
    /// the paragraphs that are captions
    caption_paras: HashSet<usize>,
    /// a grid table cell's converter: the document's (its references,
    /// notes and examples are the cell's), and how deep cells nest
    parent: Option<&'a Converter<'a>>,
    depth: usize,
    /// a code block was made (in the document's converter: by it, or by a
    /// cell's) since this was cleared
    made_code: std::cell::Cell<bool>,
    /// what references may still copy into the document (the document's
    /// converter's: `inline::Expansion`), and each note's size
    expansion: inline::Expansion,
    note_sizes: RefCell<HashMap<usize, usize>>,
    /// headings are being read for their identifiers, which leave notes
    /// out: a note's reference is an empty note, not converted
    naming: std::cell::Cell<bool>,
}

impl<'a> Converter<'a> {
    /// The document's converter.
    fn new(tree: &'a BlockTree, ext: Extensions, columns: usize, sources: &'a Sources<'a>) -> Self {
        Converter {
            tree,
            ext,
            columns,
            sources,
            refmap: None,
            heading_ids: HashMap::new(),
            heading_inlines: RefCell::new(HashMap::new()),
            notes_in_progress: RefCell::new(HashSet::new()),
            captions: HashMap::new(),
            caption_paras: HashSet::new(),
            parent: None,
            depth: 0,
            made_code: Default::default(),
            expansion: inline::Expansion::new(tree.text_len),
            note_sizes: RefCell::new(HashMap::new()),
            naming: Default::default(),
        }
    }
}

impl Converter<'_> {
    fn refmap(&self) -> &HashMap<String, LinkDef> {
        match self.parent {
            Some(p) => p.refmap(),
            None => self.refmap.as_ref().unwrap_or(&self.tree.refmap),
        }
    }

    /// The document's converter (a cell's is nested in it).
    fn root(&self) -> &Converter<'_> {
        match self.parent {
            Some(p) => p.root(),
            None => self,
        }
    }

    fn inlines(&self, text: &str, line: usize) -> Vec<Inline> {
        self.inlines_with(text, line, self.ext)
    }

    fn inlines_with(&self, text: &str, line: usize, ext: Extensions) -> Vec<Inline> {
        let footnote = |label: &str| self.footnote(label);
        let rebase = |path: &str, line: usize| self.sources.rebase(path, line);
        let ctx = inline::Ctx {
            ext,
            refmap: self.refmap(),
            footnote: &footnote,
            rebase: if self.ext.has(Extension::RebaseRelativePaths) {
                Some(&rebase)
            } else {
                None
            },
            line,
            examples: &self.root().tree.examples,
            expansion: &self.root().expansion,
        };
        inline::parse_inlines(text, &ctx)
    }

    fn footnote(&self, label: &str) -> Option<Vec<Block>> {
        if let Some(p) = self.parent {
            return p.footnote(label);
        }
        let &n = self.tree.footnotes.get(&scan::normalize_label(label))?;
        // pfm: a note's reference in a note is its text (pandoc's markdown
        // reads a note's text apart, with no notes to refer to); an inline
        // note there stays
        if !self.notes_in_progress.borrow().is_empty() {
            // In the other formats a note's reference in a note comes to
            // nothing (an empty `Str`: `denote_blocks`), and one to the
            // note itself is text: the note named is not converted for
            // that (notes that each name the next twice took 2^n
            // conversions).
            let named_itself = self.notes_in_progress.borrow().contains(&n);
            return (!self.ext.is_pfm() && !named_itself).then(Vec::new);
        }
        if self.naming.get() {
            return Some(Vec::new());
        }
        // (the note's blocks are copied to each reference: within the
        // document's bound? Else the reference is text)
        let size = *self
            .note_sizes
            .borrow_mut()
            .entry(n)
            .or_insert_with(|| self.text_size(n));
        if !self.expansion.take(size) {
            return None;
        }
        self.notes_in_progress.borrow_mut().insert(n);
        let mut blocks = self.blocks(n);
        self.notes_in_progress.borrow_mut().remove(&n);
        denote_blocks(&mut blocks, self.ext.is_pfm());
        // a note's own figures (an inline note's text makes none: the
        // figures pass does not look into notes)
        if self.ext.has(Extension::ImplicitFigures) {
            implicit_figures(&mut blocks, self.ext.is_pfm());
        }
        Some(blocks)
    }

    /// The bytes of text in a node and what it holds (what a copy of it
    /// copies, at least one for each block).
    fn text_size(&self, n: usize) -> usize {
        let mut size = 0;
        let mut stack = vec![n];
        while let Some(k) = stack.pop() {
            size += 1 + self.tree.nodes[k].content.len();
            stack.extend_from_slice(self.tree.children(k));
        }
        size
    }

    /// The nodes in document order (pre-order).
    fn preorder(&self) -> Vec<usize> {
        let mut out = Vec::new();
        let mut stack = vec![0];
        while let Some(n) = stack.pop() {
            out.push(n);
            for &c in self.tree.children(n).iter().rev() {
                stack.push(c);
            }
        }
        out
    }

    fn heading_text(&self, n: usize) -> &str {
        self.tree.nodes[n]
            .content
            .trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r'))
    }

    /// Does a heading's text read the same for its identifier as for its
    /// content? Not if it has a `[`: a reference may resolve to a heading
    /// (implicit_header_references adds them after the identifiers are
    /// made), and a note is read with notes off (pfm) or converted again
    /// (a code block in it is looked for: `made_code`).
    fn same_inlines(text: &str) -> bool {
        !text.contains('[')
    }

    /// A heading's inlines: from its identifier's parse if kept, or parsed.
    fn heading_inlines(&self, n: usize) -> Vec<Inline> {
        let kept = self.heading_inlines.borrow_mut().remove(&n);
        kept.unwrap_or_else(|| self.inlines(self.heading_text(n), self.tree.nodes[n].start_line))
    }

    /// gfm_auto_identifiers: an id for each heading without one.
    fn assign_identifiers(&mut self) {
        let ascii = self.ext.has(Extension::AsciiIdentifiers);
        let order = self.preorder();
        // ids already used (given explicitly)
        let mut counters: HashMap<String, usize> = HashMap::new();
        for &n in &order {
            if let Some((_, id)) = self.tree.nodes[n].attrs.iter().find(|(k, _)| k == "id") {
                counters.insert(id.clone(), 0);
            }
        }
        for &n in &order {
            let node = &self.tree.nodes[n];
            if !matches!(node.kind, Kind::Heading { .. })
                || node.attrs.iter().any(|(k, _)| k == "id")
            {
                continue;
            }
            self.naming.set(true);
            let ils = self.inlines(self.heading_text(n), self.tree.nodes[n].start_line);
            self.naming.set(false);
            let text = replace_emojis(&plain_text(&ils));
            if Self::same_inlines(self.heading_text(n)) {
                self.heading_inlines.get_mut().insert(n, ils);
            }
            let ident = make_identifier(&text, ascii);
            let cnt = match counters.get(&ident) {
                None => 0,
                Some(x) => x + 1,
            };
            counters.insert(ident.clone(), cnt);
            let ident = if cnt == 0 {
                ident
            } else {
                format!("{ident}-{cnt}")
            };
            self.heading_ids.insert(n, ident);
        }
    }

    /// pfm's auto_identifiers, as pandoc's markdown reader: in document
    /// order, an id for each heading without one, unique among the ids so
    /// far (explicit or not) by `-1`, `-2`...; pandoc's recipe, or gfm's
    /// with gfm_auto_identifiers.
    fn assign_pandoc_identifiers(&mut self) {
        let gfm = self.ext.has(Extension::GfmAutoIdentifiers);
        let ascii = self.ext.has(Extension::AsciiIdentifiers);
        let mut ids = UniqueIds::default();
        for n in self.preorder() {
            let node = &self.tree.nodes[n];
            if !matches!(node.kind, Kind::Heading { .. }) {
                continue;
            }
            if let Some((_, id)) = node.attrs.iter().find(|(k, _)| k == "id") {
                ids.reserve(id);
                continue;
            }
            // (pfm: a note's reference is its text, `[^label]`, as pandoc's
            // markdown makes the identifier before it reads notes)
            let ext = match self.ext.is_pfm() {
                true => self.ext.without(Extension::Footnotes),
                false => self.ext,
            };
            let ils = self.inlines_with(self.heading_text(n), self.tree.nodes[n].start_line, ext);
            let mut text = plain_text(&ils);
            if Self::same_inlines(self.heading_text(n)) {
                self.heading_inlines.get_mut().insert(n, ils);
            }
            if gfm || ascii {
                text = replace_emojis(&text);
            }
            let base = if gfm {
                make_identifier(&text, ascii)
            } else {
                pandoc_identifier(&text, ascii)
            };
            self.heading_ids.insert(n, ids.unique(&base, ascii));
        }
    }

    /// implicit_header_references: a heading is a link reference to itself.
    fn add_heading_references(&mut self) {
        let mut refmap = self.tree.refmap.clone();
        for n in self.preorder() {
            let node = &self.tree.nodes[n];
            if !matches!(node.kind, Kind::Heading { .. }) {
                continue;
            }
            let label = node
                .content
                .trim_start_matches([' ', '\t'])
                .trim_end_matches(['\n', '\r']);
            let key = scan::normalize_label(label);
            if key.is_empty() {
                continue;
            }
            let id = self
                .heading_attrs(n)
                .iter()
                .find(|(k, _)| k == "id")
                .map(|(_, v)| v.clone());
            refmap.entry(key).or_insert(LinkDef {
                url: format!("#{}", id.unwrap_or_default()),
                title: String::new(),
                attrs: Vec::new(),
                line: 0,
            });
        }
        self.refmap = Some(refmap);
    }

    /// A heading's attributes, its automatic id first.
    fn heading_attrs(&self, n: usize) -> Attributes {
        let mut a = Vec::new();
        if let Some(id) = self.heading_ids.get(&n) {
            a.push(("id".to_owned(), id.clone()));
        }
        a.extend(self.tree.nodes[n].attrs.iter().cloned());
        a
    }

    pub fn blocks(&self, n: usize) -> Vec<Block> {
        let mut out = Vec::new();
        for &c in self.tree.children(n) {
            self.block(c, &mut out);
        }
        if self.ext.has(Extension::NativeDivs) {
            out = fold_divs(out, self.tree.nodes[n].depth);
        }
        out
    }

    fn block(&self, n: usize, out: &mut Vec<Block>) {
        let node = &self.tree.nodes[n];
        let b = match &node.kind {
            Kind::Document => {
                out.extend(self.blocks(n));
                return;
            }
            Kind::FootnoteDef | Kind::AttrBlock(_) | Kind::RefDefs | Kind::PartEnd => return,
            Kind::Paragraph | Kind::Caption { .. } if self.caption_paras.contains(&n) => return,
            Kind::Caption { .. } => {
                // no table's: the paragraph it was, then its blocks
                let kids = self.tree.children(n);
                let mut rest = kids;
                if let Some(&p) = kids.first()
                    && matches!(self.tree.nodes[p].kind, Kind::Paragraph)
                {
                    let p = &self.tree.nodes[p];
                    let text = format!(": {}", p.content.trim_matches([' ', '\t', '\n', '\r']));
                    out.push(Block::Para(self.inlines(&text, p.start_line)));
                    rest = &kids[1..];
                }
                for &k in rest {
                    self.block(k, out);
                }
                return;
            }
            Kind::Paragraph => {
                let text = node
                    .content
                    .trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r'));
                let mut ils = self.inlines(text, node.start_line);
                match self.ext.is_pfm() && self.md_plain(n) {
                    true => {
                        // pandoc reads an item's text again on its own, so
                        // a hard break of two spaces at its very end stays
                        // (a backslash's is one at any paragraph's end)
                        let last = self.tree.children(node.parent).last() == Some(&n);
                        let raw = node.content.trim_end_matches(['\n', '\r']);
                        if last && raw.ends_with("  ") && !ils.is_empty() {
                            ils.push(Inline::LineBreak);
                        }
                        Block::Plain(ils)
                    }
                    false => Block::Para(ils),
                }
            }
            Kind::Heading { level, .. } => {
                let attrs = self.heading_attrs(n);
                let h = Block::Header(Box::new(Header {
                    level: *level as i64,
                    attr: Attr::default(),
                    content: self.heading_inlines(n),
                }));
                out.push(add_block_attrs(&attrs, h));
                return;
            }
            Kind::ThematicBreak => Block::HorizontalRule,
            Kind::CodeBlock(c) => match &c.raw {
                // (pandoc's markdown: no line ending at the end)
                Some(fmt) => Block::RawBlock(Box::new(RawBlock {
                    format: fmt.clone().into(),
                    text: if self.ext.is_pfm() {
                        let t = &node.content;
                        t.strip_suffix('\n').unwrap_or(t).into()
                    } else {
                        node.content.clone().into()
                    },
                })),
                None => {
                    self.root().made_code.set(true);
                    let mut lang: String = c
                        .info
                        .chars()
                        .take_while(|&ch| !scan::is_unicode_space(ch))
                        .collect();
                    if self.ext.is_pfm() && !lang.is_empty() {
                        lang = language_class(&lang);
                    }
                    let text = node
                        .content
                        .strip_suffix('\n')
                        .unwrap_or(&node.content)
                        .to_owned();
                    let cb = Block::CodeBlock(Box::new(CodeBlock {
                        attr: Attr {
                            classes: if lang.is_empty() {
                                vec![]
                            } else {
                                vec![lang.clone().into()]
                            },
                            ..Attr::default()
                        },
                        text: text.into(),
                    }));
                    if c.attrs.is_empty() {
                        cb
                    } else if self.ext.is_pfm() {
                        // the language first, then the attributes' classes
                        let mut cb = add_block_attrs(&c.attrs, cb);
                        if let Block::CodeBlock(x) = &mut cb
                            && let Some(i) = x.attr.classes.iter().position(|k| **k == *lang)
                        {
                            let l = x.attr.classes.remove(i);
                            x.attr.classes.insert(0, l);
                        }
                        cb
                    } else {
                        add_block_attrs(&c.attrs, cb)
                    }
                }
            },
            Kind::HtmlBlock(_) => Block::RawBlock(Box::new(RawBlock {
                format: "html".into(),
                // markdown's raw HTML has no final line ending
                text: if self.ext.is_pfm() {
                    node.content.strip_suffix('\n').unwrap_or(&node.content)
                } else {
                    &node.content
                }
                .to_owned()
                .into(),
            })),
            Kind::LineBlock => Block::LineBlock(self.line_block(n)),
            Kind::GridTable { .. } => match self.grid_table(n) {
                Some(mut b) => {
                    self.finish_table(n, &mut b);
                    b
                }
                None => return,
            },
            Kind::TexBlock { .. } => Block::RawBlock(Box::new(RawBlock {
                format: "tex".into(),
                text: node.content.trim().into(),
            })),
            Kind::BlockQuote => Block::BlockQuote(self.blocks(n)),
            Kind::Alert(t) => {
                let name = t.name();
                let mut content = vec![Block::Div(Box::new(Div {
                    attr: Attr {
                        classes: vec!["title".into()],
                        ..Attr::default()
                    },
                    content: vec![Block::Para(vec![Inline::Str(name.into())])],
                }))];
                content.extend(self.blocks(n));
                Block::Div(Box::new(Div {
                    attr: Attr {
                        classes: vec![name.to_lowercase().into()],
                        ..Attr::default()
                    },
                    content,
                }))
            }
            Kind::FencedDiv { attrs: a, .. } => add_block_attrs(
                a,
                Block::Div(Box::new(Div {
                    attr: Attr::default(),
                    content: self.blocks(n),
                })),
            ),
            Kind::List(data) => self.list(n, data),
            Kind::Item(_) | Kind::DefItem { .. } | Kind::Definition { .. } => {
                // rendered by their lists
                out.extend(self.blocks(n));
                return;
            }
            Kind::DefList => {
                let items = self
                    .tree
                    .children(n)
                    .iter()
                    .map(|&item| {
                        let tight =
                            matches!(self.tree.nodes[item].kind, Kind::DefItem { tight: true });
                        let term_text = self.tree.nodes[item]
                            .content
                            .trim_matches(|c| matches!(c, ' ' | '\t' | '\n' | '\r'));
                        let term = self.inlines(term_text, self.tree.nodes[item].start_line);
                        let defs = self
                            .tree
                            .children(item)
                            .iter()
                            .map(|&d| {
                                let mut bs = self.blocks(d);
                                if tight {
                                    to_plain(&mut bs);
                                }
                                // a definition takes a task box as an item
                                // does (pfm; added by the clean room's
                                // preparer, as pandoc's markdown reads it)
                                if self.ext.is_pfm()
                                    && self.ext.has(Extension::TaskLists)
                                    && !self.starts_escaped_bracket(d)
                                {
                                    task_box(&mut bs);
                                }
                                bs
                            })
                            .collect();
                        (term, defs)
                    })
                    .collect();
                Block::DefinitionList(items)
            }
            Kind::Table(t) => {
                let mut b = self.table(t, node.start_line);
                self.finish_table(n, &mut b);
                b
            }
        };
        if node.attrs.is_empty() {
            out.push(b);
        } else {
            // a tight list's paragraph is plain before its attributes
            // wrap it in a div (`to_plain` does not look into divs: one
            // written as such keeps its paragraphs)
            let b = match b {
                Block::Para(x) if self.in_tight_list(n) => Block::Plain(x),
                b => b,
            };
            out.push(add_block_attrs(&node.attrs, b));
        }
    }

    /// Is the node an item's own block in a tight list, or a definition's
    /// in a tight definition list (commonmark formats: pfm's paragraphs
    /// are made plain as they are read)?
    fn in_tight_list(&self, n: usize) -> bool {
        let nodes = &self.tree.nodes;
        let parent = nodes[n].parent;
        let grandparent = nodes[parent].parent;
        match (&nodes[parent].kind, &nodes[grandparent].kind) {
            (Kind::Item(_), Kind::List(data)) => data.tight && !self.ext.is_pfm(),
            (Kind::Definition { .. }, Kind::DefItem { tight }) => *tight,
            _ => false,
        }
    }

    /// A table's caption and its attributes; then, with
    /// table_width_attributes, its widths and row header columns from them;
    /// with table_syntax, the syntax it was read from, last.
    fn finish_table(&self, n: usize, b: &mut Block) {
        self.add_caption(n, b);
        if let Block::Table(t) = b {
            if self.ext.has(Extension::TableWidthAttributes) {
                crate::table_attrs::apply(t);
            }
            if self.ext.has(Extension::TableSyntax) {
                let syntax = match self.tree.nodes[n].kind {
                    Kind::GridTable { .. } => "grid",
                    _ => "pipe",
                };
                crate::table_attrs::mark_syntax(t, syntax);
            }
        }
    }

    fn add_caption(&self, n: usize, b: &mut Block) {
        if let (Some(&p), Block::Table(t)) = (self.captions.get(&n), b) {
            let (blocks, attr) = self.caption(p);
            if !blocks.is_empty() {
                t.caption.content = blocks;
            }
            t.attr = attr;
            if self.ext.has(Extension::TableCaptionsX) {
                self.short_caption(t, self.tree.nodes[p].start_line);
            }
        }
    }

    /// table_captions_x: the short caption, the caption's `short-caption`
    /// attribute read as inlines (and taken off).
    fn short_caption(&self, t: &mut Table, line: usize) {
        use crate::table_x::SHORT_CAPTION;
        let attrs = &mut t.attr.attributes;
        if let Some(i) = attrs.iter().position(|(k, _)| k == SHORT_CAPTION) {
            let (_, v) = attrs.remove(i);
            t.caption.short = Some(self.inlines(v.trim_matches([' ', '\t', '\n', '\r']), line));
        }
    }

    /// A grid table, read again from its lines; each cell's text read as
    /// blocks, with the document's references and notes.
    fn grid_table(&self, n: usize) -> Option<Block> {
        let node = &self.tree.nodes[n];
        let lines: Vec<&str> = node.content.lines().collect();
        let x = self.ext.has(Extension::GridTablesX);
        let (mut t, _) = crate::grid::parse(&lines, x)?;
        let widths = crate::grid::widths(&t, self.columns);
        let to_attr = |a: Option<Attributes>| a.map(|a| attrs::to_attr(&a)).unwrap_or_default();
        let mut rows: Vec<Row> = t
            .rows
            .iter()
            .enumerate()
            .map(|(i, r)| Row {
                attr: to_attr(t.attrs.rows.remove(&i)),
                cells: r
                    .iter()
                    .map(|c| {
                        let text = crate::grid::cell_text(&c.lines);
                        // grid_tables_x: a first line of attributes
                        let (attr, alignment, text) = match x {
                            true => crate::table_x::cell_attrs(&text),
                            false => None,
                        }
                        .unwrap_or((
                            Attr::default(),
                            Alignment::AlignDefault,
                            &text,
                        ));
                        Cell {
                            attr,
                            alignment,
                            row_span: c.row_span as i64,
                            col_span: c.col_span as i64,
                            content: self.cell_blocks(text),
                        }
                    })
                    .collect(),
            })
            .collect();
        // grid_tables_x: the lines of `=` between the header and the
        // footer begin bodies
        let (head_len, breaks, foot_start) = crate::grid::parts(&t, x);
        let foot_rows = rows.split_off(foot_start);
        let mut body = rows.split_off(head_len);
        let mut head_rows = rows;
        // markdown's: a header of one row of empty cells is none
        if let [r] = head_rows.as_slice() {
            let simple = |c: &Cell| {
                c.attr == Attr::default()
                    && c.alignment == Alignment::AlignDefault
                    && c.row_span == 1
                    && c.col_span == 1
                    && c.content.is_empty()
            };
            if r.attr == Attr::default() && (r.cells.is_empty() || r.cells.iter().all(simple)) {
                head_rows.clear();
            }
        }
        let mut bodies = Vec::with_capacity(breaks.len() + 1);
        for &b in breaks.iter().rev() {
            bodies.push((b, body.split_off(b - head_len)));
        }
        bodies.push((head_len, body));
        bodies.reverse();
        // a part's attributes: after the line of `=` before it, or the
        // top border (the head's, else the first body's)
        let mut part_attr = |row: usize| match row {
            0 => to_attr(t.attrs.top.take().or_else(|| t.attrs.seps.remove(&0))),
            _ => to_attr(t.attrs.seps.remove(&row)),
        };
        let head_attr = match head_len {
            0 => Attr::default(),
            _ => part_attr(0),
        };
        let bodies: Vec<TableBody> = bodies
            .into_iter()
            .map(|(start, rows)| TableBody {
                attr: part_attr(start),
                row_head_columns: 0,
                head: vec![],
                body: rows,
            })
            .collect();
        let foot_attr = match t.foot {
            Some(_) => part_attr(foot_start),
            None => Attr::default(),
        };
        let mut table = Table {
            attr: Attr::default(),
            caption: Caption::default(),
            col_specs: t
                .cols
                .iter()
                .zip(widths)
                .map(|((a, _), w)| ColSpec {
                    alignment: match a {
                        Align::Default => Alignment::AlignDefault,
                        Align::Left => Alignment::AlignLeft,
                        Align::Right => Alignment::AlignRight,
                        Align::Center => Alignment::AlignCenter,
                    },
                    width: ColWidth::ColWidth(w),
                })
                .collect(),
            head: TableHead {
                attr: head_attr,
                rows: head_rows,
            },
            bodies,
            foot: TableFoot {
                attr: foot_attr,
                rows: foot_rows,
            },
        };
        tighten_cells(&mut table);
        Some(Block::Table(Box::new(table)))
    }

    /// The extensions a grid table cell is read with: cells in cells nest
    /// so deep, then a grid table is text.
    #[inline]
    fn cell_ext(&self) -> Extensions {
        match self.depth >= 8 {
            true => self.ext.without(Extension::GridTables),
            false => self.ext,
        }
        .without(Extension::YamlMetadataBlock)
    }

    /// A grid table cell's converter, for its text read as `tree`, in this
    /// one (references, notes and examples are the document's).
    #[inline]
    fn cell_converter<'b>(&'b self, tree: &'b BlockTree, ext: Extensions) -> Converter<'b> {
        let mut c = Converter {
            tree,
            ext,
            columns: self.columns,
            sources: self.sources,
            refmap: None,
            heading_ids: HashMap::new(),
            heading_inlines: RefCell::new(HashMap::new()),
            notes_in_progress: RefCell::new(HashSet::new()),
            captions: HashMap::new(),
            caption_paras: HashSet::new(),
            parent: Some(self),
            depth: self.depth + 1,
            made_code: Default::default(),
            // (the document's converter's are used: `root`)
            expansion: inline::Expansion::new(0),
            note_sizes: RefCell::new(HashMap::new()),
            naming: Default::default(),
        };
        if ext.has(Extension::TableCaptions) {
            c.find_captions();
        }
        c
    }

    /// A grid table cell's blocks: its text read as a document of its own,
    /// in this one (references, notes and examples are the document's).
    fn cell_blocks(&self, text: &str) -> Vec<Block> {
        let ext = self.cell_ext();
        let tree = block::parse_blocks(text, ext, &[]);
        let c = self.cell_converter(&tree, ext);
        let mut out = Vec::new();
        for &k in tree.children(0) {
            c.block(k, &mut out);
        }
        if ext.has(Extension::ImplicitFigures) {
            implicit_figures(&mut out, ext.is_pfm());
        }
        if ext.has(Extension::NativeDivs) {
            out = fold_divs(out, self.depth + 1);
        }
        out
    }

    /// A line block's lines (the node's text is its source lines).
    ///
    /// The clean room's site `line-blocks`: cleanroom/contracts/line-blocks.md.
    fn line_block(&self, n: usize) -> Vec<Vec<Inline>> {
        let node = &self.tree.nodes[n];
        line_block_texts(&node.content)
            .into_iter()
            .map(|l| match l.text.is_empty() {
                true => Vec::new(),
                false => self.inlines(&l.text, node.start_line + l.line),
            })
            .collect()
    }

    /// table_captions: a paragraph that begins with `:` (not followed by
    /// punctuation) or `Table:` is the caption of the table right before or
    /// after it (blank lines between), a caption before a table first; as
    /// pandoc reads them, left to right.
    fn find_captions(&mut self) {
        for node in &self.tree.nodes {
            let kids = &node.children;
            for (i, &k) in kids.iter().enumerate() {
                if !matches!(
                    self.tree.nodes[k].kind,
                    Kind::Table(_) | Kind::GridTable { .. }
                ) {
                    continue;
                }
                let free =
                    |j: usize| self.is_caption(kids[j]) && !self.caption_paras.contains(&kids[j]);
                let p = if i > 0 && free(i - 1) {
                    Some(kids[i - 1])
                } else if i + 1 < kids.len() && free(i + 1) {
                    Some(kids[i + 1])
                } else {
                    None
                };
                if let Some(p) = p {
                    self.captions.insert(k, p);
                    self.caption_paras.insert(p);
                }
            }
        }
    }

    fn is_caption(&self, n: usize) -> bool {
        let node = &self.tree.nodes[n];
        match node.kind {
            Kind::Paragraph => caption_text(&node.content).is_some(),
            Kind::Caption { .. } => true,
            _ => false,
        }
    }

    /// A caption's blocks, and the table's attributes from the `{...}` at
    /// the end of its (first) paragraph (table_attributes). A caption of
    /// one paragraph is `Plain`; of several blocks (table_captions_x), its
    /// paragraphs are `Para`s.
    fn caption(&self, n: usize) -> (Vec<Block>, Attr) {
        let node = &self.tree.nodes[n];
        let (first, rest) = match node.kind {
            Kind::Caption { .. } => {
                let kids = self.tree.children(n);
                match kids.first() {
                    Some(&p) if matches!(self.tree.nodes[p].kind, Kind::Paragraph) => (
                        Some((
                            self.tree.nodes[p]
                                .content
                                .trim_matches([' ', '\t', '\n', '\r']),
                            p,
                        )),
                        &kids[1..],
                    ),
                    _ => (None, kids),
                }
            }
            _ => (
                Some((
                    caption_text(&node.content)
                        .unwrap_or("")
                        .trim_matches([' ', '\t', '\n', '\r']),
                    n,
                )),
                &[][..],
            ),
        };
        let mut attr = Attr::default();
        let mut out = Vec::new();
        if let Some((mut text, p)) = first {
            if let Some((before, a)) = caption_attributes(text, self.ext) {
                attr = attrs::to_attr(&a);
                text = before;
            }
            let ils = self.inlines(text, self.tree.nodes[p].start_line);
            if !ils.is_empty() {
                out.push(match rest.is_empty() {
                    true => Block::Plain(ils),
                    false => Block::Para(ils),
                });
            }
        }
        for &k in rest {
            self.block(k, &mut out);
        }
        (out, attr)
    }

    /// Is the paragraph `Plain` in markdown? pandoc's markdown makes a
    /// paragraph `Para` when a blank line, a fenced code block or the end
    /// of the document follows it; so in a list item, followed by a
    /// sublist, it is `Plain`; and anywhere, interrupted by HTML. (Then
    /// each list is made tight or loose as a whole: `tighten_items`.)
    fn md_plain(&self, n: usize) -> bool {
        let node = &self.tree.nodes[n];
        if node.last_line_blank || node.start_line + node.lines.max(1) > self.tree.last_line {
            return false;
        }
        // (a block quote's text is read on its own: its end is as the
        // document's, for a definition's paragraph there)
        if matches!(self.tree.nodes[node.parent].kind, Kind::Definition { .. })
            && self.ends_block_quote(n)
        {
            return false;
        }
        let next = self.tree.next_sibling(n).map(|c| &self.tree.nodes[c].kind);
        // in a list (a block in an item, a div's too), a list item ends it
        let in_list = || {
            let mut p = node.parent;
            while p != 0 {
                if matches!(self.tree.nodes[p].kind, Kind::Item(_)) {
                    return true;
                }
                p = self.tree.nodes[p].parent;
            }
            false
        };
        match next {
            Some(Kind::CodeBlock(c)) if c.fenced => false,
            Some(Kind::HtmlBlock(_)) => true,
            Some(Kind::List(_)) if in_list() => true,
            // (in a definition too: one that another follows with no blank
            // line between is `Plain`, the last `Para`)
            _ => matches!(
                self.tree.nodes[node.parent].kind,
                Kind::Item(_) | Kind::Definition { .. }
            ),
        }
    }

    /// Is the node the last of a block quote's text (the last child, all
    /// the way up to the quote)?
    fn ends_block_quote(&self, mut n: usize) -> bool {
        loop {
            let parent = self.tree.nodes[n].parent;
            if self.tree.children(parent).last() != Some(&n) {
                return false;
            }
            match self.tree.nodes[parent].kind {
                Kind::BlockQuote | Kind::Alert(_) => return true,
                Kind::Document => return false,
                _ => n = parent,
            }
        }
    }

    /// Does the first block of node `n` (a list item, a definition) begin
    /// with an escaped `\\[`? It is text then, as in CommonMark: no task
    /// box (pandoc's markdown reads the box after the escape is gone).
    fn starts_escaped_bracket(&self, n: usize) -> bool {
        self.tree.children(n).first().is_some_and(|&c| {
            let node = &self.tree.nodes[c];
            matches!(node.kind, Kind::Paragraph) && node.content.trim_start().starts_with("\\[")
        })
    }

    fn list(&self, n: usize, data: &block::ListData) -> Block {
        let mut items: Vec<Vec<Block>> = Vec::new();
        for &item in self.tree.children(n) {
            let mut bs = self.blocks(item);
            if data.task {
                let checked = match &self.tree.nodes[item].kind {
                    Kind::Item(d) => d.checked,
                    _ => false,
                };
                let checkbox = Inline::Str(if checked { "\u{2612}" } else { "\u{2610}" }.into());
                match bs.first_mut() {
                    Some(Block::Plain(x)) | Some(Block::Para(x)) => {
                        x.insert(0, Inline::Space);
                        x.insert(0, checkbox);
                    }
                    _ => bs.insert(0, Block::Plain(vec![checkbox])),
                }
            }
            if data.tight && !self.ext.is_pfm() {
                to_plain(&mut bs);
            }
            if self.ext.is_pfm()
                && self.ext.has(Extension::TaskLists)
                && !self.starts_escaped_bracket(item)
            {
                task_box(&mut bs);
            }
            items.push(bs);
        }
        if self.ext.is_pfm() {
            tighten_items(&mut items, self.ext.has(Extension::ImplicitFigures));
        }
        // pandoc's markdown keeps a list's first number with startnum, and
        // its marker's style and delimiter with fancy_lists: without, the
        // list starts at 1, and its numbering is the writer's
        let pfm = self.ext.is_pfm();
        let numbered_by_writer = pfm && !self.ext.has(Extension::FancyLists);
        let from_one = pfm && !self.ext.has(Extension::Startnum);
        match data.ty {
            ListType::Bullet(_) => Block::BulletList(items),
            _ if data.task => Block::BulletList(items),
            ListType::Ordered {
                start,
                style,
                delim,
            } => Block::OrderedList(Box::new(OrderedList {
                list_attributes: ListAttributes {
                    start: if from_one { 1 } else { start as i64 },
                    style: match style {
                        _ if numbered_by_writer => ListNumberStyle::DefaultStyle,
                        NumStyle::Decimal => ListNumberStyle::Decimal,
                        NumStyle::LowerAlpha => ListNumberStyle::LowerAlpha,
                        NumStyle::UpperAlpha => ListNumberStyle::UpperAlpha,
                        NumStyle::LowerRoman => ListNumberStyle::LowerRoman,
                        NumStyle::UpperRoman => ListNumberStyle::UpperRoman,
                        NumStyle::Example => ListNumberStyle::Example,
                        NumStyle::Default => ListNumberStyle::DefaultStyle,
                    },
                    delimiter: match delim {
                        _ if numbered_by_writer => ListNumberDelim::DefaultDelim,
                        // (`#.`: pandoc's default delimiter)
                        NumDelim::Period if style == NumStyle::Default => {
                            ListNumberDelim::DefaultDelim
                        }
                        NumDelim::Period => ListNumberDelim::Period,
                        NumDelim::OneParen => ListNumberDelim::OneParen,
                        NumDelim::TwoParens => ListNumberDelim::TwoParens,
                    },
                },
                content: items,
            })),
        }
    }

    fn table(&self, t: &block::TableData, line: usize) -> Block {
        let ncols = t.aligns.len();
        let cell = |text: &str| {
            let ils = self.inlines(text, line);
            Cell {
                attr: Attr::default(),
                alignment: Alignment::AlignDefault,
                row_span: 1,
                col_span: 1,
                content: if ils.is_empty() {
                    vec![]
                } else {
                    vec![Block::Plain(ils)]
                },
            }
        };
        let row = |cells: &[String]| Row {
            attr: Attr::default(),
            cells: (0..ncols)
                .map(|i| cell(cells.get(i).map(String::as_str).unwrap_or("")))
                .collect(),
        };
        Block::Table(Box::new(Table {
            attr: Attr::default(),
            caption: Caption {
                short: None,
                content: vec![],
            },
            col_specs: t
                .aligns
                .iter()
                .zip(pipe_widths(t, self.ext.is_pfm(), self.columns))
                .map(|(a, width)| ColSpec {
                    alignment: match a {
                        Align::Default => Alignment::AlignDefault,
                        Align::Left => Alignment::AlignLeft,
                        Align::Right => Alignment::AlignRight,
                        Align::Center => Alignment::AlignCenter,
                    },
                    width,
                })
                .collect(),
            head: TableHead {
                attr: Attr::default(),
                // markdown's: a header of empty cells is none
                rows: if self.ext.is_pfm()
                    && t.header
                        .iter()
                        .all(|c| c.trim_matches([' ', '\t', '\n', '\r']).is_empty())
                {
                    vec![]
                } else {
                    vec![row(&t.header)]
                },
            },
            bodies: vec![TableBody {
                attr: Attr::default(),
                row_head_columns: 0,
                head: vec![],
                body: t.rows.iter().map(|r| row(r)).collect(),
            }],
            foot: TableFoot {
                attr: Attr::default(),
                rows: vec![],
            },
        }))
    }
}

/// pfm: a list's items made tight or loose as a whole.
///
/// The clean room's site `compact-lists`: cleanroom/contracts/compact-lists.md.
///
/// `figures` (implicit_figures): a paragraph that will be a figure is none
/// here, as in pandoc, which makes figures before it makes a list tight.
/// (The one argument added to the stub's signature, for that.)
fn tighten_items(items: &mut [Vec<Block>], figures: bool) {
    let paras = items
        .iter()
        .flatten()
        .filter(|b| matches!(b, Block::Para(xs) if !(figures && lone_image(xs))))
        .count();
    if paras == 0 {
        return;
    }
    // one paragraph, the list's very last block: it was a `Para` only for
    // what follows the list (a blank line), so the list is tight
    if paras == 1
        && let Some(last) = items.last_mut().and_then(|it| it.last_mut())
        && let Block::Para(x) = last
        && !(figures && lone_image(x))
    {
        *last = Block::Plain(std::mem::take(x));
        return;
    }
    // else a paragraph anywhere makes the whole list loose
    for b in items.iter_mut().flatten() {
        if let Block::Plain(x) = b {
            *b = Block::Para(std::mem::take(x));
        }
    }
}

/// pfm's task_lists: an item's blocks, with a box in place of the `[ ]`,
/// `[x]` or `[X]` it begins with.
///
/// The clean room's site `task-boxes`: cleanroom/contracts/task-boxes.md.
fn task_box(bs: &mut [Block]) {
    let Some(Block::Plain(xs) | Block::Para(xs)) = bs.first_mut() else {
        return;
    };
    let is_str = |x: Option<&Inline>, t: &str| matches!(x, Some(Inline::Str(s)) if s == t);
    // the inline parser read `[ ]` as three inlines, `[x]` as one `Str`
    let (len, mark) = if is_str(xs.first(), "[")
        && matches!(xs.get(1), Some(Inline::Space))
        && is_str(xs.get(2), "]")
    {
        (3, "\u{2610}")
    } else if is_str(xs.first(), "[x]") || is_str(xs.first(), "[X]") {
        (1, "\u{2612}")
    } else {
        return;
    };
    // a box only before a space or at the end (`[x]b`, `[ ]*e*`, `[x]` then
    // a line ending are text)
    if !matches!(xs.get(len), None | Some(Inline::Space)) {
        return;
    }
    xs.splice(..len, [Inline::Str(mark.into())]);
}

/// The text of a table caption: after `:` (not followed by punctuation),
/// or `Table:` or `table:`.
fn caption_text(s: &str) -> Option<&str> {
    let s = s.trim_start_matches(' ');
    if let Some(r) = s
        .strip_prefix("Table:")
        .or_else(|| s.strip_prefix("table:"))
    {
        return Some(r);
    }
    let r = s.strip_prefix(':')?;
    let punct = r.chars().next().is_some_and(|c| {
        c.is_ascii_punctuation() && !"$+<=>^`|~".contains(c)
            || !c.is_ascii() && crate::scan::char_class(Some(c)) == crate::scan::CharClass::Punct
    });
    (!punct).then_some(r)
}

/// A grid table's cells made tight where every cell is simple.
///
/// The clean room's site `compact-tables`: cleanroom/contracts/compact-tables.md.
fn tighten_cells(t: &mut Table) {
    fn rows(t: &mut Table) -> impl Iterator<Item = &mut panir::Row> {
        let bodies = t
            .bodies
            .iter_mut()
            .flat_map(|b| b.head.iter_mut().chain(b.body.iter_mut()));
        t.head
            .rows
            .iter_mut()
            .chain(bodies)
            .chain(t.foot.rows.iter_mut())
    }
    // every cell empty or one paragraph, or nothing changes
    let simple = rows(t)
        .flat_map(|r| r.cells.iter())
        .all(|c| matches!(&c.content[..], [] | [Block::Para(_) | Block::Plain(_)]));
    if !simple {
        return;
    }
    for c in rows(t).flat_map(|r| r.cells.iter_mut()) {
        to_plain(&mut c.content);
    }
}

/// A tight list's paragraphs are plain.
fn to_plain(bs: &mut [Block]) {
    for b in bs {
        if let Block::Para(x) = b {
            *b = Block::Plain(std::mem::take(x));
        }
    }
}

/// commonmark-pandoc's `addBlockAttrs`: attributes on a heading, code
/// block, table or div; anything else is wrapped in a div.
fn add_block_attrs(a: &Attributes, b: Block) -> Block {
    match b {
        Block::Header(mut h) => {
            h.attr = attrs::add_to_attr(a, h.attr);
            Block::Header(h)
        }
        Block::CodeBlock(mut c) => {
            c.attr = attrs::add_to_attr(a, c.attr);
            Block::CodeBlock(c)
        }
        Block::Table(mut t) => {
            t.attr = attrs::add_to_attr(a, t.attr);
            Block::Table(t)
        }
        Block::Div(mut d) => {
            d.attr = attrs::add_to_attr(a, d.attr);
            Block::Div(d)
        }
        b => {
            let mut with = vec![("wrapper".to_owned(), "1".to_owned())];
            with.extend(a.iter().cloned());
            Block::Div(Box::new(Div {
                attr: attrs::to_attr(&with),
                content: vec![b],
            }))
        }
    }
}

/// Notes in a note are dropped (an empty `Str`), as pandoc's commonmark
/// readers do (pfm keeps its inline notes: a reference there is text).
fn denote_blocks(bs: &mut [Block], pfm: bool) {
    struct V(bool);
    impl panir::VisitMut for V {
        fn visit_inline(&mut self, x: &mut Inline) {
            if matches!(x, Inline::Note(_)) && !self.0 {
                *x = Inline::Str(panir::Text::new());
            } else {
                panir::walk_inline(self, x);
            }
        }
    }
    for b in bs {
        panir::VisitMut::visit_block(&mut V(pfm), b);
    }
}

/// commonmark-pandoc's plain text of inlines (for identifiers): emoji as
/// `:alias:`, quotes as curly quotes, notes dropped.
fn plain_text(xs: &[Inline]) -> String {
    fn go(out: &mut String, xs: &[Inline]) {
        for x in xs {
            match x {
                Inline::Str(s) => out.push_str(s),
                Inline::Space | Inline::SoftBreak | Inline::LineBreak => out.push(' '),
                Inline::Code(c) => out.push_str(&c.text),
                Inline::Math(m) => out.push_str(&m.text),
                Inline::RawInline(r) => {
                    if r.format == "html" && r.text.starts_with("<br") {
                        out.push(' ');
                    }
                }
                Inline::Note(_) => {}
                Inline::Span(s)
                    if s.attr.classes == ["emoji"]
                        && s.attr.identifier.is_empty()
                        && s.attr.attributes.len() == 1
                        && s.attr.attributes[0].0 == "data-emoji" =>
                {
                    out.push(':');
                    out.push_str(&s.attr.attributes[0].1);
                    out.push(':');
                }
                Inline::Quoted(q) => {
                    let (l, r) = match q.quote_type {
                        panir::QuoteType::SingleQuote => ('\u{2018}', '\u{2019}'),
                        panir::QuoteType::DoubleQuote => ('\u{201c}', '\u{201d}'),
                    };
                    out.push(l);
                    go(out, &q.content);
                    out.push(r);
                }
                Inline::Emph(c)
                | Inline::Underline(c)
                | Inline::Strong(c)
                | Inline::Strikeout(c)
                | Inline::Superscript(c)
                | Inline::Subscript(c)
                | Inline::SmallCaps(c) => go(out, c),
                Inline::Cite(c) => go(out, &c.content),
                Inline::Link(l) => go(out, &l.content),
                Inline::Image(i) => go(out, &i.content),
                Inline::Span(s) => go(out, &s.content),
            }
        }
    }
    let mut out = String::new();
    go(&mut out, xs);
    out
}

/// Each emoji character becomes its first alias.
fn replace_emojis(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    while i < s.len() {
        let c = s[i..].chars().next().unwrap_or(' ');
        if !c.is_ascii()
            && let Some((len, alias)) = crate::emoji::longest_prefix(&s[i..])
        {
            out.push_str(alias);
            i += len;
            continue;
        }
        out.push(c);
        i += c.len_utf8();
    }
    out
}

/// commonmark-extensions' `makeIdentifier`.
fn make_identifier(s: &str, ascii: bool) -> String {
    let mut out = String::new();
    for c in s.to_lowercase().chars() {
        match c {
            '-' | '_' => out.push(c),
            c if scan::is_unicode_space(c) => out.push('-'),
            c if char_class(Some(c)) == CharClass::Word || is_connector_punct(c) => {
                if !ascii || c.is_ascii() {
                    out.push(c);
                } else if let Ok(i) =
                    crate::ascii_map::ASCII_MAP.binary_search_by(|(k, _)| k.cmp(&c))
                {
                    out.push(crate::ascii_map::ASCII_MAP[i].1);
                }
            }
            _ => {}
        }
    }
    out
}

/// pfm's automatic identifiers made unique, in document order: the
/// identifiers given explicitly are reserved as they come, and each
/// heading without one asks for its own from the text's identifier.
#[derive(Default)]
pub(crate) struct UniqueIds {
    /// every identifier given so far, explicit or automatic
    taken: HashSet<String>,
    /// for a base already taken, the first suffix not yet tried: suffixes
    /// below it are taken for good (none is ever freed), so the search for
    /// the next goes on from there, and alike headings stay linear
    next: HashMap<String, usize>,
}

impl UniqueIds {
    /// An identifier a heading gives explicitly (`{#id}`), in document order.
    ///
    /// The clean room's site `unique-identifiers`: cleanroom/contracts/unique-identifiers.md.
    pub(crate) fn reserve(&mut self, id: &str) {
        // (an explicit identifier is never changed, even if taken already)
        if !self.taken.contains(id) {
            self.taken.insert(id.to_string());
        }
    }

    /// The identifier of the next heading without an explicit one, whose text
    /// makes `base` (empty if it makes none); `ascii`: ascii_identifiers.
    ///
    /// The clean room's site `unique-identifiers`: cleanroom/contracts/unique-identifiers.md.
    pub(crate) fn unique(&mut self, base: &str, _ascii: bool) -> String {
        // (with ascii_identifiers both recipes give an ASCII `base` already,
        // and `section` is ASCII: nothing more to do for it here)
        let base = if base.is_empty() { "section" } else { base };
        if self.taken.insert(base.to_string()) {
            return base.to_string();
        }
        let k = self.next.entry(base.to_string()).or_insert(1);
        loop {
            let id = format!("{base}-{k}");
            *k += 1;
            if !self.taken.contains(&id) {
                self.taken.insert(id.clone());
                return id;
            }
        }
    }
}

impl UniqueIds {
    /// The identifier `unique` would give next for `base`, without taking
    /// it (the markdown writer leaves out an identifier the reader would
    /// make). Suffixes found taken are passed for good, as `unique` does.
    pub(crate) fn peek(&mut self, base: &str) -> String {
        let base = if base.is_empty() { "section" } else { base };
        if !self.taken.contains(base) {
            return base.to_string();
        }
        let k = self.next.entry(base.to_string()).or_insert(1);
        loop {
            let id = format!("{base}-{k}");
            if !self.taken.contains(&id) {
                return id;
            }
            *k += 1;
        }
    }
}

/// The identifier a heading of these inlines gets before it is made
/// unique, as the reader makes it (auto_identifiers in pfm,
/// gfm_auto_identifiers in the others), for the markdown writer; none
/// where the AST alone may not tell (a note, a link, a citation, raw or
/// a span but an emoji's: the reader makes the identifier from another
/// reading of the text), or where the format makes none.
pub(crate) fn auto_identifier_base(xs: &[Inline], ext: Extensions) -> Option<String> {
    fn plain(xs: &[Inline]) -> bool {
        xs.iter().all(|x| match x {
            Inline::Str(_)
            | Inline::Space
            | Inline::SoftBreak
            | Inline::LineBreak
            | Inline::Code(_)
            | Inline::Math(_) => true,
            Inline::Emph(c)
            | Inline::Underline(c)
            | Inline::Strong(c)
            | Inline::Strikeout(c)
            | Inline::Superscript(c)
            | Inline::Subscript(c)
            | Inline::SmallCaps(c) => plain(c),
            Inline::Quoted(q) => plain(&q.content),
            Inline::Span(s) => {
                s.attr.classes == ["emoji"]
                    && s.attr.identifier.is_empty()
                    && s.attr.attributes.len() == 1
                    && s.attr.attributes[0].0 == "data-emoji"
            }
            _ => false,
        })
    }
    if !plain(xs) {
        return None;
    }
    let ascii = ext.has(Extension::AsciiIdentifiers);
    let gfm = ext.has(Extension::GfmAutoIdentifiers);
    if ext.is_pfm() && ext.has(Extension::AutoIdentifiers) {
        let mut text = plain_text(xs);
        if gfm || ascii {
            text = replace_emojis(&text);
        }
        Some(if gfm {
            make_identifier(&text, ascii)
        } else {
            pandoc_identifier(&text, ascii)
        })
    } else if !ext.is_pfm() && gfm {
        Some(make_identifier(&replace_emojis(&plain_text(xs)), ascii))
    } else {
        None
    }
}

/// pfm: the class a fenced code block's language gives it, from the first
/// word of its info string (`lang`, not empty).
///
/// The clean room's site `language-class`: cleanroom/contracts/language-class.md.
fn language_class(lang: &str) -> String {
    // two spellings are renamed, as written (`C++` is not `c++`)
    match lang {
        "c++" => return "cpp".into(),
        "objective-c" => return "objectivec".into(),
        _ => {}
    }
    // each character lowered on its own, with no context: a final sigma is
    // `σ`, not `ς` (as `str::to_lowercase` would make it), as pandoc gives it
    lang.chars().flat_map(char::to_lowercase).collect()
}

/// pfm's automatic identifier of a heading whose text is `s` (before it is
/// made unique); `ascii`: ascii_identifiers.
///
/// The clean room's site `pandoc-identifiers`: cleanroom/contracts/pandoc-identifiers.md.
fn pandoc_identifier(s: &str, ascii: bool) -> String {
    // Haskell's isAlphaNum: general categories L and N, so a combining mark
    // goes (`q̃` is `q`)
    let alnum = scan::is_alnum;
    // words between whitespace (Haskell's isSpace), each lowered character
    // by character (no final sigma) and filtered; a word left empty is gone
    // with its space (`a—b – c` is `ab-c`)
    let mut id = String::with_capacity(s.len());
    for word in s.split(scan::is_unicode_space) {
        let mut chars = word
            .chars()
            .flat_map(char::to_lowercase)
            .filter(|&c| alnum(c) || matches!(c, '_' | '-' | '.'))
            .peekable();
        if chars.peek().is_some() {
            if !id.is_empty() {
                id.push('-');
            }
            id.extend(chars);
        }
    }
    if ascii {
        id = ascii_only(&id);
    }
    // last, everything before the first letter (Haskell's isAlpha: L; a
    // digit, `_`, `-` or `.` is no letter) goes
    let letter = |c: char| alnum(c) && !c.is_numeric();
    match id.find(letter) {
        Some(0) => id,
        Some(i) => id[i..].to_string(),
        None => String::new(),
    }
}

/// An identifier with ascii_identifiers: ASCII only.
///
/// The clean room's site `pandoc-identifiers`: cleanroom/contracts/pandoc-identifiers.md.
fn ascii_only(s: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    // a character's ASCII look-alike is what is ASCII in its canonical
    // decomposition (`ǖ` is `u`; `ø`, `ł`, `ß`, `æ` have none and go;
    // compatibility forms are not used: `ﬁ`, `²`, `①` go), but the dotless
    // `ı`, which pandoc makes `i`. (`ASCII_MAP`, gfm's, lacks the letters of
    // two marks, `ǖ`: not used here.)
    s.chars()
        .map(|c| if c == 'ı' { 'i' } else { c })
        .nfd()
        .filter(char::is_ascii)
        .collect()
}

fn is_connector_punct(c: char) -> bool {
    matches!(
        c,
        '_' | '\u{203f}' | '\u{2040}' | '\u{2054}' | '\u{fe33}' | '\u{fe34}' | '\u{fe4d}'
            ..='\u{fe4f}' | '\u{ff3f}'
    )
}

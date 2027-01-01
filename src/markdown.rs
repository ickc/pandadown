//! A markdown writer: pandoc's AST as CommonMark with the given extensions,
//! such that reading it back (with the same extensions) gives the same AST.
//!
//! Text is escaped where it would mean something but text (`needs_escape`),
//! and each block's text is read back: if it does not give the same
//! inlines, it is escaped generously (every ASCII punctuation character
//! that could mean something anywhere). Constructs that
//! the extensions cannot express are written as near as possible.

use panir::{
    Alignment, Attr, Block, Inline, ListNumberDelim, ListNumberStyle, MathType, Meta, MetaValue,
    Pandoc, QuoteType,
};

use crate::ext::{Extension, Extensions};
use crate::source_syntax;

/// How the writer lays text out in lines (pandoc's `--wrap`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Wrap {
    /// lines filled up to the columns (pandoc's default)
    #[default]
    Auto,
    /// a paragraph on one line
    None,
    /// the line endings of the text (its soft breaks) kept
    Preserve,
}

/// The writer's layout: pandoc's `--wrap` and `--columns`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WriteOptions {
    pub wrap: Wrap,
    pub columns: usize,
}

impl Default for WriteOptions {
    /// pandoc's: `--wrap=auto --columns=72`.
    fn default() -> Self {
        WriteOptions {
            wrap: Wrap::Auto,
            columns: 72,
        }
    }
}

/// Write a document as markdown (CommonMark with these extensions), its
/// soft breaks as line endings (`Wrap::Preserve`): reading it back gives
/// the same AST.
///
/// Tables: pfm writes a grid table where a pipe table won't do, whether
/// grid_tables is on or not (the command refuses `-t pfm-grid_tables`).
/// The CommonMark flavours write what a pipe table can't show as an HTML
/// table, with raw_html (as pandoc's writers do; it reads back as raw
/// HTML), and without it as a pipe table that loses what it can't show
/// (without pipe_tables, as that table's text).
pub fn to_markdown(doc: &Pandoc, ext: Extensions) -> String {
    let opts = WriteOptions {
        wrap: Wrap::Preserve,
        ..WriteOptions::default()
    };
    to_markdown_with(doc, ext, &opts)
}

/// Write a document as markdown, laid out as `opts` says. With
/// `Wrap::Auto` and `Wrap::None`, reading it back gives the same AST but
/// for spaces and soft breaks, which take each other's place.
pub fn to_markdown_with(doc: &Pandoc, ext: Extensions, opts: &WriteOptions) -> String {
    // without citations' syntax (they were rendered, or it is off), a
    // citation is the text it shows
    let uncited;
    let doc = if ext.has(Extension::Citations) {
        doc
    } else {
        let mut d = doc.clone();
        panir::VisitMut::visit_pandoc(&mut Uncite, &mut d);
        uncited = d;
        &uncited
    };
    // wrapped, soft breaks are spaces, where a line may end or not; and
    // adjacent `Str`s one, so that the text is the same however the AST
    // splits them (writing it again is a fixed point, as a formatter's)
    let wrapped;
    let doc = if opts.wrap == Wrap::Preserve {
        doc
    } else {
        wrapped = normalized(doc);
        &wrapped
    };
    // source_syntax: the labels, each of one thing, and the examples'
    let settled;
    let (doc, labels, item_labels) = if ext.has(Extension::SourceSyntax) {
        let mut d = doc.clone();
        let labels = source_syntax::settle(&mut d, Some(&Writable(ext)));
        let items = source_syntax::take_item_labels(&mut d.blocks);
        settled = d;
        (&settled, labels, items)
    } else {
        (doc, Default::default(), Default::default())
    };
    let mut w = Writer {
        ext,
        wrap: opts.wrap,
        columns: opts.columns,
        margin: 0,
        fill: false,
        fill_next: false,
        hang: 0,
        hang_now: 0,
        notes: Vec::new(),
        strategy: Strategy::Star,
        notes_written: 0,
        list_pad: 0,
        lone_loose: false,
        blank_unseen: false,
        blank_seen: false,
        after_rows: false,
        attrs_first: false,
        emph_seen: 0,
        mixed: false,
        in_cite: false,
        note_depth: 0,
        in_line_block: false,
        tex_start_code: false,
        tex_code: false,
        tex_as_is: false,
        at_block_start: false,
        item_depth: 0,
        generous: false,
        lean: false,
        place: Place::Paragraph,
        place_next: Place::Paragraph,
        inline_depth: 0,
        bracket_depth: 0,
        in_table: 0,
        in_pipe: false,
        indent_lines: false,
        force_generous: false,
        headings: heading_labels(doc),
        doc,
        doc_notes: std::cell::OnceCell::new(),
        tildes: 0,
        carets: 0,
        dollars: 0,
        note_cache: std::collections::HashMap::new(),
        omit_ids: Default::default(),
        in_meta: false,
        in_native_div: false,
        single_quotes: 0,
        link_depth: 0,
        list_after_text: false,
        raw_apart: false,
        tilde_defs: false,
        by_table: false,
        examples: if ext.has(Extension::ExampleLists) {
            example_plan(doc, &item_labels)
        } else {
            ExamplePlan::default()
        },
        top_starts: None,
        labels,
    };
    if ext.has(Extension::ImplicitHeaderReferences) {
        w.name_headings();
    }
    w.omit_ids = generated_identifiers(doc, ext, &w.labels);
    let mut out = String::new();
    if !doc.meta.is_empty() && ext.has(Extension::YamlMetadataBlock) {
        out.push_str("---\n");
        // (metadata is read apart: its headings keep their identifiers)
        w.in_meta = true;
        w.yaml_map(&doc.meta, 0, &mut out);
        w.in_meta = false;
        out.push_str("---\n\n");
    }
    w.top_starts = Some(Vec::new());
    let mut body = w.blocks(&doc.blocks, false);
    // An HTML block left open at the document's end (a comment with no
    // `-->`) would take the notes' definitions written after it: it is
    // written after them (a note's definition may stand anywhere).
    let mut last = None;
    if let (false, Some((b @ Block::RawBlock(r), rest))) = (
        w.notes.is_empty() && w.labels.links.is_empty(),
        doc.blocks.split_last(),
    ) {
        // (not one that a blank line ends; nor after a `Plain`, which is
        // one only with the HTML right after it)
        if r.format == "html"
            && html_block_state(&r.text) == HtmlEnd::Unclosed
            && !matches!(rest.last(), None | Some(Block::Plain(_)))
        {
            w.notes.clear();
            w.top_starts = Some(Vec::new());
            body = w.blocks(rest, false);
            last = Some(b);
        }
    }
    // the notes that hold examples: their definitions among the top-level
    // blocks, where they keep the examples' numbers (`example_plan`)
    let starts = w.top_starts.take().unwrap_or_default();
    let mut notes = Vec::new();
    let mut placed = Vec::new();
    let mut defined = std::collections::HashSet::new();
    for note in std::mem::take(&mut w.notes) {
        let (name, n) = (w.note_name(&note), note.text);
        // source_syntax: one definition for a label's references, after
        // the first one's block or at the end, as it was
        if let Some(label) = &note.label {
            let label = crate::scan::normalize_label(label);
            if !defined.insert(label.clone()) {
                continue;
            }
            if let Some(&g) = w.labels.places.get(&label)
                && g < starts.len()
                && !w.examples.gaps.contains_key(&note.key)
            {
                placed.push((g, placed.len() as i64, note_definition(&name, &n)));
                continue;
            }
        }
        match w.examples.gaps.get(&note.key) {
            Some(&(g, s)) if g < starts.len() => placed.push((g, s, note_definition(&name, &n))),
            Some(&(_, s)) => notes.push((s, name, n)),
            None => notes.push((i64::MIN, name, n)),
        }
    }
    // (in the order of the blocks they go before, and as `example_plan`
    // orders them; the others as written, a note's notes before them)
    notes.sort_by_key(|x| x.0);
    if !placed.is_empty() {
        placed.sort_by_key(|&(g, s, _)| (g, s));
        let mut with = String::with_capacity(body.len());
        let mut from = 0;
        for (g, _, def) in placed {
            let at = starts[g];
            with.push_str(&body[from..at]);
            from = at;
            if at > 0 {
                with.push_str("\n\n");
            }
            with.push_str(&def);
            // (a blank line after it: a line ending alone would go on
            // with the definition)
            if at < body.len() {
                let lines = body[at..].bytes().take_while(|&c| c == b'\n').count();
                (lines..2).for_each(|_| with.push('\n'));
            }
        }
        with.push_str(&body[from..]);
        body = with;
    }
    // pfm: a `%` first would begin a title block
    if out.is_empty() && body.starts_with('%') && ext.has(Extension::PandocTitleBlock) {
        out.push('\\');
    }
    // pfm with mmd_title_block: a first line such as a list item `- a: b`
    // would begin a MultiMarkdown title block (as in pandoc), and escaping
    // its colon is no way out everywhere (code, emoji, bare URIs); a blank
    // line first is
    if out.is_empty()
        && ext.is_pfm()
        && ext.has(Extension::MmdTitleBlock)
        && crate::title::mmd_title_block(&body).is_some()
    {
        out.push('\n');
    }
    out.push_str(&body);
    w.notes_written = notes.len();
    let notes_none = notes.is_empty();
    let mut open_at_end = (notes.is_empty() || last.is_some()) && ends_with_open_html(&doc.blocks);
    if !notes.is_empty() {
        if last.is_none() {
            open_at_end = notes.last().is_some_and(|(_, _, n)| n.ends_with('\n'));
        }
        for (_, i, n) in &notes {
            if !out.is_empty() {
                out.push_str("\n\n");
            }
            out.push_str(&note_definition(i, n));
        }
    }
    // source_syntax: the links' definitions, at the end (a heading's text
    // needs none)
    let mut first = true;
    for def in &w.labels.links {
        if !out.is_empty() {
            // (after an HTML block or a note that ends in one, whose own
            // line ending is written)
            out.push_str(if first { "\n\n" } else { "\n" });
        }
        first = false;
        out.push_str(&link_definition(def));
        open_at_end = false;
    }
    if let Some(b) = last {
        out.push_str("\n\n");
        out.push_str(&w.block(b, false));
    }
    // an HTML block left open at the end keeps the empty last line that a
    // final line ending makes: then that line ending is the block's own
    // (in the last note too, whose text then ends with it)
    // (written in a fence, it has no such line: the text ends as any)
    if !out.is_empty() && !(open_at_end && out.ends_with('\n')) {
        // metadata alone: its block's `---` line is the text's last
        if body.is_empty() && notes_none && first && last.is_none() && out.ends_with("---\n\n") {
            out.pop();
        } else {
            out.push('\n');
        }
    }
    out
}

/// A note's definition, `[^i]: ` and its text.
fn note_definition(i: &str, n: &str) -> String {
    // (an HTML block keeps the space after the colon: on the next line,
    // as a fence)
    let fenced = n.starts_with("```")
        || n.starts_with("~~~")
        || n.starts_with(":::")
        || crate::scan::html_block_start(n.trim_start_matches(' ').as_bytes(), false).is_some();
    if fenced {
        format!("[^{i}]:\n{}", indent(n, "    ", true))
    } else if n.is_empty() {
        // (an empty note: no space at the line's end)
        format!("[^{i}]:")
    } else {
        format!("[^{i}]: {}", indent(n, "    ", false))
    }
}

/// Is the last block, at the bottom of the last containers that go on over
/// blank lines, raw HTML ending in an empty line?
fn ends_with_open_html(bs: &[Block]) -> bool {
    match bs.last() {
        Some(Block::RawBlock(r)) => r.format == "html" && r.text.ends_with("\n\n"),
        Some(Block::BulletList(items)) => items.last().is_some_and(|i| ends_with_open_html(i)),
        Some(Block::OrderedList(l)) => l.content.last().is_some_and(|i| ends_with_open_html(i)),
        Some(Block::Div(d))
            if d.attr
                .attributes
                .iter()
                .any(|(k, v)| k == "wrapper" && v == "1") =>
        {
            ends_with_open_html(&d.content)
        }
        _ => false,
    }
}

/// How an HTML block's text ends.
#[derive(PartialEq, Eq)]
enum HtmlEnd {
    /// with its end condition (`-->`, `</script>`...): the next line is
    /// another block's
    Closed,
    /// one of those that end so, but it has not (its container ended):
    /// it would go on over blank lines
    Unclosed,
    /// at a blank line (the other kinds), or it is no HTML block's text
    Blank,
}

fn html_block_state(text: &str) -> HtmlEnd {
    // (the block's text keeps the spaces before it)
    let text = text.trim_start_matches(' ');
    match crate::scan::html_block_start(text.as_bytes(), false) {
        Some(kind @ 1..=5) => {
            let last = text
                .trim_end_matches('\n')
                .rsplit('\n')
                .next()
                .unwrap_or("");
            if crate::scan::html_block_end(kind, last.as_bytes()) {
                HtmlEnd::Closed
            } else {
                HtmlEnd::Unclosed
            }
        }
        _ => HtmlEnd::Blank,
    }
}

/// Is the last block, at the bottom of the last containers, raw HTML of
/// a kind that ends only with its own end, and has not?
fn ends_in_unclosed_html(b: &Block) -> bool {
    let last = |bs: &[Block]| bs.last().is_some_and(ends_in_unclosed_html);
    match b {
        Block::RawBlock(r) => r.format == "html" && html_block_state(&r.text) == HtmlEnd::Unclosed,
        Block::BulletList(items) => items.last().is_some_and(|i| last(i)),
        Block::OrderedList(l) => l.content.last().is_some_and(|i| last(i)),
        Block::BlockQuote(bs) => last(bs),
        _ => false,
    }
}

/// Where a space or a soft break may become a line ending (`Wrap::Auto`),
/// in a paragraph's text until it is filled (`fill_lines`). A line
/// ending of the text itself (NEL, which needs no escape) read back is no
/// NEL: the paragraph is then written again without it.
const BREAK: char = '\u{85}';

/// What follows a character in its text (`Writer::needs_escape`).
#[derive(Clone, Copy)]
struct Rest<'a> {
    chars: &'a [char],
    /// a `}` is among them
    brace: bool,
    /// they are all `#`, or none
    hashes: bool,
    /// what comes after the text; `None`: not known
    after: Option<char>,
}

struct Writer<'a> {
    ext: Extensions,
    wrap: Wrap,
    columns: usize,
    /// the columns the text is indented by (block quotes, items, notes)
    margin: usize,
    /// the text being written is a paragraph's to fill: its spaces as
    /// `BREAK`
    fill: bool,
    /// the next `block_inlines` is a paragraph's to fill
    fill_next: bool,
    /// the columns the first line of the next paragraph filled starts
    /// further right (a note's `[^12]: ` over its indentation), and of
    /// this one's
    hang: usize,
    hang_now: usize,
    /// footnote bodies, written
    notes: Notes,
    /// how to choose emphasis delimiters (see `block_inlines`)
    strategy: Strategy,
    /// footnotes written at the end
    notes_written: usize,
    /// the least room for a list item's marker (see `blocks`)
    list_pad: usize,
    /// the item is a loose list's only item, with one block: nothing in it
    /// would show it loose (see `item_with`)
    lone_loose: bool,
    /// the blocks being written are a list's items' and no item has a
    /// `Plain`: a blank line between two of them is not seen
    blank_unseen: bool,
    /// a blank line in the block being written would make the tight list it
    /// is in loose (a table's caption then goes right after it)
    blank_seen: bool,
    /// pfm, where a blank line would make the list loose: the attributes of
    /// the table being written go on a line before it, not after it
    attrs_first: bool,
    /// the block being written is right after a pipe table, where a `|` in
    /// its first line would make that a row: every `|` escaped
    after_rows: bool,
    /// emphases written so far in this attempt (`Strategy::Mask`)
    emph_seen: usize,
    /// a word beside emphasis within emphasis of the other delimiter gets
    /// an entity too (the last attempts: `push_emph`)
    mixed: bool,
    /// in a citation's brackets, where `;` separates citations
    in_cite: bool,
    /// how many notes the text is in
    note_depth: usize,
    /// in a line block's line, where a line ending in an inline note
    /// would end the line block
    in_line_block: bool,
    /// raw TeX first in a paragraph in a code span (see `line_seq`)
    tex_start_code: bool,
    /// every raw TeX in a code span (see `block_inlines_at`)
    tex_code: bool,
    /// every raw TeX as is, its later lines indented (see
    /// `block_inlines_at`)
    tex_as_is: bool,
    /// how many list items the text is in (pfm: there a list ends a
    /// `Plain` with no blank line)
    item_depth: usize,
    /// the inline being written is first in its block (see `line_seq`)
    at_block_start: bool,
    /// escape every ASCII punctuation character that could mean something
    /// (the fallback); else only where it would mean something here (see
    /// `text`), which `block_inlines` checks by reading the text back
    generous: bool,
    /// escape only what the block's text alone does not show, or what is
    /// sure to mean something: tried first, and read back
    lean: bool,
    /// what the text being written is read back as, and the next one's
    place: Place,
    place_next: Place,
    /// inlines being written, around the text (1: the text's own `Str`),
    /// and those of them in brackets (links, images, spans, citations)
    inline_depth: usize,
    bracket_depth: usize,
    /// in a table, where `|` may end a cell
    in_table: usize,
    /// pfm: in a pipe table's cell, where a `|` in code or math ends the
    /// cell too, unless escaped (as in commonmark_x)
    in_pipe: bool,
    /// the later lines of raw HTML and of titles are indented four
    /// spaces: where one would start a block (the reader drops a
    /// paragraph line's indentation). Tried when nothing else reads back.
    indent_lines: bool,
    /// escape generously from the first attempt (a heading whose text
    /// with its attributes did not read back)
    force_generous: bool,
    /// the document's headings' texts, as reference labels (a `[...]` of
    /// one is a link, with implicit_header_references)
    headings: std::collections::HashSet<String>,
    doc: &'a Pandoc,
    /// how many notes the document has (their labels are `1` up to it),
    /// counted when first asked for
    doc_notes: std::cell::OnceCell<usize>,
    /// how many `~` and `^` the block's text has (one alone pairs with
    /// nothing)
    tildes: usize,
    carets: usize,
    dollars: usize,
    /// notes written, by the note and the number of notes before it: the
    /// notes inside it and its body
    note_cache: std::collections::HashMap<(usize, usize), (Notes, String)>,
    /// headings' identifiers that the reader makes from their text, left
    /// out (see `generated_identifiers`)
    omit_ids: std::collections::HashSet<String>,
    /// writing the metadata
    in_meta: bool,
    /// in a div written as `<div>` and `</div>`, which a raw `</div>`
    /// would close
    in_native_div: bool,
    /// how many single quotations the text is in (an apostrophe written
    /// `'` could close one)
    single_quotes: usize,
    /// how many links the text is in
    link_depth: usize,
    /// pfm: the list being written follows a `Plain` with no blank line
    /// (see `blocks`)
    list_after_text: bool,
    /// the block before goes on with indented lines (a definition, a
    /// caption, or a line block right before): indented raw HTML after it
    /// would be its own
    raw_apart: bool,
    /// pfm: the definition list being written is right before a table,
    /// where a last definition `:` after a blank line would be the table's
    /// caption: marked `~`
    tilde_defs: bool,
    /// pfm: the paragraph being written is right before or after a table,
    /// where a `:` first in it would make it the table's caption
    by_table: bool,
    /// example lists' item markers, and where notes that hold examples
    /// go (see `example_plan`)
    examples: ExamplePlan,
    /// where each top-level block's text begins (before the line endings
    /// that part it from the one before), while the top level is written:
    /// for the notes' definitions that go among them
    top_starts: Option<Vec<usize>>,
    /// source_syntax: the document's labels
    labels: source_syntax::Labels,
}

/// Where a block's text stands, to read it back there: what starts a block
/// in a paragraph is text in a heading or a cell.
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Place {
    #[default]
    Paragraph,
    /// an ATX heading's line (a text of several lines is read as a
    /// paragraph's)
    Heading,
    /// a pipe table's cell
    Cell,
    /// a table's caption, after its `: `
    Caption,
}

/// Notes' texts as written, each with its blocks' address.
type Notes = Vec<WrittenNote>;

/// A note written by reference: its definition is still to be.
#[derive(Clone)]
struct WrittenNote {
    /// its blocks' address
    key: usize,
    text: String,
    /// source_syntax: the label it had
    label: Option<String>,
    /// how many notes with no label there are up to this one, itself
    /// counted: its number, but for the labels that are numbers
    nth: usize,
}

/// What smart makes of `'`, `--`, `---` and `...` (an apostrophe, an en
/// dash, an em dash, an ellipsis).
const SMART_CHARS: [char; 4] = ['\u{2019}', '\u{2013}', '\u{2014}', '\u{2026}'];

/// How many emphases a paragraph may have for `Strategy::Mask` to try
/// every choice of delimiters.
const MASK_EMPHASES: usize = 6;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Strategy {
    /// `*` everywhere, no exceptions (as the source most likely had it)
    PureStar,
    /// `_` everywhere, no exceptions
    PureUnderscore,
    /// `*` everywhere (but emphasis right inside the same kind)
    Star,
    /// `_` everywhere (but the same)
    Underscore,
    /// `*` outside, the other character inside or next to emphasis
    StarAlternating,
    /// `_` outside, the other inside or next
    UnderscoreAlternating,
    /// `_` outside, `*` everywhere inside
    UnderscoreThenStar,
    /// `*` outside, `_` everywhere inside
    StarThenUnderscore,
    /// each emphasis its own: bit `i` of the mask for the `i`th (in
    /// document order), `_` when set
    Mask(u8),
}

/// Prefix every line but (unless `first`) the first; blank lines stay empty.
fn indent(s: &str, prefix: &str, first: bool) -> String {
    let mut out = String::with_capacity(s.len() + prefix.len() * 4);
    for (i, line) in s.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if (i > 0 || first) && !line.is_empty() {
            out.push_str(prefix);
        }
        out.push_str(line);
    }
    out
}

/// Prefix every line, blank ones too (block quotes).
fn quote(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 8);
    for (i, line) in s.split('\n').enumerate() {
        if i > 0 {
            out.push('\n');
        }
        if line.is_empty() {
            out.push('>');
        } else {
            out.push_str("> ");
            out.push_str(line);
        }
    }
    out
}

/// How the writer reads its own text back: as it is (no tabs to expand),
/// with the reader's default columns.
fn reread_options(extensions: Extensions) -> crate::Options {
    crate::Options {
        tab_stop: 0,
        ..crate::Options::new(extensions)
    }
}

/// Do the blocks end in a definition whose last block is a `Para`?
fn ends_in_definition_para(bs: &[Block]) -> bool {
    match bs.last() {
        Some(Block::DefinitionList(items)) => items
            .last()
            .and_then(|(_, defs)| defs.last())
            .is_some_and(|d| matches!(d.last(), Some(Block::Para(_)))),
        _ => false,
    }
}

/// Is the block a bullet list as written: one, or (`wraps`: with the
/// attributes extension) one in the div of its attributes?
fn bullets(b: &Block, wraps: bool) -> bool {
    match b {
        Block::BulletList(_) => true,
        Block::Div(d) if wraps && is_wrapper(&d.attr) && d.content.len() == 1 => {
            bullets(&d.content[0], wraps)
        }
        _ => false,
    }
}

fn is_wrapper(a: &Attr) -> bool {
    a.attributes.iter().any(|(k, v)| k == "wrapper" && v == "1")
}

fn without_wrapper(a: &Attr) -> Attr {
    let mut a = a.clone();
    a.attributes.retain(|(k, v)| !(k == "wrapper" && v == "1"));
    a
}

fn attr_is_empty(a: &Attr) -> bool {
    a.identifier.is_empty() && a.classes.is_empty() && a.attributes.is_empty()
}

/// Is a code block's language read as a word before the attributes `rest`?
/// (One with braces is, where it reads as no attributes, nor with those
/// after it.)
fn code_word(lang: &str, rest: &Attr) -> bool {
    !lang.is_empty()
        && !lang.starts_with('=')
        && !lang.contains(|c: char| c.is_whitespace() || c == '`')
        && (!lang.contains(['{', '}'])
            || crate::attrs::parse_attributes(lang, 0).is_none()
                && crate::attrs::parse_raw_attribute(lang, 0).is_none()
                && crate::attrs::parse_attributes(&format!("{lang} {}", attr_text(rest)), 0)
                    .is_none())
}

/// `{#id .class key="value"}`
fn attr_text(a: &Attr) -> String {
    let mut parts = Vec::new();
    // (a line ending would be a space, a tab spaces, a backtick would end
    // a code fence's info)
    let esc = |v: &str| {
        let mut out = String::with_capacity(v.len());
        for (i, c) in v.char_indices() {
            match c {
                '&' if entity_after(&v[i + 1..]) => out.push_str("&amp;"),
                '"' => out.push_str("&quot;"),
                '`' => out.push_str("&#96;"),
                '\t' => out.push_str("&#9;"),
                '\n' => out.push_str("&#10;"),
                '\r' => out.push_str("&#13;"),
                c => out.push(c),
            }
        }
        out
    };
    // as `#id` and `.class` where pandoc's markdown reads them so too (a
    // class starts with a letter), else as `id="..."` and `class="..."`
    let plain_id = a
        .identifier
        .chars()
        .all(|c| c.is_alphanumeric() || "-_:.".contains(c));
    if !a.identifier.is_empty() {
        if plain_id {
            parts.push(format!("#{}", a.identifier));
        } else {
            parts.push(format!("id=\"{}\"", esc(&a.identifier)));
        }
    }
    let plain_class = |c: &str| {
        c.starts_with(char::is_alphabetic)
            && c.chars().all(|x| x.is_alphanumeric() || "-_:.".contains(x))
    };
    if a.classes.iter().all(|c| plain_class(c)) {
        for c in &a.classes {
            parts.push(format!(".{c}"));
        }
    } else {
        parts.push(format!("class=\"{}\"", esc(&a.classes.join(" "))));
    }
    for (k, v) in &a.attributes {
        parts.push(format!("{k}=\"{}\"", esc(v)));
    }
    format!("{{{}}}", parts.join(" "))
}

/// Does the text end in a backslash that escapes what comes next?
fn odd_backslashes(s: &str) -> bool {
    s.bytes().rev().take_while(|&b| b == b'\\').count() % 2 == 1
}

/// Does an entity's name (or number) and `;` begin the text, so that a `&`
/// before it would mean one?
fn entity_after(rest: &str) -> bool {
    let k = rest
        .bytes()
        .take_while(|b| b.is_ascii_alphanumeric() || *b == b'#')
        .count();
    k > 0 && rest.as_bytes().get(k) == Some(&b';')
}

/// Attributes as an HTML tag's (` id="a" class="b c" k="v"`).
fn html_attrs(a: &Attr) -> String {
    let esc = |v: &str| v.replace('&', "&amp;").replace('"', "&quot;");
    let mut out = String::new();
    if !a.identifier.is_empty() {
        out.push_str(&format!(" id=\"{}\"", esc(&a.identifier)));
    }
    if !a.classes.is_empty() {
        out.push_str(&format!(" class=\"{}\"", esc(&a.classes.join(" "))));
    }
    for (k, v) in &a.attributes {
        out.push_str(&format!(" {k}=\"{}\"", esc(v)));
    }
    out
}

/// The longest run of `c` in `s`.
fn longest_run(s: &str, c: char) -> usize {
    let mut best = 0;
    let mut cur = 0;
    for x in s.chars() {
        if x == c {
            cur += 1;
            best = best.max(cur);
        } else {
            cur = 0;
        }
    }
    best
}

impl Writer<'_> {
    // ---------------------------------------------------------- blocks

    /// May this construct have attributes: commonmark_x's `attributes`,
    /// or pandoc's markdown's extension for it?
    fn attrs_ok(&self, e: Extension) -> bool {
        self.ext.has(Extension::Attributes) || self.ext.has(e)
    }

    /// Attributes; in a table, with no `|`, which could end a cell.
    fn attrs(&self, a: &Attr) -> String {
        match self.in_table {
            0 => attr_text(a),
            _ => attr_text(a).replace('|', "&#124;"),
        }
    }

    /// Is the raw block written as it is (not in a raw attribute's fence)?
    /// Where it reads back alone: `blocks` parts it from what is around it.
    /// (With native_divs a `<div>` alone is no raw HTML, nor a `</div>` but
    /// one that closes nothing.)
    fn raw_bare(&self, r: &panir::RawBlock) -> bool {
        let reads_back = || {
            let text = r.text.strip_suffix('\n').unwrap_or(&r.text);
            let doc = crate::parse_with(&format!("{text}\n"), &reread_options(self.ext));
            matches!(doc.blocks.as_slice(), [Block::RawBlock(x)] if **x == *r)
        };
        match r.format.as_str() {
            "tex" | "latex" => self.ext.has(Extension::RawTex) && reads_back(),
            "html" => {
                let attribute = self.ext.has(Extension::RawAttribute);
                let closes = || {
                    let t = r.text.trim();
                    t.get(..5).is_some_and(|t| t.eq_ignore_ascii_case("</div"))
                };
                self.ext.has(Extension::RawHtml)
                    && !(self.raw_apart && r.text.starts_with(' ') && attribute)
                    && !(self.in_native_div && closes())
                    && (!attribute || reads_back())
            }
            _ => false,
        }
    }

    /// Does raw TeX, in a paragraph, read back as itself (and a space
    /// after it as a space: a command's name takes the spaces after it)?
    /// A letter after it (`letter`) is tried as it is: a command's name
    /// would take it.
    fn raw_tex_inline_reads_back(&self, text: &str, space: bool, letter: Option<char>) -> bool {
        let follow = match letter {
            Some(c) if !space => c,
            _ => '!',
        };
        let doc = crate::parse_with(
            &format!("x{text}{}{follow}", if space { " " } else { "" }),
            &reread_options(self.ext.without(Extension::YamlMetadataBlock)),
        );
        matches!(doc.blocks.as_slice(), [Block::Para(xs)]
        if match xs.as_slice() {
            [Inline::Str(_), Inline::RawInline(r), Inline::Str(_)] => !space && r.text == text,
            [Inline::Str(_), Inline::RawInline(r), Inline::Space, Inline::Str(_)] => {
                space && r.text == text
            }
            _ => false,
        })
    }

    /// Math between dollars; else, where that is no math (`$x $`), between
    /// backslashes if an extension reads them.
    fn math(&self, m: &panir::Math) -> String {
        let display = m.math_type == MathType::DisplayMath;
        let d = if display { "$$" } else { "$" };
        let dollars = format!("{d}{}{d}", m.text);
        let backslashes = if self.ext.has(Extension::TexMathSingleBackslash) {
            Some(if display {
                ("\\[", "\\]")
            } else {
                ("\\(", "\\)")
            })
        } else if self.ext.has(Extension::TexMathDoubleBackslash) {
            Some(if display {
                ("\\\\[", "\\\\]")
            } else {
                ("\\\\(", "\\\\)")
            })
        } else {
            None
        };
        // a line of the text could start a block (`***`, after a `%`
        // comment): the reader drops a paragraph line's indentation, and
        // four spaces start none
        if m.text.contains('\n') && !self.math_reads_back(&dollars, m) {
            let indented = format!("{d}{}{d}", m.text.replace('\n', "\n    "));
            if self.math_reads_back(&indented, m) {
                return indented;
            }
        }
        match backslashes {
            // empty math: `\(\)` is none, but its text is trimmed, so `\( \)`
            Some((o, c)) if !self.math_reads_back(&dollars, m) => {
                let text = if m.text.is_empty() { " " } else { &m.text };
                format!("{o}{text}{c}")
            }
            _ => dollars,
        }
    }

    fn math_reads_back(&self, text: &str, m: &panir::Math) -> bool {
        let doc = crate::parse_with(
            &format!("x{text}!"),
            &reread_options(self.ext.without(Extension::YamlMetadataBlock)),
        );
        matches!(doc.blocks.as_slice(), [Block::Para(xs)]
            if matches!(xs.as_slice(), [Inline::Str(_), Inline::Math(x), Inline::Str(_)]
                if **x == *m))
    }

    /// Blocks, separated by blank lines (or, `tight`, by line endings).
    fn blocks(&mut self, bs: &[Block], tight: bool) -> String {
        // tables written as HTML are raw HTML blocks here (what comes
        // before and after them is laid out as for one)
        let html: Vec<Option<Block>> =
            if !self.ext.is_pfm() && bs.iter().any(|b| matches!(b, Block::Table(_))) {
                bs.iter()
                    .map(|b| self.table_html(b).map(|r| Block::RawBlock(Box::new(r))))
                    .collect()
            } else {
                Vec::new()
            };
        let at = |i: usize| -> Option<&Block> {
            match html.get(i) {
                Some(Some(r)) => Some(r),
                _ => bs.get(i),
            }
        };
        let mut out = String::new();
        let mut prev: Option<&Block> = None;
        let mut bullet_alt = false;
        // the block before was a div written as HTML tags (its `</div>`
        // goes on to a blank line)
        let mut div_html_before = false;
        // (the top level: where each block's text begins, before the line
        // endings that part it from the one before)
        let mut starts = self.top_starts.take();
        for i in 0..bs.len() {
            let Some(b) = at(i) else { break };
            if let Some(s) = &mut starts {
                s.push(out.len());
            }
            // two bullet lists in a row: different bullets keep them apart
            // (a list with attributes, in the div that holds them, is
            // written as a list after a line of attributes)
            let wraps = self.ext.has(Extension::Attributes);
            if bullets(b, wraps) && prev.is_some_and(|p| bullets(p, wraps)) {
                bullet_alt = !bullet_alt;
            } else if bullets(b, wraps) {
                bullet_alt = false;
            }
            // raw HTML indented after a list: the list's items indented more
            let saved = self.list_pad;
            if matches!(b, Block::BulletList(_) | Block::OrderedList(_))
                && let Some(Block::RawBlock(r)) = at(i + 1)
            {
                let lead = r.text.len() - r.text.trim_start_matches(' ').len();
                if lead > 0 && self.raw_bare(r) {
                    self.list_pad = lead + 1;
                }
            }
            // pfm: raw HTML that ended the paragraph before (a `Plain`)
            // goes right after it, as is
            let html_after_plain = match (prev, b) {
                (Some(Block::Plain(_)), Block::RawBlock(r)) => {
                    self.ext.is_pfm()
                        && r.format == "html"
                        && matches!(
                            crate::scan::html_block_start(r.text.as_bytes(), true),
                            Some(1 | 6)
                        )
                }
                _ => false,
            };
            // pfm: so does a div (its tags, the first alone on its line);
            // but in a tight item, where the blank lines in the tags would
            // make the list loose, a div with attributes is fenced, right
            // after the text (or a block quote, a list or a definition
            // list, whose paragraph the fence interrupts)
            let fenced_after_plain = self.ext.is_pfm()
                && self.ext.has(Extension::FencedDivs)
                && tight
                && self.item_depth > 0
                && matches!((prev, b), (Some(Block::Plain(_) | Block::BlockQuote(_)
                    | Block::BulletList(_) | Block::OrderedList(_)
                    | Block::DefinitionList(_)), Block::Div(d))
                    if !attr_is_empty(&d.attr) && alert_type(d).is_none());
            let div_after_plain = self.ext.is_pfm()
                && self.ext.has(Extension::NativeDivs)
                && !fenced_after_plain
                && matches!((prev, b), (Some(Block::Plain(_)), Block::Div(_)))
                // (an alert is a quote, which interrupts the text)
                && !(tight && self.quote_like(b));
            // pfm: an empty div with no attributes, last in a tight item,
            // as its opening tag alone, which the item's end closes (its
            // closing tag would need a blank line before it, which would
            // make the item loose)
            let open_div = self.ext.is_pfm()
                && self.ext.has(Extension::NativeDivs)
                && tight
                && self.item_depth > 0
                && i + 1 == bs.len()
                && matches!(b, Block::Div(d) if d.content.is_empty() && attr_is_empty(&d.attr));
            // (pfm: in a list, a `Plain` then a list, with no blank line)
            let list_after_text = self.ext.is_pfm()
                && self.item_depth > 0
                && matches!(prev, Some(Block::Plain(_)))
                && matches!(b, Block::BulletList(_) | Block::OrderedList(_));
            let saved_after_text = std::mem::replace(&mut self.list_after_text, list_after_text);
            self.tilde_defs = self.ext.is_pfm()
                && self.ext.has(Extension::TableCaptions)
                && matches!(b, Block::DefinitionList(_))
                && matches!(at(i + 1), Some(Block::Table(_)));
            self.by_table = self.ext.is_pfm()
                && self.ext.has(Extension::TableCaptions)
                && matches!(b, Block::Para(_) | Block::Plain(_))
                && (matches!(prev, Some(Block::Table(_)))
                    || matches!(at(i + 1), Some(Block::Table(_))));
            self.raw_apart = match prev {
                Some(Block::DefinitionList(_)) => true,
                Some(Block::Table(t)) => !t.caption.content.is_empty() || !attr_is_empty(&t.attr),
                Some(Block::LineBlock(_)) => tight,
                _ => false,
            };
            // Would a blank line in `b` (or before it: below) make the list
            // loose? Not where no item has a `Plain` to show it.
            let seen = tight && !self.blank_unseen;
            let saved_seen = std::mem::replace(&mut self.blank_seen, seen);
            // (the line interrupts the block before, which the table would
            // go on; after the table, it would be a caption's, which the
            // next block could go on)
            self.attrs_first = seen
                && self.ext.is_pfm()
                && self.ext.has(Extension::Attributes)
                && matches!(b, Block::Table(t) if t.caption.content.is_empty()
                        && matches!(bs.get(i + 1), Some(Block::LineBlock(_) | Block::Table(_)
                            | Block::DefinitionList(_) | Block::RawBlock(_) | Block::Div(_) | Block::Header(_)))
                    || prev.is_some_and(|p| self.runs_into_table(p)));
            let notes = self.notes.len();
            let mut text = match b {
                _ if open_div => "<div>".to_owned(),
                Block::RawBlock(r) if html_after_plain => r.text.trim_end_matches('\n').to_owned(),
                Block::Div(d) if div_after_plain => self.native_div(d),
                _ => self.block(b, bullet_alt),
            };
            // right after a pipe table, a line with a `|` would be a row
            // (its `|` escaped once, for all in it)
            let row = |text: &str| {
                tight
                    && matches!(prev, Some(Block::Table(t)) if t.caption.content.is_empty())
                    && !matches!(b, Block::Table(_) | Block::LineBlock(_))
                    && out.ends_with('|')
                    && begins_as_row(text)
            };
            if !self.after_rows && row(&text) {
                self.notes.truncate(notes);
                self.after_rows = true;
                text = self.block(b, bullet_alt);
                self.after_rows = false;
            }
            // (a quote's table: the quote begins with an empty line)
            if seen && matches!(b, Block::BlockQuote(_)) && row(&text) {
                text.insert_str(0, ">\n");
            }
            // (after a definition list, a blank line is not seen before what
            // begins as a paragraph)
            let seen = seen
                && !(matches!(prev, Some(Block::DefinitionList(_)))
                    && match b {
                        Block::Plain(_) => true,
                        Block::Table(_) => text.starts_with('|'),
                        Block::Header(h) => has_breaks(&h.content),
                        _ => false,
                    });
            self.blank_seen = saved_seen;
            self.by_table = false;
            self.raw_apart = false;
            self.list_after_text = saved_after_text;
            self.list_pad = saved;
            let this_div_html = div_after_plain
                || self.ext.is_pfm()
                    && matches!(b, Block::Div(d) if attr_is_empty(&d.attr))
                    && text.ends_with("</div>");
            if text.is_empty() && !matches!(b, Block::Para(_) | Block::Plain(_)) {
                prev = Some(b);
                continue;
            }
            if prev.is_some() {
                // in a tight item, text after a block that ends in a
                // paragraph would run into that paragraph
                // (so would raw HTML of a tag that interrupts no paragraph)
                // (a div's fence, too: it does not interrupt a paragraph)
                // (and raw TeX after a quote or a list: a lazy line of
                // its paragraph)
                let text_next = matches!(b, Block::Para(_) | Block::Plain(_) | Block::Div(_))
                    || matches!(b, Block::RawBlock(r) if r.format == "tex" || r.format == "latex")
                        && !matches!(prev, Some(Block::Plain(_) | Block::Para(_)))
                    || (matches!(b, Block::Header(_)) && text.contains('\n'))
                    || matches!(b, Block::RawBlock(r) if r.format == "html"
                        && crate::scan::html_block_start(
                            r.text.trim_start_matches(' ').as_bytes(), true).is_none());
                let open_before = prev.is_some_and(ends_in_paragraph);
                // two block quotes in a row would be one, and two line
                // blocks
                let quotes = matches!(
                    (prev.map(|p| self.unwrapped(p)), b),
                    (Some(Block::BlockQuote(_)), Block::BlockQuote(_))
                        | (Some(Block::LineBlock(_)), Block::LineBlock(_))
                );
                // an HTML block goes on to a blank line (one that ended
                // with its own end, a comment's `-->`, does not)
                let html_before = matches!(prev, Some(Block::RawBlock(r))
                    if r.format == "html" && html_block_state(&r.text) != HtmlEnd::Closed);
                // a list or quote that ends in an HTML block left open (a
                // comment with no `-->`): a blank line after it would be
                // the block's
                let open_html_before = prev
                    .is_some_and(|p| !matches!(p, Block::RawBlock(_)) && ends_in_unclosed_html(p));
                // (pfm: a heading or a block quote needs a blank line before)
                let blank_before = self.ext.is_pfm()
                    && ((matches!(b, Block::Header(_))
                        && self.ext.has(Extension::BlankBeforeHeader))
                        || (matches!(b, Block::BlockQuote(_))
                            && self.ext.has(Extension::BlankBeforeBlockquote)));
                // (pfm: in a list, a `Plain` then a list, with no blank
                // line)
                let plain_list = self.ext.is_pfm()
                    && self.item_depth > 0
                    && matches!(prev, Some(Block::Plain(_)))
                    && matches!(b, Block::BulletList(_) | Block::OrderedList(_));
                // in a tight item, what would go on the block before needs
                // a line between them
                let lazy =
                    tight && prev.is_some_and(|p| self.goes_on(p, b, &out, &text, text_next, seen));
                let apart = (!tight
                    || quotes
                    || html_before
                    || div_html_before
                    || blank_before
                    || (text_next && open_before))
                    && !html_after_plain
                    && !div_after_plain
                    && !fenced_after_plain
                    && !plain_list
                    && !open_html_before
                    || lazy;
                // that line is blank; but where it would make the list loose,
                // a block quote that ends in a paragraph ends it itself, with
                // a `>` line, and there is no line before what interrupts a
                // paragraph, or where the block before does not end in one
                let quote_line = prev
                    .filter(|p| seen && apart && open_para(p))
                    .and_then(|p| self.quote_line(p, b, &out));
                // (a fence, where the format has none, is text)
                let fence = matches!(b, Block::Div(_))
                    && (self.ext.has(Extension::FencedDivs)
                        || self.ext.is_pfm()
                        || self.quote_like(b));
                let joins = lazy
                    || quotes
                    || html_before
                    || div_html_before
                    || !fence && prev.is_some_and(|p| open_end(p, &out));
                let needs_blank = apart && quote_line.is_none() && (!seen || joins);
                if let Some(line) = quote_line {
                    out.push('\n');
                    out.push_str(&line);
                }
                // (`---` with a line of text right after it could open a
                // metadata block)
                if !needs_blank
                    && matches!(prev, Some(Block::HorizontalRule))
                    && out.ends_with("---")
                {
                    out.truncate(out.len() - 3);
                    out.push_str("___");
                }
                out.push_str(if needs_blank { "\n\n" } else { "\n" });
                // (`---` right after a line of text would underline it)
                if !needs_blank && matches!(b, Block::HorizontalRule) {
                    out.push_str("___");
                    prev = Some(b);
                    div_html_before = this_div_html;
                    continue;
                }
                // two ordered lists in a row would be one: a reference
                // definition (which leaves nothing) between them
                let merge = match (b, prev) {
                    (Block::OrderedList(l2), Some(Block::OrderedList(l1))) => lists_would_merge(
                        &l1.list_attributes,
                        &l2.list_attributes,
                        self.hash_list(&l2.list_attributes),
                    ),
                    (Block::DefinitionList(_), Some(Block::DefinitionList(_))) => true,
                    _ => false,
                };
                if merge {
                    if !needs_blank {
                        out.push('\n');
                    }
                    out.push_str("[_]: #\n\n");
                }
            }
            out.push_str(&text);
            prev = Some(b);
            div_html_before = this_div_html;
        }
        self.top_starts = starts;
        out
    }

    /// Is it written as a block quote?
    fn quote_like(&self, b: &Block) -> bool {
        match b {
            Block::BlockQuote(_) => true,
            Block::Div(d) => alert_type(d).is_some() && self.ext.has(Extension::Alerts),
            _ => false,
        }
    }

    /// In a tight item, would `b`, written `text` right after `prev` (which
    /// ends `out`), go on it: as a lazy line of the paragraph it ends in, or
    /// as more of it? (Text after a definition list: `blocks`.) `text_next`:
    /// it begins with a line of text, or is a div.
    /// `seen`: a blank line would make the list loose.
    fn goes_on(
        &self,
        prev: &Block,
        b: &Block,
        out: &str,
        text: &str,
        text_next: bool,
        seen: bool,
    ) -> bool {
        // a block that interrupts no paragraph
        let weak = match b {
            Block::LineBlock(_) => self.ext.has(Extension::LineBlocks),
            // (a line of attributes interrupts one)
            Block::Table(_) => self.ext.has(Extension::PipeTables) && !text.starts_with('{'),
            Block::DefinitionList(_) => self.ext.has(Extension::DefinitionLists),
            _ => false,
        };
        let tex =
            |b: &Block| matches!(b, Block::RawBlock(r) if r.format == "tex" || r.format == "latex");
        let own = weak || tex(b);
        // (raw HTML may be written in a fence)
        let words = text_next && !matches!(b, Block::Div(_)) && !text.starts_with("```");
        // (after a table with a caption or attributes there is a line where
        // it does no harm, whatever the table ends in)
        let captioned = matches!(last_leaf(prev), Block::Table(t)
            if !t.caption.content.is_empty() || !attr_is_empty(&t.attr))
            && (!seen || self.quote_like(self.unwrapped(prev)));
        // a line of attributes interrupts a paragraph, but is a caption's
        let of_caption = text.starts_with('{')
            && matches!(last_leaf(prev), Block::Table(t)
                if matches!(t.caption.content.last(), None | Some(Block::Plain(_) | Block::Para(_))));
        let lazy = open_end(prev, out) && (own || words || of_caption)
            || captioned
                && (own
                    || matches!(b, Block::Plain(_) | Block::Para(_)) && self.quote_like(prev)
                    // (an alert)
                    || words
                        && !matches!(b, Block::Header(_))
                        && self.quote_like(prev)
                        && matches!(prev, Block::Div(_)));
        // rows go on after rows (a grid table's after its `+` line)
        let last = out.rsplit('\n').next().unwrap_or_default();
        let rows = || {
            last.starts_with('|') && begins_as_row(text)
                || last.starts_with('+') && text.starts_with(['|', '+'])
        };
        match self.unwrapped(prev) {
            // (raw TeX after a quote or a list: `blocks`; an alert here)
            Block::Div(_) if self.quote_like(prev) => self.quote_like(b) || lazy,
            Block::BlockQuote(_) if self.quote_like(b) && !matches!(b, Block::BlockQuote(_)) => {
                true
            }
            Block::BlockQuote(_) | Block::BulletList(_) | Block::OrderedList(_) => lazy,
            Block::DefinitionList(_) => weak && !matches!(b, Block::DefinitionList(_)) && lazy,
            Block::LineBlock(_) => matches!(b, Block::Table(_)) && weak && rows(),
            Block::Table(t) => {
                if t.caption.content.is_empty() && last.starts_with(['|', '+']) {
                    rows()
                } else {
                    // a caption is a paragraph (but what goes on after its
                    // attributes, if text, is read as a paragraph of its own)
                    let text = matches!(b, Block::Plain(_) | Block::Para(_));
                    lazy && !(text && out.ends_with('}'))
                }
            }
            Block::Plain(_) => weak,
            // two raw TeX blocks would be one
            prev => tex(prev) && tex(b),
        }
    }

    /// The line, `>`, that ends the paragraph that `prev` (which ends `out`)
    /// ends in, inside its block quote, where `b` comes after it: the quote
    /// is `prev`, or ends a list in it (`- > a`, then `  >`).
    fn quote_line(&self, prev: &Block, b: &Block, out: &str) -> Option<String> {
        if self.quote_like(self.unwrapped(prev)) && self.quote_like(b) {
            return None;
        }
        let quotes = self.closing_quote(prev)?;
        // the prefix of the last line, a later line's
        let last = out.rsplit('\n').next().unwrap_or_default();
        let (at, _) = last.match_indices('>').nth(quotes - 1)?;
        // (an example's later lines are four columns in, whatever its label)
        let prefix = last[..=at].replace("(@) ", "    ");
        let line = |c| if c == '>' { '>' } else { ' ' };
        (!prefix.contains('@')).then(|| prefix.chars().map(line).collect())
    }

    /// Which of the block quotes that the block ends in, from the outside
    /// (1), ends in a paragraph that a `>` line would end? Not one that ends
    /// in a list: a blank line in it would make that loose.
    fn closing_quote(&self, b: &Block) -> Option<usize> {
        let b = self.unwrapped(b);
        let inner = || last_child(b).and_then(|b| self.closing_quote(b));
        match b {
            Block::BulletList(_) | Block::OrderedList(_) | Block::DefinitionList(_) => inner(),
            _ if !self.quote_like(b) => None,
            _ if ends_quoted_para(b) => Some(1),
            _ => inner().map(|n| n + 1),
        }
    }

    /// Would a table right after the block go on it, with no `>` line to
    /// part them?
    fn runs_into_table(&self, prev: &Block) -> bool {
        match self.unwrapped(prev) {
            Block::Table(_) | Block::LineBlock(_) => true,
            // (a blank line parts these: `blocks`)
            Block::DefinitionList(_) => false,
            p => open_para(p) && self.closing_quote(p).is_none(),
        }
    }

    /// The block that a line of attributes is on (its wrapper div's), or the
    /// block itself: how its text ends.
    fn unwrapped<'b>(&self, b: &'b Block) -> &'b Block {
        match b {
            Block::Div(d) if is_wrapper(&d.attr) && self.ext.has(Extension::Attributes) => {
                match d.content.as_slice() {
                    [inner] => inner,
                    _ => b,
                }
            }
            _ => b,
        }
    }

    /// A line block's lines, as `| ` lines.
    fn line_block(&mut self, lines: &[Vec<Inline>]) -> String {
        lines
            .iter()
            .map(|l| {
                // the no-break spaces that begin a line are its
                // indentation, as typed (the reader makes spaces so)
                let lead = match l.first() {
                    Some(Inline::Str(s)) => s.chars().take_while(|&c| c == '\u{a0}').count(),
                    _ => 0,
                };
                let t = match l.first() {
                    // (only where text follows in the same `Str`: a space after
                    // them is the line's own)
                    Some(Inline::Str(s)) if lead > 0 && s.len() > 2 * lead => {
                        let mut line = l.clone();
                        line[0] = Inline::Str(s[2 * lead..].into());
                        format!("{}{}", " ".repeat(lead), self.block_inlines(&line))
                    }
                    // (a space at an end, which the reader would drop
                    // or make indentation: `{.a} b` reads so)
                    _ => self.block_inlines(l),
                };
                if t.is_empty() {
                    "|".to_owned()
                } else {
                    format!("| {t}")
                }
            })
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn block(&mut self, b: &Block, bullet_alt: bool) -> String {
        match b {
            // a paragraph empty or starting with a line ending: what is
            // left of one after a reference definition and attributes
            // (which a paragraph cannot keep)
            Block::Para(xs)
                if matches!(xs.first(), None | Some(Inline::SoftBreak))
                    && self.ext.has(Extension::Attributes) =>
            {
                let rest = xs.get(1..).unwrap_or_default();
                let mut out = String::from("[_]: #\n{.empty}");
                if !xs.is_empty() {
                    out.push('\n');
                    out.push_str(&self.block_inlines(rest));
                }
                out
            }
            Block::Plain(xs) | Block::Para(xs) => {
                self.fill_next = self.wrap == Wrap::Auto && self.in_table == 0;
                let text = self.block_inlines(xs);
                // (not in a pipe table's cell, which reads none)
                match self.in_table == 0 {
                    true => self.final_break(xs, text),
                    false => text,
                }
            }
            Block::LineBlock(lines) if self.ext.has(Extension::LineBlocks) => {
                let saved = std::mem::replace(&mut self.in_line_block, true);
                let text = self.line_block(lines);
                self.in_line_block = saved;
                text
            }
            Block::LineBlock(lines) => {
                let lines: Vec<_> = lines.iter().map(|l| self.block_inlines(l)).collect();
                lines.join("\\\n")
            }
            Block::CodeBlock(c) => self.code_block(&c.attr, &c.text),
            Block::RawBlock(r) => {
                let text = r.text.strip_suffix('\n').unwrap_or(&r.text);
                if self.raw_bare(r) {
                    text.to_owned()
                } else {
                    let fence = "`".repeat(3.max(longest_run(&r.text, '`') + 1));
                    let mut body = r.text.to_string();
                    // (pfm keeps the last line ending, as commonmark_x: a
                    // text without one is written with one)
                    if !body.is_empty() && !body.ends_with('\n') {
                        body.push('\n');
                    }
                    format!("{fence}{{={}}}\n{body}{fence}", r.format)
                }
            }
            Block::BlockQuote(bs) => {
                self.margin += 2;
                let inner = self.blocks(bs, false);
                self.margin -= 2;
                if inner.is_empty() {
                    ">".into()
                } else if self.ext.has(Extension::Alerts) && alert_like(&inner) {
                    // (a quote whose text begins `[!NOTE]` is no alert:
                    // its first line was empty, or a reference definition)
                    quote(&format!("\\{inner}"))
                } else {
                    quote(&inner)
                }
            }
            Block::OrderedList(l) => {
                let a = &l.list_attributes;
                let tight = self.list_tight(&l.content);
                let unseen = std::mem::replace(&mut self.blank_unseen, no_plain(&l.content));
                self.lone_loose = !tight && matches!(l.content.as_slice(), [i] if i.len() == 1);
                let pad = self.list_pad;
                let mut out = String::new();
                for (i, item) in l.content.iter().enumerate() {
                    self.list_pad = pad;
                    let n = a.start + i as i64;
                    let marker = if a.style == ListNumberStyle::Example
                        && self.ext.has(Extension::ExampleLists)
                    {
                        let planned = self
                            .examples
                            .markers
                            .get(&(&**l as *const panir::OrderedList as usize))
                            .and_then(|m| m.get(i))
                            .cloned();
                        if let Some(label) = planned.as_deref().and_then(marker_label)
                            && self.examples.labels.contains(label)
                        {
                            self.examples.written.insert(label.to_owned());
                        }
                        match a.delimiter {
                            _ if planned.is_some() => planned.unwrap_or_default(),
                            ListNumberDelim::Period => "@.".to_owned(),
                            ListNumberDelim::OneParen => "@)".to_owned(),
                            _ => "(@)".to_owned(),
                        }
                    } else if self.hash_list(a) {
                        // (pfm: numbered by the reader, `#.`)
                        match a.delimiter {
                            ListNumberDelim::OneParen => "#)".to_owned(),
                            ListNumberDelim::TwoParens => "(#)".to_owned(),
                            _ => "#.".to_owned(),
                        }
                    } else {
                        ordered_marker(n, &a.style, &a.delimiter)
                    };
                    if i > 0 {
                        out.push_str(if tight { "\n" } else { "\n\n" });
                    }
                    // after `A.` (and `I.`) an item needs two spaces
                    let two = matches!(
                        a.style,
                        ListNumberStyle::UpperAlpha | ListNumberStyle::UpperRoman
                    ) && matches!(
                        a.delimiter,
                        ListNumberDelim::Period | ListNumberDelim::DefaultDelim
                    );
                    // (an example item's later lines are its own from four
                    // columns, whatever its marker: `(@x3) a`, `@. a`)
                    let width = if marker.contains('@') {
                        4
                    } else {
                        marker.chars().count() + if two { 2 } else { 1 }
                    };
                    out.push_str(&self.item_with(&marker, width, item, tight));
                }
                self.blank_unseen = unseen;
                out
            }
            Block::BulletList(items) => {
                let tight = self.list_tight(items);
                let unseen = std::mem::replace(&mut self.blank_unseen, no_plain(items));
                self.lone_loose = !tight && matches!(items.as_slice(), [i] if i.len() == 1);
                let bullet = if bullet_alt { "*" } else { "-" };
                let pad = self.list_pad;
                let mut out = String::new();
                for (i, item) in items.iter().enumerate() {
                    self.list_pad = pad;
                    if i > 0 {
                        out.push_str(if tight { "\n" } else { "\n\n" });
                        // the blank line after an empty task item is
                        // swallowed (as commonmark-hs does): one more
                        let empty_task = self.ext.has(Extension::TaskLists)
                            && task_item(&items[i - 1]).is_some_and(|(_, rest)| rest.is_empty())
                            && items[i - 1].len() == 1
                            // (pfm writes a box alone as its character, but
                            // in a `Plain` of a loose list: see `bullet_item`)
                            && (!self.ext.is_pfm() || matches!(items[i - 1][0], Block::Plain(_)));
                        if empty_task && !tight {
                            out.push('\n');
                        }
                    }
                    out.push_str(&self.bullet_item(bullet, item, tight));
                }
                self.blank_unseen = unseen;
                out
            }
            Block::DefinitionList(items) => {
                let mut out = String::new();
                for (i, (term, defs)) in items.iter().enumerate() {
                    if i > 0 {
                        out.push_str("\n\n");
                    }
                    // (a figure is an image alone in a `Para`)
                    let tight = defs.iter().all(|d| !d.iter().any(loose_block));
                    out.push_str(&self.block_inlines(term));
                    let last = std::mem::take(&mut self.tilde_defs) && i + 1 == items.len();
                    let marker = if last && !tight { "~ " } else { ": " };
                    for (k, d) in defs.iter().enumerate() {
                        // (pfm: a definition that ends in a `Plain` has
                        // the next right after it: what follows
                        // it decides)
                        let close = k > 0
                            && self.ext.is_pfm()
                            && matches!(defs[k - 1].last(), Some(Block::Plain(_)));
                        out.push_str(if tight || close { "\n" } else { "\n\n" });
                        // (tight or not, a definition's blocks are apart)
                        // (`: `, later lines at column 2: pandoc's)
                        self.margin += 2;
                        let body = rule_after_marker(d, self.blocks(d, false));
                        self.margin -= 2;
                        out.push_str(marker);
                        out.push_str(&indent(&body, "  ", false));
                    }
                }
                out
            }
            Block::Header(h) => self.header(h),
            // `---` (Prettier's); `___` where `---` would read otherwise
            // (`rule_after_marker`, and in `blocks` after a line of text)
            Block::HorizontalRule => "---".into(),
            // (written as HTML where `blocks` finds it; here only as a
            // wrapper div's one block)
            Block::Table(t) => {
                if let Some(r) = self.table_html(b) {
                    return self.block(&Block::RawBlock(Box::new(r)), bullet_alt);
                }
                self.in_table += 1;
                let mut s = self.table(t);
                self.in_table -= 1;
                // the CommonMark flavours: the caption's blocks after the
                // table, outside it (pandoc's writer joins several into one
                // paragraph, with line breaks)
                if !self.ext.is_pfm() {
                    let caption = self.blocks(&t.caption.content, false);
                    if !caption.is_empty() {
                        s.push_str("\n\n");
                        s.push_str(&caption);
                    }
                }
                s
            }
            Block::Figure(f) => {
                // implicit_figures: an image alone in a paragraph
                let img = match f.content.as_slice() {
                    [Block::Plain(xs)] | [Block::Para(xs)] => match xs.as_slice() {
                        [Inline::Image(i)] => Some(i),
                        _ => None,
                    },
                    _ => None,
                };
                match img {
                    // pfm: the caption is the image's text, its description
                    // an `alt`, and the figure's attributes the image's
                    Some(i) if self.ext.is_pfm() => {
                        let mut i = i.clone();
                        i.attr.identifier = f.attr.identifier.clone();
                        if let [Block::Plain(xs)] | [Block::Para(xs)] = f.caption.content.as_slice()
                        {
                            if i.content != *xs {
                                let alt = crate::html::inline_text(&i.content);
                                i.attr.attributes.push(("alt".into(), alt.into()));
                            }
                            i.content = xs.clone();
                        }
                        i.attr.attributes.extend(f.attr.attributes.iter().cloned());
                        self.fill_next = self.wrap == Wrap::Auto && self.in_table == 0;
                        self.block_inlines(&[Inline::Image(i)])
                    }
                    Some(i) => {
                        let mut i = i.clone();
                        i.attr.identifier = f.attr.identifier.clone();
                        self.fill_next = self.wrap == Wrap::Auto && self.in_table == 0;
                        self.block_inlines(&[Inline::Image(i)])
                    }
                    None => self.blocks(&f.content, false),
                }
            }
            Block::Div(d) => self.div(d, bullet_alt),
        }
    }

    /// Is the list one that pfm writes with `#` markers: numbered from 1
    /// in no style of its own (what `#.` reads as, with fancy_lists)?
    fn hash_list(&self, a: &panir::ListAttributes) -> bool {
        self.ext.is_pfm()
            && self.ext.has(Extension::FancyLists)
            && a.style == ListNumberStyle::DefaultStyle
            && a.start == 1
    }

    fn header(&mut self, h: &panir::Header) -> String {
        // an identifier the reader would make from the text is left out
        // (not in a note: see `generated_identifiers`)
        // (source_syntax: unless it was typed)
        let typed = self.ext.has(Extension::SourceSyntax)
            && source_syntax::get(&h.attr, source_syntax::ID_SYNTAX).is_some();
        let unmarked;
        let h = if typed {
            unmarked = panir::Header {
                attr: source_syntax::without(&h.attr, source_syntax::ID_SYNTAX),
                ..h.clone()
            };
            &unmarked
        } else {
            h
        };
        let generated = !typed
            && !self.in_meta
            && self.note_depth == 0
            && !h.attr.identifier.is_empty()
            && self.omit_ids.contains(h.attr.identifier.as_str());
        let attr = if generated {
            std::borrow::Cow::Owned(Attr {
                identifier: Default::default(),
                ..h.attr.clone()
            })
        } else {
            std::borrow::Cow::Borrowed(&h.attr)
        };
        let mut attrs = if self.attrs_ok(Extension::HeaderAttributes) && !attr_is_empty(&attr) {
            format!(" {}", attr_text(&attr))
        } else {
            String::new()
        };
        let mut text = self.heading_text(h);
        // (pfm: a break at the end as a backslash, on the heading's line)
        text = self.final_break(&h.content, text);
        // where `\ ` is a no-break space, ` {` after a break's backslash
        // would be one: no attributes, if they are the identifier the
        // reader makes
        if self.ext.escapes_space() && matches!(h.content.last(), Some(Inline::LineBreak)) {
            let alone = crate::parse_with(
                &format!("{} {text}", "#".repeat(h.level.clamp(1, 6) as usize)),
                &reread_options(self.ext.without(Extension::YamlMetadataBlock)),
            );
            if matches!(alone.blocks.as_slice(), [Block::Header(x)] if x.attr == h.attr) {
                attrs.clear();
            }
        }
        if text.contains('\n') && h.level <= 2 {
            // more than one line: a setext heading
            let underline = if h.level == 1 { "===" } else { "---" };
            let written = format!("{text}{attrs}\n{underline}");
            // the attributes are on the text's last line, which with them
            // may start a block (`*` alone, then ` {#id}`): if the heading
            // does not read back, its text escaped generously
            if !attrs.is_empty() && !self.force_generous && !self.heading_reads_back(&written, h) {
                self.force_generous = true;
                let text = self.heading_text(h);
                self.force_generous = false;
                return format!("{text}{attrs}\n{underline}");
            }
            return written;
        }
        let hashes = "#".repeat(h.level.clamp(1, 6) as usize);
        let mmd = self.ext.has(Extension::MmdHeaderIdentifiers);
        // with mmd_header_identifiers, text that ends in `[...]` would
        // end in a label: escaped generously (`\[a\]`)
        if mmd && !text.is_empty() && !self.force_generous && !text.contains('\n') {
            let written = format!("{hashes} {text}{attrs}");
            if text.ends_with(']') && !self.heading_reads_back(&written, h) {
                self.force_generous = true;
                text = self.heading_text(h);
                self.force_generous = false;
            }
        }
        if text.is_empty() && !attrs.is_empty() {
            // (with mmd_header_identifiers, an identifier alone as the
            // label)
            if mmd && h.attr.classes.is_empty() && h.attr.attributes.is_empty() {
                let label = format!("{hashes} [{}]", h.attr.identifier);
                let doc = crate::parse_with(
                    &label,
                    &reread_options(self.ext.without(Extension::YamlMetadataBlock)),
                );
                if matches!(doc.blocks.as_slice(), [Block::Header(x)] if **x == *h) {
                    return label;
                }
            }
            // (attributes after no text are none, in commonmark_x and pfm:
            // on a line of their own before the heading)
            format!("{}\n{hashes}", attrs.trim_start())
        } else if text.is_empty() {
            format!("{hashes}{attrs}")
        } else {
            format!("{hashes} {text}{attrs}")
        }
    }

    fn heading_text(&mut self, h: &panir::Header) -> String {
        if !has_breaks(&h.content) {
            self.place_next = Place::Heading;
        }
        self.block_inlines(&h.content)
    }

    /// The labels that the headings' texts, as written, are: what text in
    /// brackets must not be by chance, and what a link to a heading has
    /// (source_syntax).
    fn name_headings(&mut self) {
        let doc = self.doc;
        let mut heads = Vec::new();
        headings_flow(&doc.blocks, &mut heads);
        let mut seen = std::collections::HashSet::new();
        for h in heads {
            if !source_syntax::nameable(&h.content) {
                continue;
            }
            let label = self.heading_text(h);
            let label = label.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
            let key = crate::scan::normalize_label(&label);
            let written = format!("[{label}]");
            // (the first of those alike is the one named; a link's
            // definition comes before any)
            if !seen.insert(key.clone())
                || self.labels.by_label.contains_key(&key)
                || crate::scan::scan_link_label(written.as_bytes(), 0)
                    .is_none_or(|(_, end, _)| end + 1 != written.len())
            {
                continue;
            }
            let url = format!("#{}", h.attr.identifier);
            self.labels.heading_keys.insert(key, url.clone());
            let named = source_syntax::Heading {
                label,
                content: h.content.clone(),
            };
            self.labels.headings.entry(url).or_insert(named);
        }
    }

    /// Does a heading's text, as written, read back as a heading with
    /// its content (notes and identifiers aside: the document decides
    /// those)?
    fn heading_reads_back(&self, text: &str, h: &panir::Header) -> bool {
        let ext = self
            .ext
            .without(Extension::YamlMetadataBlock)
            .without(Extension::PandocTitleBlock)
            .without(Extension::MmdTitleBlock);
        let doc = crate::parse_with(text, &reread_options(ext));
        matches!(doc.blocks.as_slice(), [Block::Header(x)]
            if x.level == h.level && same_but_notes(x.content.clone(), &h.content))
    }

    /// A fenced code block, its language first: one class is a word, and so
    /// is a language after nothing but the class that numbers lines (which
    /// is how `python {.numberLines}` reads); more are all in the
    /// attributes, in their order (`{.python .numberLines}`). Without
    /// attributes, the first class is all there is.
    fn code_block(&mut self, attr: &Attr, text: &str) -> String {
        let fence = "`".repeat(3.max(longest_run(text, '`') + 1));
        let attrs_ok = self.attrs_ok(Extension::FencedCodeAttributes);
        let numbers = |c: &str| matches!(c, "numberLines" | "number-lines");
        let mut rest = attr.clone();
        let mut info = match attr.classes.as_slice() {
            [first, ..] if !attrs_ok => first.to_string(),
            [before @ .., lang]
                if before.iter().all(|c| numbers(c)) && !numbers(lang) && {
                    rest.classes.pop();
                    code_word(lang, &rest)
                } =>
            {
                lang.to_string()
            }
            _ => {
                rest.classes.clone_from(&attr.classes);
                String::new()
            }
        };
        if attrs_ok && !attr_is_empty(&rest) {
            if !info.is_empty() {
                info.push(' ');
            }
            // (an info string's backslashes escape, as text's)
            info.push_str(&attr_text(&rest).replace('\\', "&#92;"));
        }
        let mut body = text.to_owned();
        if !body.is_empty() {
            body.push('\n');
        }
        format!("{fence}{info}\n{body}{fence}")
    }

    /// pfm: a div as its tags, each an HTML block of its own.
    fn native_div(&mut self, d: &panir::Div) -> String {
        let saved = std::mem::replace(&mut self.in_native_div, true);
        let body = self.blocks(&d.content, false);
        self.in_native_div = saved;
        let open = format!("<div{}>", html_attrs(&d.attr));
        if body.is_empty() {
            format!("{open}\n\n</div>")
        } else {
            format!("{open}\n\n{body}\n\n</div>")
        }
    }

    fn div(&mut self, d: &panir::Div, bullet_alt: bool) -> String {
        // an alert
        if let Some(t) = alert_type(d)
            && self.ext.has(Extension::Alerts)
        {
            let body = self.blocks(&d.content[1..], false);
            let mut out = format!("> [!{}]", t.to_uppercase());
            if !body.is_empty() {
                out.push('\n');
                out.push_str(&quote(&body));
            }
            return out;
        }
        // attributes on a block: an attribute line before it
        if is_wrapper(&d.attr) && d.content.len() == 1 && self.ext.has(Extension::Attributes) {
            let inner = self.block(&d.content[0], bullet_alt);
            return format!("{}\n{inner}", attr_text(&without_wrapper(&d.attr)));
        }
        // (pfm: a div without attributes as a native div; `::: {}` is a
        // div of class `{}` in commonmark_x)
        if attr_is_empty(&d.attr) && self.ext.is_pfm() && self.ext.has(Extension::NativeDivs) {
            return self.native_div(d);
        }
        let mut body = self.blocks(&d.content, false);
        // a rule right before the closing fence: `___`, which is as good,
        // and pandoc's markdown takes a `---` with a line right after it
        // for a metadata block's start and stops at what follows
        if matches!(d.content.last(), Some(Block::HorizontalRule))
            && self.ext.has(Extension::YamlMetadataBlock)
            && body.ends_with("---")
        {
            body.truncate(body.len() - 3);
            body.push_str("___");
        }
        let fence = ":".repeat(3 + longest_fence_colons(&body));
        let open = if attr_is_empty(&d.attr) {
            format!("{fence} {{.div}}")
        } else if let Some(class) = bare_class(&d.attr) {
            // one class alone: a word (pandoc's)
            format!("{fence} {class}")
        } else {
            format!("{fence} {}", attr_text(&d.attr))
        };
        if body.is_empty() {
            format!("{open}\n{fence}")
        } else if self.ext.is_pfm() && ends_in_definition_para(&d.content) {
            // (pfm: a definition's paragraph right before the fence would
            // be `Plain`; a blank line keeps it `Para`)
            format!("{open}\n{body}\n\n{fence}")
        } else {
            format!("{open}\n{body}\n{fence}")
        }
    }

    fn bullet_item(&mut self, bullet: &str, item: &[Block], tight: bool) -> String {
        // pfm: a box alone, then a definition list or a heading over
        // lines (setext), in a tight item: the first term or line on the
        // box's line (`- [ ] term`, then `: definition`, reads so; `☐`
        // would join the term, and a blank line before the heading would
        // make the list loose)
        if self.ext.is_pfm()
            && self.ext.has(Extension::TaskLists)
            && tight
            && let Some((checked, [])) = task_item(item)
            && let [Block::Plain(_), rest @ ..] = item
            && (matches!(rest.first(), Some(Block::DefinitionList(_)))
                || matches!(rest.first(), Some(Block::Header(h)) if h.level <= 2
                    && h.content.iter().any(|x| matches!(x, Inline::SoftBreak | Inline::LineBreak))))
        {
            let marker = format!("{bullet} [{}]", if checked { "x" } else { " " });
            return self.item_with(&marker, 2, rest, tight);
        }
        // task lists: a box first
        // (pfm: a box alone as its character, which reads as itself:
        // commonmark_x reads `[ ]` alone as text where the list follows a
        // paragraph's line)
        if self.ext.has(Extension::TaskLists)
            && let Some((checked, rest_first)) = task_item(item)
            && !(self.ext.is_pfm()
                && rest_first.is_empty()
                // (the box alone reads as a `Plain`, in a loose list too,
                // with the blank line after it swallowed, and with a block
                // other than a paragraph after it: a list, which `☐` would
                // make text, raw TeX, which would go on its line, and in a
                // loose list any, whose `☐` would be a `Para`; where it is
                // text, after a paragraph's line, or for a `Para`, its
                // character)
                && (self.list_after_text
                    || !matches!(
                        item,
                        [Block::Plain(_)]
                            | [Block::Plain(_), Block::BulletList(_) | Block::OrderedList(_), ..]
                    ) && !matches!(item, [Block::Plain(_), b, ..]
                        if !matches!(b, Block::Para(_) | Block::Plain(_))
                            && (!tight || matches!(b, Block::RawBlock(_))))))
        {
            let original = item;
            let mut item = item.to_vec();
            match &mut item[0] {
                Block::Plain(xs) | Block::Para(xs) => *xs = rest_first.to_vec(),
                _ => {}
            }
            self.copied(original, &item);
            let marker = format!("{bullet} [{}]", if checked { "x" } else { " " });
            if matches!(&item[0], Block::Plain(xs) | Block::Para(xs) if xs.is_empty()) {
                item.remove(0);
                if !item.is_empty() {
                    self.lone_loose = false;
                    // the rest of the box's line would be a paragraph
                    // (in an item, as `item_with`'s blocks: two bullet
                    // lists in a tight one kept apart by their bullets)
                    self.item_depth += 1;
                    self.margin += 2;
                    let body = self.blocks(&item, tight);
                    self.margin -= 2;
                    self.item_depth -= 1;
                    return format!("{marker}\n{}", indent(&body, "  ", true));
                }
            }
            return self.item_with(&marker, 2, &item, tight);
        }
        self.item(bullet, item, tight)
    }

    /// What is kept by the address of an example list, or of a note's
    /// blocks, for a copy of them too.
    fn copied(&mut self, from: &[Block], to: &[Block]) {
        #[derive(Default)]
        struct V {
            lists: Vec<usize>,
            notes: Vec<usize>,
        }
        impl panir::Visit for V {
            fn visit_block(&mut self, b: &Block) {
                if let Block::OrderedList(l) = b {
                    self.lists.push(&**l as *const panir::OrderedList as usize);
                }
                panir::walk_block_ref(self, b);
            }
            fn visit_inline(&mut self, x: &Inline) {
                if let Inline::Note(bs) = x {
                    self.notes.push(bs.as_ptr() as usize);
                }
                panir::walk_inline_ref(self, x);
            }
        }
        if self.examples.markers.is_empty() {
            return;
        }
        let (mut a, mut b) = (V::default(), V::default());
        panir::Visit::visit_blocks(&mut a, from);
        panir::Visit::visit_blocks(&mut b, to);
        for (a, b) in a.lists.iter().zip(b.lists) {
            if let Some(m) = self.examples.markers.get(a) {
                self.examples.markers.insert(b, m.clone());
            }
        }
        for (a, b) in a.notes.iter().zip(b.notes) {
            if let Some(&g) = self.examples.gaps.get(a) {
                self.examples.gaps.insert(b, g);
            }
        }
    }

    /// A list item: the marker, a space, the blocks indented under it.
    fn item(&mut self, marker: &str, item: &[Block], tight: bool) -> String {
        self.item_with(marker, marker.chars().count() + 1, item, tight)
    }

    fn item_with(&mut self, marker: &str, width: usize, item: &[Block], tight: bool) -> String {
        // (at most 4 spaces after the marker, or the item starts with code)
        let list_marker = marker.split(' ').next().unwrap_or(marker);
        let width = width.max(self.list_pad.min(list_marker.chars().count() + 4));
        self.list_pad = 0;
        let lone_loose = std::mem::take(&mut self.lone_loose);
        self.item_depth += 1;
        self.margin += width;
        let mut body = rule_after_marker(item, self.blocks(item, tight));
        self.margin -= width;
        self.item_depth -= 1;
        if lone_loose && !body.is_empty() {
            // a reference definition after a blank line makes it loose
            // (it leaves nothing; nothing refers to it)
            body.push_str("\n\n[_]: #");
        }
        if body.is_empty() {
            return marker.to_owned();
        }
        let pad = " ".repeat(width);
        // spaces at the start (raw HTML's) would count as the item's
        // indentation: the marker alone on its line; so too before two
        // empty items' markers (`- - -` is a rule)
        let first = body.lines().next().unwrap_or_default();
        if body.starts_with(' ') || marker == "-" && first.split_whitespace().eq(["-", "-"]) {
            return format!("{marker}\n{}", indent(&body, &pad, true));
        }
        // (a task item's box is not part of the indentation; an example's
        // marker, `@.`, is followed by one space, its later lines indented
        // four columns all the same)
        let gap = match marker.contains('@') {
            true => " ".to_owned(),
            false => " ".repeat(width.saturating_sub(marker.chars().count()).max(1)),
        };
        format!("{marker}{gap}{}", indent(&body, &pad, false))
    }

    fn table(&mut self, t: &panir::Table) -> String {
        if self.ext.is_pfm() {
            return self.pfm_table(t);
        }
        // A pipe table, flattened where it holds more than one can say
        // (pandoc's way): the head's later rows, the bodies' head rows and
        // the foot as body rows; cells' attributes, alignments and row
        // heads dropped; a merged cell one cell, its other places empty;
        // a cell's line breaks as spaces, its blocks' inlines on one line.
        let n = match t.col_specs.len() {
            0 => t
                .head
                .rows
                .iter()
                .chain(t.bodies.iter().flat_map(|b| b.head.iter().chain(&b.body)))
                .chain(&t.foot.rows)
                .map(|r| r.cells.iter().map(|c| c.col_span.max(1) as usize).sum())
                .max()
                .unwrap_or(0),
            n => n,
        };
        let mut rows = Vec::new();
        lay_out(t.head.rows.iter(), n, &mut rows);
        if t.head.rows.is_empty() {
            rows.push(vec![std::borrow::Cow::Borrowed(&[][..]); n]);
        }
        for body in &t.bodies {
            lay_out(body.head.iter().chain(&body.body), n, &mut rows);
        }
        lay_out(t.foot.rows.iter(), n, &mut rows);
        if !self.ext.has(Extension::PipeTables) {
            return self.table_as_text(t, &rows);
        }
        let rows: Vec<Vec<String>> = rows
            .iter()
            .map(|r| {
                r.iter()
                    .map(|xs| {
                        self.place_next = Place::Cell;
                        self.block_inlines(xs).replace('|', "\\|")
                    })
                    .collect()
            })
            .collect();
        let mut out = aligned_pipe(t, &rows);
        if !attr_is_empty(&t.attr) && self.attrs_ok(Extension::TableAttributes) {
            out = format!("{}\n{out}", attr_text(&t.attr));
        }
        out
    }

    /// Without pipe_tables (and raw_html): the flattened pipe table as a
    /// paragraph's text, which keeps the cells' text (read back, it is that
    /// paragraph, written again the same). Its lines are not aligned: the
    /// spaces would not read back.
    fn table_as_text(
        &mut self,
        t: &panir::Table,
        rows: &[Vec<std::borrow::Cow<'_, [Inline]>>],
    ) -> String {
        let n = match t.col_specs.len() {
            0 => rows.iter().map(Vec::len).max().unwrap_or(0),
            n => n,
        };
        let bar = || Inline::Str("|".into());
        // (wrapped, a paragraph's lines are filled: the rows too, else
        // the text read back would be written otherwise)
        let preserve = self.wrap == Wrap::Preserve;
        let br = || {
            if preserve {
                Inline::SoftBreak
            } else {
                Inline::Space
            }
        };
        let mut xs = Vec::new();
        for (i, r) in rows.iter().enumerate() {
            if i > 0 {
                xs.push(br());
            }
            xs.push(bar());
            for k in 0..n {
                xs.push(Inline::Space);
                if let Some(c) = r.get(k).filter(|c| !c.is_empty()) {
                    xs.extend(c.iter().cloned());
                    xs.push(Inline::Space);
                }
                xs.push(bar());
            }
            if i == 0 {
                let mut line = String::from("|");
                for k in 0..n {
                    line.push_str(match t.col_specs.get(k).map(|c| c.alignment) {
                        Some(Alignment::AlignLeft) => ":---|",
                        Some(Alignment::AlignRight) => "---:|",
                        Some(Alignment::AlignCenter) => ":---:|",
                        _ => "---|",
                    });
                }
                xs.push(br());
                xs.push(Inline::Str(line.into()));
            }
        }
        self.fill_next = self.wrap == Wrap::Auto;
        self.block_inlines(&tidy_spaces(xs))
    }

    /// Is the table written as HTML (`table_html`)?
    fn table_is_html(&self, t: &panir::Table) -> bool {
        !self.ext.is_pfm()
            && self.ext.has(Extension::RawHtml)
            && !(self.ext.has(Extension::PipeTables) && fits_pipe(t))
    }

    /// Is a list written tight? As the AST says; but in the CommonMark
    /// flavours a pipe table (or its text) needs a blank line before and
    /// after it, and an HTML table one after it, which makes the list
    /// loose when read back: an item with such a table and another block
    /// makes it loose from the start (so that the text written is a fixed
    /// point). But where a `Plain` shows the list tight, a pipe table that
    /// reads back without the blank lines does not.
    fn list_tight(&self, items: &[Vec<Block>]) -> bool {
        let pipes = self.ext.has(Extension::PipeTables) && !no_plain(items);
        is_tight(items)
            && (self.ext.is_pfm()
                || !items.iter().any(|i| {
                    i.iter().enumerate().any(|(k, b)| match b {
                        Block::Table(t) if self.table_is_html(t) => k + 1 < i.len(),
                        // (its caption is a paragraph after it)
                        Block::Table(t) => {
                            !t.caption.content.is_empty()
                                || i.len() > 1
                                    && !(pipes
                                        && (k == 0
                                            || !attr_is_empty(&t.attr)
                                                && self.attrs_ok(Extension::TableAttributes)
                                            || !self.runs_into_table(&i[k - 1])))
                        }
                        _ => false,
                    })
                }))
    }

    /// The CommonMark flavours (not pfm): a table that a pipe table cannot
    /// show, or any table without pipe_tables, as pandoc's writers do it,
    /// where raw_html is on: an HTML block, the HTML writer's text for it
    /// (its notes in a section of its own, after it), each blank line's
    /// line ending written `&#10;` (so that the block goes on).
    fn table_html(&self, b: &Block) -> Option<panir::RawBlock> {
        match b {
            Block::Table(t) if self.table_is_html(t) => {}
            _ => return None,
        }
        let mut w = crate::html::Writer::new();
        w.top_blocks(std::slice::from_ref(b));
        Some(panir::RawBlock {
            format: "html".into(),
            text: html_without_blank_lines(&w.finish()).into(),
        })
    }

    /// pfm: a pipe table, if it reads back as the table; else a grid
    /// table. Then the caption, with the table's attributes; with
    /// table_width_attributes, its widths and row header columns are among
    /// them, and the table is drawn without. With table_syntax, a table
    /// whose `table-syntax` is `grid` is a grid table, and that attribute
    /// is never written. The table's own attributes are its caption's; but
    /// on a line before the table where one would say something there
    /// (`widths="0.3 0.7"` on that line is an attribute like any other).
    fn pfm_table(&mut self, t: &panir::Table) -> String {
        let notes = self.notes.len();
        let drawn = if self.ext.has(Extension::TableWidthAttributes) {
            let mut d = t.clone();
            for c in &mut d.col_specs {
                c.width = panir::ColWidth::ColWidthDefault;
            }
            for b in &mut d.bodies {
                b.row_head_columns = 0;
                let mut rows = std::mem::take(&mut b.head);
                rows.append(&mut b.body);
                b.body = rows;
            }
            std::borrow::Cow::Owned(d)
        } else {
            std::borrow::Cow::Borrowed(t)
        };
        let own = own_attrs(t, self.ext);
        let attrs_first = std::mem::take(&mut self.attrs_first)
            || self.ext.has(Extension::Attributes) && self.says_more(&own, t, &drawn);
        let first = match attr_is_empty(&own) || !attrs_first {
            true => String::new(),
            false => format!("{}\n", attr_text(&own)),
        };
        // table_syntax: a table read from a grid table stays one
        let grid = self.ext.has(Extension::TableSyntax) && crate::table_attrs::is_grid(t);
        if let Some(pipe) = (!grid).then(|| self.pfm_pipe(&drawn)).flatten() {
            let text = format!("{first}{pipe}{}", self.table_caption(t, attrs_first));
            if self.table_reads_back(&text, t, notes) {
                return text;
            }
            self.notes.truncate(notes);
        }
        let grid = self.pfm_grid(&drawn);
        format!("{first}{grid}{}", self.table_caption(t, attrs_first))
    }

    /// Would one of the table's own attributes (`own`), among its caption's,
    /// be read as the table's widths, heads or short caption, or be there
    /// twice beside `t`'s own of that name? `drawn`: the table as the reader
    /// has it before them.
    fn says_more(&self, own: &Attr, t: &panir::Table, drawn: &panir::Table) -> bool {
        use crate::table_attrs::{
            BODY_HEADS, ROW_HEADS, WIDTHS, apply, format_body_heads, format_row_heads,
            format_widths,
        };
        let has = |keys: &[&str]| own.attributes.iter().any(|(k, _)| keys.contains(&&**k));
        self.ext.has(Extension::TableCaptionsX) && has(&[crate::table_x::SHORT_CAPTION])
            || self.ext.has(Extension::TableWidthAttributes)
                && has(&[WIDTHS, ROW_HEADS, BODY_HEADS])
                && (has(&[WIDTHS]) && format_widths(t).is_some()
                    || has(&[ROW_HEADS]) && format_row_heads(t).is_some()
                    || has(&[BODY_HEADS]) && format_body_heads(t).is_some()
                    || {
                        let mut read = drawn.clone();
                        read.attr = own.clone();
                        apply(&mut read);
                        read.attr != *own
                    })
    }

    /// `: caption {attributes}`, after a blank line (but where that would
    /// make a tight list loose: `blank_seen`), or nothing. With
    /// table_captions_x, a caption's later blocks follow, indented, and the
    /// short caption is an attribute. `attrs_first`: the table's own
    /// attributes are written already, on a line before it.
    fn table_caption(&mut self, t: &panir::Table, attrs_first: bool) -> String {
        if !self.ext.has(Extension::TableCaptions) {
            return String::new();
        }
        let x = self.ext.has(Extension::TableCaptionsX);
        // a caption's text that begins with a line ending is trimmed, as a
        // heading's: `: ` and a line ending would end the caption
        // (DESIGN.md, "What the writer cannot write", 20)
        let lead = |w: &mut Self, xs: &[Inline]| {
            let xs = match xs {
                [Inline::SoftBreak, rest @ ..] => rest,
                _ => xs,
            };
            if w.ext.has(Extension::PipeTables) {
                w.place_next = Place::Caption;
            }
            let t = w.block_inlines(xs);
            w.final_break(xs, t)
        };
        let (text, rest) = match t.caption.content.as_slice() {
            [] => (String::new(), String::new()),
            [Block::Plain(xs)] => (lead(self, xs), String::new()),
            // (with table_captions_x, a caption of one paragraph that is
            // a `Para` is one after an empty first paragraph)
            [Block::Para(xs)] if !x => (lead(self, xs), String::new()),
            [Block::Plain(xs) | Block::Para(xs), bs @ ..] if x && !bs.is_empty() => {
                (lead(self, xs), self.blocks(bs, false))
            }
            bs if x => (String::new(), self.blocks(bs, false)),
            bs => (self.blocks(bs, true).replace('\n', " "), String::new()),
        };
        let mut attr = match attrs_first {
            true => Attr::default(),
            false => own_attrs(t, self.ext),
        };
        if self.ext.has(Extension::TableWidthAttributes) {
            use crate::table_attrs::{
                BODY_HEADS, ROW_HEADS, WIDTHS, format_body_heads, format_row_heads, format_widths,
            };
            if let Some(w) = format_widths(t) {
                attr.attributes.push((WIDTHS.into(), w.into()));
            }
            if let Some(r) = format_row_heads(t) {
                attr.attributes.push((ROW_HEADS.into(), r.into()));
            }
            if let Some(r) = format_body_heads(t) {
                attr.attributes.push((BODY_HEADS.into(), r.into()));
            }
        }
        if let (true, Some(short)) = (x, &t.caption.short) {
            let s = self.block_inlines(short).replace('\n', " ");
            attr.attributes
                .push((crate::table_x::SHORT_CAPTION.into(), s.into()));
        }
        let attrs = if !attr_is_empty(&attr) && self.ext.has(Extension::TableAttributes) {
            attr_text(&attr)
        } else {
            String::new()
        };
        let apart = if self.blank_seen { "\n" } else { "\n\n" };
        if text.is_empty() && attrs.is_empty() {
            // blocks alone: the first right after the `:`, as a list
            // item's (a caption's blocks are indented as a definition's)
            return if rest.is_empty() {
                String::new()
            } else {
                format!("{apart}: {}", indent(&rest, "  ", false))
            };
        }
        // (after a line break, a space would make its backslash `\ `)
        let sep = if text.is_empty()
            || attrs.is_empty()
            || self.ext.final_backslash_breaks() && odd_backslashes(&text)
        {
            ""
        } else {
            " "
        };
        // one space after the `:`, so that the blocks' indentation is
        // the caption's
        let mut out = format!("{apart}: {text}{sep}{attrs}");
        if !rest.is_empty() {
            out.push_str("\n\n");
            out.push_str(&indent(&rest, "  ", true));
        }
        out
    }

    /// A pipe table, if the table is one: a header row (or none), one
    /// body, cells of one line of inlines, widths the dividers can give.
    fn pfm_pipe(&mut self, t: &panir::Table) -> Option<String> {
        let [body] = t.bodies.as_slice() else {
            return None;
        };
        if !t.foot.rows.is_empty()
            || !body.head.is_empty()
            || body.row_head_columns != 0
            || t.head.rows.len() > 1
            || t.col_specs.is_empty()
        {
            return None;
        }
        let n = t.col_specs.len();
        let plain = |c: &panir::Cell| {
            c.row_span == 1
                && c.col_span == 1
                && c.alignment == Alignment::AlignDefault
                && attr_is_empty(&c.attr)
        };
        let rows: Vec<&panir::Row> = t.head.rows.iter().chain(&body.body).collect();
        if rows
            .iter()
            .any(|r| r.cells.len() != n || !attr_is_empty(&r.attr) || !r.cells.iter().all(plain))
        {
            return None;
        }
        // the dividers: alignments (a pipe table has no widths of its own)
        if t.col_specs
            .iter()
            .any(|c| matches!(c.width, panir::ColWidth::ColWidth(_)))
        {
            return None;
        }
        let line = |w: &mut Self, cells: &[panir::Cell]| -> Option<Vec<String>> {
            let mut out = Vec::with_capacity(cells.len());
            for c in cells {
                let text = match c.content.as_slice() {
                    [] => String::new(),
                    [Block::Plain(xs)] | [Block::Para(xs)] => {
                        w.in_pipe = true;
                        w.place_next = Place::Cell;
                        let t = w.block_inlines(xs);
                        w.in_pipe = false;
                        t
                    }
                    _ => return None,
                };
                if text.contains('\n') {
                    return None;
                }
                out.push(text);
            }
            Some(out)
        };
        let mut rows = Vec::with_capacity(body.body.len() + 1);
        rows.push(match t.head.rows.first() {
            Some(r) => line(self, &r.cells)?,
            None => vec![String::new(); n],
        });
        for r in &body.body {
            rows.push(line(self, &r.cells)?);
        }
        Some(aligned_pipe(t, &rows))
    }

    /// A grid table: any cells, spans, a header and a footer; with
    /// grid_tables_x, bodies and the attributes of the parts, rows and
    /// cells, and cells' own alignments.
    fn pfm_grid(&mut self, t: &panir::Table) -> String {
        use crate::write_table::{Extras, GridCell, draw_grid, grid_widths, least_width};
        let x = self.ext.has(Extension::GridTablesX);
        let n = t.col_specs.len().max(1);
        let empty_row = panir::Row {
            attr: Attr::default(),
            cells: Vec::new(),
        };
        let mut extras = Extras::default();
        let mut rows: Vec<&panir::Row> = t.head.rows.iter().collect();
        // grid_tables_x: a header of empty cells (which reads as none)
        // where a line of `=` or the head's attributes need one
        let has_rows = |b: &&panir::TableBody| !b.head.is_empty() || !b.body.is_empty();
        let bodies: Vec<&panir::TableBody> = t.bodies.iter().filter(has_rows).collect();
        if x && rows.is_empty()
            && (bodies.len() > 1 || !t.foot.rows.is_empty() || !attr_is_empty(&t.head.attr))
        {
            rows.push(&empty_row);
        }
        let head = rows.len();
        if x && !attr_is_empty(&t.head.attr) {
            extras.top = Some(self.attrs(&t.head.attr));
        }
        for (i, b) in bodies.iter().enumerate() {
            if x && !attr_is_empty(&b.attr) {
                match rows.len() {
                    0 => extras.top = Some(self.attrs(&b.attr)),
                    r => extras.seps.push((r, self.attrs(&b.attr))),
                }
            }
            if x && i > 0 {
                extras.breaks.push(rows.len());
            }
            rows.extend(&b.head);
            rows.extend(&b.body);
        }
        let foot = t.foot.rows.len();
        // (with no body's rows, the line of `=` before the foot ends the
        // head too, and its attributes are the first body's, empty, as the
        // reader reads them; a foot's own are lost there)
        let foot_attr = match bodies.is_empty() {
            true => t.bodies.first().map(|b| &b.attr),
            false => Some(&t.foot.attr),
        };
        if let Some(a) = foot_attr.filter(|a| x && foot > 0 && !attr_is_empty(a)) {
            extras.seps.push((rows.len(), self.attrs(a)));
        }
        rows.extend(&t.foot.rows);
        if x {
            for (r, row) in rows.iter().enumerate() {
                if !attr_is_empty(&row.attr) {
                    extras.rows.push((r, self.attrs(&row.attr)));
                }
            }
        }
        // the cells' places: the first column free in their row
        let mut taken = vec![vec![false; n]; rows.len()];
        let mut cells = Vec::new();
        for (r, row) in rows.iter().enumerate() {
            let mut c = 0;
            for cell in &row.cells {
                while c < n && taken[r][c] {
                    c += 1;
                }
                if c >= n {
                    break;
                }
                let rs = (cell.row_span.max(1) as usize).min(rows.len() - r);
                let cs = (cell.col_span.max(1) as usize).min(n - c);
                for row_taken in taken.iter_mut().skip(r).take(rs) {
                    for x in row_taken.iter_mut().skip(c).take(cs) {
                        *x = true;
                    }
                }
                let mut text = self.blocks(&cell.content, false);
                let mut lines = Vec::new();
                if x {
                    let mut a = cell.attr.clone();
                    if let Some(v) = crate::table_x::align_name(cell.alignment) {
                        a.attributes.push((crate::table_x::ALIGN.into(), v.into()));
                    }
                    if !attr_is_empty(&a) {
                        lines.push(self.attrs(&a));
                    } else if crate::table_x::cell_attrs(&text).is_some() {
                        // text that would read as the cell's attributes;
                        // attributes of its first block: after a blank line
                        if matches!(cell.content.first(), Some(Block::Para(_) | Block::Plain(_))) {
                            let i = text.len() - text.trim_start_matches(' ').len();
                            text.insert(i, '\\');
                        } else {
                            text.insert(0, '\n');
                        }
                    }
                }
                if !text.is_empty() {
                    lines.extend(text.split('\n').map(str::to_owned));
                }
                cells.push(GridCell {
                    row: r,
                    col: c,
                    row_span: rs,
                    col_span: cs,
                    lines,
                });
                c += cs;
            }
        }
        // empty places get empty cells (a row of fewer cells)
        for (r, row_taken) in taken.iter().enumerate() {
            for (c, &x) in row_taken.iter().enumerate() {
                if !x {
                    cells.push(GridCell {
                        row: r,
                        col: c,
                        row_span: 1,
                        col_span: 1,
                        lines: Vec::new(),
                    });
                }
            }
        }
        // the widths as the table model gives them (`grid_widths`)
        let mut aligns: Vec<Alignment> = t.col_specs.iter().map(|c| c.alignment).collect();
        aligns.resize(n, Alignment::AlignDefault);
        let least: Vec<usize> = aligns.iter().map(|&a| least_width(a)).collect();
        if rows.is_empty() {
            // no rows: a header of empty cells (which reads as none)
            let cells: Vec<GridCell> = (0..n)
                .map(|c| GridCell {
                    row: 0,
                    col: c,
                    row_span: 1,
                    col_span: 1,
                    lines: Vec::new(),
                })
                .collect();
            let cols = grid_widths(&least, &cells);
            return draw_grid(&cols, &aligns, 1, &cells, 1, 0, &extras);
        }
        let cols = grid_widths(&least, &cells);
        draw_grid(&cols, &aligns, rows.len(), &cells, head, foot, &extras)
    }

    /// Does `text` read back as the table (notes' contents and citations'
    /// note numbers aside; with table_syntax, its `table-syntax` aside: a
    /// table from elsewhere, with none, written as a pipe table reads back
    /// as one marked `pipe`)?
    fn table_reads_back(&self, text: &str, t: &panir::Table, notes: usize) -> bool {
        let mut text = text.to_owned();
        for n in &self.notes[notes..] {
            text.push_str(&format!("\n\n[^{}]: x", self.note_name(n)));
        }
        let mut examples = [false; 2];
        if self.ext.has(Extension::SourceSyntax) {
            let own = text.clone();
            examples = self.define_labels(&own, notes, &mut text);
        }
        let ext = self
            .ext
            .without(Extension::YamlMetadataBlock)
            .without(Extension::TableSyntax);
        let mut doc = crate::parse_with(&text, &reread_options(ext));
        if examples[1] {
            doc.blocks.pop();
        }
        if examples[0] && !doc.blocks.is_empty() {
            doc.blocks.remove(0);
        }
        source_syntax::take_item_labels(&mut doc.blocks);
        match doc.blocks.as_slice() {
            [Block::Table(u)] => {
                let mut t = t.clone();
                if self.ext.has(Extension::TableSyntax) {
                    // (and a table in its caption, with table_captions_x)
                    crate::table_attrs::unmark(&mut t);
                }
                let mut a = Block::Table(Box::new(t));
                let mut b = Block::Table(u.clone());
                normalize_notes(&mut a);
                normalize_notes(&mut b);
                a == b
            }
            _ => false,
        }
    }

    // --------------------------------------------------------- inlines

    /// The inlines of a block: spaces at its edges as `&#32;` (else they
    /// would be trimmed), and emphasis delimiters chosen so that reading
    /// the text back gives the same inlines: the first strategy that does.
    /// A paragraph's, a heading's or a caption's text that ends in a line
    /// break: the break as a backslash at its end, with no line ending
    /// after it, where pfm reads that as a break (escaped_line_breaks).
    fn final_break(&self, xs: &[Inline], mut text: String) -> String {
        if self.ext.final_backslash_breaks()
            && matches!(xs.last(), Some(Inline::LineBreak))
            && text.ends_with("\\\n")
        {
            text.pop();
        }
        text
    }

    fn block_inlines(&mut self, xs: &[Inline]) -> String {
        // a block's text (a note's, inside a link) starts afresh
        let depths = (
            std::mem::take(&mut self.inline_depth),
            std::mem::take(&mut self.bracket_depth),
        );
        let counts = (self.tildes, self.carets, self.dollars);
        (self.tildes, self.carets, self.dollars) = count_in_text(xs);
        // (and its own attempts: a note's body inside a block's attempt
        // starts afresh, and leaves the block's as it was)
        let attempt = (
            std::mem::replace(&mut self.generous, false),
            std::mem::replace(&mut self.lean, false),
            std::mem::replace(&mut self.place, std::mem::take(&mut self.place_next)),
            self.strategy,
            self.emph_seen,
            std::mem::replace(&mut self.fill, std::mem::take(&mut self.fill_next)),
            std::mem::replace(&mut self.hang_now, std::mem::take(&mut self.hang)),
        );
        let text = self.block_inlines_at(xs);
        (
            self.generous,
            self.lean,
            self.place,
            self.strategy,
            self.emph_seen,
            self.fill,
            self.hang_now,
        ) = attempt;
        (self.inline_depth, self.bracket_depth) = depths;
        (self.tildes, self.carets, self.dollars) = counts;
        text
    }

    fn block_inlines_at(&mut self, xs: &[Inline]) -> String {
        if !has_raw_tex(xs) {
            return self.block_inlines_with(xs);
        }
        // raw TeX as is where the block reads back so; else first in the
        // block in a code span (it could be a raw TeX block); else all of
        // it (its arguments could take what comes after it: a note's
        // reference, a link's text, over a line ending too)
        let first = match xs.first() {
            Some(Inline::RawInline(r)) if matches!(r.format.as_str(), "tex" | "latex") => Some(r),
            _ => None,
        };
        let mut tries = Vec::with_capacity(4);
        tries.push((false, false, false));
        if first.is_some() {
            tries.push((true, false, false));
        }
        tries.push((first.is_some(), true, false));
        // and, first and over lines, as is with its later lines indented:
        // its code span would begin the block with a fence's backticks,
        // where its text has three in a row (#116); taken only if it reads
        // back
        let fence = first.is_some_and(|r| r.text.contains('\n') && longest_run(&r.text, '`') >= 2);
        if fence {
            tries.push((false, false, true));
        }
        let saved = (self.tex_start_code, self.tex_code, self.tex_as_is);
        let notes = self.notes.len();
        let mut text = String::new();
        let mut fallback = None;
        for (k, &(start, all, as_is)) in tries.iter().enumerate() {
            (self.tex_start_code, self.tex_code, self.tex_as_is) = (start, all, as_is);
            let t = self.block_inlines_with(xs);
            let last = k + 1 == tries.len();
            if (last && !fence) || self.reads_back(&t, xs, notes) {
                text = t;
                fallback = None;
                break;
            }
            let written = self.notes.split_off(notes);
            if !as_is {
                fallback = Some((t, written));
            }
        }
        // (nothing read back: the last code spans' text, and its notes)
        if let Some((t, written)) = fallback {
            text = t;
            self.notes.extend(written);
        }
        (self.tex_start_code, self.tex_code, self.tex_as_is) = saved;
        text
    }

    fn block_inlines_with(&mut self, xs: &[Inline]) -> String {
        let has_emph = xs.iter().any(has_emphasis);
        let strategies: &[Strategy] = if has_emph {
            &[
                Strategy::PureStar,
                Strategy::PureUnderscore,
                Strategy::Star,
                Strategy::Underscore,
                Strategy::StarAlternating,
                Strategy::UnderscoreAlternating,
                Strategy::UnderscoreThenStar,
                Strategy::StarThenUnderscore,
            ]
        } else {
            &[Strategy::Star]
        };
        // the last resort: each emphasis's delimiter on its own, when they
        // are few (2^n tries)
        let n = if has_emph { emph_count(xs) } else { 0 };
        let masks = (n <= MASK_EMPHASES)
            .then(|| (0..1u8 << n).map(Strategy::Mask))
            .into_iter()
            .flatten();
        // the emphasis as most would type it, and only the escapes that the
        // text alone does not show the need of
        if !self.force_generous {
            self.strategy = strategies[0];
            self.lean = true;
            let text = self.attempt(xs, true);
            self.lean = false;
            if let Some(text) = text {
                self.strategy = Strategy::Star;
                return text;
            }
        }
        let mut first = None;
        // escaping where a character could mean something, read back to
        // check; then escaping generously; and then, where raw HTML or a title goes
        // over lines, all again with its later lines indented (one of
        // them may start a block)
        let saved = (self.generous, self.indent_lines);
        // (asked only once the first attempt has failed: nearly every
        // block reads back at once)
        let mut over_lines_known = None;
        let mut over_lines =
            || *over_lines_known.get_or_insert_with(|| !saved.1 && lines_in_raw_or_title(xs));
        for indent_lines in [saved.1, true] {
            if indent_lines != saved.1 && !over_lines() {
                break;
            }
            self.indent_lines = indent_lines;
            for generous in [saved.0 || self.force_generous, true] {
                self.generous = generous;
                // (each emphasis's delimiter on its own only when escaping
                // generously: the worst case, a block nothing writes
                // exactly, stays near what it was)
                let masks = masks.clone().filter(|_| generous);
                // (the last attempt of all is taken unread, if the text
                // has no emphasis to choose for)
                let unread = generous && strategies.len() == 1 && (indent_lines || !over_lines());
                for st in strategies.iter().copied().chain(masks) {
                    self.strategy = st;
                    if let Some(text) = self.attempt(xs, !unread) {
                        self.strategy = Strategy::Star;
                        (self.generous, self.indent_lines) = saved;
                        return text;
                    }
                    first.get_or_insert(st);
                }
            }
        }
        // and with an entity beside emphasis that begins or ends in the
        // other delimiter (`&#97;_**b* c* a*b* c_`)
        self.mixed = n > 1;
        // (past `MASK_EMPHASES`, where there is no mask: `_` around `*`)
        for st in masks
            .chain([Strategy::UnderscoreThenStar])
            .filter(|_| n > 1)
        {
            self.strategy = st;
            if let Some(text) = self.attempt(xs, true) {
                self.strategy = Strategy::Star;
                (self.generous, self.indent_lines, self.mixed) = (saved.0, saved.1, false);
                return text;
            }
        }
        self.mixed = false;
        // nothing reads back: the first strategy, escaped generously (and
        // lines indented), unfilled
        self.generous = true;
        self.indent_lines = saved.1 || over_lines();
        self.strategy = first.unwrap_or(Strategy::Star);
        self.emph_seen = 0;
        let fill = std::mem::take(&mut self.fill);
        let text = self.edge_spaces(xs);
        self.fill = fill;
        self.strategy = Strategy::Star;
        (self.generous, self.indent_lines) = saved;
        text
    }

    /// The text in this attempt's way (`strategy`, `generous`), if it
    /// reads back (or `check` is off), a paragraph's filled: if that does
    /// not read back, unfilled.
    fn attempt(&mut self, xs: &[Inline], check: bool) -> Option<String> {
        self.emph_seen = 0;
        let notes = self.notes.len();
        let text = self.edge_spaces(xs);
        if self.fill {
            let width = self.columns.saturating_sub(self.margin).max(1);
            let first = width.saturating_sub(self.hang_now).max(1);
            let (filled, broke) = fill_lines(&text, width, first);
            if self.reads_back(&filled, xs, notes) {
                return Some(filled);
            }
            self.notes.truncate(notes);
            if !broke {
                // (the same as unfilled, but for a NEL of the text's own)
                return None;
            }
            self.fill = false;
            let text = self.attempt(xs, check);
            self.fill = true;
            return text;
        }
        if !check || self.reads_back(&text, xs, notes) {
            return Some(text);
        }
        self.notes.truncate(notes);
        None
    }

    fn edge_spaces(&mut self, xs: &[Inline]) -> String {
        let (lead, rest) = match xs.split_first() {
            Some((Inline::Space, rest)) => (true, rest),
            _ => (false, xs),
        };
        let (rest, trail) = match rest.split_last() {
            Some((Inline::Space, init)) => (init, true),
            _ => (rest, false),
        };
        let mut out = String::new();
        if lead {
            out.push_str("&#32;");
        }
        out.push_str(&self.line_seq(rest, !lead));
        if trail {
            out.push_str("&#32;");
        }
        out
    }

    /// The inlines of a block, minding the starts of lines: raw HTML there
    /// could start an HTML block instead.
    fn line_seq(&mut self, xs: &[Inline], mut at_block_start: bool) -> String {
        let mut out = String::new();
        let mut line_start = at_block_start;
        for (i, x) in xs.iter().enumerate() {
            let prev = if i > 0 { xs.get(i - 1) } else { None };
            let next = xs.get(i + 1);
            // raw TeX first in a paragraph could be a raw TeX block: as is
            // if the paragraph reads back (`block_inlines` tries), else in
            // a code span
            if let (true, true, Inline::RawInline(r)) = (at_block_start, self.tex_start_code, x)
                && matches!(r.format.as_str(), "tex" | "latex")
            {
                out.push_str(&self.raw_span(&r.text));
                out.push_str(&format!("{{={}}}", r.format));
                line_start = false;
                at_block_start = false;
                continue;
            }
            // (no HTML block starts in a cell or a heading)
            let here = matches!(self.place, Place::Paragraph | Place::Caption);
            if let (true, Inline::RawInline(r)) = (line_start && here, x) {
                let alone = next.is_none_or(begins_with_break);
                if r.format == "html" && self.ext.has(Extension::RawHtml) {
                    // (a block starts by its first line alone: a tag that
                    // goes on over a line ending starts none)
                    let first_line = r.text.split('\n').next().unwrap_or("");
                    let starts_block =
                        match crate::scan::html_block_start(first_line.as_bytes(), !at_block_start)
                        {
                            Some(7) => alone,
                            Some(_) => true,
                            None => false,
                        };
                    // (pfm: indented, a line after the first keeps its line
                    // endings, which a code span would make spaces)
                    let indent = self.ext.is_pfm() && !at_block_start;
                    if starts_block {
                        // (a code span of three backticks or more would
                        // be a fence here)
                        let fence = longest_run(&r.text, '`') >= 2;
                        if self.ext.has(Extension::RawAttribute) && !indent && !fence {
                            out.push_str(&self.raw_span(&r.text));
                            out.push_str("{=html}");
                            line_start = false;
                            at_block_start = false;
                            continue;
                        } else if !at_block_start {
                            // an indented line goes on the paragraph
                            out.push_str("    ");
                        } else {
                            // a reference definition first keeps the
                            // paragraph open (nothing refers to it: text's
                            // brackets are escaped, links are inline), and
                            // indented, the line starts no HTML block
                            out.push_str("[_]: #\n    ");
                        }
                    }
                }
            }
            self.at_block_start = at_block_start;
            self.inline(x, prev, next, &mut out);
            self.at_block_start = false;
            line_start = matches!(x, Inline::SoftBreak | Inline::LineBreak);
            at_block_start = false;
        }
        out
    }

    /// A raw inline's code span (pfm keeps its spaces, as commonmark_x).
    fn raw_span(&self, text: &str) -> String {
        match self.ext.is_pfm() {
            true => raw_code_span(text),
            false => code_span(text),
        }
    }

    /// Does `text` read back as `xs` (notes' contents and citations' note
    /// numbers aside)? Its notes (from number `notes` on)
    /// get stand-in definitions; their contents are not compared.
    fn reads_back(&self, text: &str, xs: &[Inline], notes: usize) -> bool {
        // (words alone in a cell or a heading mean nothing else)
        if matches!(self.place, Place::Cell | Place::Heading) && words_alone(xs) {
            return true;
        }
        // (a block's text, not a document: no title block or metadata at
        // its start, and an image alone is no figure; the blocks around
        // it decide those)
        let ext = self
            .ext
            .without(Extension::YamlMetadataBlock)
            .without(Extension::PandocTitleBlock)
            .without(Extension::MmdTitleBlock)
            .without(Extension::ImplicitFigures);
        // (a heading's text of several lines, a raw inline's say)
        let place = match self.place {
            Place::Heading if text.contains('\n') => Place::Paragraph,
            place => place,
        };
        let mut read = match place {
            Place::Heading => format!("# {text}"),
            Place::Cell if self.ext.is_pfm() => format!("| {text} |\n|---|"),
            // (a cell's `|` are escaped after)
            Place::Cell => format!("| {} |\n|---|", text.replace('|', "\\|")),
            Place::Caption => format!("| a |\n|---|\n\n: {text}"),
            Place::Paragraph => text.to_owned(),
        };
        for n in &self.notes[notes..] {
            read.push_str(&format!("\n\n[^{}]: x", self.note_name(n)));
        }
        let [before, after] = self.define_labels(text, notes, &mut read);
        let doc = crate::parse_with(&read, &reread_options(ext));
        let mut blocks = doc.blocks;
        if after {
            blocks.pop();
        }
        if before && !blocks.is_empty() {
            blocks.remove(0);
        }
        let mut got = match (blocks.pop(), place) {
            (Some(Block::Para(ys)), Place::Paragraph) if blocks.is_empty() => ys,
            (Some(Block::Header(h)), Place::Heading) if blocks.is_empty() => h.content,
            (Some(Block::Table(mut t)), Place::Cell) if blocks.is_empty() => {
                let row = t.head.rows.pop().map(|r| r.cells).unwrap_or_default();
                match <[panir::Cell; 1]>::try_from(row) {
                    Ok([c]) => match c.content.into_iter().next() {
                        Some(Block::Plain(ys)) => ys,
                        None => Vec::new(),
                        _ => return false,
                    },
                    Err(_) => return false,
                }
            }
            (Some(Block::Table(mut t)), Place::Caption) if blocks.is_empty() => {
                crate::table_attrs::unmark(&mut t);
                match t.caption.content.pop() {
                    Some(Block::Plain(ys) | Block::Para(ys)) if attr_is_empty(&t.attr) => ys,
                    None => Vec::new(),
                    _ => return false,
                }
            }
            (None, Place::Paragraph) => Vec::new(),
            _ => return false,
        };
        // (wrapped, a line ending reads as a soft break, written for a space)
        if self.wrap != Wrap::Preserve {
            for x in &mut got {
                panir::VisitMut::visit_inline(&mut Spaces, x);
            }
        }
        same_but_notes(got, xs)
    }

    /// Definitions for the labels in a block's `text` that the document
    /// defines elsewhere, so that text in brackets that would be a link or
    /// a note there is one in the text read back too: headings' texts,
    /// notes' numbers, and `[_]: #`. With source_syntax, also the labels
    /// of notes, links and examples; the examples' are a list at the start
    /// of those written before, and one at the end of the others (`@e
    /// [p. 3]` is a citation before its example, a number after): is there
    /// one, each?
    fn define_labels(&self, text: &str, notes: usize, read: &mut String) -> [bool; 2] {
        let mut open = None;
        let mut defined = std::collections::HashSet::new();
        // (from the first `[`: most blocks have none)
        let first = text.find('[').unwrap_or(text.len());
        let mut escaped = odd_backslashes(&text[..first]);
        for (i, b) in text.bytes().enumerate().skip(first) {
            let was = escaped;
            escaped = b == b'\\' && !was;
            if was {
                continue;
            }
            match (b, open) {
                (b'[', _) => open = Some(i + 1),
                (b']', Some(k)) => {
                    open = None;
                    let label = &text[k..i];
                    // (an inline link's text)
                    if text[i + 1..].starts_with('(') && !label.starts_with('^') {
                        continue;
                    }
                    // (each once)
                    if !defined.insert(label) {
                        continue;
                    }
                    let key = || crate::scan::normalize_label(label);
                    if !self.labels.links.is_empty()
                        && label.len() < 1000
                        && let Some(&k) = self.labels.by_label.get(&key())
                    {
                        let def = link_definition(&self.labels.links[k]);
                        read.push_str(&format!("\n\n{def}"));
                    } else if !self.labels.heading_keys.is_empty()
                        && label.len() < 1000
                        && let Some(url) = self.labels.heading_keys.get(&key())
                    {
                        read.push_str(&format!("\n\n[{label}]: {}", destination(url)));
                    } else if let Some(n) = label.strip_prefix('^')
                        && self.labels.notes.contains(&crate::scan::normalize_label(n))
                    {
                        read.push_str(&format!("\n\n[^{n}]: x"));
                    } else if let Some(n) = label.strip_prefix('^') {
                        // (this block's own, from `notes` on, have their
                        // stand-ins)
                        if n.bytes().all(|b| b.is_ascii_digit())
                            && n.parse().is_ok_and(|n: usize| {
                                (n <= notes || n > self.notes.len())
                                    && n <= *self.doc_notes.get_or_init(|| count_notes(self.doc))
                            })
                        {
                            read.push_str(&format!("\n\n[^{n}]: x"));
                        }
                    } else if label == "_"
                        || !self.headings.is_empty()
                            && self.ext.has(Extension::ImplicitHeaderReferences)
                            && label.len() < 1000
                            && self.headings.contains(&key())
                    {
                        read.push_str(&format!("\n\n[{label}]: #"));
                    }
                }
                _ => {}
            }
        }
        let (mut before, mut after) = (String::new(), String::new());
        if !self.examples.labels.is_empty() && text.contains('@') {
            for (i, _) in text.match_indices('@') {
                let end = crate::block::example_label_end(text.as_bytes(), i + 1);
                let label = &text[i + 1..end];
                if self.examples.labels.contains(label) && defined.insert(&text[i..end]) {
                    let list = match self.note_depth == 0 && self.examples.written.contains(label) {
                        true => &mut before,
                        false => &mut after,
                    };
                    list.push_str(&format!("(@{label}) x\n"));
                }
            }
        }
        let some = [!before.is_empty(), !after.is_empty()];
        if some[0] {
            // (and no line of the text goes on the list)
            read.insert_str(0, &format!("{before}\n"));
        }
        if some[1] {
            read.push_str(&format!("\n\n{after}"));
        }
        some
    }

    /// What a note is called: its label, or a number that is no label.
    fn note_name(&self, n: &WrittenNote) -> String {
        match &n.label {
            Some(label) => label.clone(),
            None => self.labels.free_number(n.nth).to_string(),
        }
    }

    /// A link's or an image's text, `text`, written: what follows it, if it
    /// is by reference (source_syntax): `]`, `][]` or `][label]`.
    /// (`before`: what is written before it).
    fn by_reference(
        &self,
        a: &Attr,
        target: &panir::Target,
        text: &str,
        around: [Option<&Inline>; 2],
        before: &str,
    ) -> Option<String> {
        if !self.ext.has(Extension::SourceSyntax) || self.in_meta {
            return None;
        }
        let [prev, next] = around;
        let mut label = source_syntax::get(a, source_syntax::LINK_LABEL)?;
        if label.is_empty() {
            label = &self.labels.headings.get(target.url.as_str())?.label;
        }
        let key = crate::scan::normalize_label(label);
        // (a space where a line may end: `BREAK`)
        if crate::scan::normalize_label(&text.replace(BREAK, " ")) != key {
            return Some(format!("][{label}]"));
        }
        // `[x]` could be a citation's, or an example's as if it were one
        // (`@a [x]`); go on with what follows; be a task's box; and at the
        // end of a heading, its identifier (mmd_header_identifiers)
        let after_key = matches!(prev, Some(Inline::Cite(_)))
            || matches!(prev, Some(Inline::Space | Inline::SoftBreak)) && {
                let before = before.trim_end_matches([' ', '\n', BREAK]);
                let word = before.rsplit([' ', '\n', BREAK]).next();
                word.is_some_and(|w| w.contains('@'))
            };
        let alone = !after_key
            && match next {
                Some(Inline::Str(s)) => !s.starts_with(['(', '[', '{', ':']),
                Some(Inline::Space | Inline::SoftBreak | Inline::LineBreak) => {
                    !self.ext.has(Extension::SpacedReferenceLinks)
                }
                None => {
                    self.place != Place::Heading || !self.ext.has(Extension::MmdHeaderIdentifiers)
                }
                _ => false,
            };
        Some(if alone && key != "x" { "]" } else { "][]" }.to_owned())
    }

    fn inline_seq(&mut self, xs: &[Inline]) -> String {
        let mut out = String::new();
        for (i, x) in xs.iter().enumerate() {
            let prev = if i > 0 { xs.get(i - 1) } else { None };
            let next = xs.get(i + 1);
            self.inline(x, prev, next, &mut out);
        }
        out
    }

    /// The contents of strikeout, a superscript, a subscript or a
    /// quotation. A delimiter beside a space does not flank, so where the
    /// syntax is read (`read`) a space at an edge is an entity, as in
    /// emphasis (`emph_inner`).
    fn delimited_seq(&mut self, xs: &[Inline], read: bool) -> String {
        let mut out = String::new();
        for (i, x) in xs.iter().enumerate() {
            let prev = if i > 0 { xs.get(i - 1) } else { None };
            let next = xs.get(i + 1);
            let at_edge = i == 0 || i + 1 == xs.len();
            match x {
                Inline::Space if read && at_edge => out.push_str("&#32;"),
                _ => self.inline(x, prev, next, &mut out),
            }
        }
        out
    }

    /// The delimiter for emphasis (not inside other emphasis).
    fn emph_char(&mut self, prev: Option<&Inline>, next: Option<&Inline>) -> char {
        if let Some(c) = self.mask_char() {
            return c;
        }
        let is_emph = |x: Option<&Inline>| matches!(x, Some(Inline::Emph(_) | Inline::Strong(_)));
        let next_to = is_emph(prev) || is_emph(next);
        match self.strategy {
            Strategy::Star
            | Strategy::PureStar
            | Strategy::StarThenUnderscore
            | Strategy::Mask(_) => '*',
            Strategy::Underscore | Strategy::PureUnderscore | Strategy::UnderscoreThenStar => '_',
            Strategy::StarAlternating => {
                if next_to {
                    '_'
                } else {
                    '*'
                }
            }
            Strategy::UnderscoreAlternating => {
                if next_to {
                    '*'
                } else {
                    '_'
                }
            }
        }
    }

    /// The delimiter for emphasis inside emphasis written with `outer`.
    /// With `Strategy::Mask`, the next emphasis's delimiter.
    fn mask_char(&mut self) -> Option<char> {
        let Strategy::Mask(m) = self.strategy else {
            return None;
        };
        let i = self.emph_seen;
        self.emph_seen += 1;
        Some(if i < 8 && m & (1 << i) != 0 { '_' } else { '*' })
    }

    fn inner_char(
        &mut self,
        outer: char,
        outer_is_strong: bool,
        inner_is_strong: bool,
        at_edge: bool,
    ) -> char {
        if let Some(c) = self.mask_char() {
            return c;
        }
        let other = if outer == '*' { '_' } else { '*' };
        match self.strategy {
            Strategy::PureStar | Strategy::PureUnderscore | Strategy::Mask(_) => outer,
            Strategy::UnderscoreThenStar => '*',
            Strategy::StarThenUnderscore => '_',
            // `***x***` is Emph [Strong x]: only the same kind inside needs
            // the other character (and Strong [Emph x])
            Strategy::Star | Strategy::Underscore => {
                if at_edge
                    && (outer_is_strong == inner_is_strong || (outer_is_strong && !inner_is_strong))
                {
                    other
                } else {
                    outer
                }
            }
            Strategy::StarAlternating | Strategy::UnderscoreAlternating => {
                if at_edge {
                    other
                } else {
                    outer
                }
            }
        }
    }

    fn inline(
        &mut self,
        x: &Inline,
        prev: Option<&Inline>,
        next: Option<&Inline>,
        out: &mut String,
    ) {
        // inside an inline, text does not start a line; inside brackets, a
        // `]` would close them (see `needs_escape`)
        let bracket = matches!(
            x,
            Inline::Link(_) | Inline::Image(_) | Inline::Span(_) | Inline::Cite(_)
        );
        let nested = !matches!(x, Inline::Note(_));
        self.inline_depth += usize::from(nested);
        self.bracket_depth += usize::from(bracket);
        self.inline_inner(x, prev, next, out);
        self.inline_depth -= usize::from(nested);
        self.bracket_depth -= usize::from(bracket);
    }

    fn inline_inner(
        &mut self,
        x: &Inline,
        prev: Option<&Inline>,
        next: Option<&Inline>,
        out: &mut String,
    ) {
        match x {
            Inline::Str(s) => self.text(s, prev, next, out),
            Inline::Space => out.push(if self.fill { BREAK } else { ' ' }),
            Inline::SoftBreak => out.push('\n'),
            Inline::LineBreak => out.push_str("\\\n"),
            Inline::Emph(xs) => {
                let c = self.emph_char(prev, next);
                let inner = self.emph_inner(xs, c, false);
                self.push_emph(out, prev, c, 1, &inner);
            }
            Inline::Strong(xs) => {
                let c = self.emph_char(prev, next);
                let inner = self.emph_inner(xs, c, true);
                self.push_emph(out, prev, c, 2, &inner);
            }
            Inline::Underline(xs) | Inline::SmallCaps(xs) => {
                let class = if matches!(x, Inline::Underline(_)) {
                    "underline"
                } else {
                    "smallcaps"
                };
                // (pfm: a bracketed span of the class is a span, as in
                // commonmark_x; a native span's is markdown's element)
                if self.ext.is_pfm() && self.ext.has(Extension::NativeSpans) {
                    out.push_str(&format!("<span class=\"{class}\">"));
                    out.push_str(&self.inline_seq(xs));
                    out.push_str("</span>");
                } else {
                    out.push('[');
                    out.push_str(&self.bracketed(xs));
                    out.push_str(&format!("]{{.{class}}}"));
                }
            }
            Inline::Strikeout(xs) => {
                out.push_str("~~");
                let read = self.ext.has(Extension::Strikeout);
                out.push_str(&self.delimited_seq(xs, read));
                out.push_str("~~");
            }
            Inline::Superscript(xs) => {
                out.push('^');
                let read = self.ext.has(Extension::Superscript);
                out.push_str(&self.delimited_seq(xs, read));
                out.push('^');
            }
            Inline::Subscript(xs) => {
                out.push('~');
                let read = self.ext.has(Extension::Subscript);
                out.push_str(&self.delimited_seq(xs, read));
                out.push('~');
            }
            Inline::Quoted(q) => {
                let c = if q.quote_type == QuoteType::SingleQuote {
                    '\''
                } else {
                    '"'
                };
                let read = self.ext.has(Extension::Smart);
                // (right after a word it would be an apostrophe or a closing
                // quote; right before one, `text`)
                if read && matches!(prev, Some(Inline::Str(_))) {
                    last_as_entity(out);
                }
                out.push(c);
                let single = usize::from(c == '\'');
                self.single_quotes += single;
                out.push_str(&self.delimited_seq(&q.content, read));
                self.single_quotes -= single;
                out.push(c);
            }
            // (without citations there is none here: `Uncite`)
            Inline::Cite(c) => {
                let mut text = String::new();
                self.cite(c, &mut text);
                // (`@a` right after a word is text)
                if matches!(prev, Some(Inline::Str(_)))
                    && !text.starts_with('[')
                    && crate::cite::after_word(out.chars().next_back())
                {
                    last_as_entity(out);
                }
                out.push_str(&text);
            }
            Inline::Code(c) => {
                if self.in_pipe {
                    out.push_str(&code_span(&c.text).replace('|', "\\|"));
                } else {
                    out.push_str(&code_span(&c.text));
                }
                if !attr_is_empty(&c.attr) && self.attrs_ok(Extension::InlineCodeAttributes) {
                    out.push_str(&self.attrs(&c.attr));
                }
            }
            Inline::Math(m) if self.in_pipe => out.push_str(&self.math(m).replace('|', "\\|")),
            Inline::Math(m) => out.push_str(&self.math(m)),
            Inline::RawInline(r) => {
                // raw HTML as is, if it reads back as one piece of raw HTML
                let one_tag = || {
                    let b = r.text.as_bytes();
                    b.first() == Some(&b'<')
                        && crate::scan::scan_inline_html(b, 0, &mut Default::default())
                            == Some(b.len())
                };
                // (in pfm, a span's tag would be a native span)
                let span_tag = || {
                    let t = r.text.to_ascii_lowercase();
                    ["<span", "</span"].iter().any(|p| {
                        t.strip_prefix(p).is_some_and(|rest| {
                            rest.starts_with(|c: char| c == '>' || c == '/' || c.is_whitespace())
                        })
                    })
                };
                // (raw TeX as is, where it reads back the same: the
                // paragraph is checked as a whole)
                // (or all of it as is, the retry of `block_inlines_at`)
                let tex = matches!(r.format.as_str(), "tex" | "latex")
                    && !self.tex_code
                    && self.ext.has(Extension::RawTex)
                    && (self.tex_as_is
                        || self.raw_tex_inline_reads_back(
                            &r.text,
                            matches!(next, Some(Inline::Space)),
                            match next {
                                Some(Inline::Str(t)) => {
                                    t.chars().next().filter(|c| c.is_alphabetic())
                                }
                                _ => None,
                            },
                        ));
                let html = r.format == "html"
                    && self.ext.has(Extension::RawHtml)
                    && (!self.ext.has(Extension::RawAttribute) || one_tag())
                    && !(self.ext.has(Extension::NativeSpans) && span_tag());
                if html && self.indent_lines {
                    // (and at a line's start, inside emphasis or the like)
                    if out.ends_with('\n') {
                        out.push_str("    ");
                    }
                    out.push_str(&r.text.replace('\n', "\n    "));
                } else if tex || html {
                    out.push_str(&self.raw_lines(&r.text, out.ends_with('\n')));
                } else {
                    // (pfm keeps a raw code span's spaces, as commonmark_x)
                    match self.ext.is_pfm() {
                        true => {
                            let span = self.raw_span(&r.text);
                            out.push_str(&self.raw_lines(&span, out.ends_with('\n')));
                        }
                        false => out.push_str(&self.raw_span(&r.text)),
                    }
                    out.push_str(&format!("{{={}}}", r.format));
                }
            }
            Inline::Link(l) => self.link(l, [prev, next], out),
            Inline::Image(i) => {
                let at = out.len();
                out.push_str("![");
                let text = self.inline_seq(&i.content);
                out.push_str(&text);
                if let Some(end) =
                    self.by_reference(&i.attr, &i.target, &text, [prev, next], &out[..at])
                {
                    out.push_str(&end);
                    return;
                }
                out.push_str(&self.target(&i.target));
                self.link_attrs(&i.attr, out);
            }
            Inline::Note(bs)
                if self.ext.has(Extension::InlineNotes)
                    && matches!(source_syntax::peel(bs), (marks, [Block::Para(xs)])
                        if xs.is_empty() && note_label(marks).is_none()) =>
            {
                out.push_str("^[]");
            }
            // a note in a note: inline (a reference would not be read
            // there), and so the note it is in
            // (after a superscript, too: its `^` and a reference's `[^`
            // would open an inline note; and in pfm with a space at an end,
            // which an entity would make part of a word; and in pfm's
            // metadata, where pandoc numbers an inline note's
            // citations otherwise than a reference's)
            Inline::Note(bs)
                if self.ext.has(Extension::InlineNotes)
                    && matches!(source_syntax::peel(bs), (marks, [Block::Para(xs)])
                        if !(self.note_depth == 0
                            && (self.in_line_block
                                && xs.iter().any(|x| matches!(x, Inline::SoftBreak))
                                // (`^[a][@b]` is no inline note: a
                                // reference, where it may be one)
                                || next_opens_bracket(next)))
                        && (self.note_depth > 0
                            || (self.ext.is_pfm() && self.in_meta)
                            // (source_syntax: as it was)
                            || marks.is_some_and(|a| {
                                source_syntax::get(a, source_syntax::NOTE_SYNTAX).is_some()
                            })
                            || note_label(marks).is_none() && xs.iter().any(has_note)
                            // (an image alone: a definition's would be a
                            // figure)
                            || matches!(xs.as_slice(), [Inline::Image(_)])
                            || matches!(prev, Some(Inline::Superscript(_)))
                            || (self.ext.is_pfm() && edge_space(xs)))) =>
            {
                let (_, [Block::Para(xs)]) = source_syntax::peel(bs) else {
                    unreachable!()
                };
                out.push_str("^[");
                // (the notes in it are in a note: inline too)
                self.note_depth += 1;
                // (what a note holds is not compared when the block's text
                // is read back: read back here, on its own, and a note in
                // it not lean)
                let lean = self.lean && self.note_depth == 1;
                let (from, notes) = (out.len(), self.notes.len());
                let outer = std::mem::replace(&mut self.lean, lean);
                out.push_str(&self.inline_seq(xs));
                self.lean = false;
                if lean && !self.reads_back(&out[from..], xs, notes) {
                    out.truncate(from);
                    self.notes.truncate(notes);
                    out.push_str(&self.inline_seq(xs));
                }
                self.lean = outer;
                self.note_depth -= 1;
                out.push(']');
            }
            Inline::Note(bs) => {
                // a note's body (and the notes in it) is the same in every
                // attempt at the block around it (`block_inlines`): written
                // once (else attempts nest, each note's within the block's)
                let key = (bs.as_ptr() as usize, self.notes.len());
                let (marks, bs) = source_syntax::peel(bs);
                let label = note_label(marks).map(str::to_owned);
                if let Some((inner, body)) = self.note_cache.get(&key).cloned() {
                    self.notes.extend(inner);
                    self.push_note(key.0, body, label);
                } else {
                    let base = self.notes.len();
                    self.note_depth += 1;
                    let margin = std::mem::replace(&mut self.margin, 4);
                    let hang = std::mem::replace(&mut self.hang, 3);
                    // (the paragraph being filled is the one around it)
                    let fill = std::mem::take(&mut self.fill);
                    let body = rule_after_marker(bs, self.blocks(bs, false));
                    (self.margin, self.hang, self.fill) = (margin, hang, fill);
                    self.note_depth -= 1;
                    let inner = self.notes[base..].to_vec();
                    self.note_cache.insert(key, (inner, body.clone()));
                    self.push_note(key.0, body, label);
                }
                let name = self.notes.last().map(|n| self.note_name(n));
                out.push_str(&format!("[^{}]", name.unwrap_or_default()));
            }
            Inline::Span(s) => self.span(s, prev, out),
        }
    }

    fn push_note(&mut self, key: usize, text: String, label: Option<String>) {
        let before = self.notes.last().map_or(0, |n| n.nth);
        self.notes.push(WrittenNote {
            key,
            text,
            nth: before + usize::from(label.is_none()),
            label,
        });
    }

    /// After a link's or an image's text: `](destination "title")`.
    fn target(&self, t: &panir::Target) -> String {
        match (t.url.is_empty(), t.title.is_empty()) {
            (true, true) => "]()".to_owned(),
            (true, false) => format!("](<> {})", self.title(&t.title)),
            (false, true) => format!("]({})", destination(&t.url)),
            (false, false) => format!("]({} {})", destination(&t.url), self.title(&t.title)),
        }
    }

    /// A link's title, in quotes (its later lines indented, with
    /// `indent_lines`).
    fn title(&self, t: &str) -> String {
        let quoted = title(t);
        if self.indent_lines {
            quoted.replace('\n', "\n    ")
        } else {
            quoted
        }
    }

    /// Is `x` of the delimiters around emphasis that ends in `c`? Those of
    /// the other character too, unless `mixed`: `*_a_*` ends in punctuation.
    fn same_run(&self, c: char, x: char) -> bool {
        x == c || !self.mixed && matches!(x, '*' | '_')
    }

    /// Emphasis, `n` of `c` around `inner`. Where that begins with punctuation
    /// or a space, the delimiter would not flank right after a word (`prev`):
    /// the word's last character becomes an entity, whose `;` lets it.
    fn push_emph(&self, out: &mut String, prev: Option<&Inline>, c: char, n: usize, inner: &str) {
        if matches!(prev, Some(Inline::Str(_)))
            // (`_` cannot open inside a word: tried with `mixed`)
            && (self.mixed && c == '_'
                || !is_word(
                    inner
                        .trim_start_matches(|x| self.same_run(c, x))
                        .chars()
                        .next(),
                ))
        {
            last_as_entity(out);
        }
        let delim = || std::iter::repeat_n(c, n);
        out.extend(delim());
        out.push_str(inner);
        out.extend(delim());
    }

    /// The contents of emphasis written with `c`: an emphasis inside, at
    /// either end, uses the other character.
    fn emph_inner(&mut self, xs: &[Inline], c: char, strong: bool) -> String {
        let mut out = String::new();
        for (i, x) in xs.iter().enumerate() {
            let prev = if i > 0 { xs.get(i - 1) } else { None };
            let next = xs.get(i + 1);
            let at_edge = i == 0 || i + 1 == xs.len();
            match x {
                Inline::Emph(ys) | Inline::Strong(ys) => {
                    let inner_strong = matches!(x, Inline::Strong(_));
                    let d = self.inner_char(c, strong, inner_strong, at_edge);
                    let n = if inner_strong { 2 } else { 1 };
                    let inner = self.emph_inner(ys, d, inner_strong);
                    self.push_emph(&mut out, prev, d, n, &inner);
                }
                // (beside a space the delimiter would not flank)
                Inline::Space if at_edge => out.push_str("&#32;"),
                _ => self.inline(x, prev, next, &mut out),
            }
        }
        out
    }

    fn link(&mut self, l: &panir::Link, around: [Option<&Inline>; 2], out: &mut String) {
        // the text is the URL (`<http://x>`, `<mailto:a@b>`), or the email
        // address (`<a@b>`)
        let text = match l.content.as_slice() {
            [Inline::Str(s)]
                if *s == l.target.url
                    || l.target.url.strip_prefix("mailto:") == Some(s.as_str()) =>
            {
                Some(s.as_str())
            }
            _ => None,
        };
        // in a link's text, a bare URI that autolink_bare_uris reads as
        // this link (commonmark_x's reading: the link in the link); `<...>`
        // would be another kind of link there
        if self.link_depth > 0
            && self.ext.has(Extension::AutolinkBareUris)
            && attr_is_empty(&l.attr)
            && l.target.title.is_empty()
            && let [Inline::Str(s)] = l.content.as_slice()
        {
            let url = &l.target.url;
            if *s == *url
                || url.strip_prefix("http://") == Some(s.as_str()) && s.starts_with("www.")
                || url.strip_prefix("mailto:") == Some(s.as_str())
            {
                out.push_str(s);
                return;
            }
        }
        if let Some(text) = text.filter(|_| {
            attr_is_empty(&l.attr) && l.target.title.is_empty() && is_autolink_url(&l.target.url)
        }) {
            out.push('<');
            out.push_str(text);
            out.push('>');
            return;
        }
        if l.attr.classes == ["wikilink"]
            && l.attr.identifier.is_empty()
            && l.attr.attributes.is_empty()
            && l.target.title.is_empty()
            && (self.ext.has(Extension::WikilinksTitleAfterPipe)
                || self.ext.has(Extension::WikilinksTitleBeforePipe))
        {
            let title = crate::html::inline_text(&l.content);
            let plain = matches!(l.content.as_slice(), [Inline::Str(_)])
                || l.content
                    .iter()
                    .all(|x| matches!(x, Inline::Str(_) | Inline::Space));
            if plain
                && !title.contains([']', '|'])
                && !l.target.url.contains([']', '|'])
                && title.trim() == title
                && l.target.url.trim() == l.target.url
            {
                let esc = |s: &str| s.replace('&', "&amp;");
                let inner = if title == l.target.url {
                    esc(&title)
                } else if self.ext.has(Extension::WikilinksTitleBeforePipe) {
                    format!("{}|{}", esc(&title), esc(&l.target.url))
                } else {
                    format!("{}|{}", esc(&l.target.url), esc(&title))
                };
                out.push_str(&format!("[[{inner}]]"));
                return;
            }
        }
        let at = out.len();
        out.push('[');
        self.link_depth += 1;
        let text = self.bracketed(&l.content);
        self.link_depth -= 1;
        out.push_str(&text);
        if let Some(end) = self.by_reference(&l.attr, &l.target, &text, around, &out[..at]) {
            out.push_str(&end);
            return;
        }
        out.push_str(&self.target(&l.target));
        self.link_attrs(&l.attr, out);
    }

    /// A link's or an image's attributes, after its destination (never the
    /// label that source_syntax records).
    fn link_attrs(&self, a: &Attr, out: &mut String) {
        let mut a = std::borrow::Cow::Borrowed(a);
        if self.ext.has(Extension::SourceSyntax) {
            source_syntax::unlabel(a.to_mut());
        }
        if !attr_is_empty(&a) && self.attrs_ok(Extension::LinkAttributes) {
            out.push_str(&self.attrs(&a));
        }
    }

    /// A link's or a bracketed span's text, after its `[`: a `^` of text
    /// first escaped, where `[^` would begin a note's reference (with a
    /// note of that label, it would be one); a superscript's stays.
    fn bracketed(&mut self, xs: &[Inline]) -> String {
        let text = self.inline_seq(xs);
        if self.ext.has(Extension::Footnotes)
            && text.starts_with('^')
            && matches!(xs.first(), Some(Inline::Str(s)) if s.starts_with('^'))
        {
            format!("\\{text}")
        } else {
            text
        }
    }

    fn span(&mut self, s: &panir::Span, prev: Option<&Inline>, out: &mut String) {
        // source_syntax: an example's number, by its label (no longer an
        // example's: its number)
        if self.ext.has(Extension::SourceSyntax)
            && let Some(label) = source_syntax::get(&s.attr, source_syntax::EXAMPLE_LABEL)
        {
            let own = source_syntax::without(&s.attr, source_syntax::EXAMPLE_LABEL);
            if self.examples.labels.contains(label) && !self.in_meta {
                out.push('@');
                out.push_str(label);
                if !attr_is_empty(&own) {
                    out.push_str(&self.attrs(&own));
                }
            } else if attr_is_empty(&own) {
                out.push_str(&self.inline_seq(&s.content));
            } else {
                let s = panir::Span {
                    attr: own,
                    content: s.content.clone(),
                };
                self.span(&s, prev, out);
            }
            return;
        }
        // emoji
        if self.ext.has(Extension::Emoji)
            && s.attr.classes == ["emoji"]
            && s.attr.identifier.is_empty()
            && s.attr.attributes.len() == 1
            && s.attr.attributes[0].0 == "data-emoji"
        {
            let alias = &s.attr.attributes[0].1;
            // (first in a paragraph by a table, `:` would begin its
            // caption: then a span)
            if crate::emoji::lookup(alias).is_some() && !(self.by_table && self.at_block_start) {
                out.push(':');
                out.push_str(alias);
                out.push(':');
                return;
            }
        }
        // attributes on one inline (not a space at the start: the
        // attributes would be alone, and could be a block's)
        if is_wrapper(&s.attr)
            && matches!(s.content.as_slice(), [x] if prev.is_some()
                || !matches!(x, Inline::Space | Inline::SoftBreak | Inline::LineBreak))
            && self.ext.has(Extension::Attributes)
        {
            let from = out.len();
            self.inline(&s.content[0], prev, None, out);
            // (`^[a]{.b}` is no note, but a span after a `^`: a span
            // around the note)
            let around = out[from..].starts_with("^[") && self.ext.has(Extension::BracketedSpans);
            if around {
                out.insert(from, '[');
                out.push(']');
                out.push_str(&self.attrs(&s.attr));
            } else {
                out.push_str(&self.attrs(&without_wrapper(&s.attr)));
            }
            return;
        }
        // (pfm: a span without attributes as a native span; `[x]{}` is
        // no span in commonmark_x. A native span too after a `]`, a
        // citation's (`][` would make a reference link), and around
        // nothing but spaces and line endings, an attribute line's after
        // an inline (its `[` would go with raw TeX or emphasis before it))
        let blank = s
            .content
            .iter()
            .all(|x| matches!(x, Inline::Space | Inline::SoftBreak));
        if self.ext.is_pfm()
            && self.ext.has(Extension::NativeSpans)
            && (attr_is_empty(&s.attr) || out.ends_with(']') || blank)
        {
            // (right after an author-in-text citation's key, `<span` would
            // go on with the key: the key braced, `@{key}`, reads the same)
            if let Some(Inline::Cite(c)) = prev
                && let [k] = c.citations.as_slice()
                && !k.id.contains(['{', '}'])
                && out.ends_with(&format!("@{}", k.id))
            {
                out.truncate(out.len() - k.id.len());
                out.push_str(&format!("{{{}}}", k.id));
            }
            out.push_str(&format!("<span{}>", html_attrs(&s.attr)));
            out.push_str(&self.inline_seq(&s.content));
            out.push_str("</span>");
            return;
        }
        if self.ext.has(Extension::BracketedSpans) && (!attr_is_empty(&s.attr) || self.ext.is_pfm())
        {
            out.push('[');
            out.push_str(&self.bracketed(&s.content));
            out.push(']');
            out.push_str(&if attr_is_empty(&s.attr) {
                "{}".to_owned()
            } else {
                self.attrs(&s.attr)
            });
            return;
        }
        out.push_str(&self.inline_seq(&s.content));
    }

    /// Text, escaped: ASCII punctuation that could mean something gets a
    /// backslash (generously, or only where it would mean something:
    /// `needs_escape`).
    fn text(&mut self, s: &str, before: Option<&Inline>, after: Option<&Inline>, out: &mut String) {
        // what comes after the text: a character, or unknown (`None`); a
        // block's end is as a line's
        let end_of_block = after.is_none() && self.inline_depth <= 1;
        // a word right after emphasis whose text ends in punctuation or a
        // space (as written): its first character as an entity (`push_emph`)
        let start_entity = matches!(before, Some(Inline::Emph(_) | Inline::Strong(_)))
            && is_word(s.chars().next())
            && out.chars().next_back().is_some_and(|c| {
                let inner = out.trim_end_matches(|x| self.same_run(c, x));
                // (nor can `_` close inside one)
                self.mixed && c == '_' || !is_word(inner.chars().next_back())
            })
            // (nor does a quotation end right before a word)
            || matches!(before, Some(Inline::Quoted(_)))
                && self.ext.has(Extension::Smart)
                && is_word(s.chars().next());
        // (an inline after the text that is not a space or a line ending
        // is written beginning with a character that is not whitespace)
        let inline_after = matches!(after, Some(x)
            if !matches!(x, Inline::Space | Inline::SoftBreak | Inline::LineBreak));
        let after = match after {
            None if end_of_block => Some('\n'),
            Some(Inline::Space) => Some(' '),
            Some(Inline::SoftBreak | Inline::LineBreak) => Some('\n'),
            Some(Inline::Str(t)) => t.chars().next(),
            Some(Inline::Link(_) | Inline::Span(_) | Inline::Note(_)) => Some('['),
            Some(Inline::Image(_)) => Some('!'),
            Some(Inline::Code(_)) => Some('`'),
            Some(Inline::Quoted(q)) if q.quote_type == QuoteType::SingleQuote => Some('\''),
            Some(Inline::Quoted(_)) => Some('"'),
            Some(Inline::Emph(_) | Inline::Strong(_)) => Some('*'),
            Some(Inline::Strikeout(_) | Inline::Subscript(_)) => Some('~'),
            Some(Inline::Superscript(_)) => Some('^'),
            _ => None,
        };
        let after_math =
            matches!(before, Some(Inline::Math(m)) if m.math_type == MathType::InlineMath);
        // (nearly every word: letters, digits and other characters that no
        // rule below escapes or writes otherwise, as it is)
        if !(after_math && s.starts_with(|c: char| c.is_ascii_digit()))
            && !start_entity
            && s.bytes().all(|b| b.is_ascii_alphanumeric() || b >= 0x80)
            && (s.is_ascii() || !s.chars().any(crate::scan::is_unicode_space))
            && !(self.ext.has(Extension::Smart) && s.contains(SMART_CHARS))
        {
            out.push_str(s);
            return;
        }
        let chars: Vec<char> = s.chars().collect();
        let mut prev: Option<char> = None;
        let backslash_math = self.ext.has(Extension::TexMathSingleBackslash)
            || self.ext.has(Extension::TexMathDoubleBackslash);
        let single_backslash_math = self.ext.has(Extension::TexMathSingleBackslash);
        // (found once: a long run of `{` or `#` is not read again at each)
        let last_brace = chars.iter().rposition(|&x| x == '}');
        let hashes = chars.iter().rposition(|&x| x != '#').map_or(0, |k| k + 1);
        for (i, &c) in chars.iter().enumerate() {
            let next = chars.get(i + 1).copied().or(after);
            // `$x$5` is no math: the digit as an entity
            if after_math && prev.is_none() && c.is_ascii_digit() {
                prev = Some(c);
                out.push_str(&format!("&#{};", c as u32));
                continue;
            }
            if start_entity && i == 0 {
                prev = Some(c);
                out.push_str(&format!("&#{};", c as u32));
                continue;
            }
            let after_backslash = prev.replace(c) == Some('\\');
            // `\(` would open math (its backslash escaped or not), and so
            // would an escaped `(`: an entity
            if (backslash_math && after_backslash || single_backslash_math)
                && matches!(c, '(' | ')' | '[' | ']')
            {
                out.push_str(&format!("&#{};", c as u32));
                continue;
            }
            // pfm: a space or line ending in a word (an entity's) as an
            // entity again
            if self.ext.is_pfm() && matches!(c, ' ' | '\t' | '\n' | '\r') {
                out.push_str(&format!("&#{};", c as u32));
                continue;
            }
            // a no-break space as `\ ` where that reads as one
            // (escaped_spaces; Kolen, 2026-12-19), with the text's own
            // character after it on the line: not at a line's or a block's
            // end, where an editor's stripping of trailing spaces would
            // leave a backslash (a line break), nor before a space, which
            // wrapping may make a line's end, nor at the end of an inline's
            // text (its closing delimiter's flanking would see the space;
            // before another inline it is written), nor at a pipe
            // table cell's end (the cell is trimmed before it is read)
            if c == '\u{a0}'
                && self.ext.escapes_space()
                && (i + 1 == chars.len() && inline_after
                    || next.is_some_and(|n| !n.is_whitespace() || n == '\u{a0}'))
            {
                out.push_str("\\ ");
                continue;
            }
            // another no-break space as an entity, which is seen; every
            // other Unicode space (an ideographic one, a thin one) as it is,
            // but where the text did not read back: an entity does not stop
            // emphasis or quotes from flanking
            if c == '\u{a0}' {
                out.push_str("&nbsp;");
                continue;
            }
            if self.generous && !c.is_ascii() && crate::scan::is_unicode_space(c) {
                out.push_str(&format!("&#x{:X};", c as u32));
                continue;
            }
            // with smart, its characters as the ASCII that reads back as them
            if self.ext.has(Extension::Smart)
                && !self.generous
                && SMART_CHARS.contains(&c)
                && let Some(a) = self.smart_ascii(c, out, next)
            {
                out.push_str(a);
                continue;
            }
            let escape = if self.generous {
                c.is_ascii_punctuation()
                    && (!matches!(c, ',' | ';' | '?' | '%' | '/') || (c == ';' && self.in_cite))
            } else {
                let rest = Rest {
                    chars: &chars[i + 1..],
                    brace: last_brace.is_some_and(|k| k > i),
                    hashes: hashes <= i + 1,
                    after,
                };
                c.is_ascii_punctuation() && self.needs_escape(c, out, next, rest)
            };
            if escape {
                out.push('\\');
            }
            out.push(c);
        }
    }

    /// With smart: the ASCII that reads back as `c` (an apostrophe, a dash,
    /// an ellipsis) written after `out` and before `next`, where nothing
    /// around it would join it or read it otherwise; else `None` (the
    /// character itself is written). pandoc's writers write the ASCII too.
    fn smart_ascii(&self, c: char, out: &str, next: Option<char>) -> Option<&'static str> {
        let prev = out.chars().next_back();
        // (a dash at a line's start could be a list's marker, a rule or a
        // setext heading's line; only the spaces at the end are looked at,
        // so that a long line is not scanned again at each character)
        let line_start = match out.trim_end_matches(' ').chars().next_back() {
            None => !out.is_empty() || self.inline_depth <= 1,
            Some(c) => c == '\n',
        };
        let alnum = |x: Option<char>| x.is_some_and(char::is_alphanumeric);
        match c {
            // (between letters an apostrophe opens nothing, but could close
            // a single quotation it is in)
            '\u{2019}' if alnum(prev) && alnum(next) && self.single_quotes == 0 => Some("'"),
            '\u{2013}' | '\u{2014}'
                if !line_start
                    && prev != Some('-')
                    && next.is_some_and(|n| !matches!(n, '-' | '@' | '\u{2013}' | '\u{2014}')) =>
            {
                Some(if c == '\u{2013}' { "--" } else { "---" })
            }
            '\u{2026}' if prev != Some('.') && next.is_some_and(|n| n != '.') => Some("..."),
            _ => None,
        }
    }

    /// Could a `[` before `rest` (then `after`) begin something but text: a
    /// link, an image, a span, a citation, a note, a task's box, a
    /// reference definition, a heading's reference? Not if its `]` is in
    /// the text, with plain text inside and nothing that continues a link
    /// after it.
    fn bracket_may_mean(&self, rest: &[char], after: Option<char>) -> bool {
        let Some(k) = rest.iter().position(|&x| x == ']' || x == '[') else {
            return true;
        };
        if rest[k] == '[' {
            return true;
        }
        let inside: String = rest[..k].iter().collect();
        let follow = rest
            .get(k + 1)
            .copied()
            .or(if k + 1 == rest.len() { after } else { None });
        inside.is_empty()
            || inside.starts_with(['^', '-', ' ', '_'])
            || inside.contains(['@', '`', '\\', '<', '$'])
            || matches!(inside.as_str(), "x" | "X")
            || follow.is_none_or(|f| matches!(f, '(' | '[' | '{' | ':'))
            || self.ext.has(Extension::ImplicitHeaderReferences)
                && self
                    .headings
                    .contains(&crate::scan::normalize_label(&inside))
    }

    /// Would `c`, written after `out` and before `next` (`None`: not
    /// known; `rest` is the rest of its text), mean something but text? For pfm and pandoc's
    /// markdown, with the writer's extensions. What it misses,
    /// `block_inlines` catches (the text does not read back: it is written
    /// again, escaped generously).
    fn needs_escape(&self, c: char, out: &str, next: Option<char>, rest: Rest) -> bool {
        let Rest {
            chars: rest,
            brace,
            hashes,
            after,
        } = rest;
        let has = |e| self.ext.has(e);
        let prev = out.chars().next_back();
        // (an escaped `-` before is no part of a dash)
        let dash = prev == Some('-') && !odd_backslashes(&out[..out.len() - 1]);
        let ws = |x: Option<char>| x.is_some_and(char::is_whitespace);
        let alnum = |x: Option<char>| x.is_some_and(char::is_alphanumeric);
        // the line so far (an empty `out` may be a line's start)
        let mut from = out.len().saturating_sub(16);
        while !out.is_char_boundary(from) {
            from -= 1;
        }
        let tail = &out[from..];
        let line = match tail.rfind('\n') {
            Some(k) => Some(&tail[k + 1..]),
            None if from == 0 => Some(tail),
            None => None,
        };
        // (a new line in the text of an inline is a line's start; the start
        // of an inline's text is not, nor is a heading's or a cell's)
        let at_line = matches!(self.place, Place::Paragraph | Place::Caption)
            && (tail.contains('\n') || self.inline_depth <= 1);
        let line = line.filter(|_| at_line).map(str::trim_start);
        let line_start = line.is_some_and(str::is_empty);
        let block_start = line_start && self.at_block_start;
        // the end of a line's word: what a marker needs after it
        let word_ends = |x: Option<char>| x.is_none_or(|x| matches!(x, ' ' | '\t' | '\n'));
        // a list marker's number or letter so far (`1`, `a`, `iv`, `#`),
        // and the marker's end after it
        let marker = word_ends(next)
            && line.is_some_and(|l| {
                let l = l.trim_start_matches('(');
                !l.is_empty()
                    && (l.chars().all(|c| c.is_ascii_digit())
                        || l == "#"
                        // (`A.` is one before two spaces only)
                        || l.chars().count() == 1
                            && l.chars().all(|x| {
                                x.is_ascii_lowercase()
                                    || x.is_ascii_uppercase() && (c == ')' || next != Some(' '))
                            })
                        || l.chars().all(|c| "ivxlcdm".contains(c))
                        || l.chars().all(|c| "IVXLCDM".contains(c)) && (c == ')' || next != Some(' ')))
            })
            // (a list ends a paragraph only if it starts at 1)
            && (!tail.contains('\n')
                || line.is_some_and(|l| matches!(l.trim_start_matches('('), "1" | "#")));
        // between spaces, a delimiter can neither open nor close
        let spaced = ws(prev) && ws(next);
        // what the text read back shows by itself: a delimiter that pairs
        // with nothing needs no escape
        if self.lean {
            match c {
                '`' | '*' | '_' | '^' | '$' | '<' | ']' | '!' => return false,
                // (in an item a line block or a table may be right before)
                '|' if self.in_table == 0 && !self.after_rows => {
                    return block_start && self.item_depth > 0 && self.ext.is_pfm();
                }
                '{' if !block_start && !brace => return false,
                // (a task's box: its item is not read here)
                '[' => {
                    let task = match rest {
                        [] => next == Some(' '),
                        [' ' | 'x' | 'X', ']', ..] => true,
                        _ => false,
                    };
                    return block_start && task;
                }
                _ => {}
            }
        }
        match c {
            // (pfm, or all_symbols_escapable: before a space or a line
            // ending too, a no-break space or a line break)
            '\\' => !next.is_some_and(|n| {
                n.is_whitespace() && !(self.ext.is_pfm() || has(Extension::AllSymbolsEscapable))
                    || n.is_alphanumeric() && !has(Extension::RawTex)
            }),
            '`' => true,
            '[' => self.bracket_depth > 0 || self.bracket_may_mean(rest, after),
            ']' => self.bracket_depth > 0,
            // (a table's or a line block's; CommonMark without
            // pipe_tables reads a `|` as text: a table written there is
            // text, which then writes back the same)
            // (in the CommonMark flavours' pipe tables every `|` of a
            // cell's text is escaped after, code's and links' too)
            '|' if self.after_rows && self.in_table == 0 && self.place != Place::Cell => true,
            '|' if self.ext.is_pfm() => self.in_table > 0 || line_start,
            '|' => line_start && self.in_table == 0 && has(Extension::PipeTables),
            // attributes: after code, a link, an image, a span or other
            // attributes, at a heading's end, or a line's start; with
            // commonmark_x's `attributes`, after anything, unless the
            // braces in this text are plainly not attributes
            '{' if has(Extension::Attributes) => !braces_are_text(rest),
            // (gfm and commonmark read attributes nowhere)
            '{' if ![
                Extension::HeaderAttributes,
                Extension::InlineCodeAttributes,
                Extension::LinkAttributes,
                Extension::BracketedSpans,
                Extension::RawAttribute,
            ]
            .into_iter()
            .any(has) =>
            {
                false
            }
            '{' => prev.is_none_or(|p| p.is_whitespace() || "`])}".contains(p)),
            '*' => !spaced,
            '_' => !spaced && !(alnum(prev) && alnum(next)),
            '~' => {
                // (a definition's marker, as `:`)
                line_start
                    && has(Extension::DefinitionLists)
                    && next.is_some_and(char::is_whitespace)
                    || !self.lean
                        && self.tildes > 1
                        && (line_start
                            || (has(Extension::Strikeout) || has(Extension::Subscript)) && !spaced)
            }
            '^' => {
                has(Extension::InlineNotes) && next == Some('[')
                    || self.carets > 1 && has(Extension::Superscript) && !spaced
                    // (`[^1]`: a note's reference, where the writer writes
                    // a note `1`)
                    || has(Extension::Footnotes) && prev == Some('[') && !out.ends_with("\\[")
            }
            '$' => has(Extension::TexMathDollars) && self.dollars > 1,
            '<' => !next.is_some_and(|n| n.is_whitespace() || n.is_ascii_digit() || n == '='),
            // an entity: `&`, a name or `#` and digits, `;`
            '&' => {
                let k = rest
                    .iter()
                    .position(|&x| !(x.is_ascii_alphanumeric() || x == '#'));
                match k {
                    Some(0) => false,
                    Some(k) => rest[k] == ';',
                    None => after.is_none_or(|a| a == ';' || a.is_ascii_alphanumeric()),
                }
            }
            '\'' | '"' => has(Extension::Smart),
            '.' => {
                marker
                    // an ellipsis: three dots or more
                    || has(Extension::Smart) && {
                        // (three are enough to know)
                        let dots = out.bytes().rev().take(3).take_while(|&x| x == b'.').count();
                        // (the first of them escaped is none of it)
                        let before = dots
                            - usize::from(dots > 0 && odd_backslashes(&out[..out.len() - dots]));
                        let after = rest.iter().take(2).take_while(|&&x| x == '.').count();
                        before + 1 + after >= 3
                    }
            }
            ')' => marker,
            // `(@)`, `(a)`: a list marker
            '(' => {
                line_start && {
                    let k = rest.iter().position(|&x| x == ')');
                    k.is_some_and(|k| {
                        let l = &rest[..k];
                        (matches!(l, ['@', ..] | ['#'])
                            || l.iter().all(char::is_ascii_digit)
                            || l.len() == 1 && l[0].is_ascii_alphabetic()
                            || l.iter().all(|x| "ivxlcdm".contains(*x))
                            || l.iter().all(|x| "IVXLCDM".contains(*x)))
                            && rest.get(k + 1).is_none_or(|x| x.is_whitespace())
                    })
                }
            }
            // a bullet, a rule, a setext heading's line or a table's; a dash
            '-' => {
                line_start && (word_ends(next) || matches!(next, Some('-' | '|' | ':')))
                    || has(Extension::Smart) && (dash || next == Some('-'))
                    || has(Extension::Citations) && next == Some('@')
            }
            '=' => {
                line_start && rest.iter().all(|&x| x == '=') && word_ends(after)
                    || has(Extension::Mark) && (prev == Some('=') || next == Some('='))
            }
            '+' => line_start && (word_ends(next) || matches!(next, Some('-' | '=' | ':'))),
            '>' => line_start,
            // a definition, a caption, a fenced div; an emoji
            ':' => {
                line_start && !next.is_some_and(char::is_alphanumeric)
                    || has(Extension::Emoji) && opens_emoji(rest, after)
                    // (`Table:` or `table:` first on a line: a caption)
                    || self.by_table
                        && line.is_some_and(|l| matches!(l.trim_start(), "Table" | "table"))
            }
            // a heading's hashes, before its text and (closing) after it
            '#' => {
                let ends = || {
                    let k = rest.iter().take_while(|&&x| x == '#').count();
                    word_ends(rest.get(k).copied().or(after))
                };
                line_start && (ends() || matches!(next, Some('.' | ')')))
                    || self.place == Place::Heading
                        && hashes
                        && after == Some('\n')
                        && prev.is_none_or(|p| p.is_whitespace() || p == '#')
            }
            '@' => {
                (has(Extension::Citations) || has(Extension::ExampleLists))
                    && !alnum(prev)
                    && next.is_none_or(|n| n.is_alphanumeric() || matches!(n, '_' | '{'))
            }
            // an image's `![` (a `[` in the text is escaped itself)
            '!' => rest.is_empty() && next.is_none_or(|n| n == '['),
            _ => false,
        }
    }

    // ------------------------------------------------------- citations

    /// A citation: its text as it was (a `Cite`'s content is its source
    /// text), if that reads back as the same; else made from the
    /// citations, as pandoc's writer does.
    fn cite(&mut self, c: &panir::Cite, out: &mut String) {
        // (its text as it is, where it reads back alone; not with `[^1]`,
        // which a note the writer numbers could make a reference)
        if let Some(v) = plain_text(&c.content)
            && !(self.ext.has(Extension::Footnotes) && has_number_note_label(&v))
            && (self.labels.notes.is_empty() || !v.contains("[^"))
        {
            if self.cite_reads_back(&v, c) {
                out.push_str(&v);
                return;
            }
            // `-@key`'s text is `@key`
            let v = format!("-{v}");
            if self.cite_reads_back(&v, c) {
                out.push_str(&v);
                return;
            }
        }
        let saved = std::mem::replace(&mut self.in_cite, true);
        let item = |w: &mut Self, x: &panir::Citation| {
            let mut s = w.inline_seq(&x.prefix);
            if !s.is_empty() {
                s.push(' ');
            }
            if x.mode == panir::CitationMode::SuppressAuthor {
                s.push('-');
            }
            s.push_str(&cite_key(&x.id));
            s.push_str(&w.inline_seq(&x.suffix));
            s
        };
        let text = match c.citations.split_first() {
            Some((first, rest)) if first.mode == panir::CitationMode::AuthorInText => {
                let mut s = cite_key(&first.id);
                let suffix = self.inline_seq(&first.suffix);
                let rest: Vec<String> = rest.iter().map(|x| item(self, x)).collect();
                if !suffix.is_empty() || !rest.is_empty() {
                    s.push_str(" [");
                    s.push_str(suffix.trim_start());
                    for (i, r) in rest.iter().enumerate() {
                        if i > 0 || !suffix.is_empty() {
                            s.push_str("; ");
                        }
                        s.push_str(r);
                    }
                    s.push(']');
                }
                s
            }
            _ => {
                let items: Vec<String> = c.citations.iter().map(|x| item(self, x)).collect();
                format!("[{}]", items.join("; "))
            }
        };
        self.in_cite = saved;
        out.push_str(&text);
    }

    /// Raw text (or a raw code span) as written in a paragraph: with
    /// `indent_lines` (the retry where a block did not read back), its
    /// later lines, and its first at a line's start, indented four spaces,
    /// so that none can begin a block (a fence, a heading...); the
    /// paragraph's reading takes them off again (pfm keeps a raw code
    /// span's line endings, as commonmark_x).
    fn raw_lines(&self, text: &str, line_start: bool) -> String {
        if !(self.indent_lines && self.ext.is_pfm()) {
            return text.to_owned();
        }
        let lead = if line_start { "    " } else { "" };
        format!("{lead}{}", text.replace('\n', "\n    "))
    }

    /// Does `text`, alone, read as this citation (note numbers aside)?
    fn cite_reads_back(&self, text: &str, c: &panir::Cite) -> bool {
        let doc = crate::parse_with(
            text,
            &reread_options(self.ext.without(Extension::YamlMetadataBlock)),
        );
        let [Block::Para(xs)] = doc.blocks.as_slice() else {
            return false;
        };
        let [Inline::Cite(d)] = xs.as_slice() else {
            return false;
        };
        // (the citations in its prefixes and suffixes too: `[@c, and @d]`)
        struct Strip;
        impl panir::VisitMut for Strip {
            fn visit_inline(&mut self, x: &mut Inline) {
                if let Inline::Cite(c) = x {
                    for k in &mut c.citations {
                        k.note_num = 0;
                    }
                }
                panir::walk_inline(self, x);
            }
        }
        let strip = |c: &panir::Cite| {
            let mut x = Inline::Cite(Box::new(c.clone()));
            panir::VisitMut::visit_inline(&mut Strip, &mut x);
            x
        };
        strip(d) == strip(c)
    }

    // ------------------------------------------------------------ YAML

    fn yaml_map(&mut self, m: &Meta, level: usize, out: &mut String) {
        let pad = "  ".repeat(level);
        for (k, v) in m {
            out.push_str(&pad);
            out.push_str(&yaml_scalar(k));
            out.push(':');
            self.yaml_value(v, level, out);
        }
    }

    /// After `key:` or `-`: the value, and its line ending.
    fn yaml_value(&mut self, v: &MetaValue, level: usize, out: &mut String) {
        let pad = "  ".repeat(level + 1);
        match v {
            MetaValue::MetaString(s) if s.is_empty() => out.push_str(" null\n"),
            MetaValue::MetaString(s) => {
                // a string is read as markdown: escape it as text
                let mut t = String::new();
                let saved = std::mem::replace(&mut self.generous, true);
                self.text(s, None, None, &mut t);
                self.generous = saved;
                out.push(' ');
                out.push_str(&yaml_scalar(&t));
                out.push('\n');
            }
            MetaValue::MetaBool(b) => out.push_str(if *b { " true\n" } else { " false\n" }),
            MetaValue::MetaInlines(xs) => {
                // (read as a paragraph: written as one, with its retries,
                // a later line indented where it would begin a block)
                let t = self.block_inlines(xs);
                out.push(' ');
                out.push_str(&yaml_scalar(&t));
                out.push('\n');
            }
            MetaValue::MetaBlocks(bs) => {
                let t = self.blocks(bs, false);
                out.push_str(" |\n");
                for line in t.split('\n') {
                    if !line.is_empty() {
                        out.push_str(&pad);
                        out.push_str(line);
                    }
                    out.push('\n');
                }
            }
            MetaValue::MetaList(xs) => {
                if xs.is_empty() {
                    out.push_str(" []\n");
                    return;
                }
                out.push('\n');
                for x in xs {
                    out.push_str(&pad);
                    out.push('-');
                    self.yaml_value(x, level + 1, out);
                }
            }
            MetaValue::MetaMap(m) => {
                if m.is_empty() {
                    out.push_str(" {}\n");
                    return;
                }
                out.push('\n');
                self.yaml_map(m, level + 1, out);
            }
        }
    }
}

/// Would a list of `b` right after a list of `a` be read as the same list?
/// (`hash`: the second is written with `#` markers, which go on any
/// ordered list of their delimiter.)
fn lists_would_merge(a: &panir::ListAttributes, b: &panir::ListAttributes, hash: bool) -> bool {
    use ListNumberStyle::*;
    let delim = |d: &ListNumberDelim| match d {
        ListNumberDelim::DefaultDelim | ListNumberDelim::Period => 0,
        ListNumberDelim::OneParen => 1,
        ListNumberDelim::TwoParens => 2,
    };
    let style = |s: &ListNumberStyle| match s {
        DefaultStyle | Example | Decimal => 0,
        LowerAlpha => 1,
        UpperAlpha => 2,
        LowerRoman => 3,
        UpperRoman => 4,
    };
    let single_roman = matches!(b.start, 1 | 5 | 10 | 50 | 100 | 500 | 1000);
    delim(&a.delimiter) == delim(&b.delimiter)
        && (hash
            || style(&a.style) == style(&b.style)
            || (single_roman
                && matches!(
                    (style(&a.style), style(&b.style)),
                    (1, 3) | (3, 1) | (2, 4) | (4, 2)
                )))
}

/// Does it start or end with a space or a line ending (which `^[...]`
/// keeps)?
fn edge_space(xs: &[Inline]) -> bool {
    let sp = |x: Option<&Inline>| matches!(x, Some(Inline::Space | Inline::SoftBreak));
    sp(xs.first()) || sp(xs.last())
}

/// Is there a note in it (at any depth)?
/// Is there raw TeX among these inlines, at any depth?
fn has_raw_tex(xs: &[Inline]) -> bool {
    struct V(bool);
    impl panir::Visit for V {
        fn visit_inline(&mut self, x: &Inline) {
            if matches!(x, Inline::RawInline(r) if matches!(r.format.as_str(), "tex" | "latex")) {
                self.0 = true;
            } else if !self.0 {
                panir::walk_inline_ref(self, x);
            }
        }
    }
    let mut v = V(false);
    panir::Visit::visit_inlines(&mut v, xs);
    v.0
}

fn has_note(x: &Inline) -> bool {
    struct V(bool);
    impl panir::Visit for V {
        fn visit_inline(&mut self, x: &Inline) {
            if matches!(x, Inline::Note(_)) {
                self.0 = true;
            } else if !self.0 {
                panir::walk_inline_ref(self, x);
            }
        }
    }
    let mut v = V(false);
    panir::Visit::visit_inline(&mut v, x);
    v.0
}

/// How many `Emph` and `Strong` there are, at any depth.
fn emph_count(xs: &[Inline]) -> usize {
    xs.iter()
        .map(|x| match x {
            Inline::Emph(c) | Inline::Strong(c) => 1 + emph_count(c),
            Inline::Link(l) => emph_count(&l.content),
            Inline::Image(i) => emph_count(&i.content),
            Inline::Span(s) => emph_count(&s.content),
            Inline::Quoted(q) => emph_count(&q.content),
            Inline::Strikeout(c) | Inline::Superscript(c) | Inline::Subscript(c) => emph_count(c),
            _ => 0,
        })
        .sum()
}

fn has_emphasis(x: &Inline) -> bool {
    match x {
        Inline::Emph(_) | Inline::Strong(_) => true,
        Inline::Link(l) => l.content.iter().any(has_emphasis),
        Inline::Image(i) => i.content.iter().any(has_emphasis),
        Inline::Span(s) => s.content.iter().any(has_emphasis),
        Inline::Quoted(q) => q.content.iter().any(has_emphasis),
        Inline::Strikeout(c) | Inline::Superscript(c) | Inline::Subscript(c) => {
            c.iter().any(has_emphasis)
        }
        _ => false,
    }
}

/// Is `c` neither whitespace nor punctuation to a delimiter's flanking?
fn is_word(c: Option<char>) -> bool {
    crate::scan::flank_class(c) == crate::scan::CharClass::Word
}

/// How many `~`, `^` and `$` the text of these inlines has (in `Str`s, at any
/// depth, and a note's reference).
fn count_in_text(xs: &[Inline]) -> (usize, usize, usize) {
    struct V(usize, usize, usize);
    impl panir::Visit for V {
        fn visit_inline(&mut self, x: &Inline) {
            match x {
                Inline::Str(s) => {
                    for b in s.bytes() {
                        match b {
                            b'~' => self.0 += 1,
                            b'^' => self.1 += 1,
                            b'$' => self.2 += 1,
                            _ => {}
                        }
                    }
                }
                // written `[^1]` or `^[...]`
                Inline::Note(_) => self.1 += 1,
                _ => {}
            }
            panir::walk_inline_ref(self, x);
        }
    }
    let mut v = V(0, 0, 0);
    panir::Visit::visit_inlines(&mut v, xs);
    (v.0, v.1, v.2)
}

/// ASCII letters, digits and commas, a space between two words at most.
fn words_alone(xs: &[Inline]) -> bool {
    let mut word = false;
    xs.iter().all(|x| match x {
        Inline::Str(s) => {
            word = true;
            !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b',')
        }
        Inline::Space => std::mem::replace(&mut word, false),
        _ => false,
    }) && word
}

/// An example's label in its marker, `(@label)`, `@label.` or `@label)`.
fn marker_label(marker: &str) -> Option<&str> {
    let label = marker.trim_start_matches('(').strip_prefix('@')?;
    label.strip_suffix([')', '.']).filter(|l| !l.is_empty())
}

/// How many notes a document has.
fn count_notes(doc: &Pandoc) -> usize {
    struct V(usize);
    impl panir::Visit for V {
        fn visit_inline(&mut self, x: &Inline) {
            self.0 += usize::from(matches!(x, Inline::Note(_)));
            panir::walk_inline_ref(self, x);
        }
    }
    let mut v = V(0);
    panir::Visit::visit_pandoc(&mut v, doc);
    v.0
}

/// The texts of a document's headings, as reference labels.
fn heading_labels(doc: &Pandoc) -> std::collections::HashSet<String> {
    struct V(std::collections::HashSet<String>);
    impl panir::Visit for V {
        fn visit_block(&mut self, b: &Block) {
            if let Block::Header(h) = b {
                self.0
                    .insert(crate::scan::normalize_label(&crate::html::inline_text(
                        &h.content,
                    )));
            }
            panir::walk_block_ref(self, b);
        }
        // (no headings in inlines but notes')
        fn visit_inline(&mut self, x: &Inline) {
            if let Inline::Note(bs) = x {
                panir::Visit::visit_blocks(self, bs);
            }
        }
    }
    let mut v = V(std::collections::HashSet::new());
    panir::Visit::visit_blocks(&mut v, &doc.blocks);
    v.0
}

/// pfm's example lists (example_lists), written so that the text reads
/// back with each list's start: each item's marker, by the list (its
/// address), and where the definitions of the notes that hold examples
/// go, by the note (its blocks' address): before which top-level block.
///
/// The reader numbers examples one after another in the order the text is
/// read: `(@)` and a new label take the next number; `(#)` (`#.`, `#)`)
/// in an example list, and a label used before, take none; a list's start
/// is its first item's number. The AST keeps the starts only, so the
/// writer chooses each item's marker: a first item `(@)` where its start
/// is the next number, else a label used before (the item that took its
/// number is given it); the others `(@)` while the count is short of
/// what the lists after need, then `(#)`.
///
/// The order is the written text's: the top-level blocks, each note's
/// definition among them, the notes' notes before them; each metadata
/// value and each grid table cell apart, as the reader reads them
/// (DEVIATIONS.md, 65). A note's definition is written
/// at the end, unless it holds examples: then before the first top-level
/// block whose first example list starts above its first one (where the
/// reader met it, as near as the starts tell). Two passes over the items,
/// one back (what each point needs the count to be at least) and one
/// forward, and a search per note: linear but for the search's logarithm.
///
/// A start that no text gives (lower than 1, or above the next number,
/// with no item before that could have counted) is written as near as it
/// goes: such an AST is not one the reader makes.
fn example_plan(
    doc: &Pandoc,
    typed: &std::collections::HashMap<(usize, usize), String>,
) -> ExamplePlan {
    use std::collections::{HashMap, HashSet};
    type Items = Vec<(usize, usize)>;
    /// An item, in the order read: its list, and its place in the list.
    struct Walk<'a> {
        lists: Vec<&'a panir::OrderedList>,
        items: Items,
        /// notes met, whose definitions come after
        notes: Vec<&'a [Block]>,
        /// citations' keys (a label must be none of them)
        keys: HashSet<String>,
        /// the items of texts read apart: grid table cells
        cells: Vec<Items>,
    }
    impl<'a> Walk<'a> {
        fn blocks(&mut self, bs: &'a [Block]) {
            for b in bs {
                match b {
                    Block::Plain(xs) | Block::Para(xs) => self.inlines(xs),
                    Block::Header(h) => self.inlines(&h.content),
                    Block::LineBlock(ls) => ls.iter().for_each(|l| self.inlines(l)),
                    Block::BlockQuote(bs) => self.blocks(bs),
                    Block::Div(d) => self.blocks(&d.content),
                    Block::BulletList(items) => items.iter().for_each(|i| self.blocks(i)),
                    Block::OrderedList(l) => {
                        let k = self.lists.len();
                        let example = l.list_attributes.style == ListNumberStyle::Example;
                        if example {
                            self.lists.push(l);
                        }
                        for (n, i) in l.content.iter().enumerate() {
                            if example {
                                self.items.push((k, n));
                            }
                            self.blocks(i);
                        }
                    }
                    Block::DefinitionList(items) => {
                        for (t, defs) in items {
                            self.inlines(t);
                            defs.iter().for_each(|d| self.blocks(d));
                        }
                    }
                    Block::Figure(f) => {
                        self.blocks(&f.content);
                        self.blocks(&f.caption.content);
                    }
                    Block::Table(t) => {
                        let rows = t
                            .head
                            .rows
                            .iter()
                            .chain(t.bodies.iter().flat_map(|b| b.head.iter().chain(&b.body)))
                            .chain(&t.foot.rows);
                        // (a cell is read apart: its examples are its own)
                        for c in rows.flat_map(|r| &r.cells) {
                            let items = std::mem::take(&mut self.items);
                            self.blocks(&c.content);
                            let own = std::mem::replace(&mut self.items, items);
                            self.cells.push(own);
                        }
                        self.blocks(&t.caption.content);
                    }
                    Block::CodeBlock(_) | Block::RawBlock(_) | Block::HorizontalRule => {}
                }
            }
        }
        fn inlines(&mut self, xs: &'a [Inline]) {
            for x in xs {
                match x {
                    Inline::Emph(c)
                    | Inline::Underline(c)
                    | Inline::Strong(c)
                    | Inline::Strikeout(c)
                    | Inline::Superscript(c)
                    | Inline::Subscript(c)
                    | Inline::SmallCaps(c) => self.inlines(c),
                    Inline::Quoted(q) => self.inlines(&q.content),
                    Inline::Cite(c) => {
                        for x in &c.citations {
                            self.keys.insert(x.id.to_string());
                            self.inlines(&x.prefix);
                            self.inlines(&x.suffix);
                        }
                    }
                    Inline::Link(l) => self.inlines(&l.content),
                    Inline::Image(i) => self.inlines(&i.content),
                    Inline::Span(s) => self.inlines(&s.content),
                    Inline::Note(bs) => self.notes.push(bs),
                    _ => {}
                }
            }
        }
        /// The notes met since `from`, each after the notes in it, as
        /// written: each note's address and its own items.
        fn notes(&mut self, from: usize, out: &mut Vec<(usize, Items)>) {
            let notes = self.notes.split_off(from);
            for bs in notes {
                let (items, at) = (std::mem::take(&mut self.items), self.notes.len());
                self.blocks(bs);
                let own = std::mem::replace(&mut self.items, items);
                self.notes(at, out);
                out.push((bs.as_ptr() as usize, own));
            }
        }
    }
    /// The items of one text read apart, from a walk over all of it.
    fn text(w: &mut Walk) -> Items {
        let mut notes = Vec::new();
        w.notes(0, &mut notes);
        let mut items = std::mem::take(&mut w.items);
        notes.into_iter().for_each(|(_, own)| items.extend(own));
        items
    }
    fn meta<'a>(v: &'a MetaValue, w: &mut Walk<'a>, texts: &mut Vec<Items>) {
        match v {
            MetaValue::MetaMap(m) => m.values().for_each(|v| meta(v, w, texts)),
            MetaValue::MetaList(vs) => vs.iter().for_each(|v| meta(v, w, texts)),
            MetaValue::MetaBlocks(bs) => {
                w.blocks(bs);
                texts.push(text(w));
            }
            MetaValue::MetaInlines(xs) => {
                w.inlines(xs);
                texts.push(text(w));
            }
            _ => {}
        }
    }
    let mut texts = Vec::new();
    let mut w = Walk {
        lists: Vec::new(),
        items: Vec::new(),
        notes: Vec::new(),
        keys: HashSet::new(),
        cells: Vec::new(),
    };
    doc.meta.values().for_each(|v| meta(v, &mut w, &mut texts));
    // the body: each top-level block's items, and the notes' definitions
    // among them
    let mut ends = Vec::with_capacity(doc.blocks.len());
    for b in &doc.blocks {
        w.blocks(std::slice::from_ref(b));
        ends.push(w.items.len());
    }
    let body = std::mem::take(&mut w.items);
    let mut notes = Vec::new();
    w.notes(0, &mut notes);
    let lists = w.lists;
    let start = |k: usize| lists[k].list_attributes.start;
    // back: `need[j]`, the least count before item j that leaves every
    // start after it possible; `target[j]`, the count that the items
    // before the next first item aim at (its start less one, where a
    // `(@)` can begin it)
    let back = |items: &[(usize, usize)]| {
        let mut need = vec![i64::MIN; items.len() + 1];
        let mut target = vec![i64::MAX; items.len() + 1];
        for (j, &(k, n)) in items.iter().enumerate().rev() {
            if n == 0 {
                let s = start(k);
                need[j] = if need[j + 1] <= s { s - 1 } else { need[j + 1] };
                target[j] = need[j];
            } else {
                need[j] = need[j + 1].saturating_sub(1);
                target[j] = target[j + 1];
            }
        }
        (need, target)
    };
    // the highest count items can reach from `count` (`fits`: if each
    // start can be read there, a first item's at most the next number)
    let reach = |items: &[(usize, usize)], count: i64| {
        items.iter().fold(count, |c, &(k, n)| match n {
            0 => c.max(start(k)),
            _ => c + 1,
        })
    };
    let fits = |items: &[(usize, usize)], count: Option<i64>| {
        items.iter().try_fold(count?, |c, &(k, n)| match n {
            0 if (1..=c + 1).contains(&start(k)) => Some(c.max(start(k))),
            0 => None,
            _ => Some(c + 1),
        })
    };
    // the notes that hold examples, in the order of their starts: at the
    // end, where they can all be read there; else, block by block, a note
    // goes where its start is the next number, and the others (their
    // first item a label used again) where the next block cannot be read
    // without the count they add
    // (each with the least count it can be read from: `need`'s first, a
    // block's or a note's checked in one step)
    let mut notes: Vec<(i64, i64, usize, Items)> = notes
        .into_iter()
        .filter_map(|(note, own)| Some((start(own.first()?.0), back(&own).0[0], note, own)))
        .collect();
    notes.sort_by_key(|&(s, _, _, _)| s);
    let at_end = notes
        .iter()
        .fold(fits(&body, Some(0)), |c, (_, _, _, own)| fits(own, c))
        .is_some();
    let mut gaps = HashMap::new();
    let mut at: Vec<Vec<Items>> = vec![Vec::new(); ends.len() + 1];
    let mut notes = notes.into_iter().peekable();
    if !at_end {
        let (mut count, mut from) = (0, 0);
        let mut waiting = std::collections::VecDeque::new();
        for (g, &end) in ends.iter().enumerate() {
            let block = &body[from..end];
            from = end;
            // (before a block with examples: the others change no count)
            if block.is_empty() {
                continue;
            }
            let least = back(block).0[0];
            loop {
                let next = if let Some(n) = notes.next_if(|&(s, _, _, _)| s <= count + 1) {
                    if n.0 == count + 1 && count >= n.1 {
                        n
                    } else {
                        // (a lower start waits: a label reads it)
                        waiting.push_back(n);
                        continue;
                    }
                } else if count < least {
                    match waiting.pop_front() {
                        Some(n) if count >= n.1 => n,
                        Some(n) => {
                            waiting.push_front(n);
                            break;
                        }
                        None => break,
                    }
                } else {
                    break;
                };
                let (_, _, note, own) = next;
                count = reach(&own, count);
                gaps.insert(note, (g, gaps.len() as i64));
                at[g].push(own);
            }
            count = reach(block, count);
        }
        notes = waiting
            .into_iter()
            .chain(notes)
            .collect::<Vec<_>>()
            .into_iter()
            .peekable();
    }
    for (_, _, note, own) in notes {
        gaps.insert(note, (ends.len(), gaps.len() as i64));
        at[ends.len()].push(own);
    }
    let mut items = Vec::with_capacity(body.len());
    let mut from = 0;
    for (g, end) in ends.iter().enumerate() {
        std::mem::take(&mut at[g])
            .into_iter()
            .for_each(|own| items.extend(own));
        items.extend_from_slice(&body[from..*end]);
        from = *end;
    }
    std::mem::take(&mut at[ends.len()])
        .into_iter()
        .for_each(|own| items.extend(own));
    texts.push(items);
    let mut markers = HashMap::new();
    let mut all_labels = HashSet::new();
    let body_text = texts.len() - 1;
    texts.append(&mut w.cells);
    // source_syntax: the labels typed
    let typed = |k: usize, n: usize| {
        let list = lists[k] as *const panir::OrderedList as usize;
        typed.get(&(list, n))
    };
    for (text, items) in texts.into_iter().enumerate() {
        let (_, target) = back(&items);
        // forward: each item's number taken (0 for none), or the item
        // whose label it uses again
        let mut count: i64 = 0;
        let mut taker: Vec<usize> = Vec::new();
        let mut number = vec![0; items.len()];
        let mut again = vec![None; items.len()];
        let mut labelled = vec![false; items.len()];
        // (each typed label's first item)
        let mut typed_by: HashMap<&String, usize> = HashMap::new();
        for (j, &(k, n)) in items.iter().enumerate() {
            let s = lists[k].list_attributes.start;
            if n == 0 && s != count + 1 && (1..=count).contains(&s) {
                let t = taker[(s - 1) as usize];
                labelled[t] = true;
                again[j] = Some(t);
            } else if let Some(&t) = typed(k, n).and_then(|l| typed_by.get(l)) {
                again[j] = Some(t);
            } else if n == 0 || count < target[j + 1] || typed(k, n).is_some() {
                if let Some(l) = typed(k, n) {
                    typed_by.insert(l, j);
                }
                count += 1;
                taker.push(j);
                number[j] = count;
            }
        }
        let label = |t: usize| {
            let (k, n) = items[t];
            if let Some(l) = typed(k, n).filter(|l| typed_by.get(l) == Some(&t)) {
                return l.clone();
            }
            let mut name = number[t].to_string();
            while w.keys.contains(&name) || typed_by.contains_key(&name) {
                name.insert(0, 'x');
            }
            name
        };
        for (j, &(k, n)) in items.iter().enumerate() {
            let name = match again[j] {
                Some(t) => format!("@{}", label(t)),
                None if labelled[j] || typed(k, n).is_some_and(|l| typed_by.get(l) == Some(&j)) => {
                    format!("@{}", label(j))
                }
                None if number[j] > 0 => "@".to_owned(),
                None => "#".to_owned(),
            };
            let l = lists[k];
            let marker = match l.list_attributes.delimiter {
                ListNumberDelim::Period => format!("{name}."),
                ListNumberDelim::OneParen => format!("{name})"),
                _ => format!("({name})"),
            };
            markers
                .entry(l as *const panir::OrderedList as usize)
                .or_insert_with(|| vec![String::new(); l.content.len()])[n] = marker;
        }
        // (a grid table cell's and metadata's are not the document's)
        if text == body_text {
            all_labels.extend(typed_by.into_keys().cloned());
        }
    }
    ExamplePlan {
        markers,
        gaps,
        labels: all_labels,
        written: HashSet::new(),
    }
}

/// What `example_plan` decides.
#[derive(Default)]
struct ExamplePlan {
    /// source_syntax: the labels typed that the document's items have
    labels: std::collections::HashSet<String>,
    /// those of them whose items are written
    written: std::collections::HashSet<String>,
    /// each example list's items' markers, by the list's address
    markers: std::collections::HashMap<usize, Vec<String>>,
    /// for a note that holds examples, by its blocks' address: the
    /// top-level block that its definition goes before (past the last:
    /// at the end), and its place in the order they are read
    gaps: std::collections::HashMap<usize, (usize, i64)>,
}

/// The headings in the flow of the text, in order.
fn headings_flow<'a>(bs: &'a [Block], out: &mut Vec<&'a panir::Header>) {
    for b in bs {
        match b {
            Block::Header(h) => out.push(h),
            Block::BlockQuote(bs) => headings_flow(bs, out),
            Block::Div(d) => headings_flow(&d.content, out),
            Block::BulletList(items) => items.iter().for_each(|i| headings_flow(i, out)),
            Block::OrderedList(l) => l.content.iter().for_each(|i| headings_flow(i, out)),
            Block::DefinitionList(items) => {
                for (_, defs) in items {
                    defs.iter().for_each(|d| headings_flow(d, out));
                }
            }
            Block::Figure(f) => headings_flow(&f.content, out),
            _ => {}
        }
    }
}

/// The headings, in order, if all are in the flow of the text (none in a
/// note, a table, a caption).
pub(crate) fn headings_in_flow(doc: &Pandoc) -> Option<Vec<&panir::Header>> {
    struct All(usize);
    impl panir::Visit for All {
        fn visit_block(&mut self, b: &Block) {
            self.0 += usize::from(matches!(b, Block::Header(_)));
            panir::walk_block_ref(self, b);
        }
    }
    let (mut all, mut heads) = (All(0), Vec::new());
    panir::Visit::visit_blocks(&mut all, &doc.blocks);
    headings_flow(&doc.blocks, &mut heads);
    (all.0 == heads.len()).then_some(heads)
}

/// The headings' identifiers that the reader would make from their text,
/// as it would read the written document: those the writer leaves out.
/// In one pass over the headings in the order they are written, each
/// identifier made as the reader makes it (pfm: unique among those so far,
/// with a counter per base; the others: commonmark-hs's, where only an
/// identifier no other element has, and no heading before has made, is
/// left out), then that pass again with the choice made, to check it
/// (linear: a hash set and a counter per base). Where a heading is not in
/// the flow of the text (in a note, a table, a caption), none is left out.
fn generated_identifiers(
    doc: &Pandoc,
    ext: Extensions,
    labels: &source_syntax::Labels,
) -> std::collections::HashSet<String> {
    use std::collections::{HashMap, HashSet};
    let none = HashSet::new();
    let marks = ext.has(Extension::SourceSyntax);
    let pfm = ext.is_pfm() && ext.has(Extension::AutoIdentifiers);
    let gfm = !ext.is_pfm() && ext.has(Extension::GfmAutoIdentifiers);
    let attrs = ext.has(Extension::Attributes) || ext.has(Extension::HeaderAttributes);
    if !(pfm || gfm) || !attrs {
        return none;
    }
    let mut heads = Vec::new();
    headings_flow(&doc.blocks, &mut heads);
    // every heading, and every identifier, anywhere in the blocks
    // (`.2`: the inlines walked too, for the notes in them; pfm needs not:
    // a note is written after all the text, so a heading in it, written
    // with its identifier, changes none made before it)
    struct All<'a>(usize, HashMap<&'a str, usize>, bool);
    impl<'a> All<'a> {
        fn attr(&mut self, a: &'a Attr) {
            if self.2 && !a.identifier.is_empty() {
                *self.1.entry(a.identifier.as_str()).or_default() += 1;
            }
        }
    }
    // (panir's `Visit` lends no lifetime: the identifiers are counted by
    // a walk of our own over what holds them)
    fn walk_blocks<'a>(all: &mut All<'a>, bs: &'a [Block]) {
        for b in bs {
            match b {
                Block::Header(h) => {
                    all.0 += 1;
                    all.attr(&h.attr);
                    walk_inlines(all, &h.content);
                }
                Block::Plain(xs) | Block::Para(xs) => walk_inlines(all, xs),
                Block::LineBlock(ls) => ls.iter().for_each(|l| walk_inlines(all, l)),
                Block::CodeBlock(c) => all.attr(&c.attr),
                Block::BlockQuote(bs) => walk_blocks(all, bs),
                Block::Div(d) => {
                    all.attr(&d.attr);
                    walk_blocks(all, &d.content);
                }
                Block::BulletList(items) => items.iter().for_each(|i| walk_blocks(all, i)),
                Block::OrderedList(l) => l.content.iter().for_each(|i| walk_blocks(all, i)),
                Block::DefinitionList(items) => {
                    for (t, defs) in items {
                        walk_inlines(all, t);
                        defs.iter().for_each(|d| walk_blocks(all, d));
                    }
                }
                Block::Figure(f) => {
                    all.attr(&f.attr);
                    walk_blocks(all, &f.content);
                    walk_blocks(all, &f.caption.content);
                }
                Block::Table(t) => {
                    all.attr(&t.attr);
                    walk_blocks(all, &t.caption.content);
                    let rows = t
                        .head
                        .rows
                        .iter()
                        .chain(t.bodies.iter().flat_map(|b| b.head.iter().chain(&b.body)))
                        .chain(&t.foot.rows);
                    for r in rows {
                        all.attr(&r.attr);
                        for c in &r.cells {
                            all.attr(&c.attr);
                            walk_blocks(all, &c.content);
                        }
                    }
                }
                Block::RawBlock(_) | Block::HorizontalRule => {}
            }
        }
    }
    // (only the notes in inlines: the reader counts the identifiers of
    // blocks alone)
    fn walk_inlines<'a>(all: &mut All<'a>, xs: &'a [Inline]) {
        if !all.2 {
            return;
        }
        for x in xs {
            match x {
                Inline::Emph(c)
                | Inline::Underline(c)
                | Inline::Strong(c)
                | Inline::Strikeout(c)
                | Inline::Superscript(c)
                | Inline::Subscript(c)
                | Inline::SmallCaps(c) => walk_inlines(all, c),
                Inline::Quoted(q) => walk_inlines(all, &q.content),
                Inline::Cite(c) => walk_inlines(all, &c.content),
                Inline::Link(l) => walk_inlines(all, &l.content),
                Inline::Image(i) => walk_inlines(all, &i.content),
                Inline::Span(s) => walk_inlines(all, &s.content),
                Inline::Note(bs) => walk_blocks(all, bs),
                _ => {}
            }
        }
    }
    let mut all = All(0, HashMap::new(), gfm);
    walk_blocks(&mut all, &doc.blocks);
    if all.0 != heads.len() {
        return none;
    }
    let base = |h: &panir::Header| {
        if marks {
            // (written as it was typed, so what a note gives an
            // identifier is known)
            let typed = labels.heading_as_typed(&h.content);
            return crate::convert::auto_identifier_base(&typed, ext);
        }
        crate::convert::auto_identifier_base(&h.content, ext)
    };
    // (source_syntax: an identifier typed is written)
    let typed = |h: &panir::Header| {
        marks && source_syntax::get(&h.attr, source_syntax::ID_SYNTAX).is_some()
    };
    if gfm {
        // commonmark-hs: an identifier made is its base, or the base and
        // a count of the headings before that made it: left out only
        // where it is the base, which nothing else has as its identifier
        // and no heading before made
        let mut made: HashSet<String> = HashSet::new();
        let mut omit = HashSet::new();
        for h in heads {
            let id = h.attr.identifier.as_str();
            match base(h) {
                Some(b) if id.is_empty() => {
                    made.insert(b);
                }
                None if id.is_empty() => return none,
                Some(b) if b == id && all.1.get(id) == Some(&1) && !made.contains(&b) => {
                    omit.insert(b.clone());
                    made.insert(b);
                }
                _ => {}
            }
        }
        return omit;
    }
    // pfm: each heading in turn, as the reader does
    let mut ids = crate::convert::UniqueIds::default();
    let mut omit: HashMap<&str, bool> = HashMap::new();
    for &h in &heads {
        let id = h.attr.identifier.as_str();
        let b = base(h);
        if id.is_empty() {
            // (the reader makes one, which the AST does not have)
            match b {
                Some(b) => drop(ids.unique(&b, false)),
                None => return none,
            }
            continue;
        }
        match b {
            _ if typed(h) => ids.reserve(id),
            Some(b) if ids.peek(&b) == id => {
                ids.unique(&b, false);
                omit.entry(id).or_insert(true);
            }
            _ => {
                ids.reserve(id);
                omit.insert(id, false);
            }
        }
    }
    let omit: HashSet<String> = omit
        .into_iter()
        .filter(|&(_, o)| o)
        .map(|(id, _)| id.to_owned())
        .collect();
    // the choice checked: the headings as written read as the reader would
    let mut ids = crate::convert::UniqueIds::default();
    for &h in &heads {
        let id = h.attr.identifier.as_str();
        if id.is_empty() || omit.contains(id) && !typed(h) {
            let Some(b) = base(h) else {
                return none;
            };
            let made = ids.unique(&b, false);
            if !id.is_empty() && made != id {
                return none;
            }
        } else {
            ids.reserve(id);
        }
    }
    omit
}

/// Would a `:` before `rest` (then `after`) open an emoji, `:alias:`?
/// A bounded look ahead: no further than the longest alias, and one
/// lookup.
fn opens_emoji(rest: &[char], after: Option<char>) -> bool {
    // (the longest alias is 41 characters)
    const LONGEST: usize = 48;
    let alias = |c: &char| c.is_ascii_alphanumeric() || matches!(c, '_' | '+' | '-');
    let n = rest
        .iter()
        .take(LONGEST + 1)
        .take_while(|c| alias(c))
        .count();
    if n == 0 || n > LONGEST {
        return false;
    }
    let close = match rest.get(n) {
        Some(&c) => c,
        // (not known what follows: as if it closed it)
        None => after.unwrap_or(':'),
    };
    let name: String = rest[..n].iter().collect();
    close == ':' && crate::emoji::lookup(&name).is_some()
}

/// Blocks written after a marker on its line (a list item's, a
/// definition's, a note's): a rule first is `___`, which no marker makes
/// part of a rule (`- ---`, `* ***` are rules).
fn rule_after_marker(bs: &[Block], body: String) -> String {
    match (bs.first(), body.strip_prefix("---")) {
        (Some(Block::HorizontalRule), Some(rest)) => format!("___{rest}"),
        _ => body,
    }
}

/// A div's one class, where it is all its attributes and a plain word
/// (a letter, then letters, digits, `-` and `_`).
fn bare_class(a: &Attr) -> Option<&str> {
    match a.classes.as_slice() {
        [c] if a.identifier.is_empty()
            && a.attributes.is_empty()
            && c.starts_with(|x: char| x.is_ascii_alphabetic())
            && c.chars()
                .all(|x| x.is_ascii_alphanumeric() || x == '-' || x == '_') =>
        {
            Some(c.as_str())
        }
        _ => None,
    }
}

/// Can a pipe table show this table, as pandoc's CommonMark writers
/// decide (found by running it, DESIGN.md "Tables in the CommonMark
/// flavours")? Every cell one line of inlines (nothing, or one `Plain` or
/// `Para` with no line break), none merged. What a pipe table loses
/// otherwise (later head rows, the foot, bodies, attributes, the caption)
/// does not count.
fn fits_pipe(t: &panir::Table) -> bool {
    let rows = t
        .head
        .rows
        .iter()
        .chain(t.bodies.iter().flat_map(|b| b.head.iter().chain(&b.body)))
        .chain(&t.foot.rows);
    for r in rows {
        for c in &r.cells {
            if c.row_span > 1 || c.col_span > 1 {
                return false;
            }
            match c.content.as_slice() {
                [] => {}
                [Block::Plain(xs)] | [Block::Para(xs)] if !has_line_break(xs) => {}
                _ => return false,
            }
        }
    }
    true
}

/// Is there a line break in these inlines, at any depth but in notes (a
/// note's text is written apart, after the table)? (pandoc's writers look
/// in notes too.)
fn has_line_break(xs: &[Inline]) -> bool {
    has_inline(xs, |x| matches!(x, Inline::LineBreak))
}

/// A line break or a soft break, at any depth but in notes.
fn has_breaks(xs: &[Inline]) -> bool {
    has_inline(xs, |x| matches!(x, Inline::LineBreak | Inline::SoftBreak))
}

fn has_inline(xs: &[Inline], f: fn(&Inline) -> bool) -> bool {
    struct V(bool, fn(&Inline) -> bool);
    impl panir::Visit for V {
        fn visit_inline(&mut self, x: &Inline) {
            if self.0 || matches!(x, Inline::Note(_)) {
                return;
            }
            if (self.1)(x) {
                self.0 = true;
            } else {
                panir::walk_inline_ref(self, x);
            }
        }
    }
    let mut v = V(false, f);
    panir::Visit::visit_inlines(&mut v, xs);
    v.0
}

/// Line breaks and soft breaks as spaces, but in notes: a pipe table's
/// cell is one line.
struct BreaksAsSpaces;

impl panir::VisitMut for BreaksAsSpaces {
    fn visit_inline(&mut self, x: &mut Inline) {
        match x {
            Inline::Note(_) => {}
            Inline::LineBreak | Inline::SoftBreak => *x = Inline::Space,
            _ => panir::walk_inline(self, x),
        }
    }
}

/// A flattened table's rows: each row's cells in its columns, a merged
/// cell's other places empty (as pandoc's writers lay them out); a row
/// short of `n` cells is filled later, cells past `n` dropped.
fn lay_out<'a>(
    rows: impl Iterator<Item = &'a panir::Row>,
    n: usize,
    out: &mut Vec<Vec<std::borrow::Cow<'a, [Inline]>>>,
) {
    let empty = || std::borrow::Cow::Borrowed(&[][..]);
    // how many rows below each column's cell still covers
    let mut pending = vec![0usize; n];
    for r in rows {
        let covered: Vec<bool> = pending.iter().map(|&p| p > 0).collect();
        for p in &mut pending {
            *p = p.saturating_sub(1);
        }
        let mut line = Vec::with_capacity(n);
        let mut cells = r.cells.iter();
        let mut col = 0;
        while col < n {
            if covered[col] {
                line.push(empty());
                col += 1;
                continue;
            }
            let Some(c) = cells.next() else { break };
            line.push(cell_line(c));
            let span = (c.col_span.max(1) as usize).min(n - col);
            for p in &mut pending[col..col + span] {
                *p = c.row_span.max(1) as usize - 1;
            }
            line.extend((1..span).map(|_| empty()));
            col += span;
        }
        out.push(line);
    }
}

/// A cell's content as one line of inlines: a `Plain`'s or a `Para`'s
/// (borrowed, if it has no breaks), else its blocks' inlines one after
/// another; line breaks and soft breaks as spaces.
fn cell_line(c: &panir::Cell) -> std::borrow::Cow<'_, [Inline]> {
    let mut xs = match c.content.as_slice() {
        [] => return std::borrow::Cow::Borrowed(&[]),
        [Block::Plain(xs)] | [Block::Para(xs)] if !has_breaks(xs) => {
            return std::borrow::Cow::Borrowed(xs);
        }
        [Block::Plain(xs)] | [Block::Para(xs)] => xs.clone(),
        bs => {
            let mut out = Vec::new();
            blocks_inlines(bs, &mut out);
            out
        }
    };
    panir::VisitMut::visit_inlines(&mut BreaksAsSpaces, &mut xs);
    std::borrow::Cow::Owned(tidy_spaces(xs))
}

/// The inlines of blocks, one block's after another's with a space
/// between: a code block as code, raw blocks as raw inlines, containers'
/// blocks in turn (a flattened table's cell).
fn blocks_inlines(bs: &[Block], out: &mut Vec<Inline>) {
    let push = |out: &mut Vec<Inline>, xs: &[Inline]| {
        if !xs.is_empty() {
            if !out.is_empty() {
                out.push(Inline::Space);
            }
            out.extend(xs.iter().cloned());
        }
    };
    for b in bs {
        match b {
            Block::Plain(xs) | Block::Para(xs) => push(out, xs),
            Block::Header(h) => push(out, &h.content),
            Block::LineBlock(lines) => lines.iter().for_each(|l| push(out, l)),
            Block::CodeBlock(c) => {
                let text = c.text.trim_end_matches('\n').replace('\n', " ");
                push(
                    out,
                    &[Inline::Code(Box::new(panir::Code {
                        attr: Attr::default(),
                        text: text.into(),
                    }))],
                );
            }
            Block::RawBlock(r) => {
                let text = r.text.trim_end_matches('\n').replace('\n', " ");
                push(
                    out,
                    &[Inline::RawInline(Box::new(panir::RawInline {
                        format: r.format.clone(),
                        text: text.into(),
                    }))],
                );
            }
            Block::BlockQuote(bs) => blocks_inlines(bs, out),
            Block::Div(d) => blocks_inlines(&d.content, out),
            Block::BulletList(items) => items.iter().for_each(|i| blocks_inlines(i, out)),
            Block::OrderedList(l) => l.content.iter().for_each(|i| blocks_inlines(i, out)),
            Block::DefinitionList(items) => {
                for (term, defs) in items {
                    push(out, term);
                    defs.iter().for_each(|d| blocks_inlines(d, out));
                }
            }
            Block::Figure(f) => {
                blocks_inlines(&f.content, out);
                blocks_inlines(&f.caption.content, out);
            }
            Block::Table(t) => {
                blocks_inlines(&t.caption.content, out);
                let rows = t
                    .head
                    .rows
                    .iter()
                    .chain(t.bodies.iter().flat_map(|b| b.head.iter().chain(&b.body)))
                    .chain(&t.foot.rows);
                for r in rows {
                    r.cells.iter().for_each(|c| blocks_inlines(&c.content, out));
                }
            }
            Block::HorizontalRule => {}
        }
    }
}

/// No space at either end, nor two in a row (as the reader reads text).
fn tidy_spaces(xs: Vec<Inline>) -> Vec<Inline> {
    let mut out: Vec<Inline> = Vec::with_capacity(xs.len());
    for x in xs {
        if matches!(x, Inline::Space) && matches!(out.last(), None | Some(Inline::Space)) {
            continue;
        }
        out.push(x);
    }
    if matches!(out.last(), Some(Inline::Space)) {
        out.pop();
    }
    out
}

/// HTML written as one HTML block: the line ending of each blank line (a
/// line of spaces and tabs, or none) written `&#10;` instead, so that
/// the block (which a blank line ends) goes on; as pandoc's CommonMark
/// writers do (an entity where a line ending was: the same text in HTML).
fn html_without_blank_lines(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    // (the line so far is at its start: after a line ending kept)
    let mut at_start = true;
    for line in html.split_inclusive('\n') {
        let blank = line
            .strip_suffix('\n')
            .is_some_and(|l| l.bytes().all(|b| b == b' ' || b == b'\t'));
        if blank && at_start {
            out.push_str(&line[..line.len() - 1]);
            out.push_str("&#10;");
            at_start = false;
        } else {
            out.push_str(line);
            at_start = line.ends_with('\n');
        }
    }
    out
}

/// A pipe table of these rows (the header first), aligned as the table
/// model writes it (`write_table::draw_pipe`): a row of fewer cells than
/// the table's columns gets empty ones (as the reader reads it), one of
/// more loses the rest (which the reader drops).
fn aligned_pipe(t: &panir::Table, rows: &[Vec<String>]) -> String {
    let n = match t.col_specs.len() {
        0 => rows.iter().map(Vec::len).max().unwrap_or(0),
        n => n,
    };
    let rows: Vec<Vec<&str>> = rows
        .iter()
        .map(|r| {
            (0..n)
                .map(|k| r.get(k).map_or("", String::as_str))
                .collect()
        })
        .collect();
    let mut aligns: Vec<Alignment> = t.col_specs.iter().map(|c| c.alignment).collect();
    aligns.resize(n, Alignment::AlignDefault);
    let widths = crate::write_table::pipe_widths(&vec![1; n], &rows);
    crate::write_table::draw_pipe(&widths, &aligns, &rows)
}

/// Soft breaks as spaces, adjacent `Str`s as one.
struct Normalize;

impl panir::VisitMut for Normalize {
    fn visit_inlines(&mut self, xs: &mut Vec<Inline>) {
        panir::walk_inlines(self, xs);
        for x in xs.iter_mut() {
            if matches!(x, Inline::SoftBreak) {
                *x = Inline::Space;
            }
        }
        join_strs(xs);
    }
}

/// Adjacent `Str`s as one.
fn join_strs(xs: &mut Vec<Inline>) {
    if xs
        .windows(2)
        .any(|w| matches!(w, [Inline::Str(_), Inline::Str(_)]))
    {
        let mut out: Vec<Inline> = Vec::with_capacity(xs.len());
        for x in xs.drain(..) {
            match (out.last_mut(), x) {
                (Some(Inline::Str(a)), Inline::Str(b)) => {
                    let mut t = a.to_string();
                    t.push_str(&b);
                    *a = t.into();
                }
                (_, x) => out.push(x),
            }
        }
        *xs = out;
    }
}

/// Citations as their content.
struct Uncite;

impl panir::VisitMut for Uncite {
    fn visit_inlines(&mut self, xs: &mut Vec<Inline>) {
        panir::walk_inlines(self, xs);
        if xs.iter().any(|x| matches!(x, Inline::Cite(_))) {
            *xs = std::mem::take(xs)
                .into_iter()
                .flat_map(|x| match x {
                    Inline::Cite(c) => c.content,
                    x => vec![x],
                })
                .collect();
            join_strs(xs);
        }
    }
}

fn normalized(doc: &Pandoc) -> Pandoc {
    let mut doc = doc.clone();
    panir::VisitMut::visit_pandoc(&mut Normalize, &mut doc);
    doc
}

/// Soft breaks as spaces.
struct Spaces;

impl panir::VisitMut for Spaces {
    fn visit_inline(&mut self, x: &mut Inline) {
        if matches!(x, Inline::SoftBreak) {
            *x = Inline::Space;
        }
        panir::walk_inline(self, x);
    }
}

/// Could a line start with this word and still be the paragraph's
/// text, in every flavour (and in pandoc's markdown, which costs only
/// where a line ends)? Not a block's
/// marker (`-`, `>`, `#`, `|`, `:`, a list's `1.`, a fence, a tag...),
/// nor raw TeX; a word, or text that only opens inlines.
fn starts_nothing(w: &str) -> bool {
    // (a word's own spaces: a no-break space's, as smart puts
    // after an abbreviation)
    let w = w.split(' ').next().unwrap_or(w);
    let b = w.as_bytes();
    let Some(&c) = b.first() else {
        return false;
    };
    let next = b.get(1).copied();
    let alnum = |x: Option<u8>| x.is_some_and(|x| x.is_ascii_alphanumeric());
    // a list's marker: `1.`, `a)`, `iv.`, `(a)` (any
    // number of digits)
    let marker = |m: &[u8]| {
        let Some((&d, n)) = m.split_last() else {
            return false;
        };
        matches!(d, b'.' | b')')
            && !n.is_empty()
            && (n.iter().all(u8::is_ascii_digit)
                || n.len() == 1 && n[0].is_ascii_alphabetic()
                || n.iter().all(|x| b"ivxlcdmIVXLCDM".contains(x)))
    };
    match c {
        _ if !c.is_ascii() => !w.starts_with(char::is_whitespace),
        b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' => !marker(b),
        // emphasis, a quotation, an image, a superscript or subscript
        b'*' | b'_' => {
            alnum(b.iter().copied().find(|&x| x != c))
                && b.iter().take_while(|&&x| x == c).count() <= 2
        }
        b'"' | b'\'' | b'!' | b'^' => next.is_some(),
        b'~' => next.is_some() && !w.starts_with("~~~"),
        b'`' => next.is_some() && !w.starts_with("```"),
        b'$' => next.is_some() && !w.starts_with("$$"),
        // a link's text, a span, a note's reference (`[x]:` is escaped)
        b'[' => next.is_some() && !w.contains("]:"),
        b'(' => !b
            .iter()
            .position(|&x| x == b')')
            .is_some_and(|k| marker(&b[1..=k]) || matches!(b[1], b'@' | b'#')),
        // an escaped character (not raw TeX's `\begin`), an entity
        b'\\' => next.is_some_and(|x| x.is_ascii_punctuation()),
        b'&' => next.is_some(),
        b'-' | b'+' => alnum(next),
        b'.' | b',' | b';' | b'?' | b'/' | b')' => true,
        _ => false,
    }
}

/// Fill lines up to `width` columns (the first `first`) at their
/// `BREAK`s, the others spaces; and whether a line was ended. A line ends
/// only before a word that `starts_nothing`, after a word that ends no
/// hard break: words between such places go on one line together.
fn fill_lines(text: &str, width: usize, first: usize) -> (String, bool) {
    let mut out = String::with_capacity(text.len());
    let mut broke = false;
    let mut room = first;
    let mut words: Vec<(&str, usize, bool)> = Vec::new();
    for (k, line) in text.split('\n').enumerate() {
        if k > 0 {
            out.push('\n');
            room = width;
        }
        // the words, their columns, and whether a line may end before
        // each; a group is a word and the words joined to it
        words.clear();
        let mut prev = "";
        for (i, w) in line.split(BREAK).enumerate() {
            let free = i > 0 && !prev.is_empty() && !prev.ends_with('\\') && starts_nothing(w);
            words.push((w, crate::widths::columns(w), free));
            prev = w;
        }
        let mut col = 0;
        let mut i = 0;
        while i < words.len() {
            let end = i + 1 + words[i + 1..].iter().take_while(|w| !w.2).count();
            let n = words[i..end].iter().map(|w| w.1).sum::<usize>() + (end - i - 1);
            if i > 0 {
                if col + 1 + n > room {
                    out.push('\n');
                    room = width;
                    col = 0;
                    broke = true;
                } else {
                    out.push(' ');
                    col += 1;
                }
            }
            for (k, w) in words[i..end].iter().enumerate() {
                if k > 0 {
                    out.push(' ');
                }
                out.push_str(w.0);
            }
            col += n;
            i = end;
        }
    }
    (out, broke)
}

/// source_syntax: the number of an example, by its label?
fn is_example_number(s: &panir::Span) -> bool {
    source_syntax::get(&s.attr, source_syntax::EXAMPLE_LABEL).is_some()
}

/// A note's label (source_syntax).
fn note_label(marks: Option<&Attr>) -> Option<&str> {
    source_syntax::get(marks?, source_syntax::NOTE_LABEL)
}

/// A link's definition (source_syntax).
fn link_definition(def: &source_syntax::LinkDef) -> String {
    let t = &def.target;
    let url = if t.url.is_empty() {
        "<>".to_owned()
    } else {
        destination(&t.url)
    };
    let mut out = format!("[{}]: {url}", def.label);
    if !t.title.is_empty() {
        out.push_str(&format!(" {}", title(&t.title)));
    }
    if !attr_is_empty(&def.attr) {
        out.push_str(&format!(" {}", attr_text(&def.attr)));
    }
    out
}

/// Labels that read back as what they stand for: read, each on its own.
struct Writable(Extensions);

impl Writable {
    fn read(&self, text: &str) -> Vec<Inline> {
        let ext = self
            .0
            .without(Extension::SourceSyntax)
            .without(Extension::YamlMetadataBlock)
            .without(Extension::PandocTitleBlock)
            .without(Extension::MmdTitleBlock);
        match crate::parse_with(text, &reread_options(ext))
            .blocks
            .as_mut_slice()
        {
            [Block::Para(xs)] => std::mem::take(xs),
            _ => Vec::new(),
        }
    }
}

impl source_syntax::Check for Writable {
    fn note(&self, label: &str) -> bool {
        let xs = self.read(&format!("a[^{label}]\n\n[^{label}]: x"));
        matches!(xs.as_slice(), [Inline::Str(_), Inline::Note(_)])
    }
    fn link(&self, def: &source_syntax::LinkDef) -> bool {
        let xs = self.read(&format!("[a][{}]\n\n{}", def.label, link_definition(def)));
        matches!(xs.as_slice(), [Inline::Link(l)] if l.target == def.target && l.attr == def.attr)
    }
}

/// Equal (`got` read back, `xs` written), but a note matches any note
/// (its text is written elsewhere).
fn same_but_notes(mut got: Vec<Inline>, xs: &[Inline]) -> bool {
    struct Strip;
    impl panir::VisitMut for Strip {
        fn visit_inline(&mut self, x: &mut Inline) {
            match x {
                Inline::Note(bs) => bs.clear(),
                // (a link's label, as the text's own definitions have it)
                Inline::Link(l) => {
                    source_syntax::unlabel(&mut l.attr);
                    panir::walk_inline(self, x);
                }
                Inline::Image(i) => {
                    source_syntax::unlabel(&mut i.attr);
                    panir::walk_inline(self, x);
                }
                // (an example's number too)
                Inline::Span(s) if is_example_number(s) => s.content.clear(),
                // a citation's note number counts from the document's start
                Inline::Cite(c) => {
                    for k in &mut c.citations {
                        k.note_num = 0;
                    }
                    panir::walk_inline(self, x);
                }
                _ => panir::walk_inline(self, x),
            }
        }
    }
    // (`xs` copied only if it has any of those to strip)
    struct Has(bool);
    impl panir::Visit for Has {
        fn visit_inline(&mut self, x: &Inline) {
            if matches!(x, Inline::Note(_) | Inline::Cite(_))
                || matches!(x, Inline::Span(s) if is_example_number(s))
                || matches!(x, Inline::Link(l) if source_syntax::is_labelled(&l.attr))
                || matches!(x, Inline::Image(i) if source_syntax::is_labelled(&i.attr))
            {
                self.0 = true;
            } else if !self.0 {
                panir::walk_inline_ref(self, x);
            }
        }
    }
    for x in &mut got {
        panir::VisitMut::visit_inline(&mut Strip, x);
    }
    let mut has = Has(false);
    panir::Visit::visit_inlines(&mut has, xs);
    if !has.0 && got == xs {
        return true;
    }
    let mut v = xs.to_vec();
    if has.0 {
        for x in &mut v {
            panir::VisitMut::visit_inline(&mut Strip, x);
        }
        if got == v {
            return true;
        }
    }
    // the same text may be split into `Str`s otherwise (the reader leaves
    // some apart: two emphases made one): compared with them joined
    panir::VisitMut::visit_inlines(&mut JoinStrs, &mut got);
    panir::VisitMut::visit_inlines(&mut JoinStrs, &mut v);
    got == v
}

/// Does the inline begin with a line ending (its own, or the first of
/// what it holds)?
fn begins_with_break(x: &Inline) -> bool {
    match x {
        Inline::SoftBreak | Inline::LineBreak => true,
        Inline::Emph(xs)
        | Inline::Strong(xs)
        | Inline::Strikeout(xs)
        | Inline::Superscript(xs)
        | Inline::Subscript(xs)
        | Inline::Underline(xs)
        | Inline::SmallCaps(xs) => xs.first().is_some_and(begins_with_break),
        Inline::Span(sp) => sp.content.first().is_some_and(begins_with_break),
        _ => false,
    }
}

/// Does the text have raw HTML, or a link's or image's title that goes
/// over lines? (Raw HTML's later lines, and raw HTML after a line ending
/// inside emphasis or the like, may start a block.)
fn lines_in_raw_or_title(xs: &[Inline]) -> bool {
    struct Lines(bool);
    impl panir::Visit for Lines {
        fn visit_inline(&mut self, x: &Inline) {
            self.0 |= match x {
                Inline::RawInline(r) => r.format == "html" || r.text.contains('\n'),
                Inline::Link(l) => l.target.title.contains('\n'),
                Inline::Image(i) => i.target.title.contains('\n'),
                _ => false,
            };
            if !self.0 {
                panir::walk_inline_ref(self, x);
            }
        }
    }
    let mut lines = Lines(false);
    panir::Visit::visit_inlines(&mut lines, xs);
    lines.0
}

/// Adjacent `Str`s as one.
struct JoinStrs;

impl panir::VisitMut for JoinStrs {
    fn visit_inlines(&mut self, xs: &mut Vec<Inline>) {
        panir::walk_inlines(self, xs);
        if xs
            .windows(2)
            .any(|w| matches!(w, [Inline::Str(_), Inline::Str(_)]))
        {
            let mut out: Vec<Inline> = Vec::with_capacity(xs.len());
            for x in xs.drain(..) {
                match (out.last_mut(), x) {
                    (Some(Inline::Str(a)), Inline::Str(b)) => {
                        let mut t = a.to_string();
                        t.push_str(&b);
                        *a = t.into();
                    }
                    (_, x) => out.push(x),
                }
            }
            *xs = out;
        }
    }
}

/// A YAML scalar that reads back as the string `s`: plain where YAML reads
/// it so (`title: A sample`), else double-quoted. Decided from the string
/// alone, in one pass.
fn yaml_scalar(s: &str) -> String {
    if yaml_plain(s) {
        s.to_owned()
    } else {
        yaml_string(s)
    }
}

/// Can `s` be a plain YAML scalar (in block context, after `key: ` or
/// `- `, or as a key) that reads back as the same string? Not if empty or
/// with spaces at its edges; not if it starts with an indicator; not with
/// `: ` or ` #` inside or `:` last; not with a control, a tab or a line
/// ending; not if YAML's core schema would read it as something but a
/// string (null, a boolean, a number; and YAML 1.1's `yes`, `no`, `on`,
/// `off`, which some readers take as booleans).
fn yaml_plain(s: &str) -> bool {
    let Some(first) = s.chars().next() else {
        return false;
    };
    if "-?:,[]{}#&*!|>'\"%@`".contains(first) || first.is_whitespace() {
        return false;
    }
    if s.ends_with(|c: char| c.is_whitespace() || c == ':')
        || s.contains(": ")
        || s.contains(" #")
        || s.chars().any(|c| {
            (c.is_whitespace() && c != ' ')
                || c.is_control()
                || c == '\u{feff}'
                || ('\u{80}'..='\u{9f}').contains(&c)
        })
    {
        return false;
    }
    !yaml_resolves(s)
}

/// Would YAML's core schema (or a 1.1 boolean) read the plain scalar `s`
/// as something but a string?
fn yaml_resolves(s: &str) -> bool {
    let lower = s.to_ascii_lowercase();
    if matches!(
        lower.as_str(),
        "null" | "~" | "true" | "false" | "yes" | "no" | "on" | "off" | "y" | "n"
    ) {
        return true;
    }
    let unsigned = s.strip_prefix(['-', '+']).unwrap_or(s);
    if matches!(lower.trim_start_matches(['-', '+']), ".inf" | ".nan") {
        return true;
    }
    let hex_or_oct = |p: &str, ok: fn(char) -> bool| {
        s.strip_prefix(p)
            .is_some_and(|r| !r.is_empty() && r.chars().all(ok))
    };
    if hex_or_oct("0x", |c| c.is_ascii_hexdigit()) || hex_or_oct("0o", |c| ('0'..='7').contains(&c))
    {
        return true;
    }
    // `[-+]?(\.[0-9]+|[0-9]+(\.[0-9]*)?)([eE][-+]?[0-9]+)?`, loosely: any
    // mix of digits, one dot and an exponent, with a digit in it
    let (mant, exp) = match unsigned.find(['e', 'E']) {
        Some(k) => (&unsigned[..k], Some(&unsigned[k + 1..])),
        None => (unsigned, None),
    };
    // (`_` too: YAML 1.1's `1_000`, for older readers)
    let mant_ok = mant.chars().any(|c| c.is_ascii_digit())
        && mant
            .chars()
            .all(|c| c.is_ascii_digit() || c == '.' || c == '_')
        && mant.matches('.').count() <= 1;
    let exp_ok = exp.is_none_or(|e| {
        let e = e.strip_prefix(['-', '+']).unwrap_or(e);
        !e.is_empty() && e.chars().all(|c| c.is_ascii_digit())
    });
    mant_ok && exp_ok
}

/// A YAML double-quoted string.
fn yaml_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            // (YAML's printable characters exclude DEL and C1 controls but
            // NEL)
            c if (c as u32) < 0x20 || (0x7f..=0x9f).contains(&(c as u32)) && c != '\u{85}' => {
                out.push_str(&format!("\\x{:02x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// The longest run of colons that starts a line of `s` (so a fenced div
/// around it is longer).
/// Notes without their contents, citations without note numbers (for
/// comparing a piece read on its own).
fn normalize_notes(b: &mut Block) {
    struct V;
    impl panir::VisitMut for V {
        fn visit_inline(&mut self, x: &mut Inline) {
            match x {
                Inline::Note(bs) => bs.clear(),
                Inline::Span(s) if is_example_number(s) => s.content.clear(),
                Inline::Link(l) => {
                    source_syntax::unlabel(&mut l.attr);
                    panir::walk_inline(self, x);
                }
                Inline::Image(i) => {
                    source_syntax::unlabel(&mut i.attr);
                    panir::walk_inline(self, x);
                }
                Inline::Cite(c) => {
                    for x in &mut c.citations {
                        x.note_num = 0;
                    }
                    panir::walk_inline(self, x);
                }
                _ => panir::walk_inline(self, x),
            }
        }
    }
    panir::VisitMut::visit_block(&mut V, b);
}

/// The text of inlines that are only text (`Str`, `Space`, `SoftBreak`).
fn plain_text(xs: &[Inline]) -> Option<String> {
    let mut s = String::new();
    for x in xs {
        match x {
            Inline::Str(t) => s.push_str(t),
            Inline::Space => s.push(' '),
            Inline::SoftBreak => s.push('\n'),
            _ => return None,
        }
    }
    Some(s)
}

/// `@key`, or `@{key}` when the key is not one by itself.
fn cite_key(k: &str) -> String {
    let plain = format!("@{k}");
    match crate::cite::key(&plain, 0) {
        Some((false, key, end)) if key == k && end == plain.len() => plain,
        _ => format!("@{{{k}}}"),
    }
}

fn longest_fence_colons(s: &str) -> usize {
    s.lines()
        .map(|l| l.trim_start().chars().take_while(|&c| c == ':').count())
        .filter(|&n| n >= 3)
        .max()
        .map(|n| n - 2)
        .unwrap_or(0)
}

/// `open_para`, for a block that ends the text `out`: a table's attributes
/// may be written before it.
fn open_end(b: &Block, out: &str) -> bool {
    open_para(b) && !(matches!(last_leaf(b), Block::Table(_)) && out.ends_with(['|', '+']))
}

/// Does the text's first line have a `|` that separates cells?
fn begins_as_row(text: &str) -> bool {
    !crate::block::pipe_separators(text.lines().next().unwrap_or_default()).is_empty()
}

/// The word's last character, if the text ends in a word, as an entity.
fn last_as_entity(out: &mut String) {
    if let Some(last) = out.chars().next_back().filter(|&l| is_word(Some(l))) {
        out.pop();
        out.push_str(&format!("&#{};", last as u32));
    }
}

/// A table's attributes, but `table-syntax` (table_syntax's record).
fn own_attrs(t: &panir::Table, ext: Extensions) -> Attr {
    let mut attr = t.attr.clone();
    if ext.has(Extension::TableSyntax) {
        attr.attributes
            .retain(|(k, _)| k != crate::table_attrs::TABLE_SYNTAX);
    }
    attr
}

/// Does the block end in a paragraph, which a line after it would go on
/// (lazily, after a list or a block quote)?
fn ends_in_paragraph(b: &Block) -> bool {
    let last = |bs: &[Block]| bs.last().is_some_and(ends_in_paragraph);
    match b {
        Block::Para(_) | Block::Plain(_) | Block::DefinitionList(_) => true,
        Block::BulletList(items) => items.last().is_some_and(|i| last(i)),
        Block::OrderedList(l) => l.content.last().is_some_and(|i| last(i)),
        Block::BlockQuote(bs) => last(bs),
        _ => false,
    }
}

/// The last block of the block's last item or definition, or of the quote.
fn last_child(b: &Block) -> Option<&Block> {
    match b {
        Block::BlockQuote(bs) => bs.last(),
        Block::Div(d) if alert_type(d).is_some() => d.content[1..].last(),
        Block::Div(d) if is_wrapper(&d.attr) => d.content.last(),
        Block::BulletList(items) => items.last()?.last(),
        Block::OrderedList(l) => l.content.last()?.last(),
        Block::DefinitionList(items) => items.last()?.1.last()?.last(),
        _ => None,
    }
}

/// The last block in the block, however deep.
fn last_leaf(b: &Block) -> &Block {
    last_child(b).map_or(b, last_leaf)
}

/// Does the block end in a paragraph's line, which a line with no prefix
/// right after it would go on?
fn open_para(b: &Block) -> bool {
    match last_leaf(b) {
        Block::Para(_) | Block::Plain(_) => true,
        // (a caption)
        Block::Table(t) => match t.caption.content.as_slice() {
            [] => !attr_is_empty(&t.attr),
            [.., last] => open_para(last),
        },
        _ => false,
    }
}

/// Does the block quote (or alert) end in a paragraph of its own, or in a
/// quote that ends in one?
fn ends_quoted_para(b: &Block) -> bool {
    match last_child(b) {
        Some(Block::Para(_) | Block::Plain(_)) => true,
        Some(b @ Block::Table(_)) => open_para(b),
        // (a blank line in this quote is none in a list in that one)
        Some(b @ (Block::BlockQuote(_) | Block::Div(_))) => open_para(b),
        _ => false,
    }
}

/// (a figure is read from a paragraph alone, which a tight list's is not)
/// Does the inline begin with a `[` (a bracketed citation, a link, a
/// bracketed span, text)?
fn next_opens_bracket(next: Option<&Inline>) -> bool {
    match next {
        Some(Inline::Cite(c)) => c
            .citations
            .first()
            .is_some_and(|x| x.mode != panir::CitationMode::AuthorInText),
        // (` {.c}`, a space's attributes, begins with the space)
        Some(Inline::Span(s)) => {
            source_syntax::get(&s.attr, "wrapper").is_none()
                || !matches!(s.content.first(), Some(Inline::Space | Inline::SoftBreak))
        }
        Some(Inline::Link(_)) => true,
        Some(Inline::Str(s)) => s.starts_with('['),
        _ => false,
    }
}

/// Does the text hold `[^` and digits and `]`, the label of a note the
/// writer writes?
fn has_number_note_label(t: &str) -> bool {
    t.match_indices("[^").any(|(i, _)| {
        let rest = &t[i + 2..];
        let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
        digits > 0 && rest.as_bytes().get(digits) == Some(&b']')
    })
}

/// No item has a `Plain` of its own (in a div's content too).
fn no_plain(items: &[Vec<Block>]) -> bool {
    fn plain(b: &Block) -> bool {
        match b {
            Block::Plain(_) => true,
            Block::Div(d) if alert_type(d).is_none() => d.content.iter().any(plain),
            _ => false,
        }
    }
    !items.iter().any(|item| item.iter().any(plain))
}

fn is_tight(items: &[Vec<Block>]) -> bool {
    !items.iter().any(|item| item.iter().any(loose_block))
}

/// Is the block a paragraph (a figure is one), or one with a line of
/// attributes before it (a wrapper div)?
fn loose_block(b: &Block) -> bool {
    match b {
        Block::Para(_) | Block::Figure(_) => true,
        Block::Div(d) if is_wrapper(&d.attr) => {
            matches!(d.content.as_slice(), [b] if loose_block(b))
        }
        _ => false,
    }
}

fn ordered_marker(n: i64, style: &ListNumberStyle, delim: &ListNumberDelim) -> String {
    let num = match style {
        ListNumberStyle::LowerAlpha => alpha(n, false),
        ListNumberStyle::UpperAlpha => alpha(n, true),
        ListNumberStyle::LowerRoman => roman(n).to_lowercase(),
        ListNumberStyle::UpperRoman => roman(n),
        _ => n.to_string(),
    };
    match delim {
        ListNumberDelim::OneParen => format!("{num})"),
        ListNumberDelim::TwoParens => format!("({num})"),
        _ => format!("{num}."),
    }
}

fn alpha(n: i64, upper: bool) -> String {
    let base = if upper { b'A' } else { b'a' };
    let i = ((n - 1).rem_euclid(26)) as u8;
    ((base + i) as char).to_string()
}

fn roman(mut n: i64) -> String {
    let table = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    for (v, s) in table {
        while n >= v {
            out.push_str(s);
            n -= v;
        }
    }
    out
}

/// A task item: checked, and its first block's inlines after the box.
fn task_item(item: &[Block]) -> Option<(bool, &[Inline])> {
    let xs = match item.first()? {
        Block::Plain(xs) | Block::Para(xs) => xs,
        _ => return None,
    };
    let checked = match xs.first()? {
        Inline::Str(s) if s == "\u{2610}" => false,
        Inline::Str(s) if s == "\u{2612}" => true,
        _ => return None,
    };
    match xs.get(1) {
        None => Some((checked, &xs[1..])),
        Some(Inline::Space) => Some((checked, &xs[2..])),
        _ => None,
    }
}

/// Does a block quote's text begin as an alert's does: `[!NOTE]` (any of
/// the five, in any case) alone on its first line?
fn alert_like(inner: &str) -> bool {
    let line = inner.split('\n').next().unwrap_or("");
    line.strip_prefix("[!")
        .and_then(|l| l.trim_end_matches([' ', '\t']).strip_suffix(']'))
        .is_some_and(|t| {
            ["note", "tip", "important", "warning", "caution"]
                .iter()
                .any(|a| t.eq_ignore_ascii_case(a))
        })
}

/// An alert div's type: `Div ("",[type],[]) [Div ("",["title"],[]) [Para [Str Name]], ...]`.
fn alert_type(d: &panir::Div) -> Option<&'static str> {
    if !d.attr.identifier.is_empty() || !d.attr.attributes.is_empty() || d.attr.classes.len() != 1 {
        return None;
    }
    let t = match d.attr.classes[0].as_str() {
        "note" => "Note",
        "tip" => "Tip",
        "important" => "Important",
        "warning" => "Warning",
        "caution" => "Caution",
        _ => return None,
    };
    match d.content.first()? {
        Block::Div(title)
            if title.attr.classes == ["title"]
                && title.attr.identifier.is_empty()
                && title.attr.attributes.is_empty()
                && matches!(title.content.as_slice(), [Block::Para(xs)] if matches!(xs.as_slice(), [Inline::Str(s)] if s == t)) =>
        {
            Some(t)
        }
        _ => None,
    }
}

/// A code span: backticks longer than any run inside, and spaces if the
/// code starts or ends with a backtick or a space.
fn code_span(text: &str) -> String {
    let ticks = "`".repeat(longest_run(text, '`') + 1);
    let pad = text.starts_with('`')
        || text.ends_with('`')
        || (text.starts_with(' ') && text.ends_with(' ') && text.bytes().any(|c| c != b' '));
    if pad {
        format!("{ticks} {text} {ticks}")
    } else {
        format!("{ticks}{text}{ticks}")
    }
}

/// Whether `{` then `rest` (the text after it, up to the end of its
/// `Str`) is plainly not attributes: it closes in the text and reads as
/// neither attributes nor a raw attribute (a quote, which might hide the
/// closer, is never taken as plain).
fn braces_are_text(rest: &[char]) -> bool {
    // (not looked for far: a word of many `{` would be read again at each)
    const FAR: usize = 256;
    let Some(end) = rest.iter().take(FAR).position(|&c| c == '}') else {
        return false;
    };
    let s: String = std::iter::once('{')
        .chain(rest[..=end].iter().copied())
        .collect();
    !s.contains(['"', '\'', '\\'])
        && crate::attrs::parse_attributes(&s, 0).is_none()
        && crate::attrs::parse_raw_attribute(&s, 0).is_none()
}

/// A raw code span (`{=format}` after it) in pfm, which keeps every
/// space: padded only where a backtick is at an end.
fn raw_code_span(text: &str) -> String {
    let ticks = "`".repeat(longest_run(text, '`') + 1);
    if text.starts_with('`') || text.ends_with('`') {
        format!("{ticks} {text} {ticks}")
    } else {
        format!("{ticks}{text}{ticks}")
    }
}

fn is_autolink_url(url: &str) -> bool {
    let (scheme, rest) = match url.split_once(':') {
        Some(x) => x,
        None => return false,
    };
    if scheme == "mailto" {
        return rest.contains('@') && !rest.contains(['<', '>', ' ', '\\']);
    }
    (2..=32).contains(&scheme.len())
        && scheme.starts_with(|c: char| c.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '.' | '-'))
        && !url
            .chars()
            .any(|c| c.is_ascii_control() || c == ' ' || c == '<' || c == '>')
        && !url.contains('\\')
        && !url
            .match_indices('&')
            .any(|(i, _)| entity_after(&url[i + 1..]))
}

/// How deep parentheses may pair in a destination without `<>` (the
/// reader's limit is 32).
const MAX_PARENS: i32 = 31;

/// A link destination: `<...>` if it has spaces or parentheses that do not
/// pair, escaped.
fn destination(url: &str) -> String {
    let mut depth = 0;
    let paired = url.chars().all(|c| {
        depth += i32::from(c == '(') - i32::from(c == ')');
        (0..=MAX_PARENS).contains(&depth)
    }) && depth == 0;
    let angle =
        !paired || url.starts_with('<') || url.chars().any(|c| c == ' ' || c.is_ascii_control());
    let mut out = String::with_capacity(url.len() + 2);
    if angle {
        out.push('<');
    }
    for (i, c) in url.char_indices() {
        let rest = &url[i + c.len_utf8()..];
        // (`*`, `_` and backticks mean nothing in a destination, `<` and
        // `>` only between `<>`)
        let escape = match c {
            '\\' => rest.is_empty() || rest.starts_with(|c: char| c.is_ascii_punctuation()),
            '<' | '>' => angle,
            '&' => entity_after(rest),
            _ => false,
        };
        if escape {
            out.push('\\');
        }
        out.push(c);
    }
    if angle {
        out.push('>');
    }
    out
}

/// A link's title: in double quotes, or in single ones where it has double
/// ones and no single.
fn title(t: &str) -> String {
    let q = if t.contains('"') && !t.contains('\'') {
        '\''
    } else {
        '"'
    };
    let mut out = String::from(q);
    for (i, c) in t.char_indices() {
        let rest = &t[i + c.len_utf8()..];
        if c == q
            || c == '\\'
                && (rest.is_empty() || rest.starts_with(|c: char| c.is_ascii_punctuation()))
            || c == '&' && entity_after(rest)
        {
            out.push('\\');
        }
        out.push(c);
    }
    out.push(q);
    out
}

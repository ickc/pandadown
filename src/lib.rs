//! pandadown: a pandoc-compatible CommonMark (+ pandoc's extensions) reader
//! and HTML writer, in safe Rust.
//!
//! ```
//! use pandadown::Extensions;
//!
//! let doc = pandadown::parse("Hello *world*", Extensions::COMMONMARK);
//! assert_eq!(pandadown::to_html(&doc), "<p>Hello <em>world</em></p>\n");
//! ```
//!
//! The AST is [`panir`]'s: pandoc's own types, which encode as pandoc's JSON.
//!
//! - **Reading**: [`parse`] (a set of [`Extensions`]), [`parse_format`] (a
//!   pandoc format string, `"gfm+smart"`), [`parse_with`] ([`Options`]:
//!   tab stops, columns, where the files came from: each a [`Source`],
//!   which [`join_files`] makes as it joins them).
//! - **Writing an AST**: [`to_html`] (pandoc's HTML), [`to_markdown`] and
//!   [`to_markdown_with`] (markdown that reads back to the same AST;
//!   [`WriteOptions`]: pandoc's `--wrap` and `--columns`), and
//!   `panir::to_string` (pandoc's JSON).
//! - **Straight through**, a top-level block at a time, the whole AST never
//!   in memory: [`markdown_to_html`], [`markdown_to_json`]; and
//!   [`markdown_to_html_blocks`], the same HTML in pieces, each with the
//!   lines it came from (a source map of the top level).
//! - **Where the syntax is**: [`source_spans`], each construct's range in
//!   the input and its markers' (to style the source as the reader reads
//!   it).
//! - **In fragments** ([`Options::fragments`]): only some lines of a text
//!   (a notebook's Markdown cells), one document for references, notes
//!   and identifiers, a block structure for each.
//! - **TaskPaper** ([`taskpaper`]): outlines as a model with spans for an
//!   editor, to pandoc's AST and back, TaskPaper 3's queries, and edits.
//!
//! ```
//! use pandadown::{Extension, Extensions, Options};
//!
//! // a format as pandoc names it, or a set built as a constant
//! let gfm: Extensions = "gfm-emoji".parse().unwrap();
//! const SMART_GFM: Extensions = Extensions::GFM.with(Extension::Smart);
//! assert!(SMART_GFM.has(Extension::Smart) && !gfm.has(Extension::Emoji));
//!
//! let html = pandadown::markdown_to_html("~~gone~~ \"quoted\"", &Options::new(SMART_GFM));
//! assert_eq!(html, "<p><del>gone</del> “quoted”</p>\n");
//!
//! // pandoc's JSON, written as each block is read
//! let mut json = Vec::new();
//! pandadown::markdown_to_json("# Hi", &Options::new(gfm), &mut json).unwrap();
//! assert!(json.starts_with(br#"{"pandoc-api-version""#));
//!
//! // and back to markdown
//! let doc = pandadown::parse("*a* and __b__", Extensions::COMMONMARK);
//! assert_eq!(pandadown::to_markdown(&doc, Extensions::COMMONMARK), "*a* and **b**\n");
//! ```
//!
//! The text is read as the `pandoc` command reads a file: a byte order
//! mark at its start is dropped, tabs are expanded ([`Options::tab_stop`]),
//! a line ends at `\n`, `\r\n` or a lone `\r`, and the end of the text
//! ends its last line (`parse(x)` is `parse(x + "\n")`). Reading never
//! fails and never panics: any text is a document. It takes time linear
//! in the text's length.
//!
//! How it works: `ARCHITECTURE.md`; why, and what was decided: `DESIGN.md`.

#![forbid(unsafe_code)]

mod ascii_map;
mod attrs;
mod block;
mod builder;
mod cite;
mod convert;
mod emoji;
mod emoji_table;
mod entities;
mod ext;
mod grid;
mod html;
mod html_attrs_table;
mod inline;
mod markdown;
mod media_table;
mod scan;
mod schemes;
mod source_syntax;
mod spans;
pub mod table;
mod table_attrs;
mod table_x;
pub mod taskpaper;
mod tex;
mod tex_commands;
mod tex_math;
mod title;
mod unicode;
mod widths;
mod write_table;
#[cfg(feature = "yaml")]
mod yaml;

pub use ext::{Extension, Extensions, FormatError};
pub use html::{HtmlPiece, to_html, to_html_notes, to_html_piece};
pub use markdown::{Wrap, WriteOptions, to_markdown, to_markdown_with};
pub use panir;
pub use source_syntax::remove_source_marks;
pub use spans::{Span, SpanKind};

use panir::Pandoc;

/// How to read a document.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Options {
    pub extensions: Extensions,
    /// Expand tabs to spaces, with tab stops this far apart, before parsing,
    /// as the `pandoc` command does (`--tab-stop`, default 4); 0 keeps them
    /// (`--preserve-tabs`), and CommonMark's own tab rules apply.
    pub tab_stop: usize,
    /// The line length pandoc's markdown reader measures tables against
    /// (`--columns`, default 72): a pipe table with a longer row, and every
    /// grid table, get relative widths from it. pfm only, and only without
    /// table_width_attributes (pfm's default), where widths come from a
    /// `widths` attribute instead.
    pub columns: usize,
    /// Where the text came from: the files in it, in order. Only
    /// rebase_relative_paths uses them. ([`join_files`] makes the text and
    /// these from several files.)
    pub sources: Vec<Source>,
    /// Read only these lines of the text, each range (its first and last
    /// line, counted from 1 as [`HtmlBlock::lines`] counts them) a
    /// *fragment*; empty (the default): the whole text, one fragment.
    ///
    /// The fragments are one document for all that a document resolves as
    /// a whole: link reference definitions, footnotes (numbered across them
    /// and written once, at the end), example list numbers, automatic
    /// identifiers kept unique, headings as implicit references,
    /// citations' note numbers. Each has a block structure of its own, as
    /// if it were read alone: whatever a fragment leaves open (a fenced
    /// code block, a list, a block quote, a `<div>`, an attribute block)
    /// ends with it, and a fragment's first lines continue nothing before
    /// it (no definition's term, no table's caption). What is between
    /// fragments is not read at all; lines and offsets stay the text's.
    /// A metadata or title block is read only at the start of a first
    /// fragment that begins at line 1.
    ///
    /// For a text whose readable parts are interleaved with other things
    /// (a notebook's Markdown cells, between its code cells). The ranges
    /// are taken as given, in order: one that begins at or before the end
    /// of the one before begins after it, and one left empty is no
    /// fragment.
    pub fragments: Vec<(usize, usize)>,
}

/// A file that the text, or a part of it from a line on, came from
/// ([`Options::sources`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Source {
    /// The text's line (counting from 1) where the file begins.
    pub first_line: usize,
    /// The file's path, as given: links in the file are rebased on its
    /// directory (rebase_relative_paths).
    pub path: String,
}

impl Options {
    pub fn new(extensions: Extensions) -> Self {
        Options {
            extensions,
            tab_stop: 4,
            columns: 72,
            sources: Vec::new(),
            fragments: Vec::new(),
        }
    }

    /// For a metadata value's text, read as markdown.
    #[cfg(feature = "yaml")]
    fn inner(&self) -> Options {
        Options {
            // (a value is no document: no metadata or title block in it)
            extensions: self
                .extensions
                .without(Extension::YamlMetadataBlock)
                .without(Extension::PandocTitleBlock)
                .without(Extension::MmdTitleBlock)
                .without(Extension::SourceSyntax),
            tab_stop: 0,
            columns: self.columns,
            sources: Vec::new(),
            fragments: Vec::new(),
        }
    }
}

/// Files, each a path and its contents, as the `pandoc` command joins
/// them: each without a byte order mark, ending with a line ending, and a
/// blank line between them. Returns the text and the sources for
/// [`Options::sources`].
pub fn join_files<P: AsRef<str>, T: AsRef<str>>(files: &[(P, T)]) -> (String, Vec<Source>) {
    let mut text = String::new();
    let mut sources = Vec::new();
    // the line endings in `text` so far
    let mut lines = 0;
    for (i, (path, content)) in files.iter().enumerate() {
        let (path, content) = (path.as_ref(), content.as_ref());
        let content = content.strip_prefix('\u{feff}').unwrap_or(content);
        if i > 0 {
            if !text.ends_with(['\n', '\r']) {
                text.push('\n');
                lines += 1;
            }
            text.push('\n');
            lines += 1;
        }
        sources.push(Source {
            first_line: lines + 1,
            path: path.to_owned(),
        });
        text.push_str(content);
        lines += line_endings(content);
    }
    (text, sources)
}

impl Default for Options {
    fn default() -> Self {
        Options::new(Extensions::COMMONMARK)
    }
}

/// Read a document (CommonMark with the given extensions) into pandoc's AST,
/// as `pandoc -f commonmark+...` does.
pub fn parse(input: &str, ext: Extensions) -> Pandoc {
    parse_with(input, &Options::new(ext))
}

/// Read a document in a pandoc format such as `commonmark_x+smart`.
pub fn parse_format(input: &str, format: &str) -> Result<Pandoc, FormatError> {
    Ok(parse(input, Extensions::from_format(format)?))
}

/// `Options::fragments` made apart and in order (see there); `None` for
/// the whole text, `Some` of none for nothing.
fn fragments(opts: &Options) -> Option<Vec<(usize, usize)>> {
    if opts.fragments.is_empty() {
        return None;
    }
    let mut out: Vec<(usize, usize)> = Vec::with_capacity(opts.fragments.len());
    for &(a, b) in &opts.fragments {
        let a = a.max(out.last().map_or(1, |l| l.1 + 1));
        if a <= b {
            out.push((a, b));
        }
    }
    Some(out)
}

/// The input made ready: tabs expanded, normalized, the metadata block (if
/// any) read and split off.
struct Prepared<'a> {
    /// the input itself where nothing had to change
    text: std::borrow::Cow<'a, str>,
    /// where the body starts, and how many lines come before it
    body: usize,
    /// where a title block (pfm) ends, 0 if there is none
    title: usize,
    lines: usize,
    /// the lines of the YAML metadata block at the top, its delimiters'
    /// among them: 0 if there is none, or a title block comes first
    #[cfg_attr(not(feature = "yaml"), allow(dead_code))]
    yaml_lines: usize,
    meta: panir::Meta,
    /// citations' note numbers so far (pandoc's markdown counts the
    /// metadata's first)
    notes: cite::NoteNumbers,
    /// the fragments' lines in the body (`Options::fragments`): empty for
    /// the whole body; one past its end when none is left
    parts: Vec<(usize, usize)>,
}

/// pfm: the metadata blocks at the top of each file after the first
/// (`opts.sources`), merged into `meta` in order, a later file's key
/// replacing an earlier one's (as pandoc's markdown). The text with each
/// block's lines left empty, if there was one.
#[cfg(feature = "yaml")]
fn file_metadata(
    text: &str,
    body: usize,
    opts: &Options,
    meta: &mut panir::Meta,
) -> Option<String> {
    // where each line begins
    let mut starts = vec![0];
    starts.extend(text.match_indices('\n').map(|(i, _)| i + 1));
    let start = |line: usize| starts.get(line - 1).copied().unwrap_or(text.len());
    let inner = opts.inner();
    let parse = |s: &str, unterminated: bool| read(s, &inner, Whole::Value { unterminated }).blocks;
    let mut cuts = Vec::new();
    // (one limit for all the later files' blocks: there may be many files)
    let mut aliases = yaml::ALIAS_LIMIT;
    for (k, file) in opts.sources.iter().enumerate().skip(1) {
        let from = start(file.first_line.max(1));
        // (a block ends within its file: an unclosed one is no block)
        let to = opts
            .sources
            .get(k + 1)
            .map_or(text.len(), |next| start(next.first_line.max(1)));
        if from < body || from >= to {
            continue;
        }
        if let Some((yaml_text, end)) = yaml::front_matter(&text[from..to])
            && let Some(m) = yaml::metadata(yaml_text, &mut aliases, &parse)
        {
            meta.extend(m);
            cuts.push((from, from + end));
        }
    }
    if cuts.is_empty() {
        return None;
    }
    let mut out = String::with_capacity(text.len());
    let mut at = 0;
    for (a, b) in cuts {
        out.push_str(&text[at..a]);
        out.extend(std::iter::repeat_n('\n', text[a..b].matches('\n').count()));
        at = b;
    }
    out.push_str(&text[at..]);
    Some(out)
}

/// With `unterminated`, the text is a metadata value, read as it is; a
/// document's last line is ended if the input does not end it.
fn prepare<'a>(input: &'a str, opts: &Options, unterminated: bool) -> Prepared<'a> {
    let mut p = prepare_meta(input, opts, unterminated);
    if opts.extensions.is_pfm() && opts.extensions.has(Extension::Citations) {
        p.notes.meta(&mut p.meta);
    }
    p
}

fn prepare_meta<'a>(input: &'a str, opts: &Options, unterminated: bool) -> Prepared<'a> {
    use std::borrow::Cow;
    // a byte order mark is not text (the pandoc command drops it, as cmark
    // does)
    let input = input.strip_prefix('\u{feff}').unwrap_or(input);
    // each step copies the text only if it changes it
    let owned = |c: Cow<'_, str>| match c {
        Cow::Owned(s) => Some(s),
        Cow::Borrowed(_) => None,
    };
    let mut text = unix_line_endings(input);
    if let Some(expanded) = owned(expand_tabs(&text, opts.tab_stop)) {
        text = Cow::Owned(expanded);
    }
    if let Some(nfc) = owned(normalize(&text)) {
        text = Cow::Owned(nfc);
    }
    // The end of the input ends its last line (CommonMark: "a line ending
    // or the end of file"): a document reads as if a line ending followed
    // it, so the same with one and without (the pandoc command adds one
    // too). What would differ: a block left open at the end keeps the
    // empty line after it, and metadata's closing `---` wants its line
    // ended.
    if !unterminated && !text.is_empty() && !text.ends_with(['\n', '\r']) {
        let mut ended = String::with_capacity(text.len() + 1);
        ended.push_str(&text);
        ended.push('\n');
        text = Cow::Owned(ended);
    }
    let ext = opts.extensions.without(Extension::SourceSyntax);
    let fragments = fragments(opts);
    // where a metadata or title block may be: the whole text, or the first
    // fragment if it begins the text
    let head: &str = match &fragments {
        None => &text,
        Some(f) => match f.first() {
            Some(&(1, last)) => {
                let mut end = 0;
                for _ in 0..last {
                    match text[end..].find('\n') {
                        Some(k) => end += k + 1,
                        None => {
                            end = text.len();
                            break;
                        }
                    }
                }
                &text[..end]
            }
            _ => "",
        },
    };
    // pfm: a title block first; YAML's values, after it, win over its
    let pandoc_title = (ext.is_pfm() && ext.has(Extension::PandocTitleBlock))
        .then(|| title::title_block(head, ext))
        .flatten();
    let mmd_title = || {
        (ext.is_pfm() && ext.has(Extension::MmdTitleBlock))
            .then(|| title::mmd_title_block(head))
            .flatten()
    };
    // (mutated only with YAML)
    #[cfg_attr(not(feature = "yaml"), allow(unused_mut))]
    let (mut meta, mut body) = pandoc_title.or_else(mmd_title).unwrap_or_default();
    let title = body;
    #[cfg_attr(not(feature = "yaml"), allow(unused_mut))]
    let mut yaml_lines = 0;
    #[cfg(feature = "yaml")]
    if ext.has(Extension::YamlMetadataBlock)
        && let Some((yaml_text, end)) = yaml::front_matter(&head[body.min(head.len())..])
    {
        let inner = opts.inner();
        // (a value without a final line ending is parsed without one,
        // by pandoc's markdown and by commonmark-hs alike:
        // `block::parse_unterminated`)
        let parse =
            |s: &str, unterminated: bool| read(s, &inner, Whole::Value { unterminated }).blocks;
        if let Some(yaml_meta) = yaml::metadata(yaml_text, &mut { yaml::ALIAS_LIMIT }, &parse) {
            if body == 0 {
                yaml_lines = yaml_text.matches('\n').count() + 2;
            }
            body += end;
            // (as pandoc: a YAML block's value replaces the title block's)
            for (k, v) in yaml_meta {
                meta.insert(k, v);
            }
        }
    }
    // pfm: a metadata block at the top of each later file too (Kolen,
    // 2026-12-16), a later file's keys winning, as pandoc's markdown
    // merges them; its lines are left blank, so that lines keep their
    // numbers
    #[cfg(feature = "yaml")]
    if ext.is_pfm()
        && ext.has(Extension::YamlMetadataBlock)
        && fragments.is_none()
        && opts.sources.len() > 1
        && let Some(blanked) = file_metadata(&text, body, opts, &mut meta)
    {
        text = std::borrow::Cow::Owned(blanked);
    }
    let lines = text[..body].matches('\n').count();
    // the fragments in the body's lines
    let parts = match fragments {
        None => Vec::new(),
        Some(f) => {
            let mut parts: Vec<(usize, usize)> = f
                .into_iter()
                .filter(|&(_, b)| b > lines)
                .map(|(a, b)| (a.saturating_sub(lines).max(1), b - lines))
                .collect();
            if parts.is_empty() {
                // (a fragment past every line: nothing is read)
                parts.push((usize::MAX, usize::MAX));
            }
            parts
        }
    };
    Prepared {
        text,
        body,
        title,
        lines,
        yaml_lines,
        meta,
        notes: cite::NoteNumbers::default(),
        parts,
    }
}

/// What is read as a whole.
#[derive(Clone, Copy, PartialEq)]
enum Whole {
    Document,
    /// a metadata value; `unterminated`: read as having no final line
    /// ending, as pandoc reads one (see `block::parse_unterminated`)
    Value {
        unterminated: bool,
    },
}

/// Parse a prepared input; each top-level block, converted, goes to `f`,
/// with the lines of the input it came from (first and last, from 1).
fn convert_each(
    p: &Prepared,
    opts: &Options,
    what: Whole,
    mut f: impl FnMut(Vec<panir::Block>, (usize, usize)),
) {
    let ext = opts.extensions.without(Extension::YamlMetadataBlock);
    let text = &p.text[p.body..];
    let tree = match what {
        Whole::Document => block::parse_blocks(text, ext, &p.parts),
        Whole::Value {
            unterminated: false,
        } => block::parse_inside(text, ext, false),
        Whole::Value { unterminated: true } => block::parse_unterminated(text, ext),
    };
    let mut notes = ext.has(Extension::Citations).then(|| p.notes.clone());
    convert::convert_each(
        &tree,
        ext,
        opts.columns,
        &convert::Sources::new(&opts.sources, p.lines),
        |mut bs, (first, last)| {
            if let Some(n) = &mut notes {
                n.blocks(&mut bs);
            }
            // (the lines before the body: a title or metadata block)
            f(bs, (p.lines + first, p.lines + last))
        },
    );
}

/// The whole document, or a metadata value: its blocks and metadata.
fn read(input: &str, opts: &Options, what: Whole) -> Pandoc {
    let unterminated = what == Whole::Value { unterminated: true };
    // a metadata value of one line has no line ending: a backslash at its
    // end is a backslash, as pandoc's markdown reads it (its line break is
    // a backslash before a line ending)
    let plain;
    let opts = if unterminated && opts.extensions.has(Extension::EscapedLineBreaks) {
        plain = Options {
            extensions: opts.extensions.without(Extension::EscapedLineBreaks),
            ..opts.clone()
        };
        &plain
    } else {
        opts
    };
    let p = prepare(input, opts, unterminated);
    let mut blocks = Vec::new();
    convert_each(&p, opts, what, |bs, _| blocks.extend(bs));
    let mut doc = Pandoc::new(blocks);
    doc.meta = p.meta;
    if opts.extensions.has(Extension::SourceSyntax) {
        source_syntax::settle(&mut doc, None);
    }
    doc
}

/// The options without source_syntax, whose marks no HTML has.
fn unmarked(opts: &Options) -> std::borrow::Cow<'_, Options> {
    if opts.extensions.has(Extension::SourceSyntax) {
        std::borrow::Cow::Owned(Options {
            extensions: opts.extensions.without(Extension::SourceSyntax),
            ..opts.clone()
        })
    } else {
        std::borrow::Cow::Borrowed(opts)
    }
}

/// Read a document with the given options.
pub fn parse_with(input: &str, opts: &Options) -> Pandoc {
    read(input, opts, Whole::Document)
}

/// How many lines the YAML metadata block at the top of a text takes, its
/// two delimiters among them, if the text begins with one that is read as
/// metadata (for a formatter that keeps it as it was typed: its comments
/// and its values' types are not in the AST).
///
/// ```
/// use pandadown::{Extensions, Options, metadata_block};
///
/// let opts = Options::new(Extensions::PFM);
/// assert_eq!(metadata_block("---\ntitle: a # b\n---\n\ntext\n", &opts), Some(3));
/// assert_eq!(metadata_block("---\n\ntext\n", &opts), None);
/// ```
#[cfg(feature = "yaml")]
pub fn metadata_block(input: &str, opts: &Options) -> Option<usize> {
    let lines = prepare_meta(input, opts, false).yaml_lines;
    (lines > 0).then_some(lines)
}

/// Markdown straight to HTML (as [`parse_with`] then [`to_html`]), one
/// top-level block at a time: the whole AST is never in memory at once.
pub fn markdown_to_html(input: &str, opts: &Options) -> String {
    let opts = &*unmarked(opts);
    let p = prepare(input, opts, false);
    let mut w = html::Writer::new();
    convert_each(&p, opts, Whole::Document, |bs, _| w.top_blocks(&bs));
    w.finish()
}

/// A piece of the HTML that [`markdown_to_html_blocks`] gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HtmlBlock {
    pub html: String,
    /// The lines of the input it came from, first and last, counted from 1
    /// as the reader counts them (a line ends at `\n`, `\r\n` or a lone
    /// `\r`); `None` for what has no single place in it: the end, where the
    /// writer puts the footnotes and the final line ending.
    pub lines: Option<(usize, usize)>,
}

/// [`markdown_to_html`]'s HTML in pieces, each with the lines of the input
/// it came from (a source map of the top level): one piece for each
/// top-level block, in order, and one for the end. The pieces, joined, are
/// `markdown_to_html`'s HTML exactly. A piece begins with the line ending
/// that separates it from the one before; a block that writes nothing
/// (raw TeX) has an empty piece.
///
/// A block's lines run from its first to its last that is not blank; a
/// table's include its caption (pfm), a block's the attribute block just
/// before it. What makes no block of its own belongs to no piece: a
/// metadata or title block, footnotes' definitions (their text is in the
/// end piece), link reference definitions on their own. The rules, and
/// how they compare with pandoc's `sourcepos`: DESIGN.md, "Source
/// positions".
///
/// ```
/// use pandadown::{Extensions, HtmlBlock, Options};
///
/// let blocks = pandadown::markdown_to_html_blocks("# Hi\n\nSome *text*\nhere.\n", &Options::new(Extensions::GFM));
/// assert_eq!(blocks[1], HtmlBlock { html: "\n<p>Some <em>text</em>\nhere.</p>".into(), lines: Some((3, 4)) });
/// ```
pub fn markdown_to_html_blocks(input: &str, opts: &Options) -> Vec<HtmlBlock> {
    markdown_to_html_blocks_with(input, opts, |_| |_: &mut Vec<panir::Block>| {})
}

/// [`markdown_to_html_blocks`] through a filter of one block at a time:
/// `filter` is given the metadata, once, and gives the function that
/// changes each top-level block before it is written (footnotes in it
/// included). What it leaves in the place of a block is that block's
/// piece, with its lines.
///
/// ```
/// use pandadown::{Extensions, Options, panir::Block};
///
/// let opts = Options::new(Extensions::PFM);
/// let blocks = pandadown::markdown_to_html_blocks_with("---\nrules: false\n---\n\na\n\n---\n", &opts, |meta| {
///     let rules = meta.contains_key("rules");
///     move |blocks: &mut Vec<Block>| blocks.retain(|b| !(rules && matches!(b, Block::HorizontalRule)))
/// });
/// assert_eq!(blocks[0].html, "<p>a</p>");
/// assert_eq!((blocks[1].html.as_str(), blocks[1].lines), ("", Some((7, 7))));
/// ```
pub fn markdown_to_html_blocks_with<F: FnMut(&mut Vec<panir::Block>)>(
    input: &str,
    opts: &Options,
    filter: impl FnOnce(&mut panir::Meta) -> F,
) -> Vec<HtmlBlock> {
    let opts = &*unmarked(opts);
    let mut p = prepare(input, opts, false);
    let mut filter = filter(&mut p.meta);
    let mut w = html::Writer::new();
    // where each block's HTML ends
    let mut ends = Vec::new();
    convert_each(&p, opts, Whole::Document, |mut bs, lines| {
        filter(&mut bs);
        w.top_blocks(&bs);
        ends.push((w.len(), lines));
    });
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

/// Where each piece of syntax is in the input: a list of [`Span`]s, each a
/// range of bytes of `input` (as given: before tabs are expanded, the text
/// normalized, a byte order mark dropped; always on character boundaries)
/// and what is there. An *element* is a construct's whole extent (a
/// heading, emphasis, a link and its text, destination and title, a code
/// block...); a *marker* is syntax that is not content (`#`, `**`, a
/// code span's backticks, a list item's bullet, `>`, an escape's
/// backslash...), inside the element it belongs to
/// ([`SpanKind::is_marker`]). For an editor: to style the source as the
/// reader reads it, the same reader as its preview.
///
/// The spans come in document order: by start, an outer one before the
/// ones inside it. Any two nest or are apart, never cross. What has no
/// span yet (DESIGN.md, "Source spans", has the table) is text,
/// unstyled. The reading is [`parse_with`]'s: a span is there exactly when
/// the AST has its construct, but where noted (a footnote's definition no
/// reference uses still has its spans).
///
/// ```
/// use pandadown::{Extensions, Options, Span, SpanKind};
///
/// let spans = pandadown::source_spans("# Hi *you*\n", &Options::new(Extensions::GFM));
/// let kinds: Vec<(&str, SpanKind)> = spans.iter().map(|s| (&"# Hi *you*\n"[s.range.clone()], s.kind)).collect();
/// assert_eq!(kinds, [
///     ("# Hi *you*", SpanKind::Heading(1)),
///     ("#", SpanKind::HeadingMarker),
///     ("*you*", SpanKind::Emphasis),
///     ("*", SpanKind::EmphasisMarker),
///     ("*", SpanKind::EmphasisMarker),
/// ]);
/// ```
pub fn source_spans(input: &str, opts: &Options) -> Vec<Span> {
    source_spans_where(input, opts, |_| true)
}

/// [`source_spans`], only the spans whose kind `keep` takes: the same
/// spans as its answer filtered, without holding the others (but one
/// block's at a time). For a reader of a few kinds in a large text (an
/// editor's scan of every link's destination: `LinkDestination`,
/// `WikiLink`), whose memory is then that of the spans it keeps.
///
/// ```
/// use pandadown::{Extensions, Options, SpanKind};
///
/// let text = "# [a](x.md)\n\n*[b](<y z.md> \"t\")*\n\n[r]: w.md\n";
/// let spans = pandadown::source_spans_where(text, &Options::new(Extensions::COMMONMARK_X), |k| {
///     k == SpanKind::LinkDestination
/// });
/// let dests: Vec<&str> = spans.iter().map(|s| &text[s.range.clone()]).collect();
/// assert_eq!(dests, ["x.md", "<y z.md>", "w.md"]);
/// ```
pub fn source_spans_where(
    input: &str,
    opts: &Options,
    keep: impl Fn(SpanKind) -> bool,
) -> Vec<Span> {
    let p = prepare(input, opts, false);
    let ext = opts
        .extensions
        .without(Extension::YamlMetadataBlock)
        .without(Extension::SourceSyntax);
    let tree = block::parse_recording(&p.text[p.body..], ext, &p.parts);
    let mut raw = tree.element_spans();
    raw.retain(|r| keep(r.kind));
    if let Some(r) = &tree.rec {
        raw.extend(r.spans.iter().filter(|r| keep(r.kind)));
    }
    convert::inline_spans(&tree, ext, &keep, &mut raw);
    spans::finish(input, &p.text, (p.title, p.body), opts.tab_stop, &keep, raw)
}

/// Markdown straight to pandoc's JSON (as [`parse_with`] then
/// `panir::to_string`), one top-level block at a time.
pub fn markdown_to_json<W: std::io::Write>(
    input: &str,
    opts: &Options,
    mut out: W,
) -> std::io::Result<()> {
    // (a label is settled over the whole document)
    if opts.extensions.has(Extension::SourceSyntax) {
        return out.write_all(panir::to_string(&parse_with(input, opts)).as_bytes());
    }
    let mut p = prepare(input, opts, false);
    let mut head = Pandoc::new(Vec::new());
    head.meta = std::mem::take(&mut p.meta);
    let envelope = panir::to_string(&head);
    // `...,"blocks":[]}`: the blocks go between the brackets
    let open = envelope
        .strip_suffix("]}")
        .expect("pandoc's JSON ends with its blocks");
    out.write_all(open.as_bytes())?;
    let mut first = true;
    let mut err = Ok(());
    convert_each(&p, opts, Whole::Document, |bs, _| {
        for b in bs {
            if err.is_err() {
                return;
            }
            if !first {
                err = out.write_all(b",");
            }
            first = false;
            if err.is_ok() {
                err = serde_json::to_writer(&mut out, &b).map_err(std::io::Error::from);
            }
        }
    });
    err?;
    out.write_all(b"]}")
}

/// Line endings as `\n`: CommonMark's three (`\n`, `\r\n`, a lone `\r`)
/// read the same in all that follows (the title block, YAML's block, the
/// blocks), which then looks for `\n` alone.
pub(crate) fn unix_line_endings(input: &str) -> std::borrow::Cow<'_, str> {
    if !input.contains('\r') {
        return input.into();
    }
    let mut out = String::with_capacity(input.len());
    let mut rest = input;
    while let Some(k) = rest.find('\r') {
        out.push_str(&rest[..k]);
        out.push('\n');
        rest = &rest[k + 1..];
        rest = rest.strip_prefix('\n').unwrap_or(rest);
    }
    out.push_str(rest);
    out.into()
}

/// How many line endings `s` has (`\n`, `\r\n` or a lone `\r` each one).
fn line_endings(s: &str) -> usize {
    let b = s.as_bytes();
    (0..b.len())
        .filter(|&i| b[i] == b'\n' || b[i] == b'\r' && b.get(i + 1) != Some(&b'\n'))
        .count()
}

/// Each tab becomes spaces up to the next tab stop (every `tab_stop`
/// characters from the start of its line); `tab_stop` 0 keeps tabs.
///
/// The clean room's site `tab-expansion`: cleanroom/contracts/tab-expansion.md.
pub(crate) fn expand_tabs(input: &str, tab_stop: usize) -> std::borrow::Cow<'_, str> {
    // the common case (no tab, or tabs kept) is the input itself, uncopied
    let Some(first) = input.find('\t').filter(|_| tab_stop > 0) else {
        return std::borrow::Cow::Borrowed(input);
    };
    let mut out = String::with_capacity(input.len() + 8);
    // the text before the first tab is copied as it is; the column count
    // starts at the start of the first tab's line
    let line_start = input[..first].rfind(['\n', '\r']).map_or(0, |k| k + 1);
    out.push_str(&input[..line_start]);
    // a column is a character (a scalar value), whatever its display width;
    // `\n`, `\r\n` and a lone `\r` all end a line, and none of them is a
    // column of the next one
    let mut col = 0usize;
    for c in input[line_start..].chars() {
        match c {
            '\t' => {
                let n = tab_stop - col % tab_stop;
                out.extend(std::iter::repeat_n(' ', n));
                col += n;
            }
            '\n' | '\r' => {
                out.push(c);
                col = 0;
            }
            _ => {
                out.push(c);
                col += 1;
            }
        }
    }
    std::borrow::Cow::Owned(out)
}

/// NFC, and U+0000 replaced, as commonmark-hs does before parsing.
pub(crate) fn normalize(input: &str) -> std::borrow::Cow<'_, str> {
    use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};
    let mut s = std::borrow::Cow::Borrowed(input);
    if input.contains('\0') {
        s = std::borrow::Cow::Owned(input.replace('\0', "\u{FFFD}"));
    }
    // line by line (nothing composes across a line ending): below U+0300
    // nothing composes (and U+0300 is the first character whose UTF-8 begins
    // with 0xCC: a line of lesser bytes is NFC, unread), and most other
    // lines are NFC too (a quick check, which reads characters)
    // (inlined: called once a line)
    #[inline(always)]
    fn nfc(line: &str) -> bool {
        line.bytes().all(|b| b < 0xCC) || is_nfc_quick(line.chars()) == IsNormalized::Yes
    }
    let mut lines = s.split_inclusive('\n');
    let mut at = 0;
    for line in lines.by_ref() {
        if !nfc(line) {
            // copied from the first line that is not
            let mut out = String::with_capacity(s.len());
            out.push_str(&s[..at]);
            out.extend(line.nfc());
            for line in lines {
                if nfc(line) {
                    out.push_str(line);
                } else {
                    out.extend(line.nfc());
                }
            }
            return std::borrow::Cow::Owned(out);
        }
        at += line.len();
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tabs_expand_to_stops_from_each_line_start() {
        // characters, not bytes, count; every line ending restarts the count
        assert_eq!(expand_tabs("é\tx", 4), "é   x");
        for nl in ["\n", "\r\n", "\r"] {
            assert_eq!(
                expand_tabs(&format!("ab{nl}\tc\td"), 4),
                format!("ab{nl}    c   d")
            );
        }
        assert_eq!(expand_tabs("a\tb", 0), "a\tb");
        // a tab-indented code block after lone carriage returns (was a
        // paragraph: the tab was counted from the line before)
        let html = markdown_to_html("x\r\r\tcode\n", &Options::default());
        assert_eq!(html, "<p>x</p>\n<pre><code>code</code></pre>\n");
    }

    /// tex_math_gfm's math blocks are found after the blocks are made, as
    /// pandoc does: in a tight list, still a `Para` (not made `Plain`);
    /// inline math loses its backticks, in a note too.
    #[test]
    fn gfm_math() {
        let doc = parse(
            "- a\n- ```math\n  x\n  ```\n\n$`y`$[^1]\n\n[^1]: $`z`$\n",
            Extensions::GFM,
        );
        assert_eq!(
            to_html(&doc),
            "<ul>\n<li>a</li>\n<li><p><span class=\"math display\">\\[x\\]</span></p></li>\n</ul>\n\
             <p><span class=\"math inline\">\\(y\\)</span><a href=\"#fn1\" class=\"footnote-ref\" \
             id=\"fnref1\" role=\"doc-noteref\"><sup>1</sup></a></p>\n\
             <section id=\"footnotes\" class=\"footnotes footnotes-end-of-document\" role=\"doc-endnotes\">\n\
             <hr />\n<ol>\n<li id=\"fn1\"><p><span class=\"math inline\">\\(z\\)</span><a href=\"#fnref1\" \
             class=\"footnote-back\" role=\"doc-backlink\">↩︎</a></p></li>\n</ol>\n</section>\n"
        );
    }

    /// A metadata value without a final line ending: an HTML block's text
    /// has none either (as commonmark-hs's), but the value's end ends its
    /// last line, as CommonMark's spec says: `***` is a thematic break
    /// (commonmark-hs's is text: DESIGN.md, "Upstream issues" 5).
    #[cfg(feature = "yaml")]
    #[test]
    fn metadata_value_without_a_line_ending() {
        let doc = parse(
            "---\na: \"<div>\\nx\"\nb: \"x\\n\\n***\"\n---\n",
            Extensions::COMMONMARK_X,
        );
        let json = panir::to_string(&doc);
        assert!(
            json.contains(
                r#""a":{"t":"MetaInlines","c":[{"t":"RawInline","c":["html","<div>\nx"]}]}"#
            ),
            "{json}"
        );
        assert!(
            json.contains(r#""b":{"t":"MetaInlines","c":[{"t":"Str","c":"x"},{"t":"LineBreak"}]}"#),
            "{json}"
        );
    }

    /// The end of the input ends its last line (issue #18): a block left
    /// open there reads as with a final line ending (as the pandoc
    /// command's input always has), and so does metadata's closing line.
    #[test]
    fn input_without_a_final_line_ending() {
        let ext = Extensions::COMMONMARK_X;
        for text in [
            "<!--",
            "a\n<!--",
            "```\na",
            "- a\n\n  ~~~\n  b",
            "> <div>",
            "a\r",
        ] {
            assert_eq!(
                parse(text, ext),
                parse(&format!("{text}\n"), ext),
                "{text:?}"
            );
            let opts = Options::new(ext);
            assert_eq!(
                markdown_to_html(text, &opts),
                markdown_to_html(&format!("{text}\n"), &opts),
                "{text:?}"
            );
        }
        let json = panir::to_string(&parse("<!--", ext));
        assert!(json.contains(r#"["html","<!--\n\n"]"#), "{json}");
        let json = panir::to_string(&parse("```\na", ext));
        assert!(json.contains(r#""a\n"]"#), "{json}");
        #[cfg(feature = "yaml")]
        {
            let doc = parse("---\ntitle: x\n---", ext);
            assert!(doc.blocks.is_empty() && doc.meta.contains_key("title"));
        }
    }

    #[test]
    fn byte_order_mark_dropped() {
        let doc = parse("\u{feff}# Hi", Extensions::COMMONMARK);
        assert_eq!(to_html(&doc), "<h1>Hi</h1>\n");
        let files = [
            ("a".to_owned(), "a\n".to_owned()),
            ("b".to_owned(), "\u{feff}# b".to_owned()),
        ];
        assert_eq!(join_files(&files).0, "a\n\n# b");
    }

    #[test]
    fn files_join_with_their_first_lines() {
        let files = [
            ("a.md".to_owned(), "1\n2".to_owned()),
            ("b.md".to_owned(), "3\n".to_owned()),
            ("c.md".to_owned(), "4".to_owned()),
        ];
        let (text, sources) = join_files(&files);
        assert_eq!(text, "1\n2\n\n3\n\n4");
        let firsts: Vec<usize> = sources.iter().map(|s| s.first_line).collect();
        assert_eq!(firsts, [1, 4, 6]);
        for s in &sources {
            let line = text.split('\n').nth(s.first_line - 1).unwrap();
            assert_eq!(&files.iter().find(|f| f.0 == s.path).unwrap().1[..1], line);
        }
    }

    /// Each table that is binary-searched is strictly sorted (and a range
    /// table's ranges are in order, apart): generated tables are only
    /// right as long as their generators sort.
    #[test]
    fn tables_are_sorted() {
        fn sorted<K: Ord + std::fmt::Debug>(name: &str, keys: impl Iterator<Item = K>) {
            let keys: Vec<K> = keys.collect();
            if let Some(w) = keys.windows(2).find(|w| w[0] >= w[1]) {
                panic!("{name}: {:?} before {:?}", w[0], w[1]);
            }
        }
        fn ranges(name: &str, t: &[(u32, u32)]) {
            if let Some((lo, hi)) = t.iter().find(|(lo, hi)| lo > hi) {
                panic!("{name}: the range {lo:#x}..={hi:#x} is empty");
            }
            if let Some(w) = t.windows(2).find(|w| w[0].1 >= w[1].0) {
                panic!("{name}: {:x?} overlaps or follows {:x?}", w[0], w[1]);
            }
        }
        sorted("ASCII_MAP", ascii_map::ASCII_MAP.iter().map(|x| x.0));
        sorted("ALIAS", emoji_table::ALIAS.iter().map(|x| x.0.as_bytes()));
        sorted("EMOJI", emoji_table::EMOJI.iter().map(|x| x.0.as_bytes()));
        sorted("VIDEO", media_table::VIDEO.iter().map(|x| x.as_bytes()));
        sorted("AUDIO", media_table::AUDIO.iter().map(|x| x.as_bytes()));
        sorted("EMBED", media_table::EMBED.iter().map(|x| x.as_bytes()));
        sorted(
            "ENTITIES",
            entities::ENTITIES.iter().map(|x| x.0.as_bytes()),
        );
        sorted("SCHEMES", schemes::SCHEMES.iter());
        use tex_commands::*;
        for (name, t) in [
            ("ZERO_ARGS", ZERO_ARGS),
            ("ONE_ARG", ONE_ARG),
            ("NO_OPTIONS", NO_OPTIONS),
            ("INLINE", INLINE),
            ("MACRO_DEFS", MACRO_DEFS),
            ("INLINE_ENVS", INLINE_ENVS),
            ("DECLARATIONS", DECLARATIONS),
            ("DEF_OR_COMMAND", DEF_OR_COMMAND),
            ("BRACED_ARG", BRACED_ARG),
            ("ARG_OPTIONAL", ARG_OPTIONAL),
            ("ARG_ANY", ARG_ANY),
            ("ARG_NO_LETTER", ARG_NO_LETTER),
        ] {
            sorted(name, t.iter());
        }
        ranges("unicode::WORD", unicode::WORD);
        ranges("unicode::SPACE", unicode::SPACE);
        ranges("widths::WIDE", widths::WIDE);
        ranges("widths::ZERO", widths::ZERO);
    }

    #[test]
    fn normalized_to_nfc() {
        assert_eq!(normalize("e\u{301}\0"), "\u{e9}\u{fffd}");
        assert!(matches!(
            normalize("plain ascii"),
            std::borrow::Cow::Borrowed(_)
        ));
    }
}

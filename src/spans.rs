//! Source spans: where in the input each piece of syntax is (the source
//! map's second slice, `source_spans`). The block parser and the inline
//! parser record, only when asked, the ranges they already know as they
//! read; this module holds what they record into, maps their offsets (in
//! the text as the reader prepared it) back to the input as given, and
//! puts the spans in order.
//!
//! The rules (what belongs to a marker, where an element ends), what is
//! covered and how it compares with pandoc's sourcepos: DESIGN.md, "Source
//! positions".

use std::collections::HashMap;
use std::ops::Range;

/// What a [`Span`] is: an *element* (the whole extent of a construct) or
/// a *marker* (characters that are syntax, not content, inside the
/// element they belong to). [`SpanKind::is_marker`] tells them apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum SpanKind {
    // ---- block elements
    /// An ATX or setext heading, with its level.
    Heading(u8),
    ThematicBreak,
    /// A fenced or indented code block, its fences included.
    CodeBlock,
    /// A fenced code block's info string (inside its `CodeBlock`).
    InfoString,
    /// A fenced raw block (```` ```{=html} ````), its fences included.
    RawBlock,
    HtmlBlock,
    /// A block quote (and an alert), from its first `>`.
    BlockQuote,
    /// A list item, from its marker.
    ListItem,
    /// A fenced div, from its opening fence to its closing one.
    Div,
    /// A footnote's definition, from its `[^label]:`.
    FootnoteDefinition,
    /// A link reference definition.
    LinkDefinition,
    /// A pipe table (from its header row to its last row) or a grid table.
    Table,
    /// A grid table's head, a body, its foot: the lines of their rows.
    TableHead,
    TableBody,
    TableFoot,
    /// A pipe table's row (the header row too; not the delimiter row); a
    /// grid table's, its lines between the borders above and below it.
    TableRow,
    /// A pipe table's cell, its text without the spaces around it; a grid
    /// table's, on each of its lines that is not blank, its text there
    /// (after the space that `|` is followed by, without the spaces at its
    /// end): one span a line, the later ones [`Span::continued`].
    TableCell,
    /// A definition list's term.
    DefinitionTerm,
    /// A definition (of a term), from its `:` or `~`.
    Definition,
    LineBlock,
    /// YAML front matter, its `---` lines included.
    MetadataBlock,
    /// pfm's title block (`%` lines).
    TitleBlock,
    // ---- inline elements
    Emphasis,
    Strong,
    Strikeout,
    Superscript,
    Subscript,
    /// `==text==` (mark).
    Highlight,
    /// A code span.
    Code,
    Link,
    Image,
    /// A link's or image's text, inside the brackets.
    LinkText,
    /// A link's (or a definition's) destination, angle brackets included.
    LinkDestination,
    /// A link's (or a definition's) title, quotes included.
    LinkTitle,
    /// A reference link's label, or a definition's, inside the brackets.
    LinkLabel,
    /// `<http://...>`, or a bare URL or email address.
    Autolink,
    /// `[[target]]`, `[[title|target]]`.
    WikiLink,
    InlineMath,
    DisplayMath,
    /// Raw HTML inline (a tag, a declaration...).
    RawHtml,
    /// An HTML comment, inline or a block.
    HtmlComment,
    /// Raw TeX, inline or a block (pfm's raw_tex).
    RawTex,
    /// A code span with a raw attribute, `` `x`{=html} ``.
    RawInline,
    /// A bracketed span `[text]{...}`, or a `<span>` (native_spans).
    Span,
    /// `[^label]`.
    FootnoteReference,
    /// `^[text]`.
    InlineNote,
    /// A citation, `@key`, `@key [p. 3]` or `[see @key, p. 3]`.
    Citation,
    /// A citation's key, `@key` (or `-@key`), in its `Citation`.
    CitationKey,
    /// `:alias:`.
    Emoji,
    // ---- markers
    /// A heading's `#`s (opening and closing), or a setext underline.
    HeadingMarker,
    /// The delimiters of emphasis, strong, strikeout, superscript,
    /// subscript and highlight.
    EmphasisMarker,
    /// A code span's backticks, or a code block's fences.
    CodeMarker,
    /// `[`, `![`, `]`, `(`, `)` of a link, image or span; `<`, `>` of an
    /// autolink; `[[`, `]]`; `^[` of an inline note.
    LinkMarker,
    /// Math's `$`, `$$`, `\(`, `\[`... and their closers.
    MathMarker,
    /// A list item's bullet or number (`-`, `1.`, `(a)`...).
    ListMarker,
    /// A task list item's box, `[ ]` or `[x]`.
    TaskMarker,
    /// A block quote's `>`.
    QuoteMarker,
    /// An alert's `[!NOTE]`.
    AlertMarker,
    /// A fenced div's fence line, `::: {.class}` or `:::`.
    DivMarker,
    /// Attributes `{#id .class key=value}` and raw attributes `{=html}`.
    Attributes,
    /// `[^` and `]` of a footnote reference; `[^label]:` of a definition.
    FootnoteMarker,
    /// `[label]:` of a link reference definition.
    LinkDefinitionMarker,
    /// The backslash of an escape.
    Escape,
    /// An entity or character reference (`&amp;`, `&#38;`).
    Entity,
    /// A hard line break's backslash, or its trailing spaces.
    HardBreak,
    /// A `|` that separates or bounds a pipe table's cells, or a grid
    /// table's cells on a line.
    TablePipe,
    /// A grid table's border along a line: `+`, `-`, `=` and `:`, as many
    /// as run together.
    TableBorder,
    /// A pipe table's delimiter row (`|---|:--:|`).
    TableDelimiterRow,
    /// A definition's `:` or `~`.
    DefinitionMarker,
    /// A line block's `|`.
    LineBlockMarker,
    /// The `<span ...>` and `</span>` of a native span.
    HtmlTag,
}

impl SpanKind {
    /// Is it a marker (syntax, to dim or hide) rather than an element?
    pub fn is_marker(self) -> bool {
        use SpanKind::*;
        matches!(
            self,
            HeadingMarker
                | EmphasisMarker
                | CodeMarker
                | LinkMarker
                | MathMarker
                | ListMarker
                | TaskMarker
                | QuoteMarker
                | AlertMarker
                | DivMarker
                | Attributes
                | FootnoteMarker
                | LinkDefinitionMarker
                | Escape
                | Entity
                | HardBreak
                | TablePipe
                | TableBorder
                | TableDelimiterRow
                | DefinitionMarker
                | LineBlockMarker
                | HtmlTag
        )
    }

    /// The kind's name in snake case (`heading`, `emphasis_marker`), as
    /// `pandadown --spans` prints it.
    pub fn name(self) -> &'static str {
        use SpanKind::*;
        match self {
            Heading(_) => "heading",
            ThematicBreak => "thematic_break",
            CodeBlock => "code_block",
            InfoString => "info_string",
            RawBlock => "raw_block",
            HtmlBlock => "html_block",
            BlockQuote => "block_quote",
            ListItem => "list_item",
            Div => "div",
            FootnoteDefinition => "footnote_definition",
            LinkDefinition => "link_definition",
            Table => "table",
            TableHead => "table_head",
            TableBody => "table_body",
            TableFoot => "table_foot",
            TableRow => "table_row",
            TableCell => "table_cell",
            DefinitionTerm => "definition_term",
            Definition => "definition",
            LineBlock => "line_block",
            MetadataBlock => "metadata_block",
            TitleBlock => "title_block",
            Emphasis => "emphasis",
            Strong => "strong",
            Strikeout => "strikeout",
            Superscript => "superscript",
            Subscript => "subscript",
            Highlight => "highlight",
            Code => "code",
            Link => "link",
            Image => "image",
            LinkText => "link_text",
            LinkDestination => "link_destination",
            LinkTitle => "link_title",
            LinkLabel => "link_label",
            Autolink => "autolink",
            WikiLink => "wikilink",
            InlineMath => "inline_math",
            DisplayMath => "display_math",
            RawHtml => "raw_html",
            HtmlComment => "html_comment",
            RawTex => "raw_tex",
            RawInline => "raw_inline",
            Span => "span",
            FootnoteReference => "footnote_reference",
            InlineNote => "inline_note",
            Citation => "citation",
            CitationKey => "citation_key",
            Emoji => "emoji",
            HeadingMarker => "heading_marker",
            EmphasisMarker => "emphasis_marker",
            CodeMarker => "code_marker",
            LinkMarker => "link_marker",
            MathMarker => "math_marker",
            ListMarker => "list_marker",
            TaskMarker => "task_marker",
            QuoteMarker => "quote_marker",
            AlertMarker => "alert_marker",
            DivMarker => "div_marker",
            Attributes => "attributes",
            FootnoteMarker => "footnote_marker",
            LinkDefinitionMarker => "link_definition_marker",
            Escape => "escape",
            Entity => "entity",
            HardBreak => "hard_break",
            TablePipe => "table_pipe",
            TableBorder => "table_border",
            TableDelimiterRow => "table_delimiter_row",
            DefinitionMarker => "definition_marker",
            LineBlockMarker => "line_block_marker",
            HtmlTag => "html_tag",
        }
    }
}

/// A stretch of the input, in bytes, and what it is. See
/// [`source_spans`](crate::source_spans).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Span {
    pub range: Range<usize>,
    pub kind: SpanKind,
    /// The span goes on an element (or marker) begun on an earlier line:
    /// a grid table's cell is a rectangle of the text, so what is in it
    /// and runs over several of its lines (emphasis, a list item, the
    /// cell itself) is a span on each of those lines, the first not
    /// continued and the later ones continued.
    pub continued: bool,
    /// The span's element goes on in a later span (on a later line of a
    /// grid table's cell): all of a split element's pieces but the last.
    pub continues: bool,
}

/// A span as a parser records it: in the coordinates of the text it reads
/// (a leaf's inline text, or the document's body), with its depth, which
/// orders spans of the same range (the outer first).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Raw {
    pub start: usize,
    pub end: usize,
    pub kind: SpanKind,
    pub depth: u32,
    /// `Span::continued`, `Span::continues`
    pub cont: bool,
    pub more: bool,
}

impl Raw {
    pub fn new(start: usize, end: usize, kind: SpanKind, depth: u32) -> Raw {
        Raw {
            start,
            end,
            kind,
            depth,
            cont: false,
            more: false,
        }
    }
}

/// A grid table cell's text as lines of the text around it: each line's
/// offset in the cell's text, its length, and where it is outside. A span
/// in the cell's text becomes a span on each line it touches (the later
/// ones continued), so that what is in two cells side by side never
/// crosses.
#[derive(Debug, Default)]
pub(crate) struct LineMap(pub Vec<(usize, usize, usize)>);

impl LineMap {
    /// `r`'s pieces, a line each, outside (`depth` added to its depth).
    pub fn split(&self, r: &Raw, depth: u32, out: &mut Vec<Raw>) {
        let lines = &self.0;
        // the line `r` begins on, and the line it ends on (an end where a
        // line begins is the line before's)
        let first = lines.partition_point(|l| l.0 <= r.start).saturating_sub(1);
        let last = lines.partition_point(|l| l.0 < r.end).saturating_sub(1);
        let from = out.len();
        for &(text, len, at) in lines.iter().take(last + 1).skip(first) {
            let s = r.start.saturating_sub(text).min(len);
            let e = r.end.saturating_sub(text).min(len);
            if s < e {
                out.push(Raw {
                    start: at + s,
                    end: at + e,
                    kind: r.kind,
                    depth: r.depth + depth,
                    cont: r.cont || out.len() > from,
                    more: true,
                });
            }
        }
        if out.len() > from
            && let Some(l) = out.last_mut()
        {
            l.more = r.more;
        }
    }
}

// ------------------------------------------------- back to the input

/// A stretch the reader's preparation replaced: `new..new_end` of its
/// output was `old..old_end` of its input.
#[derive(Clone, Copy, Debug)]
struct Edit {
    new: usize,
    new_end: usize,
    old: usize,
    old_end: usize,
}

/// One step of the preparation, as the stretches it replaced, in order.
/// An offset maps back unchanged before the first, shifted between them;
/// inside a replaced stretch, to where the stretch began (a tab's spaces
/// all map to the tab; a character that NFC composed, to the start of what
/// it was made from); at its end, to the end of what it replaced.
#[derive(Debug, Default)]
struct Step(Vec<Edit>);

impl Step {
    fn back(&self, p: usize) -> usize {
        // the last stretch that begins at or before `p` (of a deletion and
        // a stretch at the same place, the later: `p` is past the deletion)
        let k = self.0.partition_point(|e| e.new <= p);
        let Some(e) = k.checked_sub(1).map(|k| self.0[k]) else {
            return p;
        };
        if p >= e.new_end {
            e.old_end + (p - e.new_end)
        } else {
            e.old
        }
    }
}

/// From the text as the reader prepared it back to the input: the steps
/// of `prepare` (a byte order mark dropped and `\r\n` made `\n`; tabs
/// expanded; NUL replaced; NFC), each as the stretches it replaced. Empty
/// where the preparation changed nothing, which costs one comparison.
/// (`\r` alone becomes `\n`, the same length: no stretch.) The map is
/// monotonic, so spans that nest or are apart in the prepared text still
/// do; a span inside one replaced stretch may become empty.
#[derive(Debug, Default)]
pub(crate) struct Origin {
    /// in the order they were applied
    steps: Vec<Step>,
    len: usize,
}

impl Origin {
    pub fn new(input: &str, prepared: &str, tab_stop: usize) -> Origin {
        let mut o = Origin {
            steps: Vec::new(),
            len: input.len(),
        };
        // (the end of the input ends its last line: one `\n` added)
        if prepared == input || prepared.strip_suffix('\n') == Some(input) {
            return o;
        }
        // a byte order mark, and `\r\n`
        let mut step = Step::default();
        let body = match input.strip_prefix('\u{feff}') {
            Some(rest) => {
                step.0.push(Edit {
                    new: 0,
                    new_end: 0,
                    old: 0,
                    old_end: 3,
                });
                rest
            }
            None => input,
        };
        let skip = input.len() - body.len();
        // (each `\r\n` before it took a byte off)
        for (removed, (i, _)) in body.match_indices("\r\n").enumerate() {
            let new = i - removed;
            step.0.push(Edit {
                new,
                new_end: new + 1,
                old: skip + i,
                old_end: skip + i + 2,
            });
        }
        o.push(step);
        let text = crate::unix_line_endings(body);
        // tabs, as `expand_tabs` (a column is a character)
        let mut step = Step::default();
        if tab_stop > 0 && text.contains('\t') {
            let mut col = 0;
            let mut added = 0;
            for (i, c) in text.char_indices() {
                match c {
                    '\t' => {
                        let n = tab_stop - col % tab_stop;
                        step.0.push(Edit {
                            new: i + added,
                            new_end: i + added + n,
                            old: i,
                            old_end: i + 1,
                        });
                        added += n - 1;
                        col += n;
                    }
                    '\n' => col = 0,
                    _ => col += 1,
                }
            }
        }
        o.push(step);
        let text = crate::expand_tabs(&text, tab_stop);
        // NUL, 3 bytes for 1
        let mut step = Step::default();
        for (k, (i, _)) in text.match_indices('\0').enumerate() {
            step.0.push(Edit {
                new: i + 2 * k,
                new_end: i + 2 * k + 3,
                old: i,
                old_end: i + 1,
            });
        }
        o.push(step);
        let text = text.replace('\0', "\u{FFFD}");
        o.push(nfc_step(&text));
        o
    }

    fn push(&mut self, step: Step) {
        if !step.0.is_empty() {
            self.steps.push(step);
        }
    }

    /// Where an offset of the prepared text was in the input (on a
    /// character boundary: `input` is the input).
    pub fn back(&self, input: &str, p: usize) -> usize {
        let mut p = p;
        for s in self.steps.iter().rev() {
            p = s.back(p);
        }
        let mut p = p.min(self.len);
        while !input.is_char_boundary(p) {
            p -= 1;
        }
        p
    }
}

/// NFC's step, line by line as `normalize` does it, and within a line by
/// the stretches between characters that nothing before them can change
/// (a starter that is NFC by itself: Unicode's stable boundaries), so that
/// what NFC changed is found stretch by stretch.
fn nfc_step(text: &str) -> Step {
    use unicode_normalization::char::canonical_combining_class;
    use unicode_normalization::{IsNormalized, UnicodeNormalization, is_nfc_quick};
    let mut step = Step::default();
    let nfc = |line: &str| {
        line.bytes().all(|b| b < 0xCC) || is_nfc_quick(line.chars()) == IsNormalized::Yes
    };
    let boundary = |c: char| {
        canonical_combining_class(c) == 0 && is_nfc_quick(std::iter::once(c)) == IsNormalized::Yes
    };
    let (mut at, mut new) = (0, 0);
    for line in text.split_inclusive('\n') {
        if nfc(line) {
            at += line.len();
            new += line.len();
            continue;
        }
        let mut start = 0;
        let mut stretch = |from: usize, to: usize, new: &mut usize| {
            let s = &line[from..to];
            let n: String = s.nfc().collect();
            if n != s {
                step.0.push(Edit {
                    new: *new,
                    new_end: *new + n.len(),
                    old: at + from,
                    old_end: at + to,
                });
            }
            *new += n.len();
        };
        for (k, c) in line.char_indices() {
            if k > start && boundary(c) {
                stretch(start, k, &mut new);
                start = k;
            }
        }
        stretch(start, line.len(), &mut new);
        at += line.len();
    }
    step
}

/// Where a text made of pieces of the document came from: each piece's
/// start in the text and in the document, in order. A piece that is not
/// `exact` (the spaces a partly used tab leaves, a line block's no-break
/// spaces) maps whole to its start.
#[derive(Clone, Debug, Default)]
pub(crate) struct Pieces(Vec<(usize, usize, bool)>);

impl Pieces {
    pub fn push(&mut self, text: usize, doc: usize, exact: bool) {
        self.0.push((text, doc, exact));
    }

    /// The document's offset for the text's offset `t`, of the piece that
    /// begins at or before it.
    pub fn at(&self, t: usize) -> usize {
        self.of(self.0.partition_point(|p| p.0 <= t), t)
    }

    /// As `at`, but of the piece that begins before `t`: where two pieces
    /// meet, the end of the first (for a span's end).
    pub fn end_at(&self, t: usize) -> usize {
        self.of(self.0.partition_point(|p| p.0 < t), t)
    }

    fn of(&self, k: usize, t: usize) -> usize {
        match k.checked_sub(1).map(|k| self.0[k]) {
            Some((ts, doc, true)) => doc + (t - ts),
            Some((_, doc, false)) => doc,
            None => self.0.first().map_or(t, |p| p.1),
        }
    }
}

// ----------------------------------------------------- the block parser's

/// A pipe table's row as the block parser records it: where its text
/// begins and ends (without the spaces after it), and where each of its
/// cells' text begins.
#[derive(Clone, Debug, Default)]
pub(crate) struct PipeRow {
    pub start: usize,
    pub end: usize,
    pub cells: Vec<usize>,
}

/// A link reference definition's parts, as offsets in the text it was
/// read from: the label inside its brackets, the destination (angle
/// brackets included), the title (quotes included), the end before the
/// line ending.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct DefParts {
    pub label: (usize, usize),
    pub colon: usize,
    pub dest: (usize, usize),
    pub title: Option<(usize, usize)>,
    pub end: usize,
}

/// What the block parser records when asked (`block::parse_recording`),
/// in offsets of the text it reads (the document's body): markers as it
/// meets them, and for each node where its element begins and ends and
/// where its text's pieces came from.
#[derive(Debug, Default)]
pub(crate) struct BlockRec {
    pub spans: Vec<Raw>,
    /// by node: where its element begins, and where it ends so far (the
    /// end of its last line that is not blank, or of a marker after it)
    pub start: Vec<usize>,
    pub end: Vec<usize>,
    /// by node: where its text (`Node::content`) came from, as added; and
    /// how much has been taken off its front since
    pub pieces: Vec<Pieces>,
    pub cut: Vec<usize>,
    /// by table node: each row's cells' text, where each begins (the
    /// header row first)
    pub cells: HashMap<usize, Vec<PipeRow>>,
    /// by table node: the delimiter row, where it begins and ends
    pub delims: HashMap<usize, (usize, usize)>,
    /// definitions read from a node's text, before it is known whether the
    /// text keeps them (`take_reference_defs`): offsets in that text
    pub defs: Vec<DefParts>,
}

impl BlockRec {
    /// Make room for node `n`.
    pub fn node(&mut self, n: usize, start: usize) {
        if self.start.len() <= n {
            self.start.resize(n + 1, 0);
            self.end.resize(n + 1, 0);
            self.pieces.resize(n + 1, Pieces::default());
            self.cut.resize(n + 1, 0);
        }
        self.start[n] = start;
        self.end[n] = start;
    }

    pub fn mark(&mut self, start: usize, end: usize, kind: SpanKind) {
        if start < end {
            self.spans.push(Raw::new(start, end, kind, 0));
        }
    }

    /// A marker that belongs to node `n` (and extends its element).
    pub fn mark_for(&mut self, n: usize, start: usize, end: usize, kind: SpanKind) {
        self.mark(start, end, kind);
        self.extend(n, end);
    }

    pub fn extend(&mut self, n: usize, end: usize) {
        if n < self.end.len() {
            self.end[n] = self.end[n].max(end);
        }
    }

    /// The document's offset for offset `c` of node `n`'s text as it is now.
    pub fn text_at(&self, n: usize, c: usize) -> usize {
        self.pieces[n].at(self.cut[n] + c)
    }

    /// The definitions just read from node `n`'s text (which keeps them):
    /// their spans.
    pub fn commit_defs(&mut self, n: usize) {
        for d in std::mem::take(&mut self.defs) {
            let at = |c: usize| self.text_at(n, c);
            let mut parts = vec![
                (at(d.label.0 - 1), at(d.end), SpanKind::LinkDefinition),
                (
                    at(d.label.0 - 1),
                    at(d.label.0),
                    SpanKind::LinkDefinitionMarker,
                ),
                (at(d.label.0), at(d.label.1), SpanKind::LinkLabel),
                (
                    at(d.label.1),
                    at(d.colon + 1),
                    SpanKind::LinkDefinitionMarker,
                ),
                (at(d.dest.0), at(d.dest.1), SpanKind::LinkDestination),
            ];
            if let Some((ts, te)) = d.title {
                parts.push((at(ts), at(te), SpanKind::LinkTitle));
            }
            for (s, e, kind) in parts {
                if s < e {
                    self.spans.push(Raw::new(s, e, kind, 1));
                }
            }
        }
    }
}

// ------------------------------------------------------------ the end

/// The spans in the input's offsets and in order: the parsers' (in the
/// body's offsets), the metadata's, mapped back through the preparation;
/// empty ones dropped (a span inside a stretch the preparation replaced).
/// `meta`: where a title block ends and where the body begins, in the
/// prepared text. Only the kinds `keep` takes (`raw` may hold others).
pub(crate) fn finish(
    input: &str,
    prepared: &str,
    meta: (usize, usize),
    tab_stop: usize,
    keep: &dyn Fn(SpanKind) -> bool,
    raw: Vec<Raw>,
) -> Vec<Span> {
    let origin = Origin::new(input, prepared, tab_stop);
    let back = |p: usize| origin.back(input, p);
    let (title, body) = meta;
    // (start, end, depth, kind, (continued, continues))
    type Entry = (usize, usize, u32, SpanKind, (bool, bool));
    let mut all: Vec<Entry> = Vec::with_capacity(raw.len() + 2);
    // a title block, then YAML's, without the blank lines around them
    for (s, e, kind) in [
        (0, title, SpanKind::TitleBlock),
        (title, body, SpanKind::MetadataBlock),
    ] {
        let t = &prepared[s..e];
        let lead = t.len() - t.trim_start_matches([' ', '\t', '\n', '\r']).len();
        let end = t.trim_end_matches([' ', '\t', '\n', '\r']).len();
        all.push((back(s + lead), back(s + end), 0, kind, (false, false)));
    }
    for r in raw {
        all.push((
            back(body + r.start),
            back(body + r.end),
            r.depth,
            r.kind,
            (r.cont, r.more),
        ));
    }
    all.retain(|x| x.0 < x.1 && keep(x.3));
    all.sort_by_key(|x| (x.0, std::cmp::Reverse(x.1), x.2));
    // each span nests in the spans open where it begins, or begins after
    // their end; one that would cross is a bug, and is dropped
    let mut out: Vec<Span> = Vec::with_capacity(all.len());
    let mut open: Vec<usize> = Vec::new();
    for (start, end, _, kind, (continued, continues)) in all {
        while open.last().is_some_and(|&e| e <= start) {
            open.pop();
        }
        if open.last().is_some_and(|&e| end > e) {
            debug_assert!(
                false,
                "{kind:?} {start}..{end} crosses a span that ends at {open:?}"
            );
            continue;
        }
        if out
            .last()
            .is_some_and(|s| s.range == (start..end) && s.kind == kind)
        {
            debug_assert!(false, "{kind:?} {start}..{end} twice");
            continue;
        }
        open.push(end);
        out.push(Span {
            range: start..end,
            kind,
            continued,
            continues,
        });
    }
    out
}

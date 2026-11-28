//! Block structure: the first phase. Lines go in one at a time; a tree of
//! blocks (with the raw text of the leaves) comes out, along with the link
//! reference definitions. The algorithm is the one the CommonMark spec's
//! appendix describes (and commonmark.js implements): match the open blocks
//! against the line, open new ones, add the rest of the line to the tip.
//!
//! The extensions' blocks (fenced divs, footnotes, definition lists, pipe
//! tables, alerts, task and fancy lists, attributes) follow commonmark-hs,
//! which pandoc uses.

use std::collections::HashMap;

use crate::attrs::{self, Attributes};
use crate::ext::{Extension, Extensions};
use crate::scan::{self, is_space_or_tab};
use crate::spans::{BlockRec, DefParts, SpanKind};

pub(crate) const CODE_INDENT: usize = 4;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NumStyle {
    Decimal,
    LowerAlpha,
    UpperAlpha,
    LowerRoman,
    UpperRoman,
    /// `(@)`, `(@label)` (example_lists)
    Example,
    /// `#.`, `#)`, `(#)` (pandoc's markdown): numbered by the writer;
    /// such a list goes on with `#` or a number
    Default,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NumDelim {
    Period,
    OneParen,
    TwoParens,
}

#[derive(Clone, Debug, PartialEq)]
pub(crate) enum ListType {
    Bullet(u8),
    Ordered {
        start: u64,
        style: NumStyle,
        delim: NumDelim,
    },
}

#[derive(Clone, Debug)]
pub(crate) struct ListData {
    pub ty: ListType,
    pub tight: bool,
    pub marker_offset: usize,
    pub padding: usize,
    /// a task list (or, on an item, a task item)
    pub task: bool,
    /// a task item's box
    pub checked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum AlertType {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl AlertType {
    pub fn name(self) -> &'static str {
        match self {
            AlertType::Note => "Note",
            AlertType::Tip => "Tip",
            AlertType::Important => "Important",
            AlertType::Warning => "Warning",
            AlertType::Caution => "Caution",
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct TableData {
    pub aligns: Vec<Align>,
    pub header: Vec<String>,
    pub rows: Vec<Vec<String>>,
    pub cells: usize,
    /// each divider's length, dashes and colons
    pub dividers: Vec<usize>,
    /// the widest row: the columns its cells take
    pub widest: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Align {
    Default,
    Left,
    Right,
    Center,
}

#[derive(Clone, Debug)]
pub(crate) enum Kind {
    Document,
    BlockQuote,
    Alert(AlertType),
    List(ListData),
    Item(ListData),
    FencedDiv {
        fence_len: usize,
        indent: usize,
        attrs: Attributes,
    },
    FootnoteDef,
    DefList,
    /// a term (its text in `content`) and its definitions
    DefItem {
        tight: bool,
    },
    Definition {
        indent: usize,
    },
    /// a `:` caption after a table, of any blocks indented as a
    /// definition's (table_captions_x)
    Caption {
        indent: usize,
    },
    Paragraph,
    Heading {
        level: u8,
    },
    ThematicBreak,
    CodeBlock(CodeData),
    HtmlBlock(u8),
    /// raw TeX, up to `end` in the document (raw_tex)
    TexBlock {
        end: usize,
    },
    /// `| ` lines (line_blocks): its lines as written
    LineBlock,
    /// a grid table (pfm), to line `end`: its lines
    GridTable {
        end: usize,
    },
    Table(TableData),
    /// lines of `{...}` attributes, for the next block
    AttrBlock(Attributes),
    /// link reference definitions taken off a paragraph: nothing, but a
    /// block all the same (it keeps a definition list from going on, as in
    /// commonmark-hs)
    RefDefs,
    /// where a part of the text ends (`Options::fragments`), on the line
    /// after its last: nothing, a top-level block that nothing before it
    /// reaches past (a definition list, a table's caption, an attribute
    /// block, a native div)
    PartEnd,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct CodeData {
    pub fenced: bool,
    pub fence_char: u8,
    pub fence_len: usize,
    pub fence_offset: usize,
    pub info: String,
    pub attrs: Attributes,
    /// `{=format}`: a raw block
    pub raw: Option<String>,
}

#[derive(Debug)]
pub(crate) struct Node {
    pub kind: Kind,
    pub parent: usize,
    pub children: Vec<usize>,
    pub open: bool,
    pub last_line_blank: bool,
    pub last_line_checked: bool,
    /// paragraph, heading, code and HTML text; a term
    pub content: String,
    pub start_line: usize,
    /// where its first line begins in the text
    offset: usize,
    /// a top-level block's last line that is not blank, for the source map
    /// (`markdown_to_html_blocks`); 0 below the top level
    pub end_line: usize,
    /// attributes from an attribute block before it, or a heading's own
    pub attrs: Attributes,
    /// how many blocks contain it
    pub depth: usize,
    /// lines added to `content`
    pub lines: usize,
    /// its last child that is not a footnote definition (`usize::MAX`:
    /// none): where a definition's term may be (commonmark-hs keeps
    /// footnote definitions out of the blocks). Kept as children are added,
    /// so that the term is found in constant time.
    last_block: usize,
}

impl Node {
    fn new(kind: Kind, parent: usize, depth: usize, start_line: usize) -> Node {
        Node {
            kind,
            parent,
            children: Vec::new(),
            open: true,
            last_line_blank: false,
            last_line_checked: false,
            content: String::new(),
            start_line,
            offset: 0,
            end_line: 0,
            attrs: Vec::new(),
            depth,
            lines: 0,
            last_block: usize::MAX,
        }
    }
}

#[derive(Clone)]
pub(crate) struct LinkDef {
    pub url: String,
    pub title: String,
    pub attrs: Attributes,
    /// the line it is on (rebase_relative_paths)
    pub line: usize,
}

pub(crate) struct BlockTree {
    pub nodes: Vec<Node>,
    pub refmap: HashMap<String, LinkDef>,
    /// footnote definitions by normalized label (the first one wins)
    pub footnotes: HashMap<String, usize>,
    /// the number of the document's last line
    pub last_line: usize,
    /// the text's length in bytes
    pub text_len: usize,
    /// example_lists: each label's number, and the line it is on
    pub examples: HashMap<String, (u64, usize)>,
    /// each node's next sibling (`usize::MAX`: none)
    next_sibling: Vec<usize>,
    /// what was recorded for the source spans, if asked (`parse_recording`)
    pub rec: Option<Box<BlockRec>>,
}

impl BlockTree {
    pub fn children(&self, n: usize) -> &[usize] {
        &self.nodes[n].children
    }

    /// The block after `n` among its parent's children.
    pub fn next_sibling(&self, n: usize) -> Option<usize> {
        self.next_sibling
            .get(n)
            .copied()
            .filter(|&s| s != usize::MAX)
    }
}

struct Parser<'a> {
    ext: Extensions,
    nodes: Vec<Node>,
    refmap: HashMap<String, LinkDef>,
    footnotes: HashMap<String, usize>,
    next_attrs: Attributes,
    tip: usize,
    oldtip: usize,
    last_matched: usize,
    all_closed: bool,
    line: &'a str,
    line_number: usize,
    /// the document, and where the line starts in it
    doc: &'a str,
    line_start: usize,
    /// raw_tex: bytes left to scan for blocks (bounds the work to linear)
    tex_budget: usize,
    /// grid tables: bytes left to look ahead
    table_budget: usize,
    /// pfm: bytes left to look ahead for the end of a block that a div's
    /// closing fence falls in, and the last block asked about with the
    /// answer and how far in the document it holds (see `ends_ahead`)
    ahead_budget: usize,
    ends_ahead_cache: (usize, bool, usize),
    /// where the line's text began before its indentation was skipped
    indent_from: usize,
    /// the paragraph in which a `$$` that began a line is open (pfm): its
    /// lines are text
    math_open: usize,
    /// example_lists: labels' numbers and lines, the next number, and the
    /// label of the marker just read
    examples: HashMap<String, (u64, usize)>,
    next_example: u64,
    example_label: Option<String>,
    offset: usize,
    column: usize,
    next_nonspace: usize,
    next_nonspace_column: usize,
    indent: usize,
    indented: bool,
    blank: bool,
    partially_consumed_tab: bool,
    /// skip the next line if it is blank (after an empty task item, as
    /// commonmark-hs does)
    swallow_blank: bool,
    /// the last scan for the next non-space: (line, from, next nonspace,
    /// its column); a scan from inside that run of spaces ends the same
    nn_cache: (usize, usize, usize, usize),
    /// the last run of `:` measured: (line, start, length, rest blank)
    colon_cache: (usize, usize, usize, bool),
    /// the line is the input's last and has no line ending, in a value
    /// pandoc's markdown reads without one (see `parse_unterminated`)
    eof_unterminated: bool,
    /// a block start was refused on that line: it is no lazy continuation
    /// either (pandoc's list ends there)
    eof_refused: bool,
    /// the source spans' record, if asked: nothing is recorded otherwise
    rec: Option<Box<BlockRec>>,
    /// `tip_only_refdefs`'s paragraph, how far into its text it has read
    /// reference definitions, and whether the text after them can no
    /// longer be one
    refdef_cache: std::cell::Cell<(usize, usize, bool)>,
}

/// Whether a line has an odd number of `$$` (not after a `\\`): display
/// math opens or closes on it.
fn display_math_toggles(line: &str) -> bool {
    let b = line.as_bytes();
    let mut odd = false;
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'\\' => i += 2,
            b'$' if b.get(i + 1) == Some(&b'$') => {
                odd = !odd;
                i += 2;
            }
            _ => i += 1,
        }
    }
    odd
}

/// A line block's line: `|` and a space, or `|` alone.
fn line_block_line(s: &str) -> bool {
    s.strip_prefix('|')
        .is_some_and(|r| r.starts_with(' ') || r.trim_matches([' ', '\t']).is_empty())
}

/// Blocks nest at most this deep; deeper, container markers are text. (The
/// AST is a tree of `Vec`s: walking it, writing it and dropping it recurse.)
pub(crate) const MAX_NESTING: usize = 128;

fn can_contain(parent: &Kind, child: &Kind) -> bool {
    match parent {
        Kind::Document
        | Kind::BlockQuote
        | Kind::Alert(_)
        | Kind::Item(_)
        | Kind::FencedDiv { .. }
        | Kind::FootnoteDef
        | Kind::Definition { .. }
        | Kind::Caption { .. } => !matches!(
            child,
            Kind::Item(_) | Kind::DefItem { .. } | Kind::Definition { .. }
        ),
        Kind::List(_) => matches!(child, Kind::Item(_)),
        Kind::DefList => matches!(child, Kind::DefItem { .. }),
        Kind::DefItem { .. } => matches!(child, Kind::Definition { .. }),
        _ => false,
    }
}

fn accepts_lines(k: &Kind) -> bool {
    matches!(
        k,
        Kind::Paragraph
            | Kind::CodeBlock(_)
            | Kind::HtmlBlock(_)
            | Kind::TexBlock { .. }
            | Kind::LineBlock
            | Kind::GridTable { .. }
    )
}

/// Parse the block structure of a whole document; with `parts` (lines,
/// first and last, from 1, in order and apart), of those lines only, each
/// part's blocks ending with it (`Options::fragments`).
pub(crate) fn parse_blocks(input: &str, ext: Extensions, parts: &[(usize, usize)]) -> BlockTree {
    parse_blocks_with(input, ext, false, false, parts)
}

/// As [`parse_blocks`], recording for the source spans (`BlockTree::rec`).
pub(crate) fn parse_recording(input: &str, ext: Extensions, parts: &[(usize, usize)]) -> BlockTree {
    parse_blocks_with(input, ext, false, true, parts)
}

/// As [`parse_blocks`], for text that pandoc parses without a final line
/// ending (a metadata value that has none). In pfm, as pandoc's markdown:
/// a last line without one starts no block whose line pandoc's parser must
/// end with a line ending (a list item, a heading, a thematic break, a
/// fence, a table, a definition...); a block quote, raw TeX, an HTML block
/// or indented code may. In the other formats the end of the text ends
/// the line, as CommonMark's spec says (commonmark-hs looks for a line
/// ending there: DESIGN.md, "Upstream issues" 5); only the line's text
/// has none (an HTML block's last line, as commonmark-hs's).
pub(crate) fn parse_unterminated(input: &str, ext: Extensions) -> BlockTree {
    parse_blocks_with(input, ext, true, false, &[])
}

/// Each top-level block's last line that is not blank (`Node::end_line`),
/// for the source map. A line that is not blank belongs to the top-level
/// block that is last when it is read (the one it goes on in, or the one
/// it begins), so a block's lines run up to the next one's first line, and
/// its last is found from there backwards, past blank lines. (After the
/// parse, so that reading a line costs nothing more.) `lines`: how many
/// the text has.
fn end_lines(nodes: &mut [Node], text: &str, lines: usize) {
    let b = text.as_bytes();
    // the line after the block, and where it begins (one past the text's
    // end for a last line that has no line ending)
    let mut next = (lines + 1, b.len() + usize::from(!text.ends_with('\n')));
    for j in (0..nodes[0].children.len()).rev() {
        let k = nodes[0].children[j];
        let (mut line, mut end) = (next.0 - 1, next.1.saturating_sub(1));
        while line > nodes[k].start_line {
            // back over the line's spaces and tabs: at a line ending, it
            // was blank (not reading the rest of a line that is not)
            let mut i = end;
            while i > 0 && matches!(b[i - 1], b' ' | b'\t') {
                i -= 1;
            }
            if i == 0 || b[i - 1] != b'\n' {
                break;
            }
            (line, end) = (line - 1, i - 1);
        }
        nodes[k].end_line = line.max(nodes[k].start_line);
        // (a definition list begins at its term, which may come before a
        // footnote's definition before it among the blocks: the blocks
        // before end before the earliest first line after them)
        if nodes[k].start_line < next.0 {
            next = (nodes[k].start_line, nodes[k].offset);
        }
    }
}

/// Where each line of `input` begins (a line ends at `\n`, `\r\n` or a lone
/// `\r`).
fn line_starts(input: &str) -> Vec<usize> {
    let b = input.as_bytes();
    let mut out = vec![0];
    let mut i = 0;
    while let Some(k) = memchr_any(&b[i..]) {
        i += k;
        i += if b[i] == b'\r' && b.get(i + 1) == Some(&b'\n') {
            2
        } else {
            1
        };
        if i < b.len() {
            out.push(i);
        }
    }
    out
}

/// The first `\n` or `\r` in `b`.
fn memchr_any(b: &[u8]) -> Option<usize> {
    b.iter().position(|&c| c == b'\n' || c == b'\r')
}

fn parse_blocks_with(
    input: &str,
    ext: Extensions,
    unterminated: bool,
    record: bool,
    parts: &[(usize, usize)],
) -> BlockTree {
    let mut p = Parser {
        ext,
        nodes: vec![Node::new(Kind::Document, 0, 0, 1)],
        refmap: HashMap::new(),
        footnotes: HashMap::new(),
        next_attrs: Vec::new(),
        tip: 0,
        oldtip: 0,
        last_matched: 0,
        all_closed: true,
        line: "",
        line_number: 0,
        doc: input,
        line_start: 0,
        tex_budget: 4 * input.len() + 1024,
        table_budget: 4 * input.len() + 1024,
        ahead_budget: 4 * input.len() + 1024,
        ends_ahead_cache: (usize::MAX, false, 0),
        indent_from: usize::MAX,
        math_open: usize::MAX,
        examples: HashMap::new(),
        next_example: 1,
        example_label: None,
        offset: 0,
        column: 0,
        next_nonspace: 0,
        next_nonspace_column: 0,
        indent: 0,
        indented: false,
        blank: false,
        partially_consumed_tab: false,
        swallow_blank: false,
        nn_cache: (usize::MAX, 0, 0, 0),
        colon_cache: (usize::MAX, 0, 0, false),
        eof_unterminated: false,
        eof_refused: false,
        refdef_cache: std::cell::Cell::new((usize::MAX, 0, false)),
        rec: record.then(|| {
            let mut r = Box::<BlockRec>::default();
            r.node(0, 0);
            r
        }),
    };
    let bytes = input.as_bytes();
    // the lines, ended by `\n`, `\r\n` or a lone `\r`: the next of each is
    // found with `str::find` (memchr) and kept until passed, so that each
    // byte is searched once
    let find = |c: char, from: usize| input[from..].find(c).map(|k| from + k);
    let (mut next_lf, mut next_cr) = (find('\n', 0), find('\r', 0));
    let mut start = 0;
    // with parts: the part read (its index; `usize::MAX` before the first),
    // whether it is open, and where each line starts (to find where a part
    // ends before reading it)
    let mut part = usize::MAX;
    let mut in_part = false;
    let line_starts: Vec<usize> = if parts.is_empty() {
        Vec::new()
    } else {
        line_starts(input)
    };
    let mut number = 0;
    let mut ended_unterminated = false;
    loop {
        if start >= bytes.len() {
            break;
        }
        if next_lf.is_some_and(|n| n < start) {
            next_lf = find('\n', start);
        }
        if next_cr.is_some_and(|r| r < start) {
            next_cr = find('\r', start);
        }
        let (end, last) = match (next_lf, next_cr) {
            (Some(n), Some(r)) => (n.min(r), false),
            (n, r) => match n.or(r) {
                Some(e) => (e, false),
                None => (bytes.len(), true),
            },
        };
        let after = if last {
            end
        } else if input[end..].starts_with("\r\n") {
            end + 2
        } else {
            end + 1
        };
        number += 1;
        if !parts.is_empty() {
            if in_part && number > parts[part].1 {
                p.end_part(start);
                in_part = false;
            }
            if !in_part {
                // the next part that has lines from here
                let mut k = if part == usize::MAX { 0 } else { part + 1 };
                while k < parts.len() && parts[k].1 < number {
                    k += 1;
                }
                if k < parts.len() && parts[k].0 <= number {
                    part = k;
                    in_part = true;
                    // the part's text ends where the line after its last
                    // begins (lookahead stops there)
                    let to = line_starts.get(parts[k].1).copied().unwrap_or(bytes.len());
                    p.begin_part(&input[..to]);
                } else {
                    // (between parts, or after the last: not read)
                    if k >= parts.len() && part != usize::MAX {
                        break;
                    }
                    start = after;
                    continue;
                }
            }
            p.line_number = number - 1;
        }
        p.line_start = start;
        if last {
            p.eof_unterminated = unterminated;
            ended_unterminated = true;
        }
        p.incorporate_line(&input[start..end]);
        start = after;
    }
    p.line_start = start;
    // the text's end ends the part read last (one after the last has ended
    // already)
    if (parts.is_empty() || in_part) && !bytes.is_empty() && !ended_unterminated {
        // a final line ending starts an empty last line (as commonmark-hs
        // sees it): unclosed code and HTML blocks keep it
        p.incorporate_line("");
    }
    while p.tip != 0 {
        p.finalize(p.tip);
    }
    p.finalize(0);
    // (a final line ending's empty line, which `line_number` counts, is
    // no line of the text)
    let lines = if parts.is_empty() || in_part {
        p.line_number - usize::from(input.ends_with('\n'))
    } else {
        // (the last part ended before the text's end)
        line_starts.len()
    };
    end_lines(&mut p.nodes, input, lines);
    let mut next_sibling = vec![usize::MAX; p.nodes.len()];
    for node in &p.nodes {
        for w in node.children.windows(2) {
            next_sibling[w[0]] = w[1];
        }
    }
    BlockTree {
        nodes: p.nodes,
        refmap: p.refmap,
        footnotes: p.footnotes,
        last_line: p.line_number,
        text_len: input.len(),
        examples: p.examples,
        next_sibling,
        rec: p.rec,
    }
}

impl<'a> Parser<'a> {
    /// A part begins (`Options::fragments`): nothing from the one before
    /// reaches into it, and nothing in it looks past `doc`, its text's end.
    fn begin_part(&mut self, doc: &'a str) {
        self.doc = doc;
        self.next_attrs = Vec::new();
        self.math_open = usize::MAX;
        self.swallow_blank = false;
        // (caches by line number: the part's end read an empty line under
        // the number of the line after it)
        self.ends_ahead_cache = (usize::MAX, false, 0);
        self.nn_cache.0 = usize::MAX;
        self.colon_cache.0 = usize::MAX;
        self.refdef_cache.set((usize::MAX, 0, false));
    }

    /// The part read ends before the line that begins at `at`: as the end
    /// of a text ends it (its final line ending's empty line, every block
    /// closed), and a `PartEnd` block marks it.
    fn end_part(&mut self, at: usize) {
        let number = self.line_number;
        self.line_start = at;
        self.incorporate_line("");
        while self.tip != 0 {
            self.finalize(self.tip);
        }
        self.line_number = number;
        let id = self.nodes.len();
        let mut node = Node::new(Kind::PartEnd, 0, 1, number + 1);
        node.offset = at;
        node.open = false;
        self.nodes.push(node);
        self.nodes[0].children.push(id);
        self.nodes[0].last_block = id;
        if let Some(r) = &mut self.rec {
            r.node(id, at);
        }
        self.next_attrs = Vec::new();
    }

    /// Is a block start at `container` refused (see `parse_unterminated`)?
    /// Not in a block quote: pandoc's markdown parses its text again, with
    /// a final line ending (a list item's, without).
    fn eof_gated(&self, container: usize) -> bool {
        if !self.eof_unterminated || !self.ext.is_pfm() {
            return false;
        }
        let mut n = container;
        loop {
            if matches!(self.nodes[n].kind, Kind::BlockQuote | Kind::Alert(_)) {
                return false;
            }
            if n == 0 {
                return true;
            }
            n = self.nodes[n].parent;
        }
    }

    fn peek(&self, i: usize) -> Option<u8> {
        self.line.as_bytes().get(i).copied()
    }

    fn find_next_nonspace(&mut self) {
        let (line, from, nn, nn_col) = self.nn_cache;
        if line == self.line_number && from <= self.offset && self.offset <= nn {
            self.blank = nn >= self.line.len();
            self.next_nonspace = nn;
            self.next_nonspace_column = nn_col;
            self.indent = nn_col - self.column;
            self.indented = self.indent >= CODE_INDENT;
            return;
        }
        let b = self.line.as_bytes();
        let mut i = self.offset;
        let mut cols = self.column;
        while i < b.len() {
            match b[i] {
                b' ' => {
                    i += 1;
                    cols += 1;
                }
                b'\t' => {
                    i += 1;
                    cols += 4 - cols % 4;
                }
                _ => break,
            }
        }
        self.blank = i >= b.len();
        self.next_nonspace = i;
        self.next_nonspace_column = cols;
        self.indent = cols - self.column;
        self.indented = self.indent >= CODE_INDENT;
        self.nn_cache = (self.line_number, self.offset, i, cols);
    }

    /// The run of `:` at `i` on this line: its length, and whether only
    /// spaces follow it.
    fn colons_at(&mut self, i: usize) -> (usize, bool) {
        let (line, start, len, blank) = self.colon_cache;
        if line == self.line_number && start == i {
            return (len, blank);
        }
        let b = self.line.as_bytes();
        let mut j = i;
        while j < b.len() && b[j] == b':' {
            j += 1;
        }
        let blank = b[j..].iter().all(|&c| is_space_or_tab(c));
        self.colon_cache = (self.line_number, i, j - i, blank);
        (j - i, blank)
    }

    fn advance_next_nonspace(&mut self) {
        self.offset = self.next_nonspace;
        self.column = self.next_nonspace_column;
        self.partially_consumed_tab = false;
    }

    /// Advance by `count` characters, or (with `columns`) columns, where a
    /// tab may be partly consumed.
    fn advance_offset(&mut self, mut count: usize, columns: bool) {
        let b = self.line.as_bytes();
        while count > 0 && self.offset < b.len() {
            if b[self.offset] == b'\t' {
                let chars_to_tab = 4 - self.column % 4;
                if columns {
                    self.partially_consumed_tab = chars_to_tab > count;
                    let adv = chars_to_tab.min(count);
                    self.column += adv;
                    if !self.partially_consumed_tab {
                        self.offset += 1;
                    }
                    count -= adv;
                } else {
                    self.partially_consumed_tab = false;
                    self.column += chars_to_tab;
                    self.offset += 1;
                    count -= 1;
                }
            } else {
                self.partially_consumed_tab = false;
                self.offset += 1;
                self.column += 1;
                count -= 1;
            }
        }
    }

    fn advance_to_end(&mut self) {
        self.offset = self.line.len();
        self.partially_consumed_tab = false;
    }

    /// Consume up to `n` columns of spaces (and tabs).
    fn gobble_spaces(&mut self, n: usize) {
        let mut left = n;
        while left > 0 && self.peek(self.offset).is_some_and(is_space_or_tab) {
            let before = self.column;
            self.advance_offset(1, true);
            left = left.saturating_sub(self.column - before);
        }
    }

    /// Where the line goes on after up to 3 spaces.
    fn after_nonindent_spaces(&self) -> usize {
        let b = self.line.as_bytes();
        let mut k = self.offset;
        while k < b.len() && k - self.offset < 3 && b[k] == b' ' {
            k += 1;
        }
        k
    }

    fn add_line(&mut self) {
        let tip = self.tip;
        if self.partially_consumed_tab {
            if let Some(r) = &mut self.rec {
                // (spaces the text has and the document has not: the tab's)
                let at = self.nodes[tip].content.len();
                r.pieces[tip].push(at, self.line_start + self.offset, false);
            }
            self.offset += 1; // skip over the tab
            let chars_to_tab = 4 - self.column % 4;
            for _ in 0..chars_to_tab {
                self.nodes[tip].content.push(' ');
            }
        }
        // pfm keeps a paragraph's continuation lines' indentation, as
        // markdown does (raw TeX and math keep it)
        let from = if self.ext.is_pfm()
            && matches!(self.nodes[tip].kind, Kind::Paragraph)
            && self.nodes[tip].lines > 0
            && !self.partially_consumed_tab
        {
            self.indent_from.min(self.offset)
        } else {
            self.offset
        };
        let rest = &self.line[from..];
        // pfm: a line that begins with `$$` and leaves it open is a fence:
        // until the line that closes it, no block starts
        if self.ext.is_pfm()
            && self.ext.has(Extension::TexMathDollars)
            && matches!(self.nodes[tip].kind, Kind::Paragraph)
            && display_math_toggles(rest)
        {
            if self.math_open == tip {
                self.math_open = usize::MAX;
            } else if rest.trim_start_matches([' ', '\t']).starts_with("$$") {
                self.math_open = tip;
            }
        }
        if let Some(r) = &mut self.rec {
            let at = self.line_start + from;
            r.pieces[tip].push(self.nodes[tip].content.len(), at, true);
            let text = rest.trim_end_matches([' ', '\t']);
            if !text.is_empty() {
                r.extend(tip, at + text.len());
            }
            if matches!(self.nodes[tip].kind, Kind::LineBlock) && rest.starts_with('|') {
                r.mark(at, at + 1, SpanKind::LineBlockMarker);
            }
        }
        self.nodes[tip].content.push_str(rest);
        // (the unterminated last line of a value has none: an HTML block's
        // text ends without one, as commonmark-hs's; pfm's keeps one, as
        // pandoc's markdown's)
        if !(self.eof_unterminated && !self.ext.is_pfm()) {
            self.nodes[tip].content.push('\n');
        }
        self.nodes[tip].lines += 1;
    }

    fn add_child(&mut self, kind: Kind) -> usize {
        while !can_contain(&self.nodes[self.tip].kind, &kind) {
            self.finalize(self.tip);
        }
        let id = self.nodes.len();
        let tip = self.tip;
        if !matches!(kind, Kind::FootnoteDef) {
            self.nodes[tip].last_block = id;
        }
        let mut node = Node::new(kind, tip, self.nodes[tip].depth + 1, self.line_number);
        node.offset = self.line_start;
        node.attrs = std::mem::take(&mut self.next_attrs);
        self.nodes.push(node);
        if let Some(r) = &mut self.rec {
            // (where most blocks begin; the others set their own)
            r.node(
                id,
                self.line_start + self.next_nonspace.min(self.line.len()),
            );
        }
        self.nodes[tip].children.push(id);
        self.tip = id;
        id
    }

    fn close_unmatched_blocks(&mut self) {
        if !self.all_closed {
            while self.oldtip != self.last_matched {
                let parent = self.nodes[self.oldtip].parent;
                self.finalize(self.oldtip);
                self.oldtip = parent;
            }
            self.all_closed = true;
        }
    }

    fn last_child(&self, n: usize) -> Option<usize> {
        self.nodes[n].children.last().copied()
    }

    /// Is the line, a closing fence long enough for the div `n`, an open
    /// div's inside it? Only one that the line reaches: through block
    /// quotes, items and the like that the line goes on in (CommonMark's
    /// containers). commonmark-hs holds the fence for any open div
    /// inside, one in a block quote that this line has left too, and then
    /// nothing closes: a deviation.
    ///
    /// In pfm, as pandoc's markdown, the line is also taken where it
    /// reaches a block that keeps its lines as they are until its own end
    /// (fenced code, an HTML block that only its end condition closes,
    /// raw TeX, `$$` math), if that end comes (`ends_ahead`): a `:::`
    /// there is that block's text, so that a div can show a div's syntax.
    /// In the other formats the div closes, as in commonmark-hs.
    fn inner_div_takes(&mut self, n: usize, indent: usize) -> bool {
        let saved = (self.offset, self.column, self.partially_consumed_tab);
        self.gobble_spaces(indent);
        let pfm = self.ext.is_pfm();
        let mut c = n;
        let mut takes = false;
        while let Some(last) = self.last_child(c).filter(|&l| self.nodes[l].open) {
            c = last;
            self.find_next_nonspace();
            match self.nodes[c].kind {
                Kind::FencedDiv {
                    fence_len, indent, ..
                } => {
                    if !self.indented && self.peek(self.next_nonspace) == Some(b':') {
                        let (len, rest_blank) = self.colons_at(self.next_nonspace);
                        if len >= fence_len && rest_blank {
                            takes = true;
                            break;
                        }
                    }
                    self.gobble_spaces(indent);
                }
                // (these only move along the line)
                Kind::BlockQuote
                | Kind::Alert(_)
                | Kind::List(_)
                | Kind::Item(_)
                | Kind::FootnoteDef
                | Kind::DefList
                | Kind::DefItem { .. }
                | Kind::Definition { .. }
                | Kind::Caption { .. } => {
                    if !matches!(self.continue_block(c), Continue::Matched) {
                        break;
                    }
                }
                Kind::TexBlock { end } => {
                    takes = pfm && self.line_start < end;
                    break;
                }
                _ => {
                    takes = pfm && self.ends_ahead(c);
                    break;
                }
            }
        }
        (self.offset, self.column, self.partially_consumed_tab) = saved;
        self.find_next_nonspace();
        takes
    }

    /// pfm: is `c` an open block that keeps its lines as they are (fenced
    /// code, an HTML block of the first five kinds, a paragraph in `$$`
    /// math), and does its own end come on a later line, before its
    /// containers end? Then the lines up to there are its text, a div's
    /// closing fence among them. If the end never comes, the fence closes
    /// the div, and the block with it (pandoc's markdown reads no block
    /// then). Asked once for a block (`ends_ahead_cache`), within a
    /// budget: spent, the answer is no.
    fn ends_ahead(&mut self, c: usize) -> bool {
        enum End {
            Fence(u8, usize),
            Html(u8),
            Math,
        }
        let end = match self.nodes[c].kind {
            Kind::CodeBlock(ref code) if code.fenced => End::Fence(code.fence_char, code.fence_len),
            Kind::HtmlBlock(kind) if (1..=5).contains(&kind) => End::Html(kind),
            Kind::Paragraph if self.math_open == c => End::Math,
            _ => return false,
        };
        // (a paragraph may open `$$` again after the end that was found)
        let (node, found, until) = self.ends_ahead_cache;
        if node == c && self.line_start < until {
            return found;
        }
        // the containers the block is in, outermost first
        let mut chain = Vec::new();
        let mut n = self.nodes[c].parent;
        while n != 0 {
            chain.push(n);
            n = self.nodes[n].parent;
        }
        chain.reverse();
        let saved = (
            self.line,
            self.offset,
            self.column,
            self.partially_consumed_tab,
        );
        let doc = self.doc;
        let mut pos = self.line_start + self.line.len();
        let mut until = usize::MAX;
        let found = loop {
            if pos >= doc.len() {
                break false;
            }
            pos += if doc[pos..].starts_with("\r\n") { 2 } else { 1 };
            let line_end = doc[pos..].find(['\n', '\r']).map_or(doc.len(), |k| pos + k);
            let line = &doc[pos..line_end];
            if line.len() + 1 > self.ahead_budget {
                self.ahead_budget = 0;
                break false;
            }
            self.ahead_budget -= line.len() + 1;
            // (a div's closing fence on the way is the block's, if its
            // end comes: it ends no container here)
            let Some(rest) = self.after_containers(&chain, line, false) else {
                break false;
            };
            let ends = match end {
                End::Fence(c, len) => {
                    let t = rest.trim_start_matches(' ');
                    let run = t.bytes().take_while(|&x| x == c).count();
                    rest.len() - t.len() <= 3
                        && run >= len
                        && t.as_bytes()[run..].iter().all(|&x| is_space_or_tab(x))
                }
                End::Html(kind) => scan::html_block_end(kind, rest.as_bytes()),
                End::Math => {
                    if rest.bytes().all(is_space_or_tab) {
                        break false;
                    }
                    display_math_toggles(rest)
                }
            };
            if ends {
                until = pos;
                break true;
            }
            pos = line_end;
        };
        (
            self.line,
            self.offset,
            self.column,
            self.partially_consumed_tab,
        ) = saved;
        self.nn_cache.0 = usize::MAX;
        self.colon_cache.0 = usize::MAX;
        self.ends_ahead_cache = (c, found, until);
        found
    }

    /// Is the line a run of colons alone that would close a fenced div
    /// which it does not reach (one in a block quote or an item that the
    /// line has left)? Then it is no paragraph continuation text: with
    /// the container's marker or indentation it would end the div, not go
    /// on the paragraph.
    fn closes_unreached_div(&mut self) -> bool {
        if self.indented || self.peek(self.next_nonspace) != Some(b':') {
            return false;
        }
        let (len, rest_blank) = self.colons_at(self.next_nonspace);
        if !rest_blank || len < 3 {
            return false;
        }
        let mut c = self.nodes[self.tip].parent;
        while c != self.last_matched && c != 0 {
            if matches!(self.nodes[c].kind, Kind::FencedDiv { fence_len, .. } if fence_len <= len) {
                return true;
            }
            c = self.nodes[c].parent;
        }
        false
    }

    fn incorporate_line(&mut self, line: &'a str) {
        if std::mem::take(&mut self.swallow_blank) && line.bytes().all(is_space_or_tab) {
            self.line_number += 1;
            return;
        }
        self.line = line;
        self.line_number += 1;
        self.indent_from = usize::MAX;
        self.offset = 0;
        self.column = 0;
        self.blank = false;
        self.partially_consumed_tab = false;
        self.oldtip = self.tip;

        // 1. which open blocks does the line continue?
        let mut container = 0;
        while let Some(last) = self.last_child(container) {
            if !self.nodes[last].open {
                break;
            }
            container = last;
            self.find_next_nonspace();
            let (offset, nn) = (self.offset, self.next_nonspace);
            match self.continue_block(container) {
                Continue::Matched => {
                    if self.rec.is_some() {
                        self.record_continued(container, nn);
                    }
                }
                Continue::NotMatched => {
                    container = self.nodes[container].parent;
                    break;
                }
                Continue::LineDone => {
                    if self.rec.is_some() {
                        self.record_line_done(container, offset, nn);
                    }
                    return;
                }
            }
        }
        self.all_closed = container == self.oldtip;
        self.last_matched = container;

        let mut matched_leaf = !matches!(self.nodes[container].kind, Kind::Paragraph)
            && accepts_lines(&self.nodes[container].kind);

        // 2. new block starts
        while !matched_leaf {
            self.find_next_nonspace();
            // in display math, a line goes on the paragraph (pfm)
            let in_math = self.math_open == self.tip && !self.blank;
            if in_math || !self.indented && !self.maybe_special(self.next_nonspace) {
                self.indent_from = self.offset;
                self.advance_next_nonspace();
                break;
            }
            match self.try_block_starts(container) {
                Start::None => {
                    self.indent_from = self.offset;
                    self.advance_next_nonspace();
                    break;
                }
                Start::Container => container = self.tip,
                Start::Leaf => {
                    container = self.tip;
                    matched_leaf = true;
                }
                Start::LineDone => return,
            }
        }

        // 3. the rest of the line
        if !self.all_closed
            && !self.blank
            && matches!(self.nodes[self.tip].kind, Kind::Paragraph)
            && !self.eof_refused
            && !self.closes_unreached_div()
        {
            // lazy paragraph continuation
            self.add_line();
            return;
        }
        self.close_unmatched_blocks();
        if self.blank
            && let Some(last) = self.last_child(container)
        {
            self.nodes[last].last_line_blank = true;
        }
        let last_line_blank = self.blank
            && !match &self.nodes[container].kind {
                Kind::BlockQuote | Kind::Alert(_) => true,
                Kind::CodeBlock(c) => c.fenced,
                Kind::Item(_) => {
                    self.nodes[container].children.is_empty()
                        && self.nodes[container].start_line == self.line_number
                }
                _ => false,
            };
        let mut cont = container;
        loop {
            self.nodes[cont].last_line_blank = last_line_blank;
            if cont == 0 {
                break;
            }
            cont = self.nodes[cont].parent;
        }

        if accepts_lines(&self.nodes[container].kind) {
            self.add_line();
            if let Kind::HtmlBlock(t) = self.nodes[container].kind
                && (1..=5).contains(&t)
                && scan::html_block_end(
                    t,
                    &self.line.as_bytes()[self.offset.min(self.line.len())..],
                )
            {
                self.finalize(container);
            }
        } else if self.offset < self.line.len() && !self.blank {
            self.add_child(Kind::Paragraph);
            self.advance_next_nonspace();
            self.add_line();
        }
    }

    /// Is the line going on a paragraph in pfm, where markdown lets fewer
    /// blocks interrupt one than CommonMark (a lazy one too)? Not if it is
    /// only reference definitions so far: to pandoc's markdown, each is a
    /// block of its own.
    fn in_md_paragraph(&self) -> bool {
        self.ext.is_pfm()
            && matches!(self.nodes[self.tip].kind, Kind::Paragraph)
            && !self.tip_only_refdefs()
    }

    /// Is the paragraph at the tip only reference definitions so far?
    /// Asked at every line that could start a block, so what was read is
    /// kept (`refdef_cache`): the definitions before the last are not read
    /// again (the last is: a title on the next line would be its), and
    /// text that begins no definition stays none. What is left may be a
    /// definition that more lines complete (its destination on the next
    /// line, a title over lines): it is read again, while it is short.
    fn tip_only_refdefs(&self) -> bool {
        let n = self.tip;
        let c = &self.nodes[n].content;
        if !c.starts_with('[') {
            return false;
        }
        let (node, at, dead) = self.refdef_cache.get();
        let known = node == n && at <= c.len() && c.is_char_boundary(at);
        if known && dead {
            return false;
        }
        let mut pos = if known { at } else { 0 };
        let mut last = pos;
        while c.as_bytes().get(pos) == Some(&b'[') {
            match parse_reference(&c[pos..], self.ext) {
                Some((_, _, len, _)) => {
                    last = pos;
                    pos += len;
                }
                None => break,
            }
        }
        let rest = &c[pos..];
        let only = pos > 0
            && rest
                .bytes()
                .all(|x| matches!(x, b' ' | b'\t' | b'\n' | b'\r'));
        let dead = !only && (!rest.starts_with('[') || rest.len() > 1024);
        self.refdef_cache
            .set((n, if only { last } else { pos }, dead));
        only
    }

    /// This line from the offset and the lines after it, each as it goes
    /// on in the open containers down to `container` (a block quote's
    /// marker, an item's or a definition's indentation), up to a blank
    /// line or one that `go_on` refuses (a grid table looks ahead); within
    /// the budget.
    fn lines_ahead_while(&mut self, container: usize, go_on: impl Fn(&str) -> bool) -> Vec<String> {
        let mut out = vec![self.line[self.offset.min(self.line.len())..].to_owned()];
        // the containers, outermost first
        let mut chain = Vec::new();
        let mut c = container;
        while c != 0 {
            chain.push(c);
            c = self.nodes[c].parent;
        }
        chain.reverse();
        let saved = (
            self.line,
            self.offset,
            self.column,
            self.partially_consumed_tab,
        );
        let mut pos = self.line_start + self.line.len();
        let doc = self.doc;
        loop {
            if pos >= doc.len() {
                break;
            }
            pos += if doc[pos..].starts_with("\r\n") { 2 } else { 1 };
            let end = doc[pos..].find(['\n', '\r']).map_or(doc.len(), |k| pos + k);
            let line = &doc[pos..end];
            if line.len() + 1 > self.table_budget {
                self.table_budget = 0;
                break;
            }
            self.table_budget -= line.len() + 1;
            let rest = if line.trim().is_empty() {
                ""
            } else if let Some(r) = self.after_containers(&chain, line, true) {
                r
            } else {
                break;
            };
            if !go_on(rest) {
                break;
            }
            let is_blank = rest.trim().is_empty();
            out.push(rest.to_owned());
            pos = end;
            if is_blank {
                break;
            }
        }
        (
            self.line,
            self.offset,
            self.column,
            self.partially_consumed_tab,
        ) = saved;
        self.nn_cache.0 = usize::MAX;
        self.colon_cache.0 = usize::MAX;
        self.find_next_nonspace();
        out
    }

    /// What is left of a line ahead after each of `chain`'s containers
    /// has taken its part (as `continue_block`, but nothing is closed), if
    /// the line goes on in all of them. Leaves the parser on that line:
    /// the caller puts it back.
    ///
    /// With `divs_close`, a line that is a div's closing fence ends that
    /// div; without, it goes on in it (the caller's block holds it).
    fn after_containers(
        &mut self,
        chain: &[usize],
        line: &'a str,
        divs_close: bool,
    ) -> Option<&'a str> {
        self.line = line;
        self.offset = 0;
        self.column = 0;
        self.partially_consumed_tab = false;
        self.nn_cache.0 = usize::MAX;
        self.colon_cache.0 = usize::MAX;
        for &c in chain {
            self.find_next_nonspace();
            match self.nodes[c].kind {
                Kind::FencedDiv {
                    fence_len, indent, ..
                } => {
                    if !self.indented && self.peek(self.next_nonspace) == Some(b':') {
                        let (len, rest_blank) = self.colons_at(self.next_nonspace);
                        if divs_close && len >= fence_len && rest_blank {
                            return None;
                        }
                    }
                    self.gobble_spaces(indent);
                }
                Kind::BlockQuote
                | Kind::Alert(_)
                | Kind::List(_)
                | Kind::Item(_)
                | Kind::FootnoteDef
                | Kind::DefList
                | Kind::DefItem { .. }
                | Kind::Definition { .. }
                | Kind::Caption { .. } => {
                    if !matches!(self.continue_block(c), Continue::Matched) {
                        return None;
                    }
                }
                _ => return None,
            }
        }
        Some(&line[self.offset.min(line.len())..])
    }

    /// Is the document's next line a pipe table's divider row (after any
    /// block quote markers)?
    fn next_line_is_divider(&self) -> bool {
        let rest = &self.doc[(self.line_start + self.line.len()).min(self.doc.len())..];
        let rest = rest.strip_prefix("\r").unwrap_or(rest);
        let rest = rest.strip_prefix('\n').unwrap_or(rest);
        let next = rest.split(['\n', '\r']).next().unwrap_or("");
        pipe_dividers(next.trim_start_matches([' ', '>'])).is_some()
    }

    /// A raw TeX block starting here, with no indentation: where it ends.
    fn tex_block_here(&mut self) -> Option<usize> {
        self.find_next_nonspace();
        if self.blank || self.indent > 0 || self.peek(self.next_nonspace) != Some(b'\\') {
            return None;
        }
        let at = self.line_start + self.next_nonspace;
        crate::tex::block(self.doc, at, &mut self.tex_budget)
    }

    /// Could a block start at `i`? (A cheap filter before trying them all.)
    fn maybe_special(&self, i: usize) -> bool {
        match self.peek(i) {
            Some(
                b'#' | b'`' | b'~' | b'*' | b'+' | b'_' | b'=' | b'<' | b'>' | b'-' | b'0'..=b'9',
            ) => true,
            Some(b':' | b'[' | b'|' | b'{' | b'(') => true,
            Some(b'\\') => self.ext.has(Extension::RawTex),
            Some(b'@') => self.ext.has(Extension::ExampleLists),
            Some(c) => self.ext.has(Extension::FancyLists) && c.is_ascii_alphabetic(),
            None => false,
        }
    }

    fn continue_block(&mut self, n: usize) -> Continue {
        match &self.nodes[n].kind {
            Kind::Document | Kind::List(_) | Kind::DefList | Kind::DefItem { .. } => {
                Continue::Matched
            }
            Kind::BlockQuote | Kind::Alert(_) => {
                if !self.indented && self.peek(self.next_nonspace) == Some(b'>') {
                    self.advance_next_nonspace();
                    self.advance_offset(1, false);
                    if self.peek(self.offset).is_some_and(is_space_or_tab) {
                        self.advance_offset(1, true);
                    }
                    Continue::Matched
                } else {
                    Continue::NotMatched
                }
            }
            Kind::Item(d) => {
                let need = d.marker_offset + d.padding;
                if self.blank {
                    if self.nodes[n].children.is_empty() {
                        Continue::NotMatched
                    } else {
                        self.advance_next_nonspace();
                        Continue::Matched
                    }
                } else if self.indent >= need {
                    self.advance_offset(need, true);
                    Continue::Matched
                } else {
                    Continue::NotMatched
                }
            }
            Kind::FencedDiv {
                fence_len, indent, ..
            } => {
                let (fence_len, indent) = (*fence_len, *indent);
                if !self.indented && self.peek(self.next_nonspace) == Some(b':') {
                    let (len, rest_blank) = self.colons_at(self.next_nonspace);
                    if len >= fence_len && rest_blank {
                        // a closing fence, unless a div inside takes it
                        if !self.inner_div_takes(n, indent) {
                            while self.tip != n {
                                self.finalize(self.tip);
                            }
                            self.finalize(n);
                            return Continue::LineDone;
                        }
                    }
                }
                self.gobble_spaces(indent);
                Continue::Matched
            }
            Kind::FootnoteDef => {
                if self.indent >= 4 {
                    self.advance_offset(4, true);
                    Continue::Matched
                } else if self.blank {
                    self.advance_next_nonspace();
                    Continue::Matched
                } else {
                    Continue::NotMatched
                }
            }
            Kind::Definition { indent } | Kind::Caption { indent } => {
                let indent = *indent;
                if self.indent >= indent {
                    self.advance_offset(indent, true);
                    Continue::Matched
                } else if self.blank {
                    self.advance_next_nonspace();
                    Continue::Matched
                } else {
                    Continue::NotMatched
                }
            }
            Kind::Heading { .. } | Kind::ThematicBreak | Kind::RefDefs | Kind::PartEnd => {
                Continue::NotMatched
            }
            Kind::CodeBlock(c) => {
                if c.fenced {
                    let (fc, fl, fo) = (c.fence_char, c.fence_len, c.fence_offset);
                    if self.indent <= 3 && self.peek(self.next_nonspace) == Some(fc) {
                        let b = self.line.as_bytes();
                        let mut j = self.next_nonspace;
                        while j < b.len() && b[j] == fc {
                            j += 1;
                        }
                        let len = j - self.next_nonspace;
                        if len >= fl && b[j..].iter().all(|&c| is_space_or_tab(c)) {
                            self.finalize(n);
                            return Continue::LineDone;
                        }
                    }
                    let mut i = fo;
                    while i > 0 && self.peek(self.offset).is_some_and(is_space_or_tab) {
                        self.advance_offset(1, true);
                        i -= 1;
                    }
                    Continue::Matched
                } else if self.indent >= CODE_INDENT {
                    self.advance_offset(CODE_INDENT, true);
                    Continue::Matched
                } else if self.blank {
                    self.advance_next_nonspace();
                    Continue::Matched
                } else {
                    Continue::NotMatched
                }
            }
            Kind::HtmlBlock(t) => {
                if self.blank && (*t == 6 || *t == 7) {
                    Continue::NotMatched
                } else {
                    Continue::Matched
                }
            }
            Kind::GridTable { end } => {
                if self.line_number <= *end {
                    Continue::Matched
                } else {
                    Continue::NotMatched
                }
            }
            Kind::LineBlock => {
                // another `| ` line, or one that goes on the last
                let rest = &self.line[self.offset.min(self.line.len())..];
                if self.blank && !rest.starts_with('|') {
                    Continue::NotMatched
                } else if line_block_line(rest) || rest.starts_with(' ') && !self.blank {
                    Continue::Matched
                } else {
                    Continue::NotMatched
                }
            }
            Kind::TexBlock { end } => {
                let end = *end;
                if self.line_start < end {
                    Continue::Matched
                } else if let Some(e) = self.tex_block_here() {
                    self.nodes[n].kind = Kind::TexBlock { end: e };
                    Continue::Matched
                } else {
                    Continue::NotMatched
                }
            }
            Kind::Paragraph => {
                if self.blank {
                    Continue::NotMatched
                } else {
                    Continue::Matched
                }
            }
            Kind::Table(_) => {
                if self.blank {
                    return Continue::NotMatched;
                }
                let rest = &self.line[self.after_nonindent_spaces()..];
                let pfm = self.ext.is_pfm();
                match pipe_cells(rest, pfm) {
                    Some(mut cells) => {
                        if let Kind::Table(t) = &mut self.nodes[n].kind {
                            cells.truncate(t.aligns.len());
                            t.widest = t.widest.max(row_columns(rest, t.aligns.len(), pfm));
                            t.cells += cells.len();
                            t.rows.push(cells);
                            if t.rows.len() * t.aligns.len() - t.cells > 200_000 {
                                return Continue::NotMatched;
                            }
                        }
                        Continue::LineDone
                    }
                    None => Continue::NotMatched,
                }
            }
            Kind::AttrBlock(_) => {
                if self.indented {
                    return Continue::NotMatched;
                }
                match attribute_line(self.line, self.next_nonspace, self.ext.is_pfm()) {
                    Some(more) => {
                        if let Kind::AttrBlock(a) = &mut self.nodes[n].kind {
                            a.extend(more);
                        }
                        Continue::LineDone
                    }
                    None => Continue::NotMatched,
                }
            }
        }
    }

    fn try_block_starts(&mut self, container: usize) -> Start {
        if self.nodes[container].depth + 2 >= MAX_NESTING {
            return self.try_leaf_starts(container);
        }
        let nn = self.next_nonspace;
        let c = self.peek(nn);
        let ext = self.ext;
        if self.eof_gated(container) && !(matches!(c, Some(b'>' | b'\\' | b'<')) || self.indented) {
            self.eof_refused = true;
            return Start::None;
        }

        // alert
        if !self.indented
            && c == Some(b'>')
            && ext.has(Extension::Alerts)
            && !(ext.has(Extension::BlankBeforeBlockquote) && self.in_md_paragraph())
            && let Some(t) = alert_start(&self.line[nn..])
        {
            self.close_unmatched_blocks();
            let id = self.add_child(Kind::Alert(t));
            self.advance_to_end();
            if self.rec.is_some() {
                self.rec_mark(id, nn, nn + 1, SpanKind::QuoteMarker);
                let s = &self.line[nn..];
                let k = nn + 1 + usize::from(s.as_bytes().get(1) == Some(&b' '));
                if let Some(close) = self.line[k..].find(']') {
                    self.rec_mark(id, k, k + close + 1, SpanKind::AlertMarker);
                }
            }
            return Start::Container;
        }

        // block quote (in pfm, not in a paragraph: blank_before_blockquote)
        if !self.indented
            && c == Some(b'>')
            && !(ext.has(Extension::BlankBeforeBlockquote) && self.in_md_paragraph())
        {
            self.advance_next_nonspace();
            self.advance_offset(1, false);
            if self.peek(self.offset).is_some_and(is_space_or_tab) {
                self.advance_offset(1, true);
            }
            self.close_unmatched_blocks();
            let id = self.add_child(Kind::BlockQuote);
            self.rec_mark(id, nn, nn + 1, SpanKind::QuoteMarker);
            return Start::Container;
        }

        // fenced div (in pfm, not in a paragraph)
        if !self.indented
            && c == Some(b':')
            && ext.has(Extension::FencedDivs)
            && !self.in_md_paragraph()
            && let Some((len, attrs)) = fenced_div_start(&self.line[nn..], self.ext.is_pfm())
        {
            self.close_unmatched_blocks();
            let id = self.add_child(Kind::FencedDiv {
                fence_len: len,
                indent: self.indent,
                attrs,
            });
            self.advance_to_end();
            self.rec_mark(id, nn, self.trimmed_end(), SpanKind::DivMarker);
            return Start::Container;
        }

        // footnote definition (in pfm, not in a paragraph: there `[^1]:`
        // is a note's reference and a colon, as in pandoc's markdown;
        // but in a note's own paragraph it is the next note: a note ends
        // at a line that begins with a note's marker)
        if !self.indented
            && c == Some(b'[')
            && ext.has(Extension::Footnotes)
            && !(self.in_md_paragraph() && !self.tip_in_footnote())
            && let Some((label, len)) = footnote_label(&self.line[nn..])
            && self.line.as_bytes().get(nn + len) == Some(&b':')
        {
            self.close_unmatched_blocks();
            let id = self.add_child(Kind::FootnoteDef);
            self.rec_mark(id, nn, nn + len + 1, SpanKind::FootnoteMarker);
            self.footnotes
                .entry(scan::normalize_label(&label))
                .or_insert(id);
            self.advance_next_nonspace();
            self.advance_offset(len + 1, false);
            return Start::Container;
        }

        // definition
        if !self.indented
            && matches!(c, Some(b':' | b'~'))
            && ext.has(Extension::DefinitionLists)
            && let Some(r) = self.definition_start(container)
        {
            return r;
        }

        // a caption of several blocks (table_captions_x)
        if !self.indented
            && c == Some(b':')
            && ext.is_pfm()
            && ext.has(Extension::TableCaptions)
            && ext.has(Extension::TableCaptionsX)
            && let Some(r) = self.caption_start(container)
        {
            return r;
        }

        // task list item (pfm reads the box after parsing, as markdown)
        if !self.indented
            && matches!(c, Some(b'-' | b'*' | b'+'))
            && ext.has(Extension::TaskLists)
            && !ext.is_pfm()
            && let Some(r) = self.task_item_start(container)
        {
            return r;
        }

        self.try_leaf_starts(container)
    }

    /// The blocks that contain no other blocks.
    fn try_leaf_starts(&mut self, container: usize) -> Start {
        let b = self.line.as_bytes();
        let nn = self.next_nonspace;
        let c = self.peek(nn);
        let in_paragraph = matches!(self.nodes[container].kind, Kind::Paragraph);
        let ext = self.ext;
        let deep = self.nodes[container].depth + 2 >= MAX_NESTING;
        // pfm's own blocks that do not interrupt a paragraph, a lazy one
        // neither (but one of reference definitions only)
        // (asked only where such a block could start: a paragraph of
        // reference definitions is parsed for it)
        let md_para = |p: &Self| {
            if ext.is_pfm() {
                p.in_md_paragraph()
            } else {
                in_paragraph
            }
        };

        // ATX heading (in pfm, not in a paragraph: blank_before_header)
        if !self.indented
            && c == Some(b'#')
            && !(ext.has(Extension::BlankBeforeHeader) && self.in_md_paragraph())
        {
            let mut j = nn;
            while j < b.len() && b[j] == b'#' {
                j += 1;
            }
            let level = j - nn;
            if level <= 6 && (j == b.len() || is_space_or_tab(b[j])) {
                self.advance_next_nonspace();
                self.advance_offset(level, false);
                self.close_unmatched_blocks();
                let rest = &self.line[self.offset..];
                let content = atx_content(rest);
                let id = self.add_child(Kind::Heading { level: level as u8 });
                self.nodes[id].content = content.to_owned();
                if self.rec.is_some() {
                    self.record_atx(id, nn, level);
                }
                self.advance_to_end();
                return Start::Leaf;
            }
        }

        // fenced code (and raw blocks)
        if !self.indented && matches!(c, Some(b'`' | b'~')) {
            let fc = c.unwrap_or(b'`');
            let mut j = nn;
            while j < b.len() && b[j] == fc {
                j += 1;
            }
            let len = j - nn;
            if len >= 3 {
                let rest = &self.line[j..];
                // raw_attribute: ```{=format}
                let raw = if ext.has(Extension::RawAttribute) {
                    let k = j + rest.len() - rest.trim_start_matches([' ', '\t']).len();
                    attrs::parse_raw_attribute(self.line, k).and_then(|(fmt, end)| {
                        self.line[end..].bytes().all(is_space_or_tab).then_some(fmt)
                    })
                } else {
                    None
                };
                if raw.is_some() || !(fc == b'`' && rest.contains('`')) {
                    self.close_unmatched_blocks();
                    let raw_block = raw.is_some();
                    let id = self.add_child(Kind::CodeBlock(CodeData {
                        fenced: true,
                        fence_char: fc,
                        fence_len: len,
                        fence_offset: self.indent,
                        raw,
                        ..CodeData::default()
                    }));
                    if self.rec.is_some() {
                        self.rec_mark(id, nn, j, SpanKind::CodeMarker);
                        let info = j + rest.len() - rest.trim_start_matches([' ', '\t']).len();
                        let kind = match raw_block {
                            true => SpanKind::Attributes,
                            false => SpanKind::InfoString,
                        };
                        self.rec_mark(id, info, self.trimmed_end().max(info), kind);
                    }
                    self.advance_next_nonspace();
                    self.advance_offset(len, false);
                    return Start::Leaf;
                }
            }
        }

        // a line block (pfm; it does not interrupt a paragraph, and a pipe
        // table's header comes first)
        if c == Some(b'|')
            && self.indent == 0
            && ext.has(Extension::LineBlocks)
            && !md_para(self)
            && line_block_line(&self.line[nn..])
            && !self.next_line_is_divider()
        {
            self.close_unmatched_blocks();
            self.add_child(Kind::LineBlock);
            return Start::Leaf;
        }

        // raw TeX (it does not interrupt a paragraph)
        if c == Some(b'\\')
            && ext.has(Extension::RawTex)
            && !md_para(self)
            && let Some(end) = self.tex_block_here()
        {
            self.close_unmatched_blocks();
            self.add_child(Kind::TexBlock { end });
            return Start::Leaf;
        }

        // HTML block (one of any other tag, CommonMark's seventh kind,
        // does not interrupt a paragraph: nor one that the line would
        // lazily go on, where commonmark-hs starts one: a deviation)
        if !self.indented && c == Some(b'<') && ext.has(Extension::RawHtml) {
            let lazy = !self.all_closed
                && !self.blank
                && matches!(self.nodes[self.tip].kind, Kind::Paragraph);
            if let Some(t) = scan::html_block_start(&b[nn..], in_paragraph || lazy)
                // in markdown, a comment, a processing instruction, a
                // declaration or CDATA does not interrupt a paragraph
                .filter(|t| !(self.in_md_paragraph() && (2..=5).contains(t)))
            {
                self.close_unmatched_blocks();
                self.add_child(Kind::HtmlBlock(t));
                // the spaces are part of the HTML block: offset stays
                return Start::Leaf;
            }
        }

        // setext heading
        if !self.indented && in_paragraph && matches!(c, Some(b'=' | b'-')) {
            let ch = c.unwrap_or(b'=');
            let mut j = nn;
            while j < b.len() && b[j] == ch {
                j += 1;
            }
            if b[j..].iter().all(|&x| is_space_or_tab(x)) {
                self.close_unmatched_blocks();
                // resolve reference definitions first; if that is all there
                // is, the paragraph stays as it was (and may go on)
                let original = std::mem::take(&mut self.nodes[container].content);
                let mut content = original.clone();
                self.take_reference_defs(&mut content, self.nodes[container].start_line);
                if !content.is_empty() {
                    if let Some(r) = &mut self.rec {
                        r.commit_defs(container);
                        r.cut[container] += original.len() - content.len();
                        let lead = content.len()
                            - content.trim_start_matches([' ', '\t', '\n', '\r']).len();
                        r.start[container] = r.text_at(container, lead);
                    }
                    let end = self.trimmed_end();
                    self.rec_mark(container, nn, end, SpanKind::HeadingMarker);
                    if content.len() < original.len() {
                        self.insert_refdefs_before(container);
                    }
                    self.nodes[container].kind = Kind::Heading {
                        level: if ch == b'=' { 1 } else { 2 },
                    };
                    self.nodes[container].content = content;
                    self.advance_to_end();
                    return Start::Leaf;
                }
                if let Some(r) = &mut self.rec {
                    r.defs.clear();
                }
                self.nodes[container].content = original;
            }
        }

        // a grid table (pfm)
        if self.indent <= 3
            && c == Some(b'+')
            && ext.is_pfm()
            && ext.has(Extension::GridTables)
            && !md_para(self)
            && crate::grid::starts(
                &self.line[self.offset.min(self.line.len())..],
                ext.has(Extension::GridTablesX),
            )
        {
            let ahead = self.lines_ahead_while(container, |l| {
                l.trim_start_matches(' ').starts_with(['+', '|'])
            });
            let lines: Vec<&str> = ahead.iter().map(String::as_str).collect();
            if let Some((_, n)) = crate::grid::parse(&lines, ext.has(Extension::GridTablesX)) {
                self.close_unmatched_blocks();
                self.add_child(Kind::GridTable {
                    end: self.line_number + n - 1,
                });
                return Start::Leaf;
            }
        }

        // thematic break (in pfm, not in a paragraph)
        if !self.indented && is_thematic_break(&b[nn..]) && !self.in_md_paragraph() {
            self.close_unmatched_blocks();
            let id = self.add_child(Kind::ThematicBreak);
            self.advance_to_end();
            if let Some(r) = &mut self.rec {
                r.extend(
                    id,
                    self.line_start + self.line.trim_end_matches([' ', '\t']).len(),
                );
            }
            return Start::Leaf;
        }

        // list item (in pfm, not in a paragraph unless
        // lists_without_preceding_blankline, or a sublist in an item's)
        // (pandoc's markdown, in a list, ends a paragraph at a list item,
        // a lazy one in a block quote in the item too)
        let in_list = || {
            let mut n = self.nodes[self.tip].parent;
            while n != 0 {
                if matches!(self.nodes[n].kind, Kind::Item(_)) {
                    return true;
                }
                n = self.nodes[n].parent;
            }
            false
        };
        // (asked only of a line that could start an item)
        let could_be_marker = c.is_some_and(|c| {
            c.is_ascii_alphanumeric() || matches!(c, b'-' | b'+' | b'*' | b'#' | b'(' | b'@')
        });
        if !deep
            && could_be_marker
            && (!self.indented || matches!(self.nodes[container].kind, Kind::List(_)))
            && (!self.in_md_paragraph()
                || ext.has(Extension::ListsWithoutPrecedingBlankline)
                || in_list())
            && let Some(mut data) = self.parse_list_marker(container)
        {
            self.close_unmatched_blocks();
            if let Some(label) = self.example_label.take() {
                // numbered in document order; a label seen before
                // keeps its number
                let n = match self.examples.get(&label) {
                    Some(&(n, _)) => n,
                    None => {
                        let n = self.next_example;
                        self.next_example += 1;
                        if !label.is_empty() {
                            self.examples.insert(label, (n, self.line_number));
                        }
                        n
                    }
                };
                if let ListType::Ordered { start, .. } = &mut data.ty {
                    *start = n;
                }
            }
            let tip_matches = match &self.nodes[self.tip].kind {
                Kind::List(l) => !l.task && l.ty_matches(&data),
                _ => false,
            };
            if !tip_matches {
                self.add_child(Kind::List(data.clone()));
            }
            let id = self.add_child(Kind::Item(data));
            if self.rec.is_some() {
                // (a marker is a run of characters up to a space, a tab or
                // the line's end)
                let len = self.line[nn..]
                    .find([' ', '\t'])
                    .unwrap_or(self.line.len() - nn);
                self.rec_mark(id, nn, nn + len, SpanKind::ListMarker);
            }
            return Start::Container;
        }

        // attributes for the next block
        if !self.indented
            && c == Some(b'{')
            && ext.has(Extension::Attributes)
            && !in_paragraph
            && let Some(a) = attribute_line(self.line, nn, self.ext.is_pfm())
        {
            self.close_unmatched_blocks();
            let id = self.add_child(Kind::AttrBlock(a));
            self.advance_to_end();
            self.rec_mark(id, nn, self.trimmed_end(), SpanKind::Attributes);
            return Start::LineDone;
        }

        // pipe table: a paragraph of one line, then a divider row
        if in_paragraph
            && ext.has(Extension::PipeTables)
            && let Some(r) = self.table_start(container)
        {
            return r;
        }

        // indented code
        if self.indented && !matches!(self.nodes[self.tip].kind, Kind::Paragraph) && !self.blank {
            self.advance_offset(CODE_INDENT, true);
            self.close_unmatched_blocks();
            let id = self.add_child(Kind::CodeBlock(CodeData::default()));
            if let Some(r) = &mut self.rec {
                r.node(id, self.line_start + self.offset);
            }
            return Start::Leaf;
        }

        Start::None
    }

    fn table_start(&mut self, para: usize) -> Option<Start> {
        if self.nodes[para].lines != 1 {
            return None;
        }
        let (aligns, dividers) = pipe_dividers(&self.line[self.after_nonindent_spaces()..])?;
        let content = &self.nodes[para].content;
        let header = pipe_cells(content.trim_end_matches('\n'), self.ext.is_pfm())?;
        if header.len() != aligns.len() {
            return None;
        }
        let widest = row_columns(content, aligns.len(), self.ext.is_pfm());
        if self.rec.is_some() {
            let header = content.trim_end_matches('\n').to_owned();
            let k = self.after_nonindent_spaces();
            let end = self.trimmed_end().max(k);
            self.rec_mark(para, k, end, SpanKind::TableDelimiterRow);
            let at = self.line_start;
            if let Some(r) = &mut self.rec {
                r.delims.insert(para, (at + k, at + end));
            }
            let at = self.rec.as_ref().map_or(0, |r| r.text_at(para, 0));
            self.record_row(para, &header, at, aligns.len());
        }
        self.close_unmatched_blocks();
        self.nodes[para].kind = Kind::Table(TableData {
            aligns,
            header,
            rows: Vec::new(),
            cells: 0,
            dividers,
            widest,
        });
        self.nodes[para].content.clear();
        self.advance_to_end();
        Some(Start::LineDone)
    }

    /// `: definition` (or `~`): after a term paragraph, or another definition.
    fn definition_start(&mut self, container: usize) -> Option<Start> {
        let b = self.line.as_bytes();
        let start_col = self.column;
        let nn = self.next_nonspace;
        // whitespace after the marker
        match b.get(nn + 1) {
            Some(b' ' | b'\t') | None => {}
            _ => return None,
        }
        // where would the term come from?
        enum Term {
            Tight(usize),
            Loose(usize),
            Item,
        }
        let term = match &self.nodes[container].kind {
            Kind::Paragraph => Term::Tight(container),
            Kind::DefItem { .. } => Term::Item,
            // (commonmark-hs keeps footnote definitions out of the blocks,
            // so the term may come before one; not pfm's: pandoc's
            // markdown reads such a definition's line as a term)
            _ => match if self.ext.is_pfm() {
                self.last_child(container)
            } else {
                Some(self.nodes[container].last_block).filter(|&l| l != usize::MAX)
            } {
                Some(l) if matches!(self.nodes[l].kind, Kind::Paragraph) && !self.nodes[l].open => {
                    Term::Loose(l)
                }
                _ => return None,
            },
        };
        let indent = self.past_marker(start_col);
        self.close_unmatched_blocks();
        match term {
            Term::Item => {}
            Term::Tight(p) | Term::Loose(p) => {
                let tight = matches!(term, Term::Tight(_));
                // the paragraph becomes the term
                let parent = self.nodes[p].parent;
                let mut text = std::mem::take(&mut self.nodes[p].content);
                // markdown: reference definitions before the term are
                // blocks of their own (unless they are all there is)
                let whole = text.len();
                if tight && self.ext.is_pfm() && text.starts_with('[') {
                    let mut pos = 0;
                    while text.as_bytes().get(pos) == Some(&b'[') {
                        match parse_reference(&text[pos..], self.ext) {
                            Some((_, _, len, _)) => pos += len,
                            None => break,
                        }
                    }
                    if pos > 0 && !text[pos..].trim().is_empty() {
                        let line = self.nodes[p].start_line;
                        self.take_reference_defs(&mut text, line);
                    }
                }
                // (it is the last of its siblings but for footnotes: found
                // from the end, else every term costs the document so far)
                let siblings = &mut self.nodes[parent].children;
                if let Some(k) = siblings.iter().rposition(|&c| c == p) {
                    siblings.remove(k);
                }
                if self.tip == p {
                    self.tip = parent;
                }
                // join a definition list just before, or start one
                let reopen = self
                    .last_child(parent)
                    .filter(|&l| matches!(self.nodes[l].kind, Kind::DefList));
                while self.tip != parent {
                    self.finalize(self.tip);
                }
                match reopen {
                    Some(l) => {
                        self.nodes[l].open = true;
                        self.nodes[parent].last_block = l;
                        self.tip = l;
                    }
                    None => {
                        // (beginning with its term, for the source map)
                        let list = self.add_child(Kind::DefList);
                        self.nodes[list].start_line = self.nodes[p].start_line;
                        self.nodes[list].offset = self.nodes[p].offset;
                        if let Some(r) = &mut self.rec {
                            r.start[list] = r.start[p];
                        }
                    }
                }
                let item = self.add_child(Kind::DefItem { tight });
                if let Some(r) = &mut self.rec {
                    // (the term's text is the paragraph's, less the
                    // definitions taken off its front)
                    r.commit_defs(p);
                    r.pieces[item] = std::mem::take(&mut r.pieces[p]);
                    r.cut[item] = r.cut[p] + whole - text.len();
                    r.start[item] = r.start[p];
                }
                self.nodes[item].content = text;
            }
        }
        let id = self.add_child(Kind::Definition { indent });
        self.rec_mark(id, nn, nn + 1, SpanKind::DefinitionMarker);
        Some(Start::Container)
    }

    /// Past a one-character marker (`:`, `~`) and the spaces after it, as
    /// a list item's: up to 4, else 1 (indented code), or the line's end.
    /// The content's indentation from `start_col`.
    fn past_marker(&mut self, start_col: usize) -> usize {
        let len = self.line.len();
        self.advance_next_nonspace();
        self.advance_offset(1, true);
        let save = (self.offset, self.column, self.partially_consumed_tab);
        let col0 = self.column;
        while self.column - col0 < 4 && self.peek(self.offset).is_some_and(is_space_or_tab) {
            self.advance_offset(1, true);
        }
        let n_spaces = self.column - col0;
        let after_ws = self.peek(self.offset).is_some_and(is_space_or_tab);
        if after_ws || n_spaces == 0 || self.offset >= len {
            // too many spaces (indented code) or none: one column only
            (self.offset, self.column, self.partially_consumed_tab) = save;
            if self.peek(self.offset).is_some_and(is_space_or_tab) {
                self.advance_offset(1, true);
            }
        }
        self.column - start_col
    }

    /// `: caption` right after a table (table_captions_x): a container,
    /// so that blocks indented as a definition's go on in the caption.
    fn caption_start(&mut self, container: usize) -> Option<Start> {
        if matches!(self.nodes[container].kind, Kind::Paragraph) {
            return None;
        }
        let last = self.last_child(container)?;
        if !matches!(
            self.nodes[last].kind,
            Kind::Table(_) | Kind::GridTable { .. }
        ) {
            return None;
        }
        match self.line.as_bytes().get(self.next_nonspace + 1) {
            Some(b' ' | b'\t') | None => {}
            _ => return None,
        }
        let indent = self.past_marker(self.column);
        self.close_unmatched_blocks();
        self.add_child(Kind::Caption { indent });
        Some(Start::Container)
    }

    /// `- [ ] text` (task_lists): a bullet item with a box; the rest of
    /// the line is a paragraph.
    fn task_item_start(&mut self, container: usize) -> Option<Start> {
        let b = self.line.as_bytes();
        let nn = self.next_nonspace;
        let marker = b[nn];
        match b.get(nn + 1) {
            Some(b' ' | b'\t') => {}
            _ => return None,
        }
        // spaces after the marker: up to 4 not followed by more, or 1
        let save = (self.offset, self.column, self.partially_consumed_tab);
        let marker_offset = self.indent;
        self.advance_next_nonspace();
        self.advance_offset(1, true);
        let col0 = self.column;
        let s = (self.offset, self.column, self.partially_consumed_tab);
        while self.column - col0 < 4 && self.peek(self.offset).is_some_and(is_space_or_tab) {
            self.advance_offset(1, true);
        }
        if self.peek(self.offset).is_some_and(is_space_or_tab) {
            (self.offset, self.column, self.partially_consumed_tab) = s;
            self.advance_offset(1, true);
        }
        let padding = 1 + self.column - col0;
        // the box, after up to 3 more spaces
        let mut k = self.offset;
        let mut sp = 0;
        while sp < 3 && b.get(k) == Some(&b' ') {
            k += 1;
            sp += 1;
        }
        let checked = match (b.get(k), b.get(k + 1), b.get(k + 2)) {
            (Some(b'['), Some(b' '), _) => {
                let mut e = k + 1;
                while b.get(e) == Some(&b' ') {
                    e += 1;
                }
                (b.get(e) == Some(&b']')).then_some((false, e + 1))
            }
            (Some(b'['), Some(b'x' | b'X'), Some(b']')) => Some((true, k + 3)),
            _ => None,
        };
        let Some((checked, after)) = checked else {
            (self.offset, self.column, self.partially_consumed_tab) = save;
            return None;
        };
        match b.get(after) {
            None | Some(b' ' | b'\t') => {}
            _ => {
                (self.offset, self.column, self.partially_consumed_tab) = save;
                return None;
            }
        }
        let rest_blank = b[after..].iter().all(|&c| is_space_or_tab(c));
        if matches!(self.nodes[container].kind, Kind::Paragraph) && rest_blank {
            (self.offset, self.column, self.partially_consumed_tab) = save;
            return None;
        }
        let data = ListData {
            ty: ListType::Bullet(marker),
            tight: true,
            marker_offset,
            padding,
            task: true,
            checked,
        };
        self.close_unmatched_blocks();
        let tip_matches = match &self.nodes[self.tip].kind {
            Kind::List(l) => l.task && l.ty_matches(&data),
            _ => false,
        };
        if !tip_matches {
            self.add_child(Kind::List(data.clone()));
        }
        let id = self.add_child(Kind::Item(data));
        self.rec_mark(id, nn, nn + 1, SpanKind::ListMarker);
        self.rec_mark(id, k, after, SpanKind::TaskMarker);
        if !rest_blank {
            self.offset = after;
            self.partially_consumed_tab = false;
            self.add_child(Kind::Paragraph);
            self.add_line();
            self.advance_to_end();
            return Some(Start::LineDone);
        }
        self.advance_to_end();
        self.swallow_blank = true;
        Some(Start::Container)
    }

    /// Is the tip in a footnote definition that is still open?
    fn tip_in_footnote(&self) -> bool {
        let mut n = self.tip;
        while n != 0 {
            if matches!(self.nodes[n].kind, Kind::FootnoteDef) {
                return true;
            }
            n = self.nodes[n].parent;
        }
        false
    }

    /// Is the block in a list item (at any depth)?
    fn in_item(&self, mut n: usize) -> bool {
        while n != 0 {
            if matches!(self.nodes[n].kind, Kind::Item(_)) {
                return true;
            }
            n = self.nodes[n].parent;
        }
        false
    }

    fn parse_list_marker(&mut self, container: usize) -> Option<ListData> {
        if self.indent >= 4 {
            return None;
        }
        // (a label from a marker that failed, `@a.b`, is not this one's)
        self.example_label = None;
        let b = self.line.as_bytes();
        let nn = self.next_nonspace;
        let in_paragraph = matches!(self.nodes[container].kind, Kind::Paragraph);
        let example = self
            .ext
            .has(Extension::ExampleLists)
            .then(|| example_marker(&b[nn..]))
            .flatten();
        let (ty, marker_len) = match b.get(nn) {
            _ if example.is_some() => {
                let (label, delim, len) = example.expect("an example marker");
                self.example_label = Some(label);
                (
                    ListType::Ordered {
                        start: 0,
                        style: NumStyle::Example,
                        delim,
                    },
                    len,
                )
            }
            Some(&c @ (b'*' | b'+' | b'-')) => (ListType::Bullet(c), 1),
            _ if self.ext.has(Extension::FancyLists) => {
                let parent = match &self.nodes[container].kind {
                    Kind::List(l) if !l.task => Some(l.ty.clone()),
                    _ => None,
                };
                let (ty, len) = fancy_marker(&b[nn..], parent.as_ref(), self.ext.is_pfm())?;
                // a paragraph is interrupted only by a list that starts at
                // 1: `1.`; in pfm, under an item's paragraph, also the
                // first of another style (`a.`, `i.`), as pandoc's
                // markdown starts a sublist there
                let first = match ty {
                    ListType::Ordered {
                        start: 1, style, ..
                    } => {
                        style == NumStyle::Decimal
                            || self.ext.is_pfm()
                                && style != NumStyle::Example
                                && self.in_item(container)
                    }
                    _ => false,
                };
                if in_paragraph && !first {
                    return None;
                }
                (ty, len)
            }
            Some(b'0'..=b'9') => {
                let mut j = nn;
                let mut v: u64 = 0;
                while j < b.len() && b[j].is_ascii_digit() && j - nn < 9 {
                    v = v * 10 + (b[j] - b'0') as u64;
                    j += 1;
                }
                match b.get(j) {
                    Some(&d @ (b'.' | b')')) if !in_paragraph || v == 1 => {
                        let delim = if d == b'.' {
                            NumDelim::Period
                        } else {
                            NumDelim::OneParen
                        };
                        (
                            ListType::Ordered {
                                start: v,
                                style: NumStyle::Decimal,
                                delim,
                            },
                            j + 1 - nn,
                        )
                    }
                    _ => return None,
                }
            }
            _ => return None,
        };
        // a space, tab or the end of the line after the marker
        match b.get(nn + marker_len) {
            None | Some(b' ' | b'\t') => {}
            _ => return None,
        }
        // an item interrupting a paragraph must not be empty
        if in_paragraph && b[nn + marker_len..].iter().all(|&c| is_space_or_tab(c)) {
            return None;
        }
        self.advance_next_nonspace();
        self.advance_offset(marker_len, true);
        let spaces_start_col = self.column;
        let spaces_start_offset = self.offset;
        loop {
            self.advance_offset(1, true);
            let next = self.peek(self.offset);
            if !(self.column - spaces_start_col < 5 && next.is_some_and(is_space_or_tab)) {
                break;
            }
        }
        let blank_item = self.peek(self.offset).is_none();
        let spaces_after = self.column - spaces_start_col;
        let padding = if !(1..5).contains(&spaces_after) || blank_item {
            self.column = spaces_start_col;
            self.offset = spaces_start_offset;
            self.partially_consumed_tab = false;
            if self.peek(self.offset).is_some_and(is_space_or_tab) {
                self.advance_offset(1, true);
            }
            marker_len + 1
        } else {
            marker_len + spaces_after
        };
        Some(ListData {
            ty,
            tight: true,
            marker_offset: self.indent,
            padding,
            task: false,
            checked: false,
        })
    }

    fn finalize(&mut self, n: usize) {
        let parent = self.nodes[n].parent;
        self.nodes[n].open = false;
        match &self.nodes[n].kind {
            Kind::Paragraph => {
                let mut content = std::mem::take(&mut self.nodes[n].content);
                // abbreviations: definition lines at the start go
                if self.ext.is_pfm() && self.ext.has(Extension::Abbreviations) {
                    while abbreviation(&content) {
                        let cut = content.find('\n').map_or(content.len(), |k| k + 1);
                        content.drain(..cut);
                        if let Some(r) = &mut self.rec {
                            r.cut[n] += cut;
                        }
                    }
                }
                let before = content.len();
                let had = self.take_reference_defs(&mut content, self.nodes[n].start_line);
                if let Some(r) = &mut self.rec {
                    r.commit_defs(n);
                    r.cut[n] += before - content.len();
                }
                if had
                    && content
                        .bytes()
                        .all(|c| matches!(c, b' ' | b'\t' | b'\n' | b'\r'))
                {
                    // only definitions: no paragraph
                    self.nodes[n].kind = Kind::RefDefs;
                } else if had {
                    self.insert_refdefs_before(n);
                }
                // nothing left (abbreviations): no paragraph (a
                // non-breaking space is something)
                if content
                    .bytes()
                    .all(|c| matches!(c, b' ' | b'\t' | b'\n' | b'\r'))
                    && matches!(self.nodes[n].kind, Kind::Paragraph)
                {
                    self.nodes[n].kind = Kind::RefDefs;
                }
                self.nodes[n].content = content;
            }
            Kind::Heading { .. } => {
                let pfm = self.ext.is_pfm();
                if self.ext.has(Extension::Attributes) || self.ext.has(Extension::HeaderAttributes)
                {
                    let content = std::mem::take(&mut self.nodes[n].content);
                    let trimmed = content.trim_end_matches(['\n', '\r']);
                    match final_attributes(trimmed, true, pfm) {
                        Some((text, a)) => {
                            if let Some(r) = &mut self.rec {
                                let rest = &trimmed[text.len()..];
                                let from = text.len() + rest.len()
                                    - rest.trim_start_matches([' ', '\t', '\n', '\r']).len();
                                let to = text.len()
                                    + rest.trim_end_matches([' ', '\t', '\n', '\r']).len();
                                let (s, e) = (r.text_at(n, from), r.text_at(n, to));
                                r.mark(s, e, SpanKind::Attributes);
                            }
                            self.nodes[n].content = text.to_owned();
                            self.nodes[n].attrs.extend(a);
                        }
                        None => self.nodes[n].content = content,
                    }
                }
                // mmd_header_identifiers: `# Heading [id]`
                if self.ext.is_pfm() && self.ext.has(Extension::MmdHeaderIdentifiers) {
                    let text = self.nodes[n].content.trim_end().to_owned();
                    if let Some(open) = text.strip_suffix(']').and_then(|t| t.rfind('[')) {
                        let label = &text[open + 1..text.len() - 1];
                        if !label.contains(['[', ']']) && open > 0 {
                            let id: String = label.to_lowercase().split_whitespace().collect();
                            self.nodes[n].attrs.push(("id".to_owned(), id));
                            self.nodes[n].content = text[..open].trim_end().to_owned();
                        }
                    }
                }
            }
            Kind::CodeBlock(c) if c.fenced => {
                let is_raw = c.raw.is_some();
                let content = std::mem::take(&mut self.nodes[n].content);
                let (first, rest) = match content.find('\n') {
                    Some(i) => (&content[..i], &content[i + 1..]),
                    None => (&content[..], ""),
                };
                // (the first line, the info string, is taken off)
                if let Some(r) = &mut self.rec {
                    r.cut[n] += content.len() - rest.len();
                }
                let first = first.trim_matches(|c| c == ' ' || c == '\t');
                let pfm = self.ext.is_pfm();
                // (pfm: the attributes read from the line as written, with
                // their own escapes, as pandoc's markdown)
                let mut info = if pfm {
                    first.to_owned()
                } else {
                    scan::unescape(first)
                };
                let mut a = Vec::new();
                if !is_raw
                    && (self.ext.has(Extension::Attributes)
                        || self.ext.has(Extension::FencedCodeAttributes))
                    && let Some((text, found)) = final_attributes(&info, false, pfm)
                {
                    info = text.to_owned();
                    a = found;
                }
                if pfm {
                    info = scan::unescape(&info);
                }
                let rest = rest.to_owned();
                if let Kind::CodeBlock(c) = &mut self.nodes[n].kind {
                    c.info = info;
                    c.attrs = a;
                }
                self.nodes[n].content = rest;
            }
            Kind::CodeBlock(_) => {
                // indented: drop trailing blank lines
                let content = &mut self.nodes[n].content;
                let mut lines: Vec<&str> = content.split('\n').collect();
                while lines.last().is_some_and(|l| l.bytes().all(is_space_or_tab)) {
                    lines.pop();
                }
                let mut s = lines.join("\n");
                s.push('\n');
                *content = s;
            }
            Kind::List(_) => {
                let tight = self.list_is_tight(n);
                if let Kind::List(d) = &mut self.nodes[n].kind {
                    d.tight = tight;
                }
            }
            Kind::AttrBlock(a) => {
                self.next_attrs = a.clone();
            }
            _ => {}
        }
        if self.tip == n {
            self.tip = parent;
        }
    }

    /// A `RefDefs` block just before `n`.
    fn insert_refdefs_before(&mut self, n: usize) {
        let parent = self.nodes[n].parent;
        let id = self.nodes.len();
        let mut node = Node::new(
            Kind::RefDefs,
            parent,
            self.nodes[n].depth,
            self.nodes[n].start_line,
        );
        node.offset = self.nodes[n].offset;
        node.open = false;
        self.nodes.push(node);
        if let Some(r) = &mut self.rec {
            let start = r.start[n];
            r.node(id, start);
        }
        let siblings = &mut self.nodes[parent].children;
        let at = siblings
            .iter()
            .rposition(|&c| c == n)
            .unwrap_or(siblings.len());
        siblings.insert(at, id);
        // (before `n`, a block, it is the last block only if `n` is gone)
        if at + 1 == siblings.len() {
            self.nodes[parent].last_block = id;
        }
    }

    fn ends_with_blank_line(&mut self, mut n: usize) -> bool {
        loop {
            if self.nodes[n].last_line_blank {
                return true;
            }
            let is_list = matches!(self.nodes[n].kind, Kind::List(_) | Kind::Item(_));
            if !self.nodes[n].last_line_checked && is_list {
                self.nodes[n].last_line_checked = true;
                match self.nodes[n].children.last() {
                    Some(&c) => n = c,
                    None => return false,
                }
            } else {
                self.nodes[n].last_line_checked = true;
                return false;
            }
        }
    }

    fn list_is_tight(&mut self, list: usize) -> bool {
        // (by index: `ends_with_blank_line` marks nodes as it goes)
        let items = self.nodes[list].children.len();
        for i in 0..items {
            let item = self.nodes[list].children[i];
            let has_next_item = i + 1 < items;
            if self.ends_with_blank_line(item) && has_next_item {
                return false;
            }
            let subs = self.nodes[item].children.len();
            for j in 0..subs {
                let sub = self.nodes[item].children[j];
                if self.ends_with_blank_line(sub) && (has_next_item || j + 1 < subs) {
                    return false;
                }
            }
        }
        true
    }

    /// Take link reference definitions off the start of a paragraph's text.
    fn take_reference_defs(&mut self, content: &mut String, first_line: usize) -> bool {
        let mut pos = 0;
        let mut line = first_line;
        let mut any = false;
        while content.as_bytes().get(pos) == Some(&b'[') {
            match parse_reference(&content[pos..], self.ext) {
                Some((label, mut def, len, p)) => {
                    if let Some(r) = &mut self.rec {
                        let at = |(a, b): (usize, usize)| (pos + a, pos + b);
                        r.defs.push(DefParts {
                            label: at(p.label),
                            colon: pos + p.colon,
                            dest: at(p.dest),
                            title: p.title.map(at),
                            end: pos + p.end,
                        });
                    }
                    def.line = line;
                    line += content[pos..pos + len].matches('\n').count();
                    self.refmap.entry(label).or_insert(def);
                    pos += len;
                    any = true;
                }
                None => break,
            }
        }
        if pos > 0 {
            content.drain(..pos);
        }
        any
    }
}

/// Recording for the source spans (`rec`): offsets are the line's, made the
/// document's here. Nothing of this runs unless spans were asked for.
impl Parser<'_> {
    /// A marker on this line (`from..to`), which belongs to node `n` and
    /// extends its element.
    fn rec_mark(&mut self, n: usize, from: usize, to: usize, kind: SpanKind) {
        let at = self.line_start;
        if let Some(r) = &mut self.rec {
            r.mark_for(n, at + from, at + to, kind);
        }
    }

    /// Where the line's text ends, spaces and tabs after it left out.
    fn trimmed_end(&self) -> usize {
        self.line.trim_end_matches([' ', '\t']).len()
    }

    /// The marker of a container that the line went on in.
    fn record_continued(&mut self, n: usize, nn: usize) {
        if matches!(self.nodes[n].kind, Kind::BlockQuote | Kind::Alert(_)) {
            self.rec_mark(n, nn, nn + 1, SpanKind::QuoteMarker);
        }
    }

    /// A line that a block took whole as it went on: a closing fence, a
    /// table's row, more attributes. (`offset`: where the line was read
    /// from; `nn`: its first character that is not a space.)
    fn record_line_done(&mut self, n: usize, offset: usize, nn: usize) {
        let end = self.trimmed_end().max(nn);
        match &self.nodes[n].kind {
            Kind::FencedDiv { .. } => self.rec_mark(n, nn, end, SpanKind::DivMarker),
            Kind::CodeBlock(_) => self.rec_mark(n, nn, end, SpanKind::CodeMarker),
            Kind::AttrBlock(_) => self.rec_mark(n, nn, end, SpanKind::Attributes),
            Kind::Table(t) => {
                let ncols = t.aligns.len();
                // (as `continue_block` reads the row: after up to 3 spaces)
                let b = self.line.as_bytes();
                let mut k = offset;
                while k < b.len() && k - offset < 3 && b[k] == b' ' {
                    k += 1;
                }
                let line = self.line;
                self.record_row(n, &line[k..], self.line_start + k, ncols);
            }
            _ => {}
        }
    }

    /// An ATX heading's markers (its `#`s, a closing sequence) and where
    /// its text is.
    fn record_atx(&mut self, n: usize, nn: usize, level: usize) {
        let rest = &self.line[self.offset..];
        let from = self.offset + rest.len() - rest.trim_start_matches([' ', '\t']).len();
        let to = (self.offset + rest.trim_end_matches([' ', '\t']).len()).max(from);
        let t = &self.line[from..to];
        let without = t.trim_end_matches('#');
        self.rec_mark(n, nn, nn + level, SpanKind::HeadingMarker);
        if without.is_empty() {
            self.rec_mark(n, from, to, SpanKind::HeadingMarker);
        } else if without.len() < t.len() && without.ends_with([' ', '\t']) {
            self.rec_mark(n, from + without.len(), to, SpanKind::HeadingMarker);
        }
        let at = self.line_start;
        if let Some(r) = &mut self.rec {
            r.pieces[n].push(0, at + from, true);
            r.extend(n, at + to);
        }
    }

    /// A pipe table's row, `text` at `at` in the document: the row, its
    /// pipes and its first `ncols` cells (the AST's; the rest are dropped),
    /// and where each cell's text begins.
    fn record_row(&mut self, n: usize, text: &str, at: usize, ncols: usize) {
        let pfm = self.ext.is_pfm();
        let (Some(cells), Some(r)) = (pipe_cell_spans(text, pfm), &mut self.rec) else {
            return;
        };
        let row_end = at + text.trim_end_matches([' ', '\t']).len();
        r.mark_for(n, at, row_end, SpanKind::TableRow);
        for p in pipe_separators(text, pfm) {
            r.mark(at + p, at + p + 1, SpanKind::TablePipe);
        }
        let mut starts = Vec::with_capacity(ncols);
        for &(a, e) in cells.iter().take(ncols) {
            let cell = &text[a..e];
            let lead = cell.len() - cell.trim_start_matches([' ', '\t']).len();
            let len = cell.trim_matches([' ', '\t']).len();
            r.mark(at + a + lead, at + a + lead + len, SpanKind::TableCell);
            starts.push(at + a + lead);
            // (CommonMark's tables take `\|`'s backslash away: an escape,
            // in a code span too)
            if !pfm {
                for (k, _) in cell.match_indices("\\|") {
                    r.mark(at + a + k, at + a + k + 1, SpanKind::Escape);
                }
            }
        }
        r.cells.entry(n).or_default().push(crate::spans::PipeRow {
            start: at,
            end: row_end,
            cells: starts,
        });
    }
}

impl BlockTree {
    /// Where each node's element ends (with `rec` only): the end of its
    /// last line that is not blank, or of the last marker or block in it.
    pub(crate) fn node_ends(&self) -> Vec<usize> {
        let Some(r) = &self.rec else {
            return Vec::new();
        };
        let mut end = r.end.clone();
        end.resize(self.nodes.len(), 0);
        // (a child comes after its parent in the arena)
        for n in (1..self.nodes.len()).rev() {
            let p = self.nodes[n].parent;
            end[p] = end[p].max(end[n]);
        }
        end
    }

    /// The blocks' elements, for the source spans (with `rec` only): each
    /// node's kind, from where it begins to the end of its last line that
    /// is not blank, or of the last marker or block in it.
    pub(crate) fn element_spans(&self) -> Vec<crate::spans::Raw> {
        use crate::spans::Raw;
        let Some(r) = &self.rec else {
            return Vec::new();
        };
        let end = self.node_ends();
        let mut out = Vec::new();
        let mut stack = vec![0];
        while let Some(n) = stack.pop() {
            stack.extend(self.nodes[n].children.iter().rev());
            let node = &self.nodes[n];
            let kind = match &node.kind {
                Kind::BlockQuote | Kind::Alert(_) => SpanKind::BlockQuote,
                Kind::Item(_) => SpanKind::ListItem,
                Kind::FencedDiv { .. } => SpanKind::Div,
                Kind::FootnoteDef => SpanKind::FootnoteDefinition,
                Kind::Definition { .. } => SpanKind::Definition,
                Kind::Heading { level } => SpanKind::Heading(*level),
                Kind::ThematicBreak => SpanKind::ThematicBreak,
                Kind::CodeBlock(c) if c.raw.is_some() => SpanKind::RawBlock,
                Kind::CodeBlock(_) => SpanKind::CodeBlock,
                Kind::HtmlBlock(2) => SpanKind::HtmlComment,
                Kind::HtmlBlock(_) => SpanKind::HtmlBlock,
                Kind::TexBlock { .. } => SpanKind::RawTex,
                Kind::LineBlock => SpanKind::LineBlock,
                Kind::GridTable { .. } | Kind::Table(_) => SpanKind::Table,
                Kind::DefItem { .. } => {
                    // the term: its text without the spaces around it
                    let c = &node.content;
                    // (as the converter trims it)
                    let lead = c.len() - c.trim_start_matches([' ', '\t', '\n', '\r']).len();
                    let len = c.trim_matches([' ', '\t', '\n', '\r']).len();
                    if len > 0 {
                        let (s, e) = (r.text_at(n, lead), r.text_at(n, lead + len));
                        out.push(Raw::new(s, e, SpanKind::DefinitionTerm, 0));
                    }
                    continue;
                }
                _ => continue,
            };
            if r.start[n] < end[n] {
                out.push(Raw::new(r.start[n], end[n], kind, 0));
            }
        }
        out
    }
}

enum Continue {
    Matched,
    NotMatched,
    LineDone,
}

enum Start {
    None,
    Container,
    Leaf,
    /// the line is used up
    LineDone,
}

impl ListData {
    fn ty_matches(&self, other: &ListData) -> bool {
        match (&self.ty, &other.ty) {
            (ListType::Bullet(a), ListType::Bullet(b)) => a == b,
            (
                ListType::Ordered {
                    style: s1,
                    delim: d1,
                    ..
                },
                ListType::Ordered {
                    start: n2,
                    style: s2,
                    delim: d2,
                },
            ) => {
                // a roman numeral of one digit may continue an alphabetic list
                let single_roman = matches!(n2, 1 | 5 | 10 | 50 | 100 | 500 | 1000);
                d1 == d2
                    && match (s1, s2) {
                        (NumStyle::LowerAlpha, NumStyle::LowerRoman)
                        | (NumStyle::UpperAlpha, NumStyle::UpperRoman)
                        | (NumStyle::LowerRoman, NumStyle::LowerAlpha)
                        | (NumStyle::UpperRoman, NumStyle::UpperAlpha) => single_roman,
                        _ => s1 == s2,
                    }
            }
            _ => false,
        }
    }
}

/// The end of an example's label that begins at `i`.
///
/// The clean room's site `example-markers`: cleanroom/contracts/example-markers.md.
pub(crate) fn example_label_end(s: &[u8], i: usize) -> usize {
    // letters and digits of any script (Haskell's isAlphaNum: categories L
    // and N, not marks), with a `_` or `-` only where one of them follows
    let alnum_at = |j: usize| -> Option<usize> {
        // the character at `j`, decoded from at most 4 bytes (not the rest
        // of the text, which would make the scan quadratic)
        let chunk = s.get(j..(j + 4).min(s.len()))?;
        let valid = match std::str::from_utf8(chunk) {
            Ok(t) => t,
            Err(e) => std::str::from_utf8(&chunk[..e.valid_up_to()]).ok()?,
        };
        let c = valid.chars().next()?;
        scan::is_alnum(c).then_some(c.len_utf8())
    };
    let mut j = i;
    loop {
        if let Some(n) = alnum_at(j) {
            j += n;
        } else if matches!(s.get(j), Some(b'_' | b'-'))
            && let Some(n) = alnum_at(j + 1)
        {
            j += 1 + n;
        } else {
            return j;
        }
    }
}

/// An example list's marker at the start of `s`: the label, the delimiter
/// and the marker's length.
///
/// The clean room's site `example-markers`: cleanroom/contracts/example-markers.md.
fn example_marker(s: &[u8]) -> Option<(String, NumDelim, usize)> {
    // `(@label)`, `@label)` or `@label.`; the label may be empty
    let paren = s.first() == Some(&b'(');
    let at = usize::from(paren);
    if s.get(at) != Some(&b'@') {
        return None;
    }
    let end = example_label_end(s, at + 1);
    let delim = match (paren, s.get(end)) {
        (true, Some(b')')) => NumDelim::TwoParens,
        (false, Some(b')')) => NumDelim::OneParen,
        (false, Some(b'.')) => NumDelim::Period,
        _ => return None,
    };
    // (the label is whole characters: `example_label_end` stops on a
    // boundary)
    let label = String::from_utf8_lossy(&s[at + 1..end]).into_owned();
    Some((label, delim, end + 1))
}

fn roman_value(s: &[u8], upper: bool) -> Option<u64> {
    let digit = |c: u8| {
        let c = if upper { c } else { c.to_ascii_uppercase() };
        match c {
            b'I' => 1,
            b'V' => 5,
            b'X' => 10,
            b'L' => 50,
            b'C' => 100,
            b'D' => 500,
            b'M' => 1000,
            _ => 0,
        }
    };
    // parse as commonmark-hs's romanNumeral: thousands, then 900/500/400,
    // hundreds, 90/50/40, tens, 9/5/4, ones
    let mut i = 0;
    let mut total = 0u64;
    let at = |i: usize, v: u64| s.get(i).is_some_and(|&c| digit(c) == v);
    while at(i, 1000) {
        total += 1000;
        i += 1;
    }
    let step = |i: &mut usize, total: &mut u64, one: u64, five: u64, ten: u64| {
        if at(*i, one) && at(*i + 1, ten) {
            *total += 9 * one;
            *i += 2;
            return;
        }
        if at(*i, five) {
            *total += 5 * one;
            *i += 1;
        }
        if at(*i, one) && at(*i + 1, five) {
            *total += 4 * one;
            *i += 2;
        }
        while at(*i, one) {
            *total += one;
            *i += 1;
        }
    };
    step(&mut i, &mut total, 100, 500, 1000);
    step(&mut i, &mut total, 10, 50, 100);
    step(&mut i, &mut total, 1, 5, 10);
    (i == s.len() && total > 0).then_some(total)
}

/// A fancy_lists ordered marker at the start of `s`: its type and length.
/// With `hash` (pfm), also pandoc's markdown's `#.`, `#)` and `(#)`: an
/// item numbered by the writer, which goes on any ordered list of its
/// delimiter, and else starts a list of its own style.
fn fancy_marker(s: &[u8], parent: Option<&ListType>, hash: bool) -> Option<(ListType, usize)> {
    let word_end = |i: usize| {
        let mut j = i;
        while j < s.len() && s[j].is_ascii_alphanumeric() {
            j += 1;
        }
        j
    };
    // after a marker with a period, an uppercase letter needs two spaces
    let check_space = |end: usize, style: NumStyle, delim: NumDelim| {
        if delim == NumDelim::Period && matches!(style, NumStyle::UpperAlpha | NumStyle::UpperRoman)
        {
            match s.get(end) {
                None => true,
                Some(b' ') => s.get(end + 1) == Some(&b' '),
                _ => false,
            }
        } else {
            true
        }
    };
    let hash_marker = match s {
        [b'#', b'.', ..] if hash => Some((NumDelim::Period, 2)),
        [b'#', b')', ..] if hash => Some((NumDelim::OneParen, 2)),
        [b'(', b'#', b')', ..] if hash => Some((NumDelim::TwoParens, 3)),
        _ => None,
    };
    if let Some((delim, len)) = hash_marker {
        return Some(match parent {
            // (after `A.`, two spaces, as that list's own markers)
            Some(&ListType::Ordered {
                start,
                style,
                delim: d,
            }) if d == delim && check_space(len, style, delim) => (
                ListType::Ordered {
                    start,
                    style,
                    delim,
                },
                len,
            ),
            _ => (
                ListType::Ordered {
                    start: 1,
                    style: NumStyle::Default,
                    delim,
                },
                len,
            ),
        });
    }
    let parse = |style: Option<NumStyle>, allow_roman_one: bool| -> Option<(ListType, usize)> {
        let paren = s.first() == Some(&b'(');
        let start = paren as usize;
        let we = word_end(start);
        let word = &s[start..we];
        if word.is_empty() {
            return None;
        }
        let num_style = |w: &[u8]| -> Option<(u64, NumStyle)> {
            let try_style = |st: NumStyle| -> Option<(u64, NumStyle)> {
                match st {
                    // (a list begun with `#` goes on with a number)
                    NumStyle::Decimal | NumStyle::Default => {
                        if w.iter().all(u8::is_ascii_digit) && w.len() < 10 {
                            std::str::from_utf8(w).ok()?.parse().ok().map(|v| (v, st))
                        } else {
                            None
                        }
                    }
                    NumStyle::LowerAlpha => (w.len() == 1 && w[0].is_ascii_lowercase())
                        .then(|| ((w[0] - b'a' + 1) as u64, st)),
                    NumStyle::UpperAlpha => (w.len() == 1 && w[0].is_ascii_uppercase())
                        .then(|| ((w[0] - b'A' + 1) as u64, st)),
                    NumStyle::LowerRoman => (w.len() < 10
                        && w.iter().all(|c| b"ivxlcdm".contains(c)))
                    .then(|| roman_value(w, false))
                    .flatten()
                    .map(|v| (v, st)),
                    NumStyle::UpperRoman => (w.len() < 10
                        && w.iter().all(|c| b"IVXLCDM".contains(c)))
                    .then(|| roman_value(w, true))
                    .flatten()
                    .map(|v| (v, st)),
                    NumStyle::Example => None,
                }
            };
            match style {
                Some(st) => try_style(st),
                None => try_style(NumStyle::Decimal)
                    .or({
                        if allow_roman_one {
                            match w {
                                b"i" => Some((1, NumStyle::LowerRoman)),
                                b"I" => Some((1, NumStyle::UpperRoman)),
                                _ => None,
                            }
                        } else {
                            None
                        }
                    })
                    .or_else(|| try_style(NumStyle::LowerAlpha))
                    .or_else(|| try_style(NumStyle::UpperAlpha))
                    .or_else(|| try_style(NumStyle::LowerRoman))
                    .or_else(|| try_style(NumStyle::UpperRoman)),
            }
        };
        let (start_n, st) = num_style(word)?;
        let delim = match (paren, s.get(we)) {
            (true, Some(b')')) => NumDelim::TwoParens,
            (false, Some(b'.')) => NumDelim::Period,
            (false, Some(b')')) => NumDelim::OneParen,
            _ => return None,
        };
        let end = we + 1;
        check_space(end, st, delim).then_some((
            ListType::Ordered {
                start: start_n,
                style: st,
                delim,
            },
            end,
        ))
    };
    // in a list: the same style and delimiter first
    if let Some(ListType::Ordered { style, delim, .. }) = parent
        && let Some(r @ (ListType::Ordered { delim: d, .. }, _)) = parse(Some(*style), false)
        && d == *delim
    {
        return Some(r);
    }
    parse(None, parent.is_none())
}

fn is_thematic_break(s: &[u8]) -> bool {
    let Some(&c) = s.first() else {
        return false;
    };
    if !matches!(c, b'*' | b'-' | b'_') {
        return false;
    }
    let mut n = 0;
    for &x in s {
        if x == c {
            n += 1;
        } else if !is_space_or_tab(x) {
            return false;
        }
    }
    n >= 3
}

/// The text of an ATX heading, without its closing sequence.
fn atx_content(s: &str) -> &str {
    let t = s.trim_matches(|c| c == ' ' || c == '\t');
    // a closing sequence of #s, preceded by a space (or the whole content)
    let without = t.trim_end_matches('#');
    if without.is_empty() {
        return "";
    }
    if without.len() < t.len() && without.ends_with([' ', '\t']) {
        return without.trim_end_matches([' ', '\t']);
    }
    t
}

/// `> [!NOTE]` and the like, alone on the line (`s` from the `>`).
fn alert_start(s: &str) -> Option<AlertType> {
    let b = s.as_bytes();
    let mut i = 1;
    if b.get(i) == Some(&b' ') {
        i += 1;
    }
    if !s[i..].starts_with("[!") {
        return None;
    }
    i += 2;
    let start = i;
    while i < b.len() && b[i].is_ascii_alphanumeric() {
        i += 1;
    }
    let t = match s[start..i].to_ascii_uppercase().as_str() {
        "NOTE" => AlertType::Note,
        "TIP" => AlertType::Tip,
        "IMPORTANT" => AlertType::Important,
        "WARNING" => AlertType::Warning,
        "CAUTION" => AlertType::Caution,
        _ => return None,
    };
    if b.get(i) != Some(&b']') {
        return None;
    }
    s[i + 1..].bytes().all(is_space_or_tab).then_some(t)
}

/// `::: attributes` (or `::: class`), opening a fenced div.
fn fenced_div_start(s: &str, pfm: bool) -> Option<(usize, Attributes)> {
    let b = s.as_bytes();
    let mut i = 0;
    while i < b.len() && b[i] == b':' {
        i += 1;
    }
    let len = i;
    if len < 3 {
        return None;
    }
    while i < b.len() && is_space_or_tab(b[i]) {
        i += 1;
    }
    let (a, end) = match attrs::parse_attributes(s, i, pfm) {
        Some(r) => r,
        None => {
            let mut e = i;
            while e < b.len() && !matches!(b[e], b' ' | b'\t') {
                e += 1;
            }
            if e == i {
                return None;
            }
            (vec![("class".to_owned(), s[i..e].to_owned())], e)
        }
    };
    s[end..].bytes().all(is_space_or_tab).then_some((len, a))
}

/// `[^label]` at the start of `s`: the label and the length.
pub(crate) fn footnote_label(s: &str) -> Option<(String, usize)> {
    let b = s.as_bytes();
    if !s.starts_with("[^") {
        return None;
    }
    let mut i = 2;
    loop {
        match b.get(i) {
            None | Some(b'[' | b'\n' | b'\r') => return None,
            Some(b']') => break,
            Some(b'\\') if b.get(i + 1).is_some_and(u8::is_ascii_punctuation) => i += 2,
            _ => i += 1,
        }
    }
    let label = &s[2..i];
    label
        .bytes()
        .any(|c| c != b' ' && c != b'\t')
        .then(|| (label.to_owned(), i + 1))
}

/// A line of attributes alone (`{...}` then spaces), from `i`.
fn attribute_line(line: &str, i: usize, pfm: bool) -> Option<Attributes> {
    let (a, end) = attrs::parse_attributes(line, i, pfm)?;
    line[end..].bytes().all(is_space_or_tab).then_some(a)
}

/// Attributes ending `s` (commonmark-hs's `parseFinalAttributes`): the
/// text before them and the attributes. With `need_space`, whitespace
/// must come before them.
fn final_attributes(s: &str, need_space: bool, pfm: bool) -> Option<(&str, Attributes)> {
    let b = s.as_bytes();
    let is_ws = |c: u8| matches!(c, b' ' | b'\t' | b'\n' | b'\r');
    // they end the text
    if s.trim_end_matches([' ', '\t', '\n', '\r'])
        .as_bytes()
        .last()
        != Some(&b'}')
    {
        return None;
    }
    // A `{` that no whitespace comes before may lie in the value that an
    // earlier one read to the text's end (pfm's bare values hold braces),
    // so each such try is charged what it may read: past the budget,
    // none is tried (`{a=b` again and again was quadratic).
    let mut budget = 8 * b.len() + 4096;
    let mut i = 0;
    while i < b.len() {
        // candidate starts: a run of whitespace, or (without need_space) a `{`
        let ws_start = is_ws(b[i]) && (i == 0 || !is_ws(b[i - 1]));
        // (pfm: attributes that are all the text, as pandoc's markdown)
        let at_start = pfm && i == 0 && b[i] == b'{';
        let mut inner = !need_space && b[i] == b'{' && !ws_start && !at_start;
        if inner {
            let cost = b.len() - i;
            inner = cost <= budget;
            budget = budget.saturating_sub(cost);
        }
        if ws_start || at_start || inner {
            let mut j = i;
            while j < b.len() && is_ws(b[j]) {
                j += 1;
            }
            if let Some((a, end)) = attrs::parse_attributes(s, j, pfm)
                && s[end..].bytes().all(is_ws)
            {
                return Some((&s[..i], a));
            }
        }
        i += 1;
    }
    None
}

/// A pipe table's row as cells (`md`: markdown's reading, pfm), each without
/// the spaces around it; None if it is no row.
///
/// The clean room's site `pipe-tables`: cleanroom/contracts/pipe-tables.md.
pub(crate) fn pipe_cells(s: &str, md: bool) -> Option<Vec<String>> {
    let cells = pipe_cell_spans(s, md)?;
    Some(
        cells
            .into_iter()
            .map(|(a, e)| {
                let cell = s[a..e].trim_matches([' ', '\t']);
                // CommonMark's tables take the backslash of `\|` away (in a code
                // span too); markdown leaves the escape to the inline parser
                if md || !cell.contains("\\|") {
                    cell.to_owned()
                } else {
                    cell.replace("\\|", "|")
                }
            })
            .collect(),
    )
}

/// The cells of a row, as byte ranges of `s` with the spaces around them:
/// between the `|` that separate them, a `|` at the line's start bounding
/// the first, and the text after the last `|` a cell if it is not blank.
/// None if no `|` separates or bounds anything (or, in CommonMark's
/// reading, `md` false, if that leaves no cell).
#[inline]
pub(crate) fn pipe_cell_spans(s: &str, md: bool) -> Option<Vec<(usize, usize)>> {
    let seps = pipe_separators(s, md);
    let first = *seps.first()?;
    let blank = |t: &str| t.bytes().all(|c| c == b' ' || c == b'\t');
    let mut cells = Vec::with_capacity(seps.len());
    // (a `|` that begins the line only bounds the first cell)
    let mut start = if blank(&s[..first]) { first + 1 } else { 0 };
    for &p in &seps {
        if p >= start {
            cells.push((start, p));
            start = p + 1;
        }
    }
    if !blank(&s[start..]) {
        cells.push((start, s.len()));
    }
    // a line of one `|` (and spaces): markdown's row of one empty cell;
    // CommonMark's tables want a cell
    if cells.is_empty() {
        if !md {
            return None;
        }
        cells.push((s.len(), s.len()));
    }
    Some(cells)
}

/// Where the `|` that separate a row's cells are. CommonMark's reading: any
/// `|` but right after a backslash. Markdown's (`md`): a backslash takes
/// the ASCII punctuation after it, and a code span, `$` math and an HTML
/// tag, comment or processing instruction are read whole, so that a `|`
/// in them separates nothing. Linear: what a span's end is is found
/// once for the whole line (backtick runs by length, the next unescaped
/// `$` and `$$`), or remembered when a search fails (HTML comments).
#[inline]
pub(crate) fn pipe_separators(s: &str, md: bool) -> Vec<usize> {
    let b = s.as_bytes();
    if !md {
        return (0..b.len())
            .filter(|&i| b[i] == b'|' && (i == 0 || b[i - 1] != b'\\'))
            .collect();
    }
    let spans = MdSpans::new(b);
    let mut seps = Vec::new();
    let mut comment_none_after = usize::MAX;
    let mut pi_none_after = usize::MAX;
    let mut i = 0;
    while i < b.len() {
        i = match b[i] {
            b'|' => {
                seps.push(i);
                i + 1
            }
            b'\\' if b.get(i + 1).is_some_and(|c| c.is_ascii_punctuation()) => i + 2,
            b'`' => {
                let len = b[i..].iter().take_while(|&&c| c == b'`').count();
                spans.code_end(i, len).unwrap_or(i + len)
            }
            b'$' => spans.math_end(b, i).unwrap_or(i + 1),
            b'<' => {
                let end = if b[i..].starts_with(b"<!--") {
                    find_from(b, i + 4, b"-->", &mut comment_none_after).map(|p| p + 3)
                } else if b[i..].starts_with(b"<?") {
                    find_from(b, i + 2, b"?>", &mut pi_none_after).map(|p| p + 2)
                } else if b.get(i + 1) == Some(&b'/') {
                    scan::scan_closing_tag(b, i)
                } else {
                    scan::scan_open_tag(b, i)
                };
                end.unwrap_or(i + 1)
            }
            _ => i + 1,
        };
    }
    seps
}

/// `pat` in `b` from `from` on; a search that failed is remembered (`none`:
/// none from there on), so that later ones from further on fail at once.
fn find_from(b: &[u8], from: usize, pat: &[u8], none: &mut usize) -> Option<usize> {
    if from >= *none {
        return None;
    }
    let r = b
        .get(from..)
        .and_then(|t| t.windows(pat.len()).position(|w| w == pat))
        .map(|k| from + k);
    if r.is_none() {
        *none = from;
    }
    r
}

/// What a row's code spans and `$` math need, found in one pass each.
struct MdSpans {
    /// the start of each maximal run of backticks, by the run's length
    runs: HashMap<usize, Vec<usize>>,
    /// for each position, the next `$` at or after it that no backslash
    /// escapes (`usize::MAX`: none), and the next such `$$`
    dollar: Vec<usize>,
    double: Vec<usize>,
    /// whether a `$` may close inline math: no space before it, no digit
    /// after it
    closes: Vec<bool>,
}

impl MdSpans {
    fn new(b: &[u8]) -> MdSpans {
        let mut runs: HashMap<usize, Vec<usize>> = HashMap::new();
        let mut i = 0;
        while i < b.len() {
            if b[i] == b'`' {
                let len = b[i..].iter().take_while(|&&c| c == b'`').count();
                runs.entry(len).or_default().push(i);
                i += len;
            } else {
                i += 1;
            }
        }
        // a `$` is escaped by an odd run of backslashes right before it
        let mut escaped = vec![false; b.len()];
        let mut backslashes = 0;
        for (k, &c) in b.iter().enumerate() {
            escaped[k] = backslashes % 2 == 1;
            backslashes = if c == b'\\' { backslashes + 1 } else { 0 };
        }
        let mut dollar = vec![usize::MAX; b.len() + 1];
        let mut double = vec![usize::MAX; b.len() + 1];
        let mut closes = vec![false; b.len()];
        for k in (0..b.len()).rev() {
            let open = b[k] == b'$' && !escaped[k];
            dollar[k] = if open { k } else { dollar[k + 1] };
            double[k] = if open && b.get(k + 1) == Some(&b'$') {
                k
            } else {
                double[k + 1]
            };
            closes[k] = k > 0
                && !matches!(b[k - 1], b' ' | b'\t')
                && !b.get(k + 1).is_some_and(u8::is_ascii_digit);
        }
        MdSpans {
            runs,
            dollar,
            double,
            closes,
        }
    }

    /// A code span opened by `len` backticks at `i`: its end, after the
    /// first later run of the same length; None if there is none (the run
    /// is then text, whole: pfm's reading, as CommonMark's).
    fn code_end(&self, i: usize, len: usize) -> Option<usize> {
        let starts = self.runs.get(&len)?;
        let k = starts.partition_point(|&p| p < i + len);
        starts.get(k).map(|&p| p + len)
    }

    /// `$` math at `i`: `$$...$$` to the next unescaped `$$`; else `$...$`,
    /// not opened before a space, to the next unescaped `$` if that one may
    /// close; its end. None: the `$` is text.
    fn math_end(&self, b: &[u8], i: usize) -> Option<usize> {
        let next = |v: &[usize], k: usize| Some(v[k.min(b.len())]).filter(|&p| p != usize::MAX);
        if self.double[i] == i {
            // (no closing `$$`: the first `$` is text, the second may open)
            return next(&self.double, i + 2).map(|c| c + 2);
        }
        if matches!(b.get(i + 1), None | Some(b' ' | b'\t')) {
            return None;
        }
        let c = next(&self.dollar, i + 1)?;
        self.closes[c].then_some(c + 1)
    }
}

/// How many columns a row's first `n` cells take in the source (`md`:
/// markdown's reading).
///
/// The clean room's site `pipe-tables`: cleanroom/contracts/pipe-tables.md.
fn row_columns(row: &str, n: usize, md: bool) -> usize {
    let row = row.trim_end_matches('\n');
    pipe_cell_spans(row, md).map_or(0, |cells| {
        cells
            .iter()
            .take(n)
            .map(|&(a, e)| crate::widths::columns(&row[a..e]))
            .sum()
    })
}

/// A divider row: the columns' alignments and the dividers' lengths.
pub(crate) fn pipe_dividers(s: &str) -> Option<(Vec<Align>, Vec<usize>)> {
    let s = s.trim_end_matches([' ', '\t']);
    let b = s.as_bytes();
    let has_pipe = b.first() == Some(&b'|');
    let body = if has_pipe { &s[1..] } else { s };
    let mut parts: Vec<&str> = body.split('|').collect();
    let piped = parts.len() - 1;
    if parts
        .last()
        .is_some_and(|p| p.trim_matches([' ', '\t']).is_empty())
    {
        parts.pop();
    }
    if parts.is_empty() || !(has_pipe || piped > 0) {
        return None;
    }
    parts
        .into_iter()
        .map(|p| {
            let p = p.trim_matches([' ', '\t']);
            let len = p.len();
            let left = p.starts_with(':');
            let right = p.ends_with(':') && p.len() > 1;
            let dashes = p.trim_start_matches(':').trim_end_matches(':');
            if dashes.is_empty() || !dashes.bytes().all(|c| c == b'-') {
                return None;
            }
            let a = match (left, right) {
                (true, true) => Align::Center,
                (true, false) => Align::Left,
                (false, true) => Align::Right,
                (false, false) => Align::Default,
            };
            Some((a, len))
        })
        .collect::<Option<Vec<_>>>()
        .map(|v| v.into_iter().unzip())
}

/// An abbreviation's definition (PHP Markdown Extra's, which pandoc reads
/// and drops): `*[label]: text`.
fn abbreviation(s: &str) -> bool {
    s.strip_prefix('*').is_some_and(|r| {
        scan::scan_link_label(r.as_bytes(), 0)
            .is_some_and(|(_, _, e)| r.as_bytes().get(e) == Some(&b':'))
    })
}

/// A `key=value` pair after spaces at `i` (MultiMarkdown's link
/// attributes): the pair and where it ends.
fn key_value(s: &str, mut i: usize) -> Option<((String, String), usize)> {
    let b = s.as_bytes();
    let s0 = i;
    while i < b.len() && is_space_or_tab(b[i]) {
        i += 1;
    }
    if i == s0 {
        return None;
    }
    let ks = i;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'-' | b'_' | b':' | b'.'))
    {
        i += 1;
    }
    if i == ks || b.get(i) != Some(&b'=') {
        return None;
    }
    let key = s[ks..i].to_owned();
    i += 1;
    let (vs, ve, end) = match b.get(i) {
        Some(&q @ (b'"' | b'\'')) => {
            let e = i + 1 + s[i + 1..].find(q as char)?;
            (i + 1, e, e + 1)
        }
        _ => {
            let mut e = i;
            while e < b.len() && !b[e].is_ascii_whitespace() {
                e += 1;
            }
            (i, e, e)
        }
    };
    Some(((key, s[vs..ve].to_owned()), end))
}

/// A link reference definition at the start of `s`: (normalized label,
/// definition, length consumed including the line ending, where its parts
/// are for the source spans).
fn parse_reference(s: &str, ext: Extensions) -> Option<(String, LinkDef, usize, DefParts)> {
    let b = s.as_bytes();
    let (ls, le, mut i) = scan::scan_link_label(b, 0)?;
    if b.get(i) != Some(&b':') {
        return None;
    }
    i += 1;
    i = scan::skip_spaces_one_newline(b, i);
    let (ds, de, dend) = scan::scan_link_destination(b, i)?;
    if dend == i && b.get(i) != Some(&b'<') {
        return None;
    }
    let dest_start = i;
    let dest_end = dend;
    let at_line_end = |mut k: usize| {
        while k < b.len() && is_space_or_tab(b[k]) {
            k += 1;
        }
        (k >= b.len() || b[k] == b'\n' || b[k] == b'\r').then_some(k)
    };
    // optional attributes, then the end of the line
    let with_attrs = |k: usize| -> Option<(usize, Attributes)> {
        if let Some(e) = at_line_end(k) {
            return Some((e, Vec::new()));
        }
        let mut j = k;
        let mut a = Vec::new();
        if ext.has(Extension::Attributes) || ext.has(Extension::LinkAttributes) {
            let mut i = j;
            while i < b.len() && is_space_or_tab(b[i]) {
                i += 1;
            }
            if let Some((found, end)) = attrs::parse_attributes(s, i, ext.is_pfm()) {
                a = found;
                j = end;
            }
        }
        // mmd_link_attributes: `key=value` pairs
        if ext.has(Extension::MmdLinkAttributes) {
            while let Some((kv, end)) = key_value(s, j) {
                a.push(kv);
                j = end;
            }
        }
        at_line_end(j).map(|e| (e, a))
    };
    i = scan::skip_spaces_one_newline(b, dest_end);
    let mut title = None;
    let mut title_raw = None;
    let mut found = None;
    if i != dest_end
        && let Some((ts, te, tend)) = scan::scan_link_title(b, i)
        && let Some(r) = with_attrs(tend)
    {
        title = Some((ts, te));
        title_raw = Some((i, tend));
        found = Some(r);
    }
    let (end, a) = match found {
        Some(r) => r,
        None => with_attrs(dest_end)?,
    };
    let mut end = end;
    if end < b.len() {
        if b[end] == b'\r' && b.get(end + 1) == Some(&b'\n') {
            end += 1;
        }
        end += 1;
    }
    let label = scan::normalize_label(&s[ls..le]);
    if label.is_empty() {
        return None;
    }
    let parts = DefParts {
        label: (ls, le),
        colon: le + 1,
        dest: (dest_start, dest_end),
        title: title_raw,
        end: s[..end].trim_end_matches([' ', '\t', '\n', '\r']).len(),
    };
    let url = scan::unescape(&s[ds..de]);
    let title = title
        .map(|(a, b)| scan::title_text(&s[a..b], ext.is_pfm()))
        .unwrap_or_default();
    Some((
        label,
        LinkDef {
            url,
            title,
            attrs: a,
            line: 0,
        },
        end,
        parts,
    ))
}

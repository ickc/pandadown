//! Inlines: the second phase. A paragraph's (or heading's) text becomes
//! pandoc inlines.
//!
//! One pass left to right turns the text into a flat list of tokens, with a
//! stack of emphasis delimiters and one of brackets, as the CommonMark
//! spec's appendix describes. Instead of splicing nodes when emphasis
//! matches, a match is recorded on its two delimiter tokens; a second pass
//! builds the tree from the flat list with a stack. Both passes are linear.
//!
//! Emphasis is generalized as commonmark-hs generalizes it: each delimiter
//! character has a spec (`*`, `_`; `~` for strikeout and subscript, `^`
//! for superscript, `'` and `"` for smart quotes).

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;

use panir::{
    Attr, Block, Code, Image, Inline, Link, Math, MathType, QuoteType, Quoted, RawInline, Span,
    Target,
};

use crate::attrs::{self, Attributes};
use crate::block::LinkDef;
use crate::builder::Inlines;
use crate::ext::{Extension, Extensions};
use crate::scan::{self, CharClass, HtmlScanCache, char_class};
use crate::spans::{Raw, SpanKind};
use crate::tex_math::BackslashMath;

/// A link destination rebased, given the line it is on.
pub(crate) type Rebase<'a> = &'a dyn Fn(&str, usize) -> String;

/// What the inline parser needs from the document.
pub(crate) struct Ctx<'a> {
    pub ext: Extensions,
    pub refmap: &'a HashMap<String, LinkDef>,
    /// A footnote's contents by label, if there is such a note.
    pub footnote: &'a dyn Fn(&str) -> Option<Vec<Block>>,
    /// rebase_relative_paths: a link's destination, given the line it is
    /// on; and the line of the block being parsed
    pub rebase: Option<Rebase<'a>>,
    pub line: usize,
    /// example_lists: each label's number, and its line
    pub examples: &'a HashMap<String, (u64, usize)>,
    /// what references may still add to the document (see `Expansion`)
    pub expansion: &'a Expansion,
}

/// The bytes that references may still copy into the document. pandoc's
/// AST has no reference: a link reference's destination and title, and a
/// footnote's blocks, are copied to each place that refers to them. What
/// references add is bounded by the document's size (`EXPANSION_FACTOR`
/// times it, and `EXPANSION_FLOOR` always): past that, a reference is not
/// one, and is text, as in cmark (whose bound is the document's size, or
/// 100 KB). A deliberate deviation (DESIGN.md, 16).
pub(crate) struct Expansion {
    left: std::cell::Cell<usize>,
}

/// How many times the document's size references may add to it.
pub(crate) const EXPANSION_FACTOR: usize = 16;
/// What references may add to any document, however small.
pub(crate) const EXPANSION_FLOOR: usize = 100_000;

impl Expansion {
    /// For a document of `text_len` bytes.
    pub(crate) fn new(text_len: usize) -> Self {
        Expansion {
            left: std::cell::Cell::new(
                text_len
                    .saturating_mul(EXPANSION_FACTOR)
                    .saturating_add(EXPANSION_FLOOR),
            ),
        }
    }

    /// May a reference add `bytes`? If so, they are taken.
    pub(crate) fn take(&self, bytes: usize) -> bool {
        let left = self.left.get();
        if bytes > left {
            return false;
        }
        self.left.set(left - bytes);
        true
    }
}

enum Tok {
    /// text as `Builder.text` (spaces become `Space`)
    Text(String),
    /// text as `Builder.str` (one `Str`)
    Str(String),
    /// a decoded entity, as `Builder.text`, kept apart from the text around
    Entity(String),
    SoftBreak,
    LineBreak,
    Inline(Inline),
    Delim(usize),
    /// an opening bracket: `brackets[i]`
    Open(usize),
    /// the closing bracket of a link, image or span: `brackets[i]`
    Close(usize),
    /// attributes for what comes just before
    Attrs(Attributes),
    /// nothing (a token taken back, as an inline note's opening may be)
    Skip,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum MatchKind {
    Emph,
    Strong,
    Strikeout,
    Subscript,
    Superscript,
    SingleQuoted,
    DoubleQuoted,
    /// `==text==` (mark): a span of class `mark`
    Mark,
    /// no constructor: the delimiters stay, as text, around the contents
    Literal(u8),
}

#[derive(Clone, Copy)]
struct FmtSpec {
    intraword: bool,
    ignore_punct: bool,
    single: Option<MatchKind>,
    double: Option<MatchKind>,
    unmatched: char,
}

fn fmt_spec(c: u8, ext: Extensions) -> Option<FmtSpec> {
    use MatchKind::*;
    let spec = |intraword, ignore_punct, single, double, unmatched| {
        Some(FmtSpec {
            intraword,
            ignore_punct,
            single,
            double,
            unmatched,
        })
    };
    match c {
        b'*' => spec(true, false, Some(Emph), Some(Strong), '*'),
        b'_' => spec(false, false, Some(Emph), Some(Strong), '_'),
        b'\'' if ext.has(Extension::Smart) => spec(false, false, Some(SingleQuoted), None, '’'),
        b'"' if ext.has(Extension::Smart) => spec(false, false, Some(DoubleQuoted), None, '“'),
        b'~' if ext.has(Extension::Strikeout) || ext.has(Extension::Subscript) => spec(
            true,
            true,
            ext.has(Extension::Subscript).then_some(Subscript),
            ext.has(Extension::Strikeout).then_some(Strikeout),
            '~',
        ),
        b'^' if ext.has(Extension::Superscript) => spec(true, true, Some(Superscript), None, '^'),
        b'=' if ext.has(Extension::Mark) => spec(true, true, None, Some(Mark), '='),
        _ => None,
    }
}

fn delim_index(c: u8) -> usize {
    match c {
        b'*' => 0,
        b'_' => 1,
        b'\'' => 2,
        b'"' => 3,
        b'~' => 4,
        b'=' => 6,
        _ => 5,
    }
}

struct Delim {
    ch: u8,
    /// where the run begins
    start: usize,
    spec: FmtSpec,
    orig: usize,
    count: usize,
    can_open: bool,
    can_close: bool,
    prev: Option<usize>,
    next: Option<usize>,
    /// matches where this is the closer, innermost first
    closes: Vec<MatchKind>,
    /// matches where this is the opener, innermost first
    opens: Vec<MatchKind>,
}

enum BracketResult {
    Link(Target, Attributes),
    Image(Target, Attributes),
    Span(Attributes),
    Note,
    /// `<span ...>` to `</span>` (native_spans)
    HtmlSpan(Attr),
}

struct Bracket {
    image: bool,
    /// the delimiter on top of the stack when this bracket was pushed
    prev_delim: Option<usize>,
    /// position in the text just after the `[`
    text_start: usize,
    /// a later bracket was pushed while this was on the stack
    bracket_after: bool,
    /// `<span ...>` (native_spans): its attributes and its text, raw HTML
    /// if it does not close
    tag: Option<(Attr, String)>,
    /// inline_notes: a `^[` that may be a note: its `^`'s token, and its
    /// delimiter (with superscript), to take back if it is one
    note: Option<(usize, Option<usize>)>,
    /// `emph_openers` when it opened, for when it closes: a run in its text
    /// closes none of the runs before it then (#113)
    openers: [usize; 2],
    result: Option<BracketResult>,
    /// for the source spans: where it opens (its `[`, `![` or `<span>`),
    /// where it closes (its `]` or `</span>`), where what follows it ends,
    /// and a link's parts
    open: usize,
    close: usize,
    end: usize,
    parts: LinkParts,
}

/// Where a link's parts are, for the source spans: an inline link's
/// destination and title (as written), or a reference's label's brackets.
#[derive(Clone, Copy, Default)]
struct LinkParts {
    /// `(...)` follows the `]`
    paren: bool,
    dest: Option<(usize, usize)>,
    title: Option<(usize, usize)>,
    /// the `[` and `]` of `[label]` or `[]`
    label: Option<(usize, usize)>,
}

/// An open `[`, `![` or `^[` on the bracket stack.
struct OpenBracket {
    /// its `brackets` index
    id: usize,
    /// native_spans: the furthest matching `]` (by `cite_bracket_close`) of
    /// this bracket and of the open brackets below it, down to the
    /// innermost `<span>` open when it was pushed (0: none). A `</span>`
    /// before that `]` is raw HTML (see `html_span`); with this, the check
    /// takes constant time.
    reach: usize,
}

struct Parser<'a, 'c> {
    s: &'a str,
    b: &'a [u8],
    pos: usize,
    ext: Extensions,
    ctx: &'c Ctx<'c>,
    toks: Vec<Tok>,
    delims: Vec<Delim>,
    /// runs of `*` and of `_` so far that may open emphasis and that no
    /// later run may close yet, and the last run that may close one (pfm:
    /// a citation right after it is refused, as after a word)
    emph_openers: [usize; 2],
    emph_closer: Option<usize>,
    delim_top: Option<usize>,
    brackets: Vec<Bracket>,
    /// The bracket stack, as two stacks: the open brackets (`[`, `![`,
    /// `^[`) and the open `<span>` tags (native_spans), innermost last.
    /// Brackets are numbered in the order they open, so the two interleave
    /// by number. Kept apart, the innermost `[` is found, and taken off,
    /// in constant time however many `<span>`s are open above it.
    open_brackets: Vec<OpenBracket>,
    open_spans: Vec<usize>,
    /// brackets numbered below this cannot open links (they were open when
    /// a link formed: no links in links)
    links_barrier: usize,
    html_cache: HtmlScanCache,
    backtick_runs: Option<HashMap<usize, Vec<usize>>>,
    /// a single quote here cannot open (it follows a closed bracket)
    quote_cannot_open_at: usize,
    /// no email autolink starts before this position
    no_email_before: usize,
    /// the bytes that may start something (see `special`)
    specials: [bool; 256],
    /// citations: a bracket's contents being read for its citations, where
    /// a key is a bare citation (no brackets after it, none in brackets)
    cite_keys_only: bool,
    /// with `cite_keys_only`: just after the `]` of the inline notes opened
    /// so far (the furthest), in whose text citations are read as anywhere
    /// (#114)
    note_text_end: usize,
    /// citations: each `[`'s matching `]`, found once
    cite_close: Option<HashMap<usize, usize>>,
    /// citations: each `{`'s closing `}` for a braced key, found once
    brace_ends: Option<HashMap<usize, usize>>,
    /// citations: bytes left to read again as brackets' contents (bounds
    /// the work to linear), shared with the parsers of those contents (an
    /// inline note in them reads brackets' contents again: #114)
    cite_budget: Rc<Cell<usize>>,
    /// raw_tex: bytes left to scan for groups and environments
    tex_budget: usize,
    /// wikilinks: the last search for a `]`, from where and where it was
    /// found (none: from there on there is no `]`); later searches from
    /// inside that stretch find the same, so each byte is searched once
    next_close: Option<(usize, Option<usize>)>,
    /// autolink_bare_uris: starts from which no domain can be read (a
    /// failed domain's first part: every start in it fails the same way)
    no_domain: std::ops::Range<usize>,
    /// autolink_bare_uris: the text's last `@` (no email starts after it)
    last_at: Option<usize>,
    /// short_subsuperscripts: for each position, where the next space, tab
    /// or line ending is (made when first needed)
    next_space: Option<Vec<usize>>,
    /// backslash math (tex_math_single_backslash, tex_math_double_backslash)
    tex_math: BackslashMath,
    /// no line ending from here on (a `%` comment in `$` math looked for
    /// one and found none: a later one finds none either)
    no_line_end_from: usize,
    /// `$` math: bytes left to scan for closers that are not found (a
    /// `$$` whose every later `$$` is in a `%` comment reads to the end:
    /// spent, a `$` is text). Text as people write it spends none to
    /// speak of: a `$` with no closer reads to the next `$`.
    dollar_budget: usize,
    /// the source spans, if asked: the spans of finished tokens (code,
    /// math, autolinks...), each with its token's index, recorded where
    /// the token is made (`atom`)
    rec: Option<Vec<(usize, Raw)>>,
}

/// Parse the inline content of a block.
pub(crate) fn parse_inlines(s: &str, ctx: &Ctx) -> Vec<Inline> {
    parse_inlines_with(s, ctx, false)
}

fn parse_inlines_with(s: &str, ctx: &Ctx, cite_keys_only: bool) -> Vec<Inline> {
    let mut p = Parser::new(s, ctx, cite_keys_only);
    p.run();
    p.process_emphasis(None);
    p.build()
}

/// A bracket's contents read for its citations (`cite_keys_only`), with
/// what is left of the budget of the parser it is in.
fn parse_cite_contents(s: &str, ctx: &Ctx, budget: &Rc<Cell<usize>>) -> Vec<Inline> {
    let mut p = Parser::new(s, ctx, true);
    p.cite_budget = Rc::clone(budget);
    p.run();
    p.process_emphasis(None);
    p.build()
}

/// The source spans of a block's inline text, in its offsets: the parse
/// as `parse_inlines` makes it, read for where each construct is instead
/// of built into inlines.
pub(crate) fn inline_spans(s: &str, ctx: &Ctx) -> Vec<Raw> {
    let mut p = Parser::new(s, ctx, false);
    p.rec = Some(Vec::new());
    p.run();
    p.process_emphasis(None);
    let mut out = Vec::new();
    p.record(&mut out);
    out
}

impl<'a, 'c> Parser<'a, 'c> {
    fn new(s: &'a str, ctx: &'c Ctx<'c>, cite_keys_only: bool) -> Self {
        Parser {
            s,
            b: s.as_bytes(),
            pos: 0,
            ext: ctx.ext,
            ctx,
            toks: Vec::new(),
            delims: Vec::new(),
            emph_openers: [0; 2],
            emph_closer: None,
            delim_top: None,
            brackets: Vec::new(),
            open_brackets: Vec::new(),
            open_spans: Vec::new(),
            links_barrier: 0,
            html_cache: HtmlScanCache::default(),
            backtick_runs: None,
            quote_cannot_open_at: usize::MAX,
            no_email_before: 0,
            specials: specials(ctx.ext),
            cite_keys_only,
            note_text_end: 0,
            cite_close: None,
            brace_ends: None,
            cite_budget: Rc::new(Cell::new(4 * s.len() + 1024)),
            tex_budget: 4 * s.len() + 1024,
            next_close: None,
            no_domain: 0..0,
            last_at: if ctx.ext.has(Extension::AutolinkBareUris) {
                s.bytes().rposition(|c| c == b'@')
            } else {
                None
            },
            next_space: None,
            tex_math: BackslashMath::new(s.len()),
            no_line_end_from: usize::MAX,
            dollar_budget: 8 * s.len() + 4096,
            rec: None,
        }
    }
}

const TRAILING_PUNCT: &[u8] = b"!\"')*,.:;?_~<";

impl<'a, 'c> Parser<'a, 'c> {
    #[inline]
    fn special(&self, b: u8) -> bool {
        self.specials[b as usize]
    }
}

/// The bytes the inline parser stops at, with these extensions. (Made for
/// every paragraph: a few groups set, not 256 bytes asked about.)
fn specials(ext: Extensions) -> [bool; 256] {
    use Extension::*;
    let any = |es: &[Extension]| es.iter().any(|&e| ext.has(e));
    let groups: [(&[u8], bool); 10] = [
        (b"\n\\`*_[]!<&", true),
        (b"'\".", ext.has(Smart)),
        (b"-", any(&[Smart, Citations])),
        (b"~", any(&[Strikeout, Subscript])),
        (b"^", any(&[Superscript, InlineNotes])),
        (b"$", ext.has(TexMathDollars)),
        (b"=", ext.has(Mark)),
        (b":", ext.has(Emoji)),
        (b"@", any(&[Citations, ExampleLists])),
        (
            b"{",
            any(&[Attributes, InlineCodeAttributes, LinkAttributes]),
        ),
    ];
    let mut t = [false; 256];
    for (bytes, on) in groups {
        if on {
            for &b in bytes {
                t[b as usize] = true;
            }
        }
    }
    t
}

impl<'a, 'c> Parser<'a, 'c> {
    fn run(&mut self) {
        while self.pos < self.b.len() {
            let c = self.b[self.pos];
            match c {
                b'\n' => self.newline(),
                b'\\' => self.backslash(),
                b'`' => self.backticks(),
                b'^' if self.ext.has(Extension::InlineNotes) && self.inline_note_open() => {}
                b'*' | b'_' | b'~' | b'^' | b'\'' | b'"' | b'='
                    if fmt_spec(c, self.ext).is_some() =>
                {
                    if c == b'_' && self.ext.has(Extension::AutolinkBareUris) && self.try_autolink()
                    {
                        continue;
                    }
                    self.delim(c)
                }
                b'[' => self.open_bracket(),
                b'!' if self.b.get(self.pos + 1) == Some(&b'[') => {
                    // a footnote or wikilink right after `!` is not an image
                    self.pos += 1;
                    let save = self.toks.len();
                    self.toks.push(Tok::Str("!".into()));
                    if (self.ext.has(Extension::Footnotes) && self.footnote_ref())
                        || ((self.ext.has(Extension::WikilinksTitleAfterPipe)
                            || self.ext.has(Extension::WikilinksTitleBeforePipe))
                            && self.wikilink())
                    {
                        continue;
                    }
                    self.toks.truncate(save);
                    self.push_bracket(true, self.pos + 1);
                    self.pos += 1;
                }
                b']' => self.close_bracket(),
                b'<' => self.angle(),
                b'&' => self.entity(),
                b'.' if self.ext.has(Extension::Smart)
                    && self.b[self.pos..].starts_with(b"...") =>
                {
                    self.pos += 3;
                    self.toks.push(Tok::Str("…".into()));
                }
                // old_dashes: `--` an em dash, `-` before a digit an en dash
                b'-' if self.ext.has(Extension::Smart)
                    && self.ext.has(Extension::OldDashes)
                    && (self.b.get(self.pos + 1) == Some(&b'-')
                        || self.b.get(self.pos + 1).is_some_and(u8::is_ascii_digit)) =>
                {
                    let em = self.b.get(self.pos + 1) == Some(&b'-');
                    self.pos += 1 + em as usize;
                    self.toks.push(Tok::Str(if em { "—" } else { "–" }.into()));
                }
                b'-' if self.ext.has(Extension::Smart)
                    && self.b.get(self.pos + 1) == Some(&b'-') =>
                {
                    self.dashes()
                }
                b'$' if self.ext.has(Extension::TexMathDollars) && self.math() => {}
                b':' if self.ext.has(Extension::Emoji) && self.emoji() => {}
                b'{' if self.attributes_here() && self.attributes() => {}
                b'@' if self.ext.has(Extension::ExampleLists) && self.example_ref() => {}
                b'-' if self.ext.has(Extension::ExampleLists) && self.example_dash_ref() => {}
                b'@' | b'-' if self.ext.has(Extension::Citations) && self.textual_cite() => {}
                _ => self.text(),
            }
        }
    }

    fn text(&mut self) {
        if self.ext.has(Extension::AutolinkBareUris) {
            return self.text_with_autolinks();
        }
        let start = self.pos;
        let mut i = self.pos + 1;
        while i < self.b.len() && !self.special(self.b[i]) {
            i += 1;
        }
        self.pos = i;
        self.push_text(&self.s[start..i]);
    }

    fn push_text(&mut self, t: &str) {
        if let Some(Tok::Text(last)) = self.toks.last_mut() {
            last.push_str(t);
        } else {
            self.toks.push(Tok::Text(t.to_owned()));
        }
    }

    fn skip_line_start_spaces(&mut self) {
        while self.pos < self.b.len() && self.b[self.pos] == b' ' {
            self.pos += 1;
        }
    }

    fn newline(&mut self) {
        self.pos += 1;
        let mut hard = false;
        let mut spaced = false;
        if let Some(Tok::Text(t)) = self.toks.last_mut() {
            let trimmed = t.trim_end_matches(' ').len();
            hard = t.len() - trimmed >= 2;
            spaced = t.len() > trimmed;
            t.truncate(trimmed);
            if t.is_empty() {
                self.toks.pop();
            }
        }
        if hard || self.ext.has(Extension::HardLineBreaks) {
            self.toks.push(Tok::LineBreak);
            if hard {
                let nl = self.pos - 1;
                let spaces = self.b[..nl]
                    .iter()
                    .rev()
                    .take_while(|&&c| c == b' ')
                    .count();
                self.atom(nl - spaces, nl, SpanKind::HardBreak);
            }
        } else if !self.ext.has(Extension::IgnoreLineBreaks) {
            self.toks.push(Tok::SoftBreak);
        } else if spaced || matches!(self.b.get(self.pos), Some(b' ' | b'\t')) {
            // the line ending is nothing, but a space around it stays
            self.push_text(" ");
            while matches!(self.b.get(self.pos), Some(b' ' | b'\t')) {
                self.pos += 1;
            }
        }
        self.skip_line_start_spaces();
    }

    fn backslash(&mut self) {
        let at = self.pos;
        if (self.ext.has(Extension::TexMathSingleBackslash)
            || self.ext.has(Extension::TexMathDoubleBackslash))
            && self.backslash_math()
        {
            return;
        }
        if self.ext.has(Extension::RawTex)
            && self.char_at(self.pos + 1).is_some_and(char::is_alphabetic)
            && let Some((_, end)) = crate::tex::command(self.s, self.pos, &mut self.tex_budget)
        {
            self.toks
                .push(Tok::Inline(Inline::RawInline(Box::new(RawInline {
                    format: "tex".into(),
                    text: self.s[self.pos..end].into(),
                }))));
            self.atom(at, end, SpanKind::RawTex);
            self.pos = end;
            return;
        }
        match self.b.get(self.pos + 1) {
            Some(b'\n') => {
                self.pos += 2;
                self.toks.push(Tok::LineBreak);
                self.atom(at, at + 1, SpanKind::HardBreak);
                self.skip_line_start_spaces();
            }
            Some(&c) if scan::is_ascii_punct(c) => {
                self.pos += 2;
                // (in citations' brackets, a `;` that separates nothing)
                let t = match c {
                    b';' if self.keys_only() => crate::cite::TEXT_SEMICOLON.to_string(),
                    _ => (c as char).to_string(),
                };
                self.toks.push(Tok::Str(t));
                self.atom(at, at + 1, SpanKind::Escape);
            }
            // escaped_spaces (pfm), as pandoc's markdown and djot: `\ ` is
            // a no-break space
            Some(b' ') if self.ext.escapes_space() => {
                self.pos += 2;
                self.toks.push(Tok::Str("\u{a0}".into()));
                self.atom(at, at + 1, SpanKind::Escape);
            }
            // markdown's all_symbols_escapable: any symbol, and `\ ` is a
            // non-breaking space
            Some(_)
                if self.ext.has(Extension::AllSymbolsEscapable)
                    && self.char_at(self.pos + 1).is_some_and(|c| {
                        !c.is_alphanumeric() && !matches!(c, '\r' | '\n' | '\t')
                    }) =>
            {
                let c = self.char_at(self.pos + 1).expect("checked");
                self.pos += 1 + c.len_utf8();
                let t = if c == ' ' { '\u{a0}' } else { c };
                self.toks.push(Tok::Str(t.to_string()));
                self.atom(at, at + 1, SpanKind::Escape);
            }
            _ => {
                self.pos += 1;
                self.toks.push(Tok::Str("\\".into()));
            }
        }
    }

    /// Backslash math here (tex_math_single_backslash,
    /// tex_math_double_backslash): `crate::tex_math::BackslashMath`.
    fn backslash_math(&mut self) -> bool {
        let single = self.ext.has(Extension::TexMathSingleBackslash);
        let double = self.ext.has(Extension::TexMathDoubleBackslash);
        let Some((math_type, text, end)) = self.tex_math.at(self.s, self.pos, single, double)
        else {
            return false;
        };
        let kind = match math_type {
            MathType::DisplayMath => SpanKind::DisplayMath,
            MathType::InlineMath => SpanKind::InlineMath,
        };
        self.toks.push(Tok::Inline(Inline::Math(Box::new(Math {
            math_type,
            text: text.into(),
        }))));
        // (`\(` or `\\(`, and the closer as long)
        let at = self.pos;
        let k = if self.b[at..].starts_with(b"\\\\") {
            3
        } else {
            2
        };
        self.atom(at, end, kind);
        self.atom(at, at + k, SpanKind::MathMarker);
        self.atom(end - k, end, SpanKind::MathMarker);
        self.pos = end;
        true
    }

    fn find_backtick_closer(&mut self, from: usize, len: usize) -> Option<usize> {
        let b = self.b;
        let runs = self.backtick_runs.get_or_insert_with(|| {
            let mut m: HashMap<usize, Vec<usize>> = HashMap::new();
            let mut i = 0;
            while i < b.len() {
                if b[i] == b'`' {
                    let st = i;
                    while i < b.len() && b[i] == b'`' {
                        i += 1;
                    }
                    m.entry(i - st).or_default().push(st);
                } else {
                    i += 1;
                }
            }
            m
        });
        // a search, not a cursor: citations' bracket scan asks ahead
        let starts = runs.get(&len)?;
        starts.get(starts.partition_point(|&s| s < from)).copied()
    }

    fn backticks(&mut self) {
        let start = self.pos;
        let mut i = start;
        while i < self.b.len() && self.b[i] == b'`' {
            i += 1;
        }
        let n = i - start;
        match self.find_backtick_closer(i, n) {
            Some(close) => {
                let raw = &self.s[i..close];
                self.pos = close + n;
                if self.ext.has(Extension::RawAttribute)
                    && let Some((fmt, end)) = attrs::parse_raw_attribute(self.s, self.pos)
                {
                    let text = raw.to_owned();
                    let after = self.pos;
                    self.pos = end;
                    self.toks
                        .push(Tok::Inline(Inline::RawInline(Box::new(RawInline {
                            format: fmt.into(),
                            text: text.into(),
                        }))));
                    self.atom(start, end, SpanKind::RawInline);
                    self.atom(start, i, SpanKind::CodeMarker);
                    self.atom(close, after, SpanKind::CodeMarker);
                    self.atom(after, end, SpanKind::Attributes);
                    return;
                }
                let mut code: String = raw.replace('\n', " ");
                if code.len() >= 2
                    && code.starts_with(' ')
                    && code.ends_with(' ')
                    && code.bytes().any(|c| c != b' ')
                {
                    code = code[1..code.len() - 1].to_owned();
                }
                self.toks.push(Tok::Inline(Inline::Code(Box::new(Code {
                    attr: Attr::default(),
                    text: code.into(),
                }))));
                self.atom(start, close + n, SpanKind::Code);
                self.atom(start, i, SpanKind::CodeMarker);
                self.atom(close, close + n, SpanKind::CodeMarker);
            }
            None => {
                self.pos = i;
                self.toks.push(Tok::Str(self.s[start..i].to_owned()));
            }
        }
    }

    fn char_before(&self, i: usize) -> Option<char> {
        self.s[..i].chars().next_back()
    }

    fn char_at(&self, i: usize) -> Option<char> {
        self.s[i..].chars().next()
    }

    fn delim(&mut self, c: u8) {
        self.delim_upto(c, self.b.len());
    }

    /// A run of delimiters, ending at `end` at the latest.
    fn delim_upto(&mut self, c: u8, end: usize) {
        let spec = fmt_spec(c, self.ext).expect("a delimiter character");
        let start = self.pos;
        let mut i = start;
        while i < end && self.b[i] == c {
            i += 1;
        }
        let n = i - start;
        let before = scan::flank_class(self.char_before(start));
        let after = scan::flank_class(self.char_at(i));
        let pre_ws = before == CharClass::Space;
        let post_ws = after == CharClass::Space;
        let pre_punct = !spec.ignore_punct && before == CharClass::Punct;
        let post_punct = !spec.ignore_punct && after == CharClass::Punct;
        let left = !post_ws && (!post_punct || pre_ws || pre_punct);
        let right = !pre_ws && (!pre_punct || post_ws || post_punct);
        let mut can_open = left && (spec.intraword || !right || pre_punct);
        let can_close = right && (spec.intraword || !left || post_punct);
        if c == b'\'' && start == self.quote_cannot_open_at {
            can_open = false;
        }
        self.pos = i;
        let id = self.delims.len();
        self.delims.push(Delim {
            ch: c,
            start,
            spec,
            orig: n,
            count: n,
            can_open,
            can_close,
            prev: self.delim_top,
            next: None,
            closes: Vec::new(),
            opens: Vec::new(),
        });
        if let Some(t) = self.delim_top {
            self.delims[t].next = Some(id);
        }
        self.delim_top = Some(id);
        self.toks.push(Tok::Delim(id));
        if matches!(c, b'*' | b'_') {
            let k = usize::from(c == b'_');
            if can_close && self.emph_openers[k] > 0 {
                self.emph_openers[k] -= 1;
                self.emph_closer = Some(id);
            } else if can_open {
                self.emph_openers[k] += 1;
            }
        }
    }

    fn remove_delim(&mut self, d: usize) {
        let (prev, next) = (self.delims[d].prev, self.delims[d].next);
        if let Some(p) = prev {
            self.delims[p].next = next;
        }
        match next {
            Some(n) => self.delims[n].prev = prev,
            None => self.delim_top = prev,
        }
    }

    /// Match emphasis delimiters above `bottom` (the spec's "process
    /// emphasis"), then drop them from the stack.
    fn process_emphasis(&mut self, bottom: Option<usize>) {
        // per closer kind: openers below this are not worth trying
        let mut openers_bottom: [Option<usize>; 42] = [None; 42];
        let mut closer = match bottom {
            Some(b) => self.delims[b].next,
            None => {
                let mut c = self.delim_top;
                while let Some(x) = c {
                    match self.delims[x].prev {
                        Some(p) => c = Some(p),
                        None => break,
                    }
                }
                c
            }
        };
        let above = |x: usize, b: Option<usize>| b.is_none_or(|b| x > b);
        while let Some(cl) = closer {
            if !self.delims[cl].can_close {
                closer = self.delims[cl].next;
                continue;
            }
            let cd = &self.delims[cl];
            // (by the run's length, as the spec's algorithm and
            // commonmark.js: what the rule of three asks about.
            // commonmark-hs keys by what is left of the run, so a closer
            // partly used stops at another kind's bottom: a deviation)
            let key = delim_index(cd.ch) * 6 + if cd.can_open { 3 } else { 0 } + cd.orig % 3;
            let mut opener = cd.prev;
            let mut found = None;
            while let Some(op) = opener {
                if !above(op, bottom) {
                    break;
                }
                let od = &self.delims[op];
                let cd = &self.delims[cl];
                let both = (od.can_open && od.can_close) || (cd.can_open && cd.can_close);
                let rule3 =
                    !both || cd.orig.is_multiple_of(3) || !(od.orig + cd.orig).is_multiple_of(3);
                // only lengths the spec has a constructor for match
                // (commonmark-hs's delimsMatch since commonmark 0.3.2,
                // jgm/commonmark-hs#181): strikethrough's and mark's
                // delimiters come in twos only, so a single `~` or `=`
                // matches nothing, and leaves the delimiters between alone
                let pairs = cd.spec.single.is_some()
                    || cd.spec.double.is_some() && od.count >= 2 && cd.count >= 2;
                if od.ch == cd.ch && od.can_open && rule3 && pairs {
                    // with short_subsuperscripts (MultiMarkdown's `x^2`), a
                    // superscript or subscript holds no spaces, as in
                    // pandoc's markdown; else `x^2 y^3` would be one
                    // superscript (asked last, and in constant time: an
                    // opener of another character would rescan the text)
                    let single = od.count < 2 || cd.count < 2 || cd.spec.double.is_none();
                    let (from, to) = (od.start + od.orig, cd.start);
                    let spaced = self.ext.has(Extension::ShortSubsuperscripts)
                        && matches!(cd.ch, b'^' | b'~')
                        && single
                        && next_space(&mut self.next_space, self.b, from) < to;
                    if !spaced {
                        found = Some(op);
                        break;
                    }
                }
                // a previous closer of this kind found no opener at or
                // below its position
                if openers_bottom[key].is_some_and(|ob| op <= ob) {
                    break;
                }
                opener = od.prev;
            }
            match found {
                Some(op) => {
                    let spec = self.delims[cl].spec;
                    let (kind, use_n) = match (spec.single, spec.double) {
                        (_, Some(d)) if self.delims[op].count.min(self.delims[cl].count) >= 2 => {
                            (d, 2)
                        }
                        (Some(s), _) => (s, 1),
                        _ => (MatchKind::Literal(self.delims[cl].ch), 1),
                    };
                    self.delims[op].count -= use_n;
                    self.delims[cl].count -= use_n;
                    self.delims[op].opens.push(kind);
                    self.delims[cl].closes.push(kind);
                    // delimiters between opener and closer are done
                    let mut x = self.delims[cl].prev;
                    while let Some(d) = x {
                        if d == op {
                            break;
                        }
                        x = self.delims[d].prev;
                        self.remove_delim(d);
                    }
                    if self.delims[op].count == 0 {
                        self.remove_delim(op);
                    }
                    if self.delims[cl].count == 0 {
                        let next = self.delims[cl].next;
                        self.remove_delim(cl);
                        closer = next;
                    }
                }
                None => {
                    openers_bottom[key] = Some(cl);
                    closer = self.delims[cl].next;
                }
            }
        }
        // remove everything above bottom
        while let Some(t) = self.delim_top {
            if Some(t) == bottom {
                break;
            }
            self.remove_delim(t);
        }
    }

    fn open_bracket(&mut self) {
        if self.ext.has(Extension::Footnotes) && self.footnote_ref() {
            return;
        }
        if (self.ext.has(Extension::WikilinksTitleAfterPipe)
            || self.ext.has(Extension::WikilinksTitleBeforePipe))
            && self.wikilink()
        {
            return;
        }
        if self.ext.has(Extension::Citations) && !self.keys_only() && self.normal_cite() {
            return;
        }
        self.push_bracket(false, self.pos + 1);
        self.pos += 1;
    }

    /// The `]` matching the `[` at `open`, skipping escapes, code spans
    /// and dollar math (`[see @a, $[0, 1)$]`).
    fn cite_bracket_close(&mut self, open: usize) -> Option<usize> {
        if self.cite_close.is_none() {
            let mut map = HashMap::new();
            let mut stack = Vec::new();
            let b = self.b;
            let mut i = 0;
            // (after math that does not close, `$` is text: each byte is
            // read at most twice)
            let mut math = self.ext.has(Extension::TexMathDollars);
            while i < b.len() {
                match b[i] {
                    b'\\' => i += 2,
                    b'$' if math => match dollar_math_end(b, i) {
                        Some(e) => i = e,
                        None => {
                            // (a `$` before a space opens nothing)
                            math =
                                matches!(b.get(i + 1), None | Some(b' ' | b'\t' | b'\n' | b'\r'));
                            i += 1;
                        }
                    },
                    b'`' => {
                        let start = i;
                        while i < b.len() && b[i] == b'`' {
                            i += 1;
                        }
                        if let Some(close) = self.find_backtick_closer(i, i - start) {
                            i = close + (i - start);
                        }
                    }
                    b'[' => {
                        stack.push(i);
                        i += 1;
                    }
                    b']' => {
                        if let Some(o) = stack.pop() {
                            map.insert(o, i);
                        }
                        i += 1;
                    }
                    _ => i += 1,
                }
            }
            self.cite_close = Some(map);
        }
        self.cite_close.as_ref()?.get(&open).copied()
    }

    /// A bracket's contents read for citations: keys are bare citations.
    /// None if over the budget, or without an `@`.
    fn cite_contents(&mut self, from: usize, to: usize) -> Option<Vec<Inline>> {
        let len = to - from;
        if !self.spend_cite_budget(len) {
            return None;
        }
        let inner = &self.s[from..to];
        inner
            .contains('@')
            .then(|| parse_cite_contents(inner, self.ctx, &self.cite_budget))
    }

    /// `[see @a, p. 3; @b]`: a citation in brackets, unless a link's
    /// destination, a reference or a span's attributes follow.
    fn normal_cite(&mut self) -> bool {
        let open = self.pos;
        let Some(close) = self.cite_bracket_close(open) else {
            return false;
        };
        let after = close + 1;
        let followed = match self.b.get(after) {
            Some(b'(') => self.inline_link(after + 1).is_some(),
            Some(b'{') => {
                self.ext.has(Extension::BracketedSpans)
                    && attrs::parse_attributes(self.s, after).is_some()
            }
            Some(b'[') => self.b.get(after + 1) != Some(&b'^'),
            _ => false,
        };
        if followed {
            return false;
        }
        let Some(xs) = self.cite_contents(open + 1, close) else {
            return false;
        };
        let Some(citations) = crate::cite::items(xs) else {
            return false;
        };
        let content = crate::cite::text(&self.s[open..after]);
        self.toks
            .push(Tok::Inline(Inline::Cite(Box::new(panir::Cite {
                citations,
                content,
            }))));
        self.atom(open, after, SpanKind::Citation);
        self.cite_spans(open + 1, close);
        self.pos = after;
        true
    }

    /// `@label` (example_lists): the example's number. A label from
    /// before is never a citation; one from later is, unless nothing in
    /// brackets follows it (as pandoc reads them), and where no citation
    /// can be (after a word: `x@label`) it is the number. In a citation's
    /// brackets (`[@label]`, `[see @label, p. 3]`) a key is a citation's,
    /// before its label or after, as pandoc reads it.
    fn example_ref(&mut self) -> bool {
        if self.keys_only() {
            return false;
        }
        let b = self.b;
        let start = self.pos + 1;
        let i = crate::block::example_label_end(b, start);
        let Some(&(n, line)) = self.ctx.examples.get(&self.s[start..i]) else {
            return false;
        };
        if self.longer_key(self.pos, i) {
            return false;
        }
        if line <= self.ctx.line || !self.ext.has(Extension::Citations) || !self.textual_cite() {
            self.pos = i;
            self.example_number(start, i, n);
            return true;
        }
        self.bare_cite_to_number(start, i, n);
        true
    }

    /// `-@label` (example_lists): with a label from before, the `-` is
    /// text and the rest the number; from later, a citation that is the
    /// number when bare, the `-` dropped (as pandoc's markdown reads them:
    /// a citation first, then the number).
    fn example_dash_ref(&mut self) -> bool {
        if self.keys_only() || self.b.get(self.pos + 1) != Some(&b'@') {
            return false;
        }
        let start = self.pos + 2;
        let i = crate::block::example_label_end(self.b, start);
        let Some(&(n, line)) = self.ctx.examples.get(&self.s[start..i]) else {
            return false;
        };
        if self.longer_key(self.pos, i) {
            return false;
        }
        if line <= self.ctx.line || !self.ext.has(Extension::Citations) || !self.textual_cite() {
            self.pos += 1;
            self.toks.push(Tok::Str("-".into()));
            return true;
        }
        self.bare_cite_to_number(start, i, n);
        true
    }

    /// The number `n` for the label from `start` to `end` (with
    /// source_syntax, marked with it).
    fn example_number(&mut self, start: usize, end: usize, n: u64) {
        self.toks.push(if self.ext.has(Extension::SourceSyntax) {
            let label = &self.s[start..end];
            Tok::Inline(crate::source_syntax::example_reference(label, n))
        } else {
            Tok::Str(n.to_string())
        });
    }

    /// Is what was read last an inline, not text? (An example's number is
    /// text, marked by source_syntax or not.)
    fn after_inline(&self) -> bool {
        match self.toks.last() {
            Some(Tok::Inline(Inline::Span(s))) => !crate::source_syntax::is_example_reference(s),
            Some(Tok::Inline(_)) => true,
            _ => false,
        }
    }

    /// Is a citation's key at `at` (`@` or `-@`) longer than the label that
    /// ends at `label_end` (`@a:b`, with a label `a`)? Then it is a
    /// citation, where one can be, as pandoc's markdown reads it: the key
    /// first, a label only if it is the whole key.
    fn longer_key(&mut self, at: usize, label_end: usize) -> bool {
        if !self.ext.has(Extension::Citations)
            || !self.after_inline() && crate::cite::after_word(self.char_before(at))
        {
            return false;
        }
        self.cite_key(at).is_some_and(|(_, _, end)| end > label_end)
    }

    /// A citation just read, of one key and nothing in brackets after it,
    /// as an example's number: it counts for no note number (pandoc's
    /// markdown counts it, as the citation it read first: DEVIATIONS.md,
    /// 64).
    fn bare_cite_to_number(&mut self, start: usize, end: usize, n: u64) {
        if let Some(Tok::Inline(Inline::Cite(c))) = self.toks.last()
            && c.citations.len() == 1
            && matches!(c.content.as_slice(), [Inline::Str(_)])
        {
            self.toks.pop();
            self.example_number(start, end, n);
            // (no citation's span, nor its key's: the AST has the number)
            if let Some(r) = &mut self.rec {
                r.truncate(r.len().saturating_sub(2));
            }
        }
    }

    /// `@a`, `-@a`: an author-in-text citation, with what follows in
    /// brackets (`@a [p. 3]`, `@a [p. 3; @b]`, `@a [@b]`), unless those
    /// brackets are a link.
    fn textual_cite(&mut self) -> bool {
        let start = self.pos;
        // after a word, but not right after raw TeX or code
        if !self.after_inline() && crate::cite::after_word(self.char_before(start)) {
            return false;
        }
        // nor right after emphasis closes (pandoc's markdown counts that as
        // after a word): a run that may close one that is open
        if let Some(&Tok::Delim(d)) = self.toks.last() {
            let run = &self.delims[d];
            if self.emph_closer == Some(d) && run.start + run.orig == start {
                return false;
            }
        }
        let Some((suppress, key, end)) = self.cite_key(start) else {
            return false;
        };
        self.pos = end;
        if !self.keys_only() {
            if let Some(x) = self.cite_brackets_after(suppress, &key, end) {
                self.toks.push(Tok::Inline(x));
                self.atom(start, self.pos, SpanKind::Citation);
                self.atom(start, end, SpanKind::CitationKey);
                // (the brackets' text, after the key and spaces)
                let open = end + self.s[end..].find('[').unwrap_or(0);
                self.cite_spans(open + 1, self.pos - 1);
                return true;
            }
            // brackets on the next line that are a reference link: pandoc's
            // markdown reads them as the citation's, finds a link, and puts
            // a space between (not the line ending)
            if let Some(j) = self.cite_link_after(end) {
                self.toks
                    .push(Tok::Inline(crate::cite::bare(suppress, key)));
                self.atom(start, end, SpanKind::Citation);
                self.atom(start, end, SpanKind::CitationKey);
                self.toks.push(Tok::Inline(Inline::Space));
                self.pos = j;
                return true;
            }
        }
        self.toks
            .push(Tok::Inline(crate::cite::bare(suppress, key)));
        self.atom(start, end, SpanKind::Citation);
        self.atom(start, end, SpanKind::CitationKey);
        true
    }

    /// After a citation at `end`: whitespace over a line ending, then
    /// brackets that are a reference link (alone); where they begin.
    fn cite_link_after(&mut self, end: usize) -> Option<usize> {
        let b = self.b;
        let mut j = end;
        while matches!(b.get(j), Some(b' ' | b'\t')) {
            j += 1;
        }
        match b.get(j) {
            Some(b'\r') if b.get(j + 1) == Some(&b'\n') => j += 2,
            Some(b'\r' | b'\n') => j += 1,
            _ => return None,
        }
        while matches!(b.get(j), Some(b' ' | b'\t')) {
            j += 1;
        }
        if b.get(j) != Some(&b'[') || b.get(j + 1) == Some(&b'^') {
            return None;
        }
        let close = self.cite_bracket_close(j)?;
        if matches!(b.get(close + 1), Some(b'[' | b'(' | b'{')) {
            return None;
        }
        self.is_reference(&self.s[j + 1..close]).then_some(j)
    }

    /// Is `label` a defined reference's? (Asked of brackets after a
    /// citation, nested ones too: a label too long to be one is not read.)
    fn is_reference(&self, label: &str) -> bool {
        !scan::label_too_long(label) && self.ctx.refmap.contains_key(&scan::normalize_label(label))
    }

    fn cite_brackets_after(&mut self, suppress: bool, key: &str, end: usize) -> Option<Inline> {
        let b = self.b;
        let mut j = end;
        while matches!(b.get(j), Some(b' ' | b'\t')) {
            j += 1;
        }
        if b.get(j) == Some(&b'\r') {
            j += 1;
        }
        if b.get(j) == Some(&b'\n') {
            j += 1;
        }
        while matches!(b.get(j), Some(b' ' | b'\t')) {
            j += 1;
        }
        if b.get(j) != Some(&b'[') || b.get(j + 1) == Some(&b'^') {
            return None;
        }
        let close = self.cite_bracket_close(j)?;
        if matches!(b.get(close + 1), Some(b'[' | b'(' | b'{')) {
            return None;
        }
        // brackets that are a reference link stay one
        if self.is_reference(&self.s[j + 1..close]) {
            return None;
        }
        if !self.spend_cite_budget(close - j) {
            return None;
        }
        let xs = parse_cite_contents(&self.s[j + 1..close], self.ctx, &self.cite_budget);
        let Inline::Cite(first) = crate::cite::bare(suppress, key.to_owned()) else {
            unreachable!("a bare citation")
        };
        let mut citations = first.citations;
        match crate::cite::items(xs.clone()) {
            Some(more) => citations.extend(more),
            None => {
                let (suffix, more) = crate::cite::textual_suffix(xs)?;
                citations[0].suffix = suffix;
                citations.extend(more);
            }
        }
        self.pos = close + 1;
        let source = format!("@{key} {}", &self.s[end..=close]);
        Some(Inline::Cite(Box::new(panir::Cite {
            citations,
            content: crate::cite::text(&source),
        })))
    }

    /// A new bracket (a `[` or a `<span>`), its token pushed: its number.
    fn new_bracket(&mut self, image: bool, text_start: usize) -> usize {
        let id = self.brackets.len();
        self.brackets.push(Bracket {
            image,
            prev_delim: self.delim_top,
            text_start,
            bracket_after: false,
            tag: None,
            note: None,
            openers: self.emph_openers,
            result: None,
            // (a `[` or `![`; a `<span>` sets its own)
            open: text_start.saturating_sub(1 + usize::from(image)),
            close: 0,
            end: 0,
            parts: LinkParts::default(),
        });
        self.toks.push(Tok::Open(id));
        id
    }

    /// Open a `[` (`![`, `^[`), whose text starts at `text_start`.
    fn push_bracket(&mut self, image: bool, text_start: usize) {
        // the innermost open `[` has a bracket in its text, so that text
        // is no label (a `<span>` in it is none: `[a <span>b</span>]` may
        // be a reference)
        if let Some(top) = self.open_brackets.last() {
            self.brackets[top.id].bracket_after = true;
        }
        let id = self.new_bracket(image, text_start);
        let reach = match self.open_spans.last() {
            Some(&span) => {
                let own = self.cite_bracket_close(text_start - 1).unwrap_or(0);
                let below = self.open_brackets.last().filter(|b| b.id > span);
                own.max(below.map_or(0, |b| b.reach))
            }
            None => 0,
        };
        self.open_brackets.push(OpenBracket { id, reach });
    }

    fn close_bracket(&mut self) {
        let close_pos = self.pos;
        self.pos += 1;
        // the innermost `[`: `<span>`s opened after it are in its text
        let Some(opener) = self.open_brackets.last().map(|b| b.id) else {
            self.push_text("]");
            return;
        };
        let links_ok = opener >= self.links_barrier;
        let result = match self.inline_note_close(opener, close_pos) {
            true => Some(BracketResult::Note),
            false => self.bracket_suffix(opener, close_pos, links_ok),
        };
        self.open_brackets.pop();
        if result.is_some() {
            // the `<span>`s in it do not close: raw HTML
            while self.open_spans.last().is_some_and(|&s| s > opener) {
                self.open_spans.pop();
            }
        }
        match result {
            Some(r) => {
                let is_link = matches!(r, BracketResult::Link(..));
                self.brackets[opener].result = Some(r);
                self.brackets[opener].close = close_pos;
                self.brackets[opener].end = self.pos;
                let bottom = self.brackets[opener].prev_delim;
                self.process_emphasis(bottom);
                self.emph_openers = self.brackets[opener].openers;
                self.toks.push(Tok::Close(opener));
                if is_link {
                    // no links in links: no bracket open now may be one
                    self.links_barrier = self.brackets.len();
                }
            }
            None => {
                self.pos = close_pos + 1;
                self.push_text("]");
            }
        }
        self.quote_cannot_open_at = self.pos;
    }

    /// native_spans: `<span ...>` opens a bracket, as a link's `[` does
    /// (emphasis does not cross it); `</span>` closes the nearest, and
    /// any bracket still open in it is text.
    fn html_span(&mut self, i: usize, end: usize) -> bool {
        let tag = &self.s[i..end];
        let is_span = |n: &str| n.eq_ignore_ascii_case("span");
        if scan::scan_open_tag(self.b, i) == Some(end) && !tag.ends_with("/>") {
            let (name, attr) = attrs::html_open_tag(tag);
            if !is_span(&name) {
                return false;
            }
            let id = self.new_bracket(false, end);
            self.brackets[id].tag = Some((attr, tag.to_owned()));
            self.brackets[id].open = i;
            self.open_spans.push(id);
            self.pos = end;
            return true;
        }
        let name = tag[2..].trim_end_matches(|c: char| c == '>' || c.is_ascii_whitespace());
        let Some(&span) = self.open_spans.last() else {
            return false;
        };
        if !(tag.starts_with("</") && is_span(name)) {
            return false;
        }
        // a `[` in the span that closes later keeps `</span>` in it (as
        // pandoc reads brackets first): then this is raw HTML
        let inside = |b: &&OpenBracket| b.id > span;
        if self
            .open_brackets
            .last()
            .filter(inside)
            .is_some_and(|b| b.reach > i)
        {
            return false;
        }
        while self.open_brackets.last().filter(inside).is_some() {
            self.open_brackets.pop();
        }
        self.open_spans.pop();
        let (attr, _) = self.brackets[span].tag.clone().expect("a span");
        self.brackets[span].result = Some(BracketResult::HtmlSpan(attr));
        (self.brackets[span].close, self.brackets[span].end) = (i, end);
        let bottom = self.brackets[span].prev_delim;
        self.process_emphasis(bottom);
        self.emph_openers = self.brackets[span].openers;
        self.toks.push(Tok::Close(span));
        self.pos = end;
        true
    }

    /// At a `^` (inline_notes): if an inline note may begin here, read its
    /// opening and return true; else read nothing and return false (the `^` is
    /// then read as without inline_notes).
    ///
    /// The clean room's site `inline-notes`: cleanroom/contracts/inline-notes.md.
    fn inline_note_open(&mut self) -> bool {
        // the run of `^` here, and a `[` right after it
        let run_end = self.pos
            + self.b[self.pos..]
                .iter()
                .take_while(|&&c| c == b'^')
                .count();
        if self.b.get(run_end) != Some(&b'[') {
            return false;
        }
        let superscript = fmt_spec(b'^', self.ext).is_some();
        // the run's last `^` is the note's; the ones before it are read
        // first, as a run of their own (`H^2^^[n]`: one closes `^2`)
        let caret = run_end - 1;
        if caret > self.pos {
            if superscript {
                self.delim_upto(b'^', caret);
            } else {
                self.push_text(&self.s[self.pos..caret]);
                self.pos = caret;
            }
        }
        // the note's `^`, read as it would be without inline notes (a
        // delimiter or text) until its `]` shows whether it is a note
        let tok = self.toks.len();
        let delim = if superscript {
            self.delim_upto(b'^', caret + 1);
            self.delim_top
        } else {
            self.toks.push(Tok::Str("^".into()));
            self.pos = caret + 1;
            None
        };
        if self.cite_keys_only {
            self.note_in_cite(run_end);
        }
        self.push_bracket(false, run_end + 1);
        let id = self.brackets.len() - 1;
        self.brackets[id].note = Some((tok, delim));
        self.pos = run_end + 1;
        true
    }

    /// Spend `len` of the budget for reading brackets' contents again: false
    /// if too little is left.
    fn spend_cite_budget(&self, len: usize) -> bool {
        let left = self.cite_budget.get();
        if len > left {
            return false;
        }
        self.cite_budget.set(left - len);
        true
    }

    /// In a citation's brackets, an inline note's text (its `[` at `open`)
    /// is read with citations as anywhere (`[^[[@2]] @r]`), as pandoc's
    /// markdown reads a note's text: to its `]`, where nothing after makes
    /// it a link or a span.
    fn note_in_cite(&mut self, open: usize) {
        let Some(close) = self.cite_bracket_close(open) else {
            return;
        };
        let after = close + 1;
        if matches!(self.b.get(after), Some(b'(' | b'['))
            || self.ext.has(Extension::BracketedSpans)
                && attrs::parse_attributes(self.s, after).is_some()
        {
            return;
        }
        self.note_text_end = self.note_text_end.max(after);
    }

    /// Citations: a bracket's contents being read for its citations (keys
    /// are bare citations), outside an inline note's text.
    fn keys_only(&self) -> bool {
        self.cite_keys_only && self.pos >= self.note_text_end
    }

    /// Whether the bracket `opener`, closing at `close_pos` (its `]`), is an
    /// inline note; if so, what its opening left in the tokens is dealt with.
    ///
    /// The clean room's site `inline-notes`: cleanroom/contracts/inline-notes.md.
    fn inline_note_close(&mut self, opener: usize, close_pos: usize) -> bool {
        let Some((tok, delim)) = self.brackets[opener].note else {
            return false;
        };
        // not a note where what follows would make the brackets a link or a
        // span: `(` (even no link's: then it is text), `[`, or attributes
        let after = close_pos + 1;
        if matches!(self.b.get(after), Some(b'(' | b'['))
            || self.ext.has(Extension::BracketedSpans)
                && attrs::parse_attributes(self.s, after).is_some()
        {
            return false;
        }
        // a note: its `^` shows nothing and pairs with nothing (the emphasis
        // inside is matched above what was below it)
        self.toks[tok] = Tok::Skip;
        if let Some(d) = delim {
            self.brackets[opener].prev_delim = self.delims[d].prev;
            self.remove_delim(d);
        }
        true
    }

    /// What follows `]` (at `close_pos`): a span's attributes, an inline
    /// link's target, or a reference.
    fn bracket_suffix(
        &mut self,
        opener: usize,
        close_pos: usize,
        links_ok: bool,
    ) -> Option<BracketResult> {
        let after = close_pos + 1;
        if self.ext.has(Extension::BracketedSpans)
            && let Some((a, end)) = attrs::parse_attributes(self.s, after)
        {
            self.pos = end;
            return Some(BracketResult::Span(a));
        }
        let image = self.brackets[opener].image;
        if !image && !links_ok {
            return None;
        }
        let (target, a) = self.link_target(opener, close_pos)?;
        Some(if image {
            BracketResult::Image(target, a)
        } else {
            BracketResult::Link(target, a)
        })
    }

    /// After `]` (at `close_pos`): an inline link's target, or a reference.
    fn link_target(&mut self, opener: usize, close_pos: usize) -> Option<(Target, Attributes)> {
        let b = self.b;
        let after = close_pos + 1;
        if b.get(after) == Some(&b'(')
            && let Some((mut t, end, parts)) = self.inline_link(after + 1)
        {
            self.pos = end;
            self.brackets[opener].parts = parts;
            if let Some(r) = self.ctx.rebase {
                t.url = r(&t.url, self.ctx.line).into();
            }
            return Some((t, Vec::new()));
        }
        // reference link: [text][label], [text][], [text]; with
        // spaced_reference_links, spaces (and a line ending) may come first
        let mut label = None;
        let mut end = after;
        let mut at = after;
        let mut brackets = None;
        if self.ext.has(Extension::SpacedReferenceLinks) && b.get(after) != Some(&b'[') {
            let k = scan::skip_spaces_one_newline(b, after);
            // (not brackets that are a citation or a note's reference:
            // those follow a shortcut reference, as pandoc's markdown)
            if b.get(k) == Some(&b'[')
                && !scan::scan_link_label(b, k).is_some_and(|(ls, le, _)| self.cite_or_note(ls, le))
            {
                at = k;
            }
        }
        if let Some((ls, le, lend)) = scan::scan_link_label(b, at) {
            if le > ls {
                label = Some(&self.s[ls..le]);
            }
            end = lend;
            brackets = Some((at, le));
        }
        let label = match label {
            Some(l) => l,
            None => {
                if self.brackets[opener].bracket_after {
                    return None;
                }
                &self.s[self.brackets[opener].text_start..close_pos]
            }
        };
        if scan::label_too_long(label) {
            return None;
        }
        let key = scan::normalize_label(label);
        if key.is_empty() {
            return None;
        }
        let def = self.ctx.refmap.get(&key)?;
        // (what the reference copies here: within the document's bound?)
        let copied = def.url.len()
            + def.title.len()
            + def
                .attrs
                .iter()
                .map(|(k, v)| k.len() + v.len())
                .sum::<usize>();
        if !self.ctx.expansion.take(copied) {
            return None;
        }
        self.pos = end;
        self.brackets[opener].parts.label = brackets;
        let url = match self.ctx.rebase {
            Some(r) => r(&def.url, def.line),
            None => def.url.clone(),
        };
        Some((
            Target {
                url: url.into(),
                title: def.title.clone().into(),
            },
            {
                let mut attrs = def.attrs.clone();
                if self.ext.has(Extension::SourceSyntax) {
                    let mark = crate::source_syntax::made(crate::source_syntax::LINK_LABEL);
                    // (a heading's: whatever its text is)
                    let label = if def.heading { "" } else { label };
                    attrs.push((mark, label.to_owned()));
                }
                attrs
            },
        ))
    }

    /// Is the text of brackets, `s[ls..le]`, a note's reference (`^...`)
    /// or does it hold a citation's key (`@key` not after a word)?
    fn cite_or_note(&mut self, ls: usize, le: usize) -> bool {
        let s = self.s;
        let t = &s[ls..le];
        if t.starts_with('^') && self.ext.has(Extension::Footnotes) {
            return true;
        }
        self.ext.has(Extension::Citations)
            && t.match_indices('@').any(|(k, _)| {
                !crate::cite::after_word(t[..k].chars().next_back())
                    && self.cite_key(ls + k).is_some()
            })
    }

    /// `cite::key` at `pos`, braced keys' ends found once for the text.
    fn cite_key(&mut self, pos: usize) -> Option<(bool, String, usize)> {
        let ends = self
            .brace_ends
            .get_or_insert_with(|| crate::cite::brace_ends(self.s));
        crate::cite::key_with(self.s, pos, &|i| ends.get(&i).copied())
    }

    /// An inline link's `(destination "title")`, from just after the `(`:
    /// the target, the end, and where its parts are.
    fn inline_link(&self, i: usize) -> Option<(Target, usize, LinkParts)> {
        let b = self.b;
        let i = skip_ws(b, i);
        let mut parts = LinkParts {
            paren: true,
            ..LinkParts::default()
        };
        let (url, mut j) = if b.get(i) == Some(&b')') {
            (String::new(), i)
        } else {
            let (ds, de, dend) = scan::scan_link_destination(b, i)?;
            parts.dest = Some((i, dend));
            (
                scan::unescape_with(
                    &self.s[ds..de],
                    self.ext.has(Extension::AllSymbolsEscapable),
                ),
                dend,
            )
        };
        let k = skip_ws(b, j);
        let mut title = String::new();
        if k > j {
            if let Some((ts, te, tend)) = scan::scan_link_title(b, k) {
                title = scan::title_text(
                    &self.s[ts..te],
                    self.ext.has(Extension::AllSymbolsEscapable),
                );
                parts.title = Some((k, tend));
                j = skip_ws(b, tend);
            } else {
                j = k;
            }
        }
        if b.get(j) == Some(&b')') {
            Some((
                Target {
                    url: url.into(),
                    title: title.into(),
                },
                j + 1,
                parts,
            ))
        } else {
            None
        }
    }

    fn angle(&mut self) {
        let i = self.pos;
        if let Some((cs, ce, end, email)) = scan::scan_autolink(self.b, i) {
            let text = &self.s[cs..ce];
            let url = if email {
                format!("mailto:{text}")
            } else {
                text.to_owned()
            };
            self.toks.push(Tok::Inline(Inline::Link(Box::new(Link {
                attr: Attr::default(),
                content: vec![Inline::Str(text.into())],
                target: Target {
                    url: url.into(),
                    title: panir::Text::new(),
                },
            }))));
            self.atom(i, end, SpanKind::Autolink);
            self.atom(i, i + 1, SpanKind::LinkMarker);
            self.atom(end - 1, end, SpanKind::LinkMarker);
            self.pos = end;
            return;
        }
        if self.ext.has(Extension::RawHtml)
            && let Some(end) = scan::scan_inline_html(self.b, i, &mut self.html_cache)
        {
            if self.ext.has(Extension::NativeSpans) && self.html_span(i, end) {
                return;
            }
            self.toks
                .push(Tok::Inline(Inline::RawInline(Box::new(RawInline {
                    format: "html".into(),
                    text: self.s[i..end].into(),
                }))));
            let kind = match self.b[i..].starts_with(b"<!--") {
                true => SpanKind::HtmlComment,
                false => SpanKind::RawHtml,
            };
            self.atom(i, end, kind);
            self.pos = end;
            return;
        }
        self.pos += 1;
        self.toks.push(Tok::Str("<".into()));
    }

    fn entity(&mut self) {
        match scan::scan_entity(self.b, self.pos) {
            Some((t, n)) => {
                self.pos += n;
                // (in citations' brackets, a `;` that separates nothing)
                let t = match t.as_ref() {
                    ";" if self.keys_only() => crate::cite::TEXT_SEMICOLON.into(),
                    _ => t,
                };
                self.toks.push(Tok::Entity(t));
                self.atom(self.pos - n, self.pos, SpanKind::Entity);
            }
            None => {
                self.pos += 1;
                self.toks.push(Tok::Str("&".into()));
            }
        }
    }

    // ------------------------------------------------------- extensions

    fn dashes(&mut self) {
        let start = self.pos;
        while self.pos < self.b.len() && self.b[self.pos] == b'-' {
            self.pos += 1;
        }
        let n = self.pos - start;
        let (em, en) = if n.is_multiple_of(3) {
            (n / 3, 0)
        } else if n.is_multiple_of(2) {
            (0, n / 2)
        } else if n % 3 == 2 {
            ((n - 2) / 3, 1)
        } else {
            ((n - 4) / 3, 2)
        };
        let s = "—".repeat(em) + &"–".repeat(en);
        self.toks.push(Tok::Str(s));
    }

    /// `$...$` or `$$...$$` (tex_math_dollars).
    fn math(&mut self) -> bool {
        let b = self.b;
        let start = self.pos;
        let display = b.get(start + 1) == Some(&b'$');
        let content_start = start + if display { 2 } else { 1 };
        if !display {
            // not before whitespace (commonmark-hs's: ASCII only)
            match self.char_at(content_start) {
                None | Some(' ' | '\t' | '\n' | '\r') => return false,
                _ => {}
            }
        }
        if self.dollar_budget == 0 {
            return false;
        }
        let mut depth = 0usize;
        let mut i = content_start;
        let found = 'scan: loop {
            if i >= b.len() {
                break 'scan None;
            }
            match b[i] {
                b'$' if depth == 0 => {
                    if !display || b.get(i + 1) == Some(&b'$') {
                        break 'scan Some(i);
                    }
                    i += 1;
                }
                b'\\' => {
                    // the next token goes with it
                    i += 1;
                    if i < b.len() {
                        i += self.token_len(i);
                    }
                }
                // a TeX comment, to just after its line's end: its braces
                // and dollars don't count (commonmark-extensions 0.2.8, as
                // pandoc's markdown); no line end, no math (a lone CR is
                // none: pandoc drops it)
                b'%' => {
                    if i >= self.no_line_end_from {
                        break 'scan None;
                    }
                    match b[i..].iter().position(|&c| c == b'\n') {
                        Some(p) => i += p + 1,
                        None => {
                            self.no_line_end_from = i;
                            break 'scan None;
                        }
                    }
                }
                b'{' => {
                    depth += 1;
                    if depth > 1000 {
                        break 'scan None;
                    }
                    i += 1;
                }
                b'}' => {
                    if depth == 0 {
                        break 'scan None;
                    }
                    depth -= 1;
                    i += 1;
                }
                _ => i += 1,
            }
        };
        let Some(end) = found else {
            // (what was read for nothing)
            let read = i.min(b.len()) - content_start;
            self.dollar_budget = self.dollar_budget.saturating_sub(read);
            return false;
        };
        let contents = &self.s[content_start..end];
        let after = end + if display { 2 } else { 1 };
        if !display {
            if contents.is_empty() {
                return false;
            }
            if contents.ends_with([' ', '\t', '\r', '\n']) {
                return false;
            }
            // not followed by a digit ($5)
            if self
                .word_at(after)
                .is_some_and(|w| w.starts_with(|c: char| c.is_ascii_digit()))
            {
                return false;
            }
        }
        let text = contents;
        self.pos = after;
        let text = match !display && self.ext.has(Extension::TexMathGfm) {
            true => gfm_inline_math(text).into(),
            false => text.into(),
        };
        self.toks.push(Tok::Inline(Inline::Math(Box::new(Math {
            math_type: if display {
                MathType::DisplayMath
            } else {
                MathType::InlineMath
            },
            text,
        }))));
        let kind = match display {
            true => SpanKind::DisplayMath,
            false => SpanKind::InlineMath,
        };
        self.atom(start, after, kind);
        self.atom(start, content_start, SpanKind::MathMarker);
        self.atom(end, after, SpanKind::MathMarker);
        true
    }

    /// The length of commonmark-hs's token at `i`: a run of word
    /// characters, a run of spaces, or one character.
    fn token_len(&self, i: usize) -> usize {
        let Some(c) = self.char_at(i) else {
            return 0;
        };
        match char_class(Some(c)) {
            CharClass::Word => self.word_end(i) - i,
            _ if c == ' ' => self.b[i..].iter().take_while(|&&x| x == b' ').count(),
            _ if c == '\r' && self.b.get(i + 1) == Some(&b'\n') => 2,
            _ => c.len_utf8(),
        }
    }

    fn word_end(&self, i: usize) -> usize {
        let b = self.b;
        let mut j = i;
        // ASCII letters and digits are word characters, other ASCII is not:
        // only past a non-ASCII character is the text decoded
        while j < b.len() && b[j].is_ascii_alphanumeric() {
            j += 1;
        }
        if b.get(j).is_some_and(|&c| c >= 0x80) {
            for c in self.s[j..].chars() {
                if char_class(Some(c)) != CharClass::Word {
                    break;
                }
                j += c.len_utf8();
            }
        }
        j
    }

    /// The word token at `i`, if there is one.
    fn word_at(&self, i: usize) -> Option<&'a str> {
        let e = self.word_end(i);
        (e > i).then(|| &self.s[i..e])
    }

    /// `:alias:` (emoji).
    fn emoji(&mut self) -> bool {
        let start = self.pos + 1;
        let mut i = start;
        loop {
            let w = self.word_end(i);
            if w > i {
                i = w;
            } else if matches!(self.b.get(i), Some(b'_' | b'+' | b'-')) {
                i += 1;
            } else {
                break;
            }
        }
        if i == start || self.b.get(i) != Some(&b':') {
            return false;
        }
        let alias = &self.s[start..i];
        let Some(v) = crate::emoji::lookup(alias) else {
            return false;
        };
        self.pos = i + 1;
        self.toks.push(Tok::Inline(Inline::Span(Box::new(Span {
            attr: Attr {
                identifier: panir::Text::new(),
                classes: vec!["emoji".into()],
                attributes: vec![("data-emoji".into(), alias.into())],
            },
            content: vec![Inline::Str(v.into())],
        }))));
        self.atom(start - 1, i + 1, SpanKind::Emoji);
        true
    }

    /// `{...}` attributes for what precedes.
    /// Whether attributes may follow here: after anything with commonmark's
    /// `attributes`; in pfm only after inline code (inline_code_attributes)
    /// and a link or image (link_attributes).
    fn attributes_here(&self) -> bool {
        if self.ext.has(Extension::Attributes) {
            return true;
        }
        match self.toks.last() {
            Some(Tok::Inline(Inline::Code(_))) => self.ext.has(Extension::InlineCodeAttributes),
            Some(Tok::Close(i)) => {
                self.ext.has(Extension::LinkAttributes)
                    && matches!(
                        self.brackets[*i].result,
                        Some(BracketResult::Link(..) | BracketResult::Image(..))
                    )
            }
            _ => false,
        }
    }

    fn attributes(&mut self) -> bool {
        let Some((a, end)) = attrs::parse_attributes(self.s, self.pos) else {
            return false;
        };
        // attributes go with the last token of text only
        if let Some(Tok::Text(t)) = self.toks.last_mut() {
            let unit = last_unit_start(t);
            if unit > 0 {
                let rest = t.split_off(unit);
                self.toks.push(Tok::Text(rest));
            }
        }
        let at = self.pos;
        self.pos = end;
        self.toks.push(Tok::Attrs(a));
        self.atom(at, end, SpanKind::Attributes);
        true
    }

    /// `[^label]`: a footnote reference, if the note exists.
    fn footnote_ref(&mut self) -> bool {
        let b = self.b;
        if b.get(self.pos + 1) != Some(&b'^') {
            return false;
        }
        let mut i = self.pos + 2;
        loop {
            match b.get(i) {
                None | Some(b'[' | b'\n' | b'\r') => return false,
                Some(b']') => break,
                Some(b'\\') if b.get(i + 1).is_some_and(|c| c.is_ascii_punctuation()) => i += 2,
                _ => i += 1,
            }
        }
        let label = &self.s[self.pos + 2..i];
        if !label.bytes().any(|c| c != b' ' && c != b'\t') {
            return false;
        }
        let Some(blocks) = (self.ctx.footnote)(label) else {
            return false;
        };
        let at = self.pos;
        self.pos = i + 1;
        self.toks.push(Tok::Inline(Inline::Note(blocks)));
        self.atom(at, i + 1, SpanKind::FootnoteReference);
        self.atom(at, at + 2, SpanKind::FootnoteMarker);
        self.atom(i, i + 1, SpanKind::FootnoteMarker);
        true
    }

    /// `[[target]]`, `[[title|target]]` or `[[target|title]]`.
    fn wikilink(&mut self) -> bool {
        let b = self.b;
        if b.get(self.pos + 1) != Some(&b'[') || b.get(self.pos + 2) == Some(&b'[') {
            return false;
        }
        let start = self.pos + 2;
        let Some(end) = self.next_close_bracket(start) else {
            return false;
        };
        if b.get(end + 1) != Some(&b']') {
            return false;
        }
        let inner = &self.s[start..end];
        let (title, url) = match inner.split_once('|') {
            None => (inner, inner),
            Some((x, y)) => {
                if self.ext.has(Extension::WikilinksTitleBeforePipe) {
                    (x, y)
                } else {
                    (y, x)
                }
            }
        };
        let strip = |s: &str| {
            scan::unescape_entities(s)
                .trim_matches(scan::is_unicode_space)
                .to_owned()
        };
        let at = self.pos;
        self.pos = end + 2;
        if let Some(r) = &mut self.rec {
            let t = self.toks.len();
            let mut put = |s, e, kind, depth| r.push((t, Raw::new(s, e, kind, depth)));
            put(at, end + 2, SpanKind::WikiLink, 0);
            put(at, at + 2, SpanKind::LinkMarker, 1);
            // with a `|`: its two parts, each without the spaces around it
            // (an empty one has no span), and the `|` between them
            if let Some(bar) = inner.find('|').map(|i| start + i) {
                let trimmed = |s: usize, e: usize| {
                    let part = &self.s[s..e];
                    let kept = part.trim_start_matches(scan::is_unicode_space);
                    let s = s + (part.len() - kept.len());
                    (s, s + kept.trim_end_matches(scan::is_unicode_space).len())
                };
                let (first, second) = if self.ext.has(Extension::WikilinksTitleBeforePipe) {
                    (SpanKind::LinkText, SpanKind::LinkDestination)
                } else {
                    (SpanKind::LinkDestination, SpanKind::LinkText)
                };
                let (s, e) = trimmed(start, bar);
                if s < e {
                    put(s, e, first, 1);
                }
                put(bar, bar + 1, SpanKind::LinkMarker, 1);
                let (s, e) = trimmed(bar + 1, end);
                if s < e {
                    put(s, e, second, 1);
                }
            }
            put(end, end + 2, SpanKind::LinkMarker, 1);
        }
        self.toks.push(Tok::Inline(Inline::Link(Box::new(Link {
            attr: Attr {
                classes: vec!["wikilink".into()],
                ..Attr::default()
            },
            content: {
                let mut x = Inlines::new();
                x.push_text(&strip(title));
                x.into_vec()
            },
            target: Target {
                url: strip(url).into(),
                title: panir::Text::new(),
            },
        }))));
        true
    }

    /// The first `]` at or after `from`. A search remembers what it found,
    /// so that many `[[` without a `]` after them take linear time.
    fn next_close_bracket(&mut self, from: usize) -> Option<usize> {
        if let Some((start, found)) = self.next_close
            && start <= from
            && found.is_none_or(|f| from <= f)
        {
            return found;
        }
        let found = self.b[from..]
            .iter()
            .position(|&c| c == b']')
            .map(|k| from + k);
        self.next_close = Some((from, found));
        found
    }

    // ------------------------------------------------- bare autolinks

    /// Text, trying bare autolinks (autolink_bare_uris) at each token.
    fn text_with_autolinks(&mut self) {
        let start = self.pos;
        if self.try_autolink() {
            return;
        }
        let mut i = start + self.token_len(start).max(1);
        while i < self.b.len() && !self.special(self.b[i]) {
            if self.autolink_at(i).is_some() {
                break;
            }
            i += self.token_len(i).max(1);
        }
        self.pos = i;
        self.push_text(&self.s[start..i]);
    }

    fn try_autolink(&mut self) -> bool {
        match self.autolink_at(self.pos) {
            Some((url, text_end)) => {
                let text = self.s[self.pos..text_end].to_owned();
                if let Some(r) = &mut self.rec {
                    r.push((
                        self.toks.len(),
                        Raw::new(self.pos, text_end, SpanKind::Autolink, 0),
                    ));
                }
                self.pos = text_end;
                let attr = Attr::default();
                self.toks.push(Tok::Inline(Inline::Link(Box::new(Link {
                    attr,
                    content: vec![Inline::Str(text.into())],
                    target: Target {
                        url: url.into(),
                        title: panir::Text::new(),
                    },
                }))));
                true
            }
            None => false,
        }
    }

    /// A bare URL, `www.` link or email address starting at `i`: the
    /// URL and the end.
    fn autolink_at(&mut self, i: usize) -> Option<(String, usize)> {
        let c = self.char_at(i)?;
        let is_word = char_class(Some(c)) == CharClass::Word;
        if !(is_word || matches!(c, '.' | '-' | '_' | '+')) {
            return None;
        }
        // (this is asked at every word of text: `www`, `http`, `https` and
        // `ftp` begin with one of these, and an email address needs an `@`
        // after its start)
        if is_word && matches!(c, 'w' | 'h' | 'f') {
            let word = self.word_at(i)?;
            let preceded_ok = match self.char_before(i) {
                None => true,
                Some(p) => match char_class(Some(p)) {
                    CharClass::Space => true,
                    CharClass::Word => false,
                    CharClass::Punct => matches!(p, '(' | '*' | '_' | '~' | '['),
                },
            };
            if preceded_ok
                && word == "www"
                && let Some(e) = self.valid_domain(i)
            {
                let e = self.link_path(e);
                return Some((format!("http://{}", &self.s[i..e]), e));
            }
            if preceded_ok
                && matches!(word, "http" | "https" | "ftp")
                && self.b[i + word.len()..].starts_with(b"://")
                && let Some(e) = self.valid_domain(i + word.len() + 3)
            {
                let e = self.link_path(e);
                return Some((self.s[i..e].to_owned(), e));
            }
        }
        // email: name tokens (words, . - _ +), @, a domain
        if i < self.no_email_before || self.last_at.is_none_or(|at| at <= i) {
            return None;
        }
        let mut j = i;
        while let Some(ch) = self.char_at(j) {
            if char_class(Some(ch)) == CharClass::Word {
                j = self.word_end(j);
            } else if matches!(ch, '.' | '-' | '_' | '+') {
                j += 1;
            } else {
                break;
            }
        }
        if j == i || self.b.get(j) != Some(&b'@') {
            self.no_email_before = j.max(i + 1);
            return None;
        }
        let Some(e) = self.valid_domain(j + 1) else {
            // a start after `i` reads the same name to the same `@`
            self.no_email_before = j;
            return None;
        };
        Some((format!("mailto:{}", &self.s[i..e]), e))
    }

    /// Domain parts (word characters, `-`, `_`, ending in a word
    /// character) joined by dots, at least two: the end.
    fn valid_domain(&mut self, i: usize) -> Option<usize> {
        if self.no_domain.contains(&i) {
            return None;
        }
        // a part's end, and whether it ends in a word character
        let part = |mut j: usize| -> (usize, bool) {
            let mut last_word = false;
            loop {
                let w = self.word_end(j);
                if w > j {
                    j = w;
                    last_word = true;
                } else if matches!(self.b.get(j), Some(b'-' | b'_')) {
                    j += 1;
                    last_word = false;
                } else {
                    break;
                }
            }
            (j, last_word)
        };
        let (first, word) = part(i);
        let mut j = first;
        let mut parts = 1;
        while word && self.b.get(j) == Some(&b'.') {
            match part(j + 1) {
                (e, true) if e > j + 1 => {
                    j = e;
                    parts += 1;
                }
                _ => break,
            }
        }
        if first > i && word && parts >= 2 {
            return Some(j);
        }
        // a start inside the first part reads the same parts after it
        self.no_domain = i..first.max(i + 1);
        None
    }

    /// The rest of a bare link after its domain (commonmark-hs's
    /// `linkPath`): its end.
    fn link_path(&self, mut i: usize) -> usize {
        let b = self.b;
        let mut parens = 0usize;
        let mut brackets = 0usize;
        let trailing = |c: u8| TRAILING_PUNCT.contains(&c);
        loop {
            match b.get(i) {
                None | Some(b' ' | b'\t' | b'\n' | b'\r' | b'<') => return i,
                Some(b'&') => {
                    if self.entity_then_end(i) {
                        return i;
                    }
                    i += 1;
                }
                Some(b'(') => {
                    parens += 1;
                    i += 1;
                }
                Some(b')') if parens > 0 => {
                    parens -= 1;
                    i += 1;
                }
                Some(b')') => return i,
                Some(b'[') => {
                    brackets += 1;
                    i += 1;
                }
                Some(b']') if brackets > 0 => {
                    brackets -= 1;
                    i += 1;
                }
                Some(b']') => return i,
                Some(&c) if trailing(c) => {
                    let mut k = i;
                    while k < b.len() && trailing(b[k]) {
                        k += 1;
                    }
                    // the punctuation is part of the link only if more follows
                    let more = match b.get(k) {
                        None | Some(b' ' | b'\t' | b'\n' | b'\r') => false,
                        Some(b'&') => !self.entity_then_end(k),
                        Some(b')') => parens > 0,
                        Some(b']') => brackets > 0,
                        _ => true,
                    };
                    if more {
                        i = k;
                    } else {
                        return i;
                    }
                }
                _ => i += self.token_len(i).max(1),
            }
        }
    }

    /// At `&`: a word, `;`, trailing punctuation, then whitespace or the end?
    fn entity_then_end(&self, i: usize) -> bool {
        let w = self.word_end(i + 1);
        if w == i + 1 || self.b.get(w) != Some(&b';') {
            return false;
        }
        let mut k = w + 1;
        while k < self.b.len() && TRAILING_PUNCT.contains(&self.b[k]) {
            k += 1;
        }
        k >= self.b.len() || matches!(self.b[k], b' ' | b'\t' | b'\n' | b'\r')
    }

    // ----------------------------------------------------- source spans

    /// For the source spans: a span of the token just made (an element, or
    /// a marker in it). Nothing unless spans were asked for.
    fn atom(&mut self, start: usize, end: usize, kind: SpanKind) {
        if let Some(r) = &mut self.rec {
            let t = self.toks.len().saturating_sub(1);
            r.push((t, Raw::new(start, end, kind, u32::from(kind.is_marker()))));
        }
    }

    /// For the source spans: the spans of a citation's text in brackets
    /// (`from..to`), read as `cite_contents` reads it, inside the citation
    /// just made (its keys are the citation's: `CitationKey`).
    fn cite_spans(&mut self, from: usize, to: usize) {
        if self.rec.is_none() {
            return;
        }
        // (the budget shared: brackets read again inside are spent from it)
        let mut p = Parser::new(&self.s[from..to], self.ctx, true);
        p.cite_budget = Rc::clone(&self.cite_budget);
        p.rec = Some(Vec::new());
        p.run();
        p.process_emphasis(None);
        let mut inner = Vec::new();
        p.record(&mut inner);
        let t = self.toks.len() - 1;
        if let Some(r) = &mut self.rec {
            // (a key in the brackets is no citation of its own: its key's)
            for x in inner.into_iter().filter(|x| x.kind != SpanKind::Citation) {
                r.push((
                    t,
                    Raw::new(from + x.start, from + x.end, x.kind, x.depth + 2),
                ));
            }
        }
    }

    /// The source spans, from the tokens after emphasis is matched: as
    /// `build` walks them, with its frames and its depth limit (beyond
    /// which emphasis and brackets are text, and have no span), each
    /// emphasis's delimiters and each bracket's parts; with the finished
    /// tokens' own (`atom`). A span's depth is twice the frames around it
    /// (its markers and a link's parts one more), so that of two spans of
    /// the same range the outer comes first.
    fn record(&self, out: &mut Vec<Raw>) {
        /// an open emphasis: its kind and its opening delimiters
        struct Open(MatchKind, usize, usize);
        // (`None`: a bracket's frame)
        let mut frames: Vec<Option<Open>> = Vec::new();
        let mut flat = 0usize;
        let atoms = self.rec.as_deref().unwrap_or_default();
        let mut a = 0;
        for (t, tok) in self.toks.iter().enumerate() {
            let depth = 2 * frames.len() as u32;
            while let Some((_, x)) = atoms.get(a).filter(|x| x.0 == t) {
                out.push(Raw {
                    depth: depth + x.depth,
                    ..*x
                });
                a += 1;
            }
            match tok {
                Tok::Delim(d) => {
                    let d = &self.delims[*d];
                    // a closer's delimiters are used from its left, an
                    // opener's from its right (the innermost match nearest
                    // the content)
                    let mut c = d.start;
                    for &k in &d.closes {
                        let n = delim_text(d.ch, k).len();
                        if flat > 0 {
                            flat -= 1;
                        } else if let Some(Some(Open(kind, os, oe))) = frames.pop() {
                            let depth = 2 * frames.len() as u32;
                            if let Some(e) = emphasis_kind(kind) {
                                out.push(Raw::new(os, c + n, e, depth));
                                out.push(Raw::new(os, oe, SpanKind::EmphasisMarker, depth + 1));
                                out.push(Raw::new(c, c + n, SpanKind::EmphasisMarker, depth + 1));
                            }
                        }
                        c += n;
                    }
                    let used: usize = d.opens.iter().map(|&k| delim_text(d.ch, k).len()).sum();
                    let mut o = d.start + d.orig - used;
                    for &k in d.opens.iter().rev() {
                        let n = delim_text(d.ch, k).len();
                        if flat > 0 || frames.len() + 1 >= MAX_INLINE_NESTING {
                            flat += 1;
                        } else {
                            frames.push(Some(Open(k, o, o + n)));
                        }
                        o += n;
                    }
                }
                Tok::Open(i) => {
                    let br = &self.brackets[*i];
                    if br.result.is_some() && (flat > 0 || frames.len() + 1 >= MAX_INLINE_NESTING) {
                        flat += 1;
                    } else if br.result.is_some() {
                        br.spans(depth, out);
                        frames.push(None);
                    } else if br.tag.is_some() {
                        // a `<span>` that does not close: raw HTML
                        out.push(Raw::new(br.open, br.text_start, SpanKind::RawHtml, depth));
                    }
                }
                Tok::Close(_) if flat > 0 => flat -= 1,
                Tok::Close(_) => {
                    frames.pop();
                }
                _ => {}
            }
            // short_subsuperscripts: a lone `^` or `~` and the letters and
            // digits after it (`short_subsuperscripts` makes them one)
            if let (Tok::Delim(d), Some(Tok::Text(next))) = (tok, self.toks.get(t + 1))
                && self.ext.has(Extension::ShortSubsuperscripts)
            {
                let d = &self.delims[*d];
                let n = next
                    .find(|c: char| !c.is_alphanumeric())
                    .unwrap_or(next.len());
                if matches!(d.ch, b'^' | b'~')
                    && (d.orig, d.count) == (1, 1)
                    && d.closes.is_empty()
                    && d.opens.is_empty()
                    && n > 0
                {
                    let kind = match d.ch {
                        b'^' => SpanKind::Superscript,
                        _ => SpanKind::Subscript,
                    };
                    out.push(Raw::new(d.start, d.start + 1 + n, kind, depth));
                    out.push(Raw::new(
                        d.start,
                        d.start + 1,
                        SpanKind::EmphasisMarker,
                        depth + 1,
                    ));
                }
            }
        }
    }

    // ------------------------------------------------------------ build

    fn build(self) -> Vec<Inline> {
        let short = self.ext.has(Extension::ShortSubsuperscripts);
        let smart_x = self.ext.has(Extension::SmartX) && self.ext.has(Extension::Smart);
        let Parser {
            s: src,
            mut toks,
            delims,
            mut brackets,
            ..
        } = self;
        if short {
            short_subsuperscripts(&mut toks, &delims);
        }
        let mut b = Builder {
            stack: vec![(Frame::Root, Vec::new(), 0)],
            flat: 0,
        };
        for tok in toks {
            match tok {
                Tok::Text(t) | Tok::Entity(t) => b.emit_text(&t),
                Tok::Str(t) => b.emit_one(Inline::Str(t.into())),
                Tok::SoftBreak => b.emit_one(Inline::SoftBreak),
                Tok::LineBreak => b.emit_one(Inline::LineBreak),
                Tok::Inline(x) => b.emit_one(x),
                Tok::Attrs(a) => b.attrs(&a),
                Tok::Skip => {}
                Tok::Delim(d) => {
                    let d = &delims[d];
                    for k in &d.closes {
                        if b.flat > 0 {
                            // too deep: the delimiters are text
                            b.flat -= 1;
                            b.emit_one(Inline::Str(delim_text(d.ch, *k).into()));
                        } else {
                            b.close_fmt();
                        }
                    }
                    if d.count > 0 {
                        let c = match d.ch {
                            // smart_x: a lone quote after a digit is a prime
                            // (`33"`, `5'11"`, `3.5'`), but not `'` before a
                            // letter (`70's`)
                            b'"' | b'\'' if smart_x && d.orig == 1 && prime_at(src, d.start) => {
                                if d.ch == b'"' { '″' } else { '′' }
                            }
                            _ => d.spec.unmatched,
                        };
                        let t = c.to_string().repeat(d.count);
                        b.emit_one(Inline::Str(t.into()));
                    }
                    for k in d.opens.iter().rev() {
                        if b.flat > 0 || b.stack.len() >= MAX_INLINE_NESTING {
                            b.flat += 1;
                            b.emit_one(Inline::Str(delim_text(d.ch, *k).into()));
                        } else {
                            b.open(Frame::Fmt(*k));
                        }
                    }
                }
                Tok::Open(i) => {
                    // `![a]{.x}`: the `!` is text before the span
                    if brackets[i].image
                        && matches!(brackets[i].result, Some(BracketResult::Span(_)))
                    {
                        b.emit_one(Inline::Str("!".into()));
                    }
                    if brackets[i].result.is_some()
                        && (b.flat > 0 || b.stack.len() >= MAX_INLINE_NESTING)
                    {
                        // too deep: the contents are not wrapped
                        b.flat += 1;
                    } else if brackets[i].result.is_some() {
                        b.open(Frame::Bracket);
                    } else if let Some((_, raw)) = brackets[i].tag.take() {
                        b.emit_one(Inline::RawInline(Box::new(RawInline {
                            format: "html".into(),
                            text: raw.into(),
                        })));
                    } else {
                        let t = if brackets[i].image { "![" } else { "[" };
                        b.emit_one(Inline::Str(t.into()));
                    }
                }
                Tok::Close(_) if b.flat > 0 => b.flat -= 1,
                Tok::Close(i) => {
                    let content = b.close();
                    let x = match brackets[i].result.take() {
                        Some(BracketResult::Link(target, a)) => Inline::Link(Box::new(Link {
                            attr: attrs::to_attr(&a),
                            content,
                            target,
                        })),
                        Some(BracketResult::Image(target, a)) => Inline::Image(Box::new(Image {
                            attr: attrs::to_attr(&a),
                            content,
                            target,
                        })),
                        Some(BracketResult::Span(a)) => Inline::Span(Box::new(Span {
                            attr: attrs::to_attr(&a),
                            content,
                        })),
                        Some(BracketResult::Note) => {
                            let blocks = vec![Block::Para(content)];
                            Inline::Note(if self.ext.has(Extension::SourceSyntax) {
                                crate::source_syntax::inline_note(blocks)
                            } else {
                                blocks
                            })
                        }
                        Some(BracketResult::HtmlSpan(attr)) => span_inline(attr, content),
                        None => unreachable!("a bracket closes only when matched"),
                    };
                    b.emit_one(x);
                }
            }
        }
        debug_assert_eq!(b.stack.len(), 1);
        b.flush();
        b.stack.pop().map(|f| f.1).unwrap_or_default()
    }
}

/// The element a match makes, for the source spans (quotes and unmatched
/// delimiters make none: they are text).
fn emphasis_kind(k: MatchKind) -> Option<SpanKind> {
    match k {
        MatchKind::Emph => Some(SpanKind::Emphasis),
        MatchKind::Strong => Some(SpanKind::Strong),
        MatchKind::Strikeout => Some(SpanKind::Strikeout),
        MatchKind::Subscript => Some(SpanKind::Subscript),
        MatchKind::Superscript => Some(SpanKind::Superscript),
        MatchKind::Mark => Some(SpanKind::Highlight),
        MatchKind::SingleQuoted | MatchKind::DoubleQuoted | MatchKind::Literal(_) => None,
    }
}

impl Bracket {
    /// A matched bracket's spans: its element, brackets and parts.
    fn spans(&self, depth: u32, out: &mut Vec<Raw>) {
        let (open, text, close, end) = (self.open, self.text_start, self.close, self.end);
        let mut put = |s: usize, e: usize, kind: SpanKind, d: u32| {
            if s < e {
                out.push(Raw::new(s, e, kind, depth + d));
            }
        };
        match &self.result {
            Some(BracketResult::Link(..) | BracketResult::Image(..)) => {
                let kind = match self.image {
                    true => SpanKind::Image,
                    false => SpanKind::Link,
                };
                put(open, end, kind, 0);
                put(open, text, SpanKind::LinkMarker, 1);
                put(text, close, SpanKind::LinkText, 1);
                put(close, close + 1, SpanKind::LinkMarker, 1);
                let p = self.parts;
                if p.paren {
                    put(close + 1, close + 2, SpanKind::LinkMarker, 1);
                    if let Some((s, e)) = p.dest {
                        put(s, e, SpanKind::LinkDestination, 1);
                    }
                    if let Some((s, e)) = p.title {
                        put(s, e, SpanKind::LinkTitle, 1);
                    }
                    put(end - 1, end, SpanKind::LinkMarker, 1);
                }
                if let Some((lo, lc)) = p.label {
                    put(lo, lo + 1, SpanKind::LinkMarker, 1);
                    put(lo + 1, lc, SpanKind::LinkLabel, 1);
                    put(lc, lc + 1, SpanKind::LinkMarker, 1);
                }
            }
            Some(BracketResult::Span(_)) => {
                // (after an image's `!`, which is text)
                let open = open + usize::from(self.image);
                put(open, end, SpanKind::Span, 0);
                put(open, text, SpanKind::LinkMarker, 1);
                put(close, close + 1, SpanKind::LinkMarker, 1);
                put(close + 1, end, SpanKind::Attributes, 1);
            }
            Some(BracketResult::Note) => {
                // (from its `^`, just before the `[`)
                put(open - 1, end, SpanKind::InlineNote, 0);
                put(open - 1, text, SpanKind::LinkMarker, 1);
                put(close, end, SpanKind::LinkMarker, 1);
            }
            Some(BracketResult::HtmlSpan(_)) => {
                put(open, end, SpanKind::Span, 0);
                put(open, text, SpanKind::HtmlTag, 1);
                put(close, end, SpanKind::HtmlTag, 1);
            }
            None => {}
        }
    }
}

/// smart_x: is the quote at `i` a prime? After a digit, and for `'` not
/// before a letter.
fn prime_at(s: &str, i: usize) -> bool {
    let after_digit = s[..i]
        .bytes()
        .next_back()
        .is_some_and(|c| c.is_ascii_digit());
    let before_letter = s[i + 1..].chars().next().is_some_and(char::is_alphabetic);
    after_digit && (s.as_bytes()[i] == b'"' || !before_letter)
}

/// short_subsuperscripts: a lone `^` or `~` that matched nothing, before
/// letters and digits, makes them a superscript or subscript (`x^2`,
/// `H~2`), as MultiMarkdown's.
fn short_subsuperscripts(toks: &mut [Tok], delims: &[Delim]) {
    for i in 0..toks.len().saturating_sub(1) {
        let Tok::Delim(d) = toks[i] else { continue };
        let d = &delims[d];
        if !matches!(d.ch, b'^' | b'~')
            || d.orig != 1
            || d.count != 1
            || !d.closes.is_empty()
            || !d.opens.is_empty()
        {
            continue;
        }
        let Tok::Text(t) = &toks[i + 1] else { continue };
        let n = t.find(|c: char| !c.is_alphanumeric()).unwrap_or(t.len());
        if n == 0 {
            continue;
        }
        let word = Inline::Str(t[..n].into());
        let rest = t[n..].to_owned();
        toks[i] = Tok::Inline(if d.ch == b'^' {
            Inline::Superscript(vec![word])
        } else {
            Inline::Subscript(vec![word])
        });
        toks[i + 1] = Tok::Text(rest);
    }
}

/// A span as markdown makes it: some classes and styles are inlines of their
/// own.
///
/// The clean room's site `span-wrapping`: cleanroom/contracts/span-wrapping.md.
fn span_inline(mut attr: Attr, content: Vec<Inline>) -> Inline {
    #[derive(Clone, Copy)]
    enum Wrap {
        SmallCaps,
        Underline,
    }
    let wrap = |c: &str| match c {
        "smallcaps" => Some(Wrap::SmallCaps),
        "ul" | "underline" => Some(Wrap::Underline),
        _ => None,
    };
    // the common span has none of these: it stays as it is, uncopied
    let style_sc = attr
        .attributes
        .iter()
        .find(|(k, _)| k == "style")
        .is_some_and(|(_, v)| small_caps_style(v));
    if !style_sc && !attr.classes.iter().any(|c| wrap(c).is_some()) {
        return Inline::Span(Box::new(Span { attr, content }));
    }
    let wraps: Vec<Wrap> = attr.classes.iter().filter_map(|c| wrap(c)).collect();
    attr.classes.retain(|c| wrap(c).is_none());
    let mut x = content;
    // the style's small caps innermost, then the classes, the first outermost
    if style_sc {
        // the first `style` decides; then every `style` goes
        attr.attributes.retain(|(k, _)| k != "style");
        x = vec![Inline::SmallCaps(x)];
    }
    for w in wraps.into_iter().rev() {
        x = vec![match w {
            Wrap::SmallCaps => Inline::SmallCaps(x),
            Wrap::Underline => Inline::Underline(x),
        }];
    }
    if attr.identifier.is_empty() && attr.classes.is_empty() && attr.attributes.is_empty() {
        x.pop().expect("one inline, made above")
    } else {
        Inline::Span(Box::new(Span { attr, content: x }))
    }
}

/// Whether a `style` attribute is `font-variant: small-caps` alone: one
/// declaration, empty ones (`;;`) aside, its name and value in any ASCII
/// case, with spaces and tabs (only) around them.
fn small_caps_style(v: &str) -> bool {
    fn trim(s: &str) -> &str {
        s.trim_matches([' ', '\t'])
    }
    let mut decls = v.split(';').map(trim).filter(|d| !d.is_empty());
    let (Some(d), None) = (decls.next(), decls.next()) else {
        return false;
    };
    let mut parts = d.split(':');
    match (parts.next(), parts.next(), parts.next()) {
        (Some(name), Some(value), None) => {
            trim(name).eq_ignore_ascii_case("font-variant")
                && trim(value).eq_ignore_ascii_case("small-caps")
        }
        _ => false,
    }
}

enum Frame {
    Root,
    Fmt(MatchKind),
    Bracket,
}

/// Inlines nest at most this deep; deeper, emphasis and brackets are flat.
/// (The AST is a tree of `Vec`s: walking, writing and dropping it recurse.)
const MAX_INLINE_NESTING: usize = 128;

/// Builds the tree from tokens. In each frame, what the last token made
/// (from `pending` on) is kept apart until the next token comes, so that
/// attributes can still be put on it; then it is melded in.
struct Builder {
    stack: Vec<(Frame, Vec<Inline>, usize)>,
    /// open emphasis and brackets beyond MAX_INLINE_NESTING
    flat: usize,
}

/// The delimiters of a match, as text.
fn delim_text(ch: u8, k: MatchKind) -> String {
    let n = if matches!(k, MatchKind::Strong | MatchKind::Mark)
        || (ch == b'~' && k == MatchKind::Strikeout)
    {
        2
    } else {
        1
    };
    (ch as char).to_string().repeat(n)
}

impl Builder {
    fn top(&mut self) -> &mut (Frame, Vec<Inline>, usize) {
        self.stack.last_mut().expect("the root frame")
    }

    /// Meld the last token's output into what came before.
    fn flush(&mut self) {
        let (_, v, pending) = self.top();
        let p = *pending;
        if p > 0 && p < v.len() {
            let x = v.remove(p);
            if let Some(x) = crate::builder::meld(&mut v[p - 1], x) {
                v.insert(p, x);
            }
        }
        *pending = v.len();
    }

    fn emit_one(&mut self, x: Inline) {
        self.flush();
        self.top().1.push(x);
    }

    fn emit_text(&mut self, t: &str) {
        self.flush();
        crate::builder::text_pieces(&mut self.top().1, t);
    }

    fn emit(&mut self, xs: Vec<Inline>) {
        self.flush();
        self.top().1.extend(xs);
    }

    fn attrs(&mut self, a: &Attributes) {
        let (_, v, pending) = self.top();
        let p = *pending;
        for x in v[p..].iter_mut() {
            let old = std::mem::replace(x, Inline::Space);
            *x = add_inline_attrs(a, old);
        }
    }

    fn open(&mut self, f: Frame) {
        self.flush();
        self.stack.push((f, Vec::new(), 0));
    }

    fn close(&mut self) -> Vec<Inline> {
        self.flush();
        let (_, content, _) = self.stack.pop().expect("a frame to close");
        content
    }

    fn close_fmt(&mut self) {
        self.flush();
        let (frame, content, _) = self.stack.pop().expect("a frame to close");
        let Frame::Fmt(kind) = frame else {
            unreachable!("emphasis closes what it opened")
        };
        let x = match kind {
            MatchKind::Emph => Inline::Emph(content),
            MatchKind::Strong => Inline::Strong(content),
            MatchKind::Strikeout => Inline::Strikeout(content),
            MatchKind::Subscript => Inline::Subscript(content),
            MatchKind::Superscript => Inline::Superscript(content),
            MatchKind::Mark => Inline::Span(Box::new(Span {
                attr: Attr {
                    classes: vec!["mark".into()],
                    ..Attr::default()
                },
                content,
            })),
            MatchKind::SingleQuoted => Inline::Quoted(Box::new(Quoted {
                quote_type: QuoteType::SingleQuote,
                content,
            })),
            MatchKind::DoubleQuoted => Inline::Quoted(Box::new(Quoted {
                quote_type: QuoteType::DoubleQuote,
                content,
            })),
            MatchKind::Literal(c) => {
                let mut x = Inlines::new();
                x.push_str(&(c as char).to_string());
                for i in content {
                    x.push(i);
                }
                x.push_str(&(c as char).to_string());
                self.emit(x.into_vec());
                return;
            }
        };
        self.emit_one(x);
    }
}

/// commonmark-pandoc's `addInlineAttrs`.
fn add_inline_attrs(a: &Attributes, x: Inline) -> Inline {
    match x {
        Inline::Link(mut l) => {
            l.attr = attrs::add_to_attr(a, l.attr);
            Inline::Link(l)
        }
        Inline::Image(mut i) => {
            i.attr = attrs::add_to_attr(a, i.attr);
            Inline::Image(i)
        }
        // (an example's number is text, marked by source_syntax or not)
        Inline::Span(mut s) if !crate::source_syntax::is_example_reference(&s) => {
            s.attr = attrs::add_to_attr(a, s.attr);
            Inline::Span(s)
        }
        Inline::Code(mut c) => {
            c.attr = attrs::add_to_attr(a, c.attr);
            Inline::Code(c)
        }
        x => {
            let mut with = vec![("wrapper".to_owned(), "1".to_owned())];
            with.extend(a.iter().cloned());
            Inline::Span(Box::new(Span {
                attr: attrs::to_attr(&with),
                content: vec![x],
            }))
        }
    }
}

/// Where the last token of commonmark-hs's tokenizer starts in `t`: a run
/// of word characters, a run of spaces, or one character.
fn last_unit_start(t: &str) -> usize {
    let Some(c) = t.chars().next_back() else {
        return 0;
    };
    let mut start = t.len() - c.len_utf8();
    if char_class(Some(c)) == CharClass::Word {
        for d in t[..start].chars().rev() {
            if char_class(Some(d)) != CharClass::Word {
                break;
            }
            start -= d.len_utf8();
        }
    } else if c == ' ' {
        start = t.trim_end_matches(' ').len();
    }
    start
}

/// tex_math_gfm: inline math's text as GitHub writes it, `` $`x`$ ``: the
/// backticks around it gone (if they match and leave something), `\\{` and
/// `\\}` as `\{` and `\}`.
/// Dollar math at `i` (a `$`), as `Parser::math` reads it: the end after
/// its closer, or None (no math, or it does not close).
fn dollar_math_end(b: &[u8], i: usize) -> Option<usize> {
    let display = b.get(i + 1) == Some(&b'$');
    let mut j = i + if display { 2 } else { 1 };
    if !display && matches!(b.get(j), None | Some(b' ' | b'\t' | b'\n' | b'\r')) {
        return None;
    }
    let mut depth = 0usize;
    while j < b.len() {
        match b[j] {
            b'$' if depth == 0 => {
                if !display {
                    return Some(j + 1);
                }
                if b.get(j + 1) == Some(&b'$') {
                    return Some(j + 2);
                }
                j += 1;
            }
            b'\\' => j += 2,
            b'%' => j += b[j..].iter().position(|&c| c == b'\n')? + 1,
            b'{' if depth < 1000 => {
                depth += 1;
                j += 1;
            }
            b'{' => return None,
            b'}' if depth == 0 => return None,
            b'}' => {
                depth -= 1;
                j += 1;
            }
            _ => j += 1,
        }
    }
    None
}

fn gfm_inline_math(text: &str) -> String {
    let t = text.replace("\\\\{", "\\{").replace("\\\\}", "\\}");
    let ticks = t.len() - t.trim_start_matches('`').len();
    if ticks > 0
        && let Some(mid) = t[ticks..].strip_suffix(&t[..ticks])
        && !mid.is_empty()
        && !mid.ends_with('`')
    {
        return mid.to_owned();
    }
    t
}

/// Where the first space, tab or line ending at or after `from` is (the
/// end if none), from a table made on the first call.
fn next_space(table: &mut Option<Vec<usize>>, b: &[u8], from: usize) -> usize {
    let t = table.get_or_insert_with(|| {
        let mut t = vec![b.len(); b.len() + 1];
        for i in (0..b.len()).rev() {
            t[i] = if matches!(b[i], b' ' | b'\t' | b'\n') {
                i
            } else {
                t[i + 1]
            };
        }
        t
    });
    t[from.min(b.len())]
}

fn skip_ws(b: &[u8], mut i: usize) -> usize {
    while i < b.len() && matches!(b[i], b' ' | b'\t' | b'\n' | b'\r') {
        i += 1;
    }
    i
}

//! Extensions, named as pandoc names them, and formats (`commonmark_x+smart`).

use std::fmt;

/// An extension, as pandoc names it: one of the 30 of pandoc's commonmark
/// readers, or of the 74 of its markdown reader (pfm's), plus pfm's own
/// `table_width_attributes`, `grid_tables_x`, `table_captions_x`,
/// `smart_x`, `escaped_spaces` (on by default), `source_syntax` and `table_syntax`
/// (off).
///
/// `escaped_spaces` (pfm only, on by default; Kolen, 2026-12-19): `\ `
/// is a no-break space, as pandoc's markdown and djot read it, in text
/// only (not in a destination, a title or an attribute); CommonMark's
/// other escapes stay. Off, `\ ` is a backslash and a space, as
/// commonmark_x reads it. all_symbols_escapable reads it so too.
///
/// `table_syntax` (pfm only, off by default; DESIGN.md, "The source's
/// table syntax"): the reader gives each pipe or grid table the attribute
/// `table-syntax=pipe` or `table-syntax=grid` (as pandoc's sourcepos gives
/// `data-pos`), and the pfm writer keeps a `grid` table a grid table where
/// it would fit a pipe table; it never writes the attribute. A formatter
/// turns it on in both, so that a table keeps the syntax it was typed in.
///
/// `source_syntax` (pfm only, off by default; DESIGN.md, "The source's
/// labels"): the reader records as attributes what the AST has no place
/// for, a note's label and where it was defined, a reference link's label,
/// an example's, and an identifier typed though it is the automatic one,
/// and the pfm writer writes them so again; it never writes the
/// attributes. For a formatter, as `table_syntax`.
/// [`remove_source_marks`](crate::remove_source_marks) takes both
/// extensions' attributes off.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
#[non_exhaustive]
pub enum Extension {
    Abbreviations,
    Alerts,
    AllSymbolsEscapable,
    AngleBracketsEscapable,
    AsciiIdentifiers,
    Attributes,
    AutoIdentifiers,
    AutolinkBareUris,
    BacktickCodeBlocks,
    BlankBeforeBlockquote,
    BlankBeforeHeader,
    BracketedSpans,
    Citations,
    DefinitionLists,
    EastAsianLineBreaks,
    Emoji,
    EscapedLineBreaks,
    EscapedSpaces,
    ExampleLists,
    FancyLists,
    FencedCodeAttributes,
    FencedCodeBlocks,
    FencedDivs,
    Footnotes,
    FourSpaceRule,
    GfmAutoIdentifiers,
    GridTables,
    GridTablesX,
    Gutenberg,
    HardLineBreaks,
    HeaderAttributes,
    IgnoreLineBreaks,
    ImplicitFigures,
    ImplicitHeaderReferences,
    InlineCodeAttributes,
    InlineNotes,
    IntrawordUnderscores,
    LatexMacros,
    LineBlocks,
    LinkAttributes,
    ListsWithoutPrecedingBlankline,
    LiterateHaskell,
    Mark,
    MarkdownAttribute,
    MarkdownInHtmlBlocks,
    MmdHeaderIdentifiers,
    MmdLinkAttributes,
    MmdTitleBlock,
    MultilineTables,
    NativeDivs,
    NativeSpans,
    OldDashes,
    PandocTitleBlock,
    PipeTables,
    RawAttribute,
    RawHtml,
    RawTex,
    RebaseRelativePaths,
    ShortSubsuperscripts,
    ShortcutReferenceLinks,
    SimpleTables,
    Smart,
    SmartX,
    SourceSyntax,
    Sourcepos,
    SpaceInAtxHeader,
    SpacedReferenceLinks,
    Startnum,
    Strikeout,
    Subscript,
    Superscript,
    TableAttributes,
    TableCaptions,
    TableCaptionsX,
    TableSyntax,
    TableWidthAttributes,
    TaskLists,
    TexMathDollars,
    TexMathDoubleBackslash,
    TexMathGfm,
    TexMathSingleBackslash,
    WikilinksTitleAfterPipe,
    WikilinksTitleBeforePipe,
    YamlMetadataBlock,
}

use Extension::*;

/// (extension, name, a commonmark extension, a markdown (pfm) extension)
const ALL: [(Extension, &str, bool, bool); 84] = [
    (Abbreviations, "abbreviations", false, true),
    (Alerts, "alerts", true, true),
    (AllSymbolsEscapable, "all_symbols_escapable", false, true),
    (
        AngleBracketsEscapable,
        "angle_brackets_escapable",
        false,
        true,
    ),
    (AsciiIdentifiers, "ascii_identifiers", true, true),
    (Attributes, "attributes", true, true),
    (AutoIdentifiers, "auto_identifiers", false, true),
    (AutolinkBareUris, "autolink_bare_uris", true, true),
    (BacktickCodeBlocks, "backtick_code_blocks", false, true),
    (
        BlankBeforeBlockquote,
        "blank_before_blockquote",
        false,
        true,
    ),
    (BlankBeforeHeader, "blank_before_header", false, true),
    (BracketedSpans, "bracketed_spans", true, true),
    (Citations, "citations", false, true),
    (DefinitionLists, "definition_lists", true, true),
    (EastAsianLineBreaks, "east_asian_line_breaks", true, true),
    (Emoji, "emoji", true, true),
    (EscapedLineBreaks, "escaped_line_breaks", false, true),
    (EscapedSpaces, "escaped_spaces", false, true),
    (ExampleLists, "example_lists", false, true),
    (FancyLists, "fancy_lists", true, true),
    (FencedCodeAttributes, "fenced_code_attributes", false, true),
    (FencedCodeBlocks, "fenced_code_blocks", false, true),
    (FencedDivs, "fenced_divs", true, true),
    (Footnotes, "footnotes", true, true),
    (FourSpaceRule, "four_space_rule", false, true),
    (GfmAutoIdentifiers, "gfm_auto_identifiers", true, true),
    (GridTables, "grid_tables", false, true),
    (GridTablesX, "grid_tables_x", false, true),
    (Gutenberg, "gutenberg", false, true),
    (HardLineBreaks, "hard_line_breaks", true, true),
    (HeaderAttributes, "header_attributes", false, true),
    (IgnoreLineBreaks, "ignore_line_breaks", false, true),
    (ImplicitFigures, "implicit_figures", true, true),
    (
        ImplicitHeaderReferences,
        "implicit_header_references",
        true,
        true,
    ),
    (InlineCodeAttributes, "inline_code_attributes", false, true),
    (InlineNotes, "inline_notes", false, true),
    (IntrawordUnderscores, "intraword_underscores", false, true),
    (LatexMacros, "latex_macros", false, true),
    (LineBlocks, "line_blocks", false, true),
    (LinkAttributes, "link_attributes", false, true),
    (
        ListsWithoutPrecedingBlankline,
        "lists_without_preceding_blankline",
        false,
        true,
    ),
    (LiterateHaskell, "literate_haskell", false, true),
    (Mark, "mark", false, true),
    (MarkdownAttribute, "markdown_attribute", false, true),
    (MarkdownInHtmlBlocks, "markdown_in_html_blocks", false, true),
    (MmdHeaderIdentifiers, "mmd_header_identifiers", false, true),
    (MmdLinkAttributes, "mmd_link_attributes", false, true),
    (MmdTitleBlock, "mmd_title_block", false, true),
    (MultilineTables, "multiline_tables", false, true),
    (NativeDivs, "native_divs", false, true),
    (NativeSpans, "native_spans", false, true),
    (OldDashes, "old_dashes", false, true),
    (PandocTitleBlock, "pandoc_title_block", false, true),
    (PipeTables, "pipe_tables", true, true),
    (RawAttribute, "raw_attribute", true, true),
    (RawHtml, "raw_html", true, true),
    (RawTex, "raw_tex", false, true),
    (RebaseRelativePaths, "rebase_relative_paths", true, true),
    (ShortSubsuperscripts, "short_subsuperscripts", false, true),
    (
        ShortcutReferenceLinks,
        "shortcut_reference_links",
        false,
        true,
    ),
    (SimpleTables, "simple_tables", false, true),
    (Smart, "smart", true, true),
    (SmartX, "smart_x", false, true),
    (SourceSyntax, "source_syntax", false, true),
    (Sourcepos, "sourcepos", true, false),
    (SpaceInAtxHeader, "space_in_atx_header", false, true),
    (SpacedReferenceLinks, "spaced_reference_links", false, true),
    (Startnum, "startnum", false, true),
    (Strikeout, "strikeout", true, true),
    (Subscript, "subscript", true, true),
    (Superscript, "superscript", true, true),
    (TableAttributes, "table_attributes", false, true),
    (TableCaptions, "table_captions", false, true),
    (TableCaptionsX, "table_captions_x", false, true),
    (TableSyntax, "table_syntax", false, true),
    (TableWidthAttributes, "table_width_attributes", false, true),
    (TaskLists, "task_lists", true, true),
    (TexMathDollars, "tex_math_dollars", true, true),
    (
        TexMathDoubleBackslash,
        "tex_math_double_backslash",
        false,
        true,
    ),
    (TexMathGfm, "tex_math_gfm", true, false),
    (
        TexMathSingleBackslash,
        "tex_math_single_backslash",
        false,
        true,
    ),
    (
        WikilinksTitleAfterPipe,
        "wikilinks_title_after_pipe",
        true,
        true,
    ),
    (
        WikilinksTitleBeforePipe,
        "wikilinks_title_before_pipe",
        true,
        true,
    ),
    (YamlMetadataBlock, "yaml_metadata_block", true, true),
];

impl Extension {
    /// pandoc's name for it.
    pub fn name(self) -> &'static str {
        ALL[self as usize].1
    }

    /// The extension pandoc calls `name`.
    pub fn from_name(name: &str) -> Option<Extension> {
        ALL.iter().find(|x| x.1 == name).map(|x| x.0)
    }

    /// Every extension, in pandoc's (alphabetical) order.
    pub fn all() -> impl Iterator<Item = Extension> {
        ALL.iter().map(|x| x.0)
    }

    /// pandoc's commonmark, commonmark_x and gfm accept it.
    pub fn for_commonmark(self) -> bool {
        ALL[self as usize].2
    }

    /// pandoc's markdown, and so pfm, accepts it.
    pub fn for_markdown(self) -> bool {
        ALL[self as usize].3
    }
}

/// A set of extensions.
///
/// It also knows the dialect: CommonMark's (`commonmark`, `commonmark_x`,
/// `gfm`) or pfm's (pandoc's markdown on CommonMark). Where an extension
/// reads differently in pandoc's markdown, pfm reads it as markdown does.
#[derive(Clone, Copy, Default, PartialEq, Eq, Hash)]
pub struct Extensions {
    bits: u128,
    pfm: bool,
}

impl Extensions {
    pub const fn empty() -> Self {
        Extensions {
            bits: 0,
            pfm: false,
        }
    }

    pub const fn of(list: &[Extension]) -> Self {
        let mut bits = 0u128;
        let mut i = 0;
        while i < list.len() {
            bits |= 1 << list[i] as u8;
            i += 1;
        }
        Extensions { bits, pfm: false }
    }

    /// The same extensions, in pfm's dialect.
    pub const fn pfm(self) -> Self {
        Extensions {
            bits: self.bits,
            pfm: true,
        }
    }

    /// pfm's dialect (pandoc's markdown), not CommonMark's.
    #[inline]
    pub const fn is_pfm(self) -> bool {
        self.pfm
    }

    /// pandoc's `commonmark`: CommonMark with raw HTML.
    pub const COMMONMARK: Extensions = Extensions::of(&[RawHtml]);

    /// pandoc's `commonmark_x`: CommonMark with most of pandoc's extensions.
    pub const COMMONMARK_X: Extensions = Extensions::of(&[
        Alerts,
        Attributes,
        BracketedSpans,
        DefinitionLists,
        Emoji,
        FancyLists,
        FencedDivs,
        Footnotes,
        GfmAutoIdentifiers,
        ImplicitHeaderReferences,
        PipeTables,
        RawAttribute,
        RawHtml,
        Smart,
        Strikeout,
        Subscript,
        Superscript,
        TaskLists,
        TexMathDollars,
        YamlMetadataBlock,
    ]);

    /// `pfm`: pandoc's `commonmark_x` (its defaults: alerts, attributes,
    /// emoji, task lists...) plus pandoc's `markdown`'s extensions that
    /// commonmark_x lacks, with markdown's defaults for them (citations, raw
    /// TeX, grid tables, line blocks, example lists, native divs and spans,
    /// implicit figures, pandoc's identifiers...); the dialect is
    /// commonmark_x's (lists_without_preceding_blankline on,
    /// blank_before_header, blank_before_blockquote and
    /// all_symbols_escapable off: switches back to markdown's), but for two
    /// readings of a backslash kept from markdown: `\ ` a no-break space
    /// (escaped_spaces) and a backslash at a paragraph's or a heading's
    /// end a line break (escaped_line_breaks). Tables:
    /// simple and multiline ones aren't read, widths come from a `widths`
    /// attribute (table_width_attributes), and grid tables and captions hold
    /// the rest of the table AST (grid_tables_x, table_captions_x); smart_x
    /// makes primes after digits. pfm's own source_syntax and table_syntax
    /// are off.
    pub const PFM: Extensions = Extensions::of(&[
        Alerts,
        Attributes,
        AutoIdentifiers,
        BacktickCodeBlocks,
        BracketedSpans,
        Citations,
        DefinitionLists,
        Emoji,
        EscapedLineBreaks,
        EscapedSpaces,
        ExampleLists,
        FancyLists,
        FencedCodeAttributes,
        FencedCodeBlocks,
        FencedDivs,
        Footnotes,
        GridTables,
        GridTablesX,
        HeaderAttributes,
        ImplicitFigures,
        ImplicitHeaderReferences,
        InlineCodeAttributes,
        InlineNotes,
        IntrawordUnderscores,
        LatexMacros,
        LineBlocks,
        LinkAttributes,
        ListsWithoutPrecedingBlankline,
        MarkdownInHtmlBlocks,
        NativeDivs,
        NativeSpans,
        PandocTitleBlock,
        PipeTables,
        RawAttribute,
        RawHtml,
        RawTex,
        ShortcutReferenceLinks,
        Smart,
        SmartX,
        SpaceInAtxHeader,
        Startnum,
        Strikeout,
        Subscript,
        Superscript,
        TableAttributes,
        TableCaptions,
        TableCaptionsX,
        TableWidthAttributes,
        TaskLists,
        TexMathDollars,
        YamlMetadataBlock,
    ])
    .pfm();

    /// pandoc's `gfm`: GitHub-flavored markdown.
    pub const GFM: Extensions = Extensions::of(&[
        Alerts,
        AutolinkBareUris,
        Emoji,
        Footnotes,
        GfmAutoIdentifiers,
        PipeTables,
        RawHtml,
        Strikeout,
        TaskLists,
        TexMathDollars,
        TexMathGfm,
        YamlMetadataBlock,
    ]);

    #[inline]
    pub const fn has(self, e: Extension) -> bool {
        self.bits & (1 << e as u8) != 0
    }

    /// `\ ` is a no-break space (escaped_spaces, or all_symbols_escapable),
    /// at a block's end too.
    #[inline]
    pub const fn escapes_space(self) -> bool {
        self.has(EscapedSpaces) || self.has(AllSymbolsEscapable)
    }

    /// A backslash at the end of a paragraph's or a heading's text is a
    /// line break (escaped_line_breaks in pfm, as pandoc's markdown reads
    /// it; Kolen, 2026-12-19). Off, and in the CommonMark flavours, it is
    /// a backslash, as commonmark_x reads it.
    #[inline]
    pub const fn final_backslash_breaks(self) -> bool {
        self.pfm && self.has(EscapedLineBreaks)
    }

    /// The same set, with `e` on. A `const fn`, so that sets can be
    /// constants: `const X: Extensions = Extensions::GFM.with(Extension::Smart);`.
    pub const fn with(self, e: Extension) -> Self {
        Extensions {
            bits: self.bits | (1 << e as u8),
            pfm: self.pfm,
        }
    }

    /// The same set, with `e` off.
    pub const fn without(self, e: Extension) -> Self {
        Extensions {
            bits: self.bits & !(1 << e as u8),
            pfm: self.pfm,
        }
    }

    pub fn iter(self) -> impl Iterator<Item = Extension> {
        Extension::all().filter(move |e| self.has(*e))
    }

    /// Parse a pandoc format with extensions: `commonmark`, `commonmark_x`,
    /// `gfm` or `pfm`, each followed by any number of `+ext` or `-ext`. As
    /// pandoc, a format refuses an extension it doesn't have (`pfm` has
    /// markdown's 74 and its own 5, the others commonmark's 30). Also
    /// `"gfm+smart".parse::<Extensions>()`.
    pub fn from_format(format: &str) -> Result<Extensions, FormatError> {
        let end = format.find(['+', '-']).unwrap_or(format.len());
        let (base, mut rest) = format.split_at(end);
        let mut exts = match base {
            "commonmark" => Extensions::COMMONMARK,
            "commonmark_x" => Extensions::COMMONMARK_X,
            "gfm" => Extensions::GFM,
            "pfm" => Extensions::PFM,
            _ => return Err(FormatError::UnknownFormat(base.to_owned())),
        };
        while !rest.is_empty() {
            let on = rest.starts_with('+');
            rest = &rest[1..];
            let end = rest.find(['+', '-']).unwrap_or(rest.len());
            let name = &rest[..end];
            rest = &rest[end..];
            let e = Extension::from_name(name)
                .filter(|e| {
                    if exts.pfm {
                        e.for_markdown()
                    } else {
                        e.for_commonmark()
                    }
                })
                .ok_or_else(|| FormatError::UnknownExtension(name.to_owned()))?;
            if on && matches!(e, SimpleTables | MultilineTables) {
                return Err(FormatError::Unsupported(name.to_owned()));
            }
            exts = if on { exts.with(e) } else { exts.without(e) };
        }
        Ok(exts)
    }
}

impl std::str::FromStr for Extensions {
    type Err = FormatError;

    /// As [`Extensions::from_format`].
    fn from_str(format: &str) -> Result<Self, FormatError> {
        Extensions::from_format(format)
    }
}

impl fmt::Display for Extension {
    /// pandoc's name for it.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.name())
    }
}

impl std::str::FromStr for Extension {
    type Err = FormatError;

    /// The extension pandoc calls `name` (as [`Extension::from_name`]).
    fn from_str(name: &str) -> Result<Self, FormatError> {
        Extension::from_name(name).ok_or_else(|| FormatError::UnknownExtension(name.to_owned()))
    }
}

impl fmt::Debug for Extensions {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_set()
            .entries(self.iter().map(Extension::name))
            .entries(self.pfm.then_some("(pfm)"))
            .finish()
    }
}

/// Why a format string was refused.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum FormatError {
    UnknownFormat(String),
    UnknownExtension(String),
    /// an extension pfm knows by name but doesn't read (simple and
    /// multiline tables); turning it off is accepted
    Unsupported(String),
}

impl fmt::Display for FormatError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FormatError::UnknownFormat(s) => {
                write!(
                    f,
                    "unknown format {s:?} (commonmark, commonmark_x, gfm or pfm)"
                )
            }
            FormatError::UnknownExtension(s) => write!(f, "unknown extension {s:?}"),
            FormatError::Unsupported(s) => write!(
                f,
                "extension {s:?} is not supported: convert those tables to pipe or grid tables"
            ),
        }
    }
}

impl std::error::Error for FormatError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats() {
        let x = Extensions::from_format("commonmark_x-smart+autolink_bare_uris").unwrap();
        assert!(!x.has(Smart));
        assert!(x.has(AutolinkBareUris));
        assert!(x.has(PipeTables));
        assert_eq!(
            Extensions::from_format("commonmark"),
            Ok(Extensions::COMMONMARK)
        );
        assert!(Extensions::from_format("markdown").is_err());
        assert!(Extensions::from_format("gfm+nope").is_err());
        assert!(Extensions::from_format("commonmark+citations").is_err());
        assert!(Extensions::from_format("pfm-attributes").is_ok());
        assert!(Extensions::from_format("pfm+sourcepos").is_err());
        let p = Extensions::from_format("pfm-citations+mark").unwrap();
        assert!(p.is_pfm() && !p.has(Citations) && p.has(Mark) && p.has(Smart));
        assert_eq!(Extension::all().filter(|e| e.for_markdown()).count(), 82);
        assert_eq!(Extension::all().filter(|e| e.for_commonmark()).count(), 30);
        assert_eq!(Extensions::PFM.iter().count(), 51);
        assert!(Extensions::from_format("pfm-simple_tables-multiline_tables").is_ok());
        assert_eq!(
            Extensions::from_format("pfm+simple_tables"),
            Err(FormatError::Unsupported("simple_tables".into()))
        );
        assert!(Extensions::from_format("commonmark+table_width_attributes").is_err());
        assert!(Extensions::from_format("commonmark_x+grid_tables_x").is_err());
        // source_syntax and table_syntax: pfm's, off by default
        assert!(!Extensions::PFM.has(SourceSyntax));
        assert!(
            Extensions::from_format("pfm+source_syntax")
                .unwrap()
                .has(SourceSyntax)
        );
        assert!(Extensions::from_format("commonmark_x+source_syntax").is_err());
        assert!(!Extensions::PFM.has(TableSyntax));
        assert!(
            Extensions::from_format("pfm+table_syntax")
                .unwrap()
                .has(TableSyntax)
        );
        assert!(Extensions::from_format("commonmark_x+table_syntax").is_err());
        assert!(Extensions::from_format("gfm+table_syntax").is_err());
        for e in Extension::all() {
            assert_eq!(Extension::from_name(e.name()), Some(e));
            assert_eq!(e.to_string().parse::<Extension>(), Ok(e));
        }
        assert_eq!("gfm-emoji".parse(), Extensions::from_format("gfm-emoji"));
        assert!("nope".parse::<Extension>().is_err());
        // sets can be constants
        const X: Extensions = Extensions::GFM.with(Smart).without(Emoji);
        assert!(X.has(Smart) && !X.has(Emoji) && !X.is_pfm());
    }
}

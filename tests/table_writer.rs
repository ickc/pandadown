//! Tables through the CommonMark flavours' markdown writers (DESIGN.md,
//! "Tables in the CommonMark flavours"): each case of
//! tests/table_writer.json (made by scripts/gen_table_writer.py from
//! tests/data/table_writer.txt) is pandoc's AST and what pandoc's
//! commonmark, commonmark_x, gfm, gfm-raw_html and commonmark-raw_html
//! writers write for it. pandadown must write a table as pandoc does: a
//! pipe table where pandoc writes one (read back, the same AST as pandoc's
//! text; the text itself is pandadown's style), an HTML table where pandoc
//! writes one (the same text, but for where lines break). What is written
//! otherwise on purpose is listed in `DELIBERATE`, with why, and pinned in
//! the tests after it. Every text written is a fixed point.

use std::fs;
use std::path::Path;

use pandadown::panir::{self, Block, Pandoc};
use pandadown::{Extension, Extensions};
use serde::Deserialize;

#[derive(Deserialize)]
struct Cases {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    ast: serde_json::Value,
    pandoc: std::collections::BTreeMap<String, String>,
}

fn cases() -> Vec<(String, Pandoc, std::collections::BTreeMap<String, String>)> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/table_writer.json");
    let c: Cases = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    c.cases
        .into_iter()
        .map(|c| {
            let doc = serde_json::from_value(c.ast)
                .unwrap_or_else(|e| panic!("{}: pandoc's JSON: {e}", c.name));
            (c.name, doc, c.pandoc)
        })
        .collect()
}

const FORMATS: [&str; 5] = [
    "commonmark",
    "commonmark_x",
    "gfm",
    "gfm-raw_html",
    "commonmark-raw_html",
];

/// Written otherwise than pandoc on purpose: (case, format, why).
const DELIBERATE: &[(&str, &str, &str)] = &[
    // a caption of several blocks: its blocks (pandoc joins them into one
    // paragraph, with line breaks)
    ("caption-blocks", "commonmark_x", "caption's blocks"),
    ("caption-blocks", "gfm", "caption's blocks"),
    ("caption-blocks", "gfm-raw_html", "caption's blocks"),
    // a line break in a note in a cell: the note is written after the
    // table, so the pipe table holds it (pandoc writes HTML)
    ("note-with-line-break", "commonmark_x", "note's line break"),
    ("note-with-line-break", "gfm", "note's line break"),
    // a `|` in code in a cell: escaped (pandoc's is not, and its text is
    // then no table: a row of three cells over a divider of two)
    ("pipes-in-cells", "commonmark_x", "`|` in code escaped"),
    ("pipes-in-cells", "gfm", "`|` in code escaped"),
    ("pipes-in-cells", "gfm-raw_html", "`|` in code escaped"),
    // the table's attributes: pandoc writes them after the caption's text
    // (`Cap {#t}`, which reads back as text); pandadown's commonmark_x
    // before the table, the others not
    (
        "everything-lost",
        "commonmark_x",
        "attributes not in the caption",
    ),
    ("everything-lost", "gfm", "attributes not in the caption"),
    (
        "everything-lost",
        "gfm-raw_html",
        "attributes not in the caption",
    ),
];

fn ext(fmt: &str) -> Extensions {
    Extensions::from_format(fmt).unwrap()
}

/// Runs of spaces and line endings as one space: pandoc's HTML writer
/// breaks lines at 72 columns, pandadown's keeps the AST's soft breaks
/// (DESIGN.md, "The HTML writer on any AST").
fn spaced(s: &str) -> String {
    s.split([' ', '\n'])
        .filter(|w| !w.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The AST with tables' widths and identifiers taken out (pandadown's
/// commonmark_x writes `{#id}` before a pipe table, pandoc does not).
fn plain(mut doc: Pandoc) -> Pandoc {
    struct V;
    impl panir::VisitMut for V {
        fn visit_block(&mut self, b: &mut Block) {
            if let Block::Table(t) = b {
                t.attr.identifier = Default::default();
                for c in &mut t.col_specs {
                    c.width = panir::ColWidth::ColWidthDefault;
                }
            }
            panir::walk_block(self, b);
        }
    }
    panir::VisitMut::visit_pandoc(&mut V, &mut doc);
    doc
}

fn table_ids(doc: &Pandoc) -> Vec<String> {
    struct V(Vec<String>);
    impl panir::Visit for V {
        fn visit_block(&mut self, b: &Block) {
            if let Block::Table(t) = b {
                self.0.push(t.attr.identifier.to_string());
            }
            panir::walk_block_ref(self, b);
        }
    }
    let mut v = V(Vec::new());
    panir::Visit::visit_pandoc(&mut v, doc);
    v.0
}

/// What the format cannot write at all (raw HTML without raw_html, notes
/// without footnotes, math without math) is not a table's matter: the
/// writer writes it as text, escaped generously, which reads back as other
/// text (DESIGN.md, "The markdown writer": not representable).
fn representable(doc: &Pandoc, e: Extensions) -> bool {
    !((has_raw_html(doc) && !e.has(Extension::RawHtml))
        || (has_notes(doc) && !e.has(Extension::Footnotes))
        || (has(doc, |x| matches!(x, panir::Inline::Math(_))) && !e.has(Extension::TexMathDollars)))
}

fn has_table(doc: &Pandoc) -> bool {
    struct V(bool);
    impl panir::Visit for V {
        fn visit_block(&mut self, b: &Block) {
            self.0 |= matches!(b, Block::Table(_));
            panir::walk_block_ref(self, b);
        }
    }
    let mut v = V(false);
    panir::Visit::visit_pandoc(&mut v, doc);
    v.0
}

fn has_notes(doc: &Pandoc) -> bool {
    has(doc, |x| matches!(x, panir::Inline::Note(_)))
}

/// Raw HTML, which a format without raw_html cannot write.
fn has_raw_html(doc: &Pandoc) -> bool {
    struct V(bool);
    impl panir::Visit for V {
        fn visit_block(&mut self, b: &Block) {
            self.0 |= matches!(b, Block::RawBlock(r) if r.format == "html");
            panir::walk_block_ref(self, b);
        }
        fn visit_inline(&mut self, x: &panir::Inline) {
            self.0 |= matches!(x, panir::Inline::RawInline(r) if r.format == "html");
            panir::walk_inline_ref(self, x);
        }
    }
    let mut v = V(false);
    panir::Visit::visit_pandoc(&mut v, doc);
    v.0
}

fn has(doc: &Pandoc, f: fn(&panir::Inline) -> bool) -> bool {
    struct V(bool, fn(&panir::Inline) -> bool);
    impl panir::Visit for V {
        fn visit_inline(&mut self, x: &panir::Inline) {
            self.0 |= (self.1)(x);
            panir::walk_inline_ref(self, x);
        }
    }
    let mut v = V(false, f);
    panir::Visit::visit_pandoc(&mut v, doc);
    v.0
}

/// How the text writes its tables: HTML, pandoc's `[TABLE]`, or pipes.
fn kind(text: &str) -> &'static str {
    if text.contains("[TABLE]") {
        "[TABLE]"
    } else if text.contains("<table") {
        "html"
    } else {
        "pipe"
    }
}

#[test]
fn tables_as_pandoc_writes_them() {
    let mut wrong = Vec::new();
    let mut deliberate_seen = 0;
    for (name, doc, pandoc) in cases() {
        for fmt in FORMATS {
            let e = ext(fmt);
            if !representable(&doc, e) {
                continue;
            }
            let ours = pandadown::to_markdown(&doc, e);
            let theirs = &pandoc[fmt];
            let id = format!("{name} {fmt}");
            // a fixed point
            let again = pandadown::to_markdown(&pandadown::parse(&ours, e), e);
            if again != ours {
                wrong.push(format!(
                    "{id}: written again otherwise\n{ours}-- again\n{again}"
                ));
            }
            // and wrapped (20 columns: the text table is filled)
            let layout = pandadown::WriteOptions {
                wrap: pandadown::Wrap::Auto,
                columns: 20,
            };
            let wrapped = pandadown::to_markdown_with(&doc, e, &layout);
            let again = pandadown::to_markdown_with(&pandadown::parse(&wrapped, e), e, &layout);
            if again != wrapped {
                wrong.push(format!(
                    "{id}: wrapped, written again otherwise\n{wrapped}-- again\n{again}"
                ));
            }
            let same = match (kind(theirs), kind(&ours)) {
                // without raw_html pandoc writes `[TABLE]`; pandadown the
                // table flattened into a pipe table (text, without
                // pipe_tables), which keeps the cells' text
                ("[TABLE]", k) => {
                    if k != "pipe" || !ours.contains("| ") {
                        wrong.push(format!("{id}: not a pipe table for [TABLE]\n{ours}"));
                    }
                    continue;
                }
                ("html", "html") => spaced(theirs) == spaced(&ours),
                ("pipe", "pipe") => {
                    let a = pandadown::parse(&ours, e);
                    let b = pandadown::parse(theirs, e);
                    if fmt == "commonmark_x" && table_ids(&a) != table_ids(&doc) {
                        wrong.push(format!("{id}: the table's identifier lost\n{ours}"));
                    }
                    plain(a) == plain(b)
                }
                _ => false,
            };
            let listed = DELIBERATE.iter().any(|(n, f, _)| *n == name && *f == fmt);
            match (same, listed) {
                (true, true) => wrong.push(format!("{id}: listed as deliberate, but pandoc's")),
                (false, false) => wrong.push(format!(
                    "{id}: differs from pandoc\n{ours}-- pandoc\n{theirs}"
                )),
                (false, true) => deliberate_seen += 1,
                (true, false) => {}
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n\n"));
    assert_eq!(deliberate_seen, DELIBERATE.len());
}

fn case(name: &str) -> Pandoc {
    cases()
        .into_iter()
        .find(|c| c.0 == name)
        .unwrap_or_else(|| panic!("no case {name}"))
        .1
}

/// The deliberate differences, pinned.
#[test]
fn deliberate() {
    // a caption of several blocks: its blocks after the table
    assert_eq!(
        pandadown::to_markdown(&case("caption-blocks"), ext("gfm")),
        "| a |\n|---|\n| x |\n\none\n\ntwo\n"
    );
    // a note's line break: the pipe table holds the table (the note is
    // written after it)
    assert_eq!(
        pandadown::to_markdown(&case("note-with-line-break"), ext("gfm")),
        "| a     |\n|-------|\n| x[^1] |\n\n[^1]: a\\\n    b\n"
    );
    // commonmark_x: the table's identifier before it (pandoc drops it;
    // both read it back)
    assert_eq!(
        pandadown::to_markdown(&case("table-id"), ext("commonmark_x")),
        "{#t}\n| a | b |\n|---|---|\n| 1 | 2 |\n"
    );
    // without raw_html (pandoc: `[TABLE]`): the table flattened into a
    // pipe table, line breaks as spaces, merged cells one cell
    assert_eq!(
        pandadown::to_markdown(&case("line-break"), ext("gfm-raw_html")),
        "| a   | b |\n|-----|---|\n| 1 x | 2 |\n"
    );
    assert_eq!(
        pandadown::to_markdown(&case("colspan"), ext("gfm-raw_html")),
        "| a | b |\n|---|---|\n| 1 |   |\n| 3 | 4 |\n"
    );
    // plain commonmark without raw_html: the same, as text (a `|` at a
    // line's start means nothing there, and is not escaped)
    let text = pandadown::to_markdown(&case("two-paragraphs"), ext("commonmark-raw_html"));
    assert_eq!(text, "| a | b |\n|---|---|\n| 1 x | 2 |\n");
    // the HTML's lines break where the AST's soft breaks are, not at 72
    // columns as pandoc's
    let text = pandadown::to_markdown(&case("notes-in-html"), ext("gfm"));
    assert!(
        text.contains(
            "<a href=\"#fn1\" class=\"footnote-ref\" id=\"fnref1\" role=\"doc-noteref\">"
        )
    );
}

/// A hard line break in a cell (gfm without raw_html) split the row: now a
/// space. Later head rows and the caption were dropped: now body rows and
/// a paragraph after the table, as pandoc writes them.
#[test]
fn flattened() {
    assert_eq!(
        pandadown::to_markdown(&case("everything-lost"), ext("gfm")),
        "| a | b |\n|---|---|\n| c | d |\n| 1 | 2 |\n| 3 | 4 |\n| f | g |\n\nCap\n"
    );
    assert_eq!(
        pandadown::to_markdown(&case("soft-break"), ext("gfm")),
        "| a   | b |\n|-----|---|\n| x y | p |\n"
    );
}

/// A blank line in the HTML (a code block's) is written `&#10;`, so that
/// the HTML block goes on; read back, it is one raw HTML block.
#[test]
fn html_blank_lines() {
    for fmt in ["commonmark", "commonmark_x", "gfm"] {
        let text = pandadown::to_markdown(&case("code-blank-lines"), ext(fmt));
        assert!(
            text.contains("<pre><code>\n&#10;a\n&#10;b\n&#10;\n&#10;c\n  &#10;d\n</code></pre>"),
            "{text}"
        );
        let doc = pandadown::parse(&text, ext(fmt));
        assert!(
            matches!(doc.blocks.as_slice(), [Block::RawBlock(r)] if r.format == "html"),
            "{fmt}: {:?}",
            doc.blocks
        );
    }
}

/// Random tables (pfm's grid tables of the table model's generator:
/// merged cells, cells of several blocks, heads, bodies, feet, attributes)
/// through every CommonMark flavour: each text is a fixed point.
#[path = "common/random_table.rs"]
#[allow(dead_code)]
mod random_table;

#[test]
fn random_tables_fixed_point() {
    let n: usize = std::env::var("PANDADOWN_RANDOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2000);
    let mut rng = random_table::Rng(0x9e37_79b9_7f4a_7c15);
    let mut bad = Vec::new();
    let mut checked = 0;
    for _ in 0..n {
        let t = random_table::random_table(&mut rng);
        // (its prefix: a block quote's or an item's, before its first line)
        let grid = format!("{}{}", t.prefix, t.to_grid());
        let doc = pandadown::parse(&grid, random_table::pfm());
        // (a table the generator draws wrong is a paragraph)
        if !has_table(&doc) {
            continue;
        }
        for fmt in FORMATS {
            let e = ext(fmt);
            if !representable(&doc, e) {
                continue;
            }
            checked += 1;
            let ours = pandadown::to_markdown(&doc, e);
            let again = pandadown::to_markdown(&pandadown::parse(&ours, e), e);
            if again != ours {
                bad.push(format!(
                    "== {fmt}\n{grid}-- written\n{ours}-- again\n{again}"
                ));
            }
            let layout = pandadown::WriteOptions {
                wrap: pandadown::Wrap::Auto,
                columns: 20,
            };
            let ours = pandadown::to_markdown_with(&doc, e, &layout);
            let again = pandadown::to_markdown_with(&pandadown::parse(&ours, e), e, &layout);
            if again != ours {
                bad.push(format!(
                    "== {fmt}, wrapped\n{grid}-- written\n{ours}-- again\n{again}"
                ));
            }
        }
    }
    eprintln!("{checked} tables written and read back ({n} drawn, 5 formats)");
    assert!(checked >= n, "too few tables checked: {checked}");
    assert!(
        bad.is_empty(),
        "{} not a fixed point:\n{}",
        bad.len(),
        bad.iter().take(5).cloned().collect::<Vec<_>>().join("\n")
    );
}

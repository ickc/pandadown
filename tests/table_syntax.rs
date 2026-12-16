//! pfm's table_syntax (DESIGN.md, "The source's table syntax"): read, each
//! pipe or grid table records its syntax as `table-syntax=pipe|grid`; the
//! pfm writer keeps a `grid` table a grid table and never writes the
//! attribute. With the extension on in both, every text is a fixed point
//! and reads back to the same AST, the attribute included.

use std::fs;

use pandadown::panir::{self, Block, Pandoc};
use pandadown::{Extension, Extensions};
use serde::Deserialize;

#[path = "common/expected.rs"]
mod expected;

#[path = "common/random_table.rs"]
#[allow(dead_code)]
mod random_table;

const KEY: &str = "table-syntax";

fn on() -> Extensions {
    Extensions::from_format("pfm+table_syntax").unwrap()
}

fn off() -> Extensions {
    Extensions::from_format("pfm").unwrap()
}

/// The tables' attributes, in document order (cells' tables included).
fn tables(doc: &Pandoc) -> Vec<panir::Attr> {
    struct V(Vec<panir::Attr>);
    impl panir::Visit for V {
        fn visit_block(&mut self, b: &Block) {
            if let Block::Table(t) = b {
                self.0.push(t.attr.clone());
            }
            panir::walk_block_ref(self, b);
        }
    }
    let mut v = V(Vec::new());
    for b in &doc.blocks {
        panir::Visit::visit_block(&mut v, b);
    }
    v.0
}

/// Each table's `table-syntax` values.
fn syntaxes(doc: &Pandoc) -> Vec<Vec<String>> {
    tables(doc)
        .iter()
        .map(|a| {
            a.attributes
                .iter()
                .filter(|(k, _)| k == KEY)
                .map(|(_, v)| v.to_string())
                .collect()
        })
        .collect()
}

/// The document with every table's `table-syntax` taken off.
fn unmarked(mut doc: Pandoc) -> Pandoc {
    struct V;
    impl panir::VisitMut for V {
        fn visit_block(&mut self, b: &mut Block) {
            if let Block::Table(t) = b {
                t.attr.attributes.retain(|(k, _)| k != KEY);
            }
            panir::walk_block(self, b);
        }
    }
    for b in &mut doc.blocks {
        panir::VisitMut::visit_block(&mut V, b);
    }
    doc
}

fn marked(doc: &Pandoc, syntax: &str) -> Pandoc {
    struct V<'a>(&'a str);
    impl panir::VisitMut for V<'_> {
        fn visit_block(&mut self, b: &mut Block) {
            if let Block::Table(t) = b {
                t.attr.attributes.push((KEY.into(), self.0.into()));
            }
            panir::walk_block(self, b);
        }
    }
    let mut doc = doc.clone();
    for b in &mut doc.blocks {
        panir::VisitMut::visit_block(&mut V(syntax), b);
    }
    doc
}

const GRID: &str = "+---+---+\n| a | b |\n+===+===+\n| 1 | 2 |\n+---+---+\n";
const PIPE: &str = "| a | b |\n|---|---|\n| 1 | 2 |\n";

#[test]
fn reading_marks_each_table() {
    let read = |s: &str| syntaxes(&pandadown::parse(s, on()));
    assert_eq!(read(PIPE), [["pipe"]]);
    assert_eq!(read(GRID), [["grid"]]);
    // a grid table in a grid table's cell
    let nested = "+---------+\n| +---+   |\n| | n |   |\n| +---+   |\n+---------+\n";
    assert_eq!(read(nested), [["grid"], ["grid"]]);
    // a pipe table in a grid table's cell
    let nested = "+-----------+\n| | a |     |\n| |---|     |\n| | 1 |     |\n+-----------+\n";
    assert_eq!(read(nested), [["grid"], ["pipe"]]);
    // nothing else is a table; a table in a list or a quote is one
    assert_eq!(
        read("- x\n\n  | a |\n  |---|\n\n> +---+\n> | a |\n> +---+\n"),
        [["pipe"], ["grid"]]
    );
    // off: nothing
    let doc = pandadown::parse(&format!("{GRID}\n{PIPE}"), off());
    assert_eq!(syntaxes(&doc), [Vec::<String>::new(), Vec::new()]);
}

#[test]
fn the_mark_goes_last() {
    // a caption's attributes, widths, a short caption and grid_tables_x's
    let text = format!("{GRID}\n: Caption {{#t .c k=v widths=\"1/2 1/2\" short-caption=\"S\"}}\n");
    let doc = pandadown::parse(&text, on());
    let [a] = tables(&doc).try_into().unwrap();
    assert_eq!(a.identifier, "t");
    assert_eq!(a.classes, ["c"]);
    let keys: Vec<(&str, &str)> = a
        .attributes
        .iter()
        .map(|(k, v)| (k.as_str(), v.as_str()))
        .collect();
    assert_eq!(keys, [("k", "v"), (KEY, "grid")]);
    // grid_tables_x's attributes of rows and cells are theirs, not the table's
    let x = "+---------+---+\n| {.r}        |\n| {.c} a  | b |\n+=========+===+\n| 1       | 2 |\n+---------+---+\n";
    let doc = pandadown::parse(x, on());
    assert_eq!(syntaxes(&doc), [["grid"]]);
    let [a] = tables(&doc).try_into().unwrap();
    assert_eq!(a.attributes.len(), 1);
    // an author's own table-syntax: the source's syntax replaces it
    let doc = pandadown::parse(&format!("{GRID}\n: x {{table-syntax=pipe}}\n"), on());
    assert_eq!(syntaxes(&doc), [["grid"]]);
    // off, it is an attribute like any other
    let doc = pandadown::parse(&format!("{GRID}\n: x {{table-syntax=pipe}}\n"), off());
    assert_eq!(syntaxes(&doc), [["pipe"]]);
}

#[test]
fn a_grid_table_stays_a_grid_table() {
    // fits a pipe table: grid with the extension, pipe without
    let doc = pandadown::parse(GRID, on());
    assert_eq!(pandadown::to_markdown(&doc, on()), GRID);
    let plain = pandadown::parse(GRID, off());
    assert_eq!(pandadown::to_markdown(&plain, off()), PIPE);
    // read with it, written without: the attribute is written, as any
    assert_eq!(
        pandadown::to_markdown(&doc, off()),
        format!("{PIPE}\n: {{table-syntax=\"grid\"}}\n")
    );
    // a pipe table stays a pipe table
    let doc = pandadown::parse(PIPE, on());
    assert_eq!(pandadown::to_markdown(&doc, on()), PIPE);
    // with a caption and attributes
    let text = format!("{GRID}\n: Caption {{#t .c k=\"v\"}}\n");
    let doc = pandadown::parse(&text, on());
    assert_eq!(pandadown::to_markdown(&doc, on()), text);
    // a table from elsewhere (no attribute): as without the extension
    assert_eq!(pandadown::to_markdown(&plain, on()), PIPE);
}

#[test]
fn the_attribute_is_never_written() {
    let plain = pandadown::parse(&format!("{GRID}\n: x\n"), off());
    for syntax in ["grid", "pipe", "simple", "multiline", "", "other"] {
        let doc = marked(&plain, syntax);
        let text = pandadown::to_markdown(&doc, on());
        assert!(!text.contains(KEY), "{syntax}: {text}");
        let grid = syntax == "grid";
        assert_eq!(text.starts_with('+'), grid, "{syntax}: {text}");
        // and it reads back marked as written
        let back = pandadown::parse(&text, on());
        let written = if grid { "grid" } else { "pipe" };
        assert_eq!(syntaxes(&back), [[written]]);
        assert_eq!(unmarked(back), plain);
    }
    // two: the first counts, as pandoc looks an attribute up
    let doc = marked(&marked(&plain, "grid"), "pipe");
    let text = pandadown::to_markdown(&doc, on());
    assert!(text.starts_with('+') && !text.contains(KEY), "{text}");
    // a table a pipe table cannot hold, marked pipe: a grid table, marked
    // grid when read
    let wide = "+---+---+\n| a | b |\n|   |   |\n| c |   |\n+===+===+\n| 1 | 2 |\n+---+---+\n";
    let doc = pandadown::parse(wide, on());
    assert_eq!(syntaxes(&doc), [["grid"]]);
    let doc = marked(&unmarked(doc), "pipe");
    let text = pandadown::to_markdown(&doc, on());
    assert!(text.starts_with('+') && !text.contains(KEY), "{text}");
    let back = pandadown::parse(&text, on());
    assert_eq!(syntaxes(&back), [["grid"]]);
    assert_eq!(pandadown::to_markdown(&back, on()), text);
}

#[derive(Deserialize)]
struct Suite {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    format: String,
    markdown: String,
}

/// Read and written with `ext`: the same AST, and the same text again?
fn round_trips(text: &str, ext: Extensions) -> bool {
    let d1 = pandadown::parse(text, ext);
    let m1 = pandadown::to_markdown(&d1, ext);
    let d2 = pandadown::parse(&m1, ext);
    d1 == d2 && pandadown::to_markdown(&d2, ext) == m1
}

/// Every test input read as pfm (pfm's own in their format, the others'
/// in pfm): each that round-trips without the extension does with it,
/// the attribute included; and with it the tables are the same but for
/// the attribute.
#[test]
fn test_inputs_round_trip() {
    let mut inputs: Vec<(Extensions, String)> = Vec::new();
    for path in expected::files() {
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        for c in suite.cases {
            let ext = match Extensions::from_format(&c.format) {
                Ok(e) if e.is_pfm() => e,
                _ => off(),
            };
            inputs.push((ext, c.markdown));
        }
    }
    let (mut tables_seen, mut checked) = (0, 0);
    let mut bad = Vec::new();
    for (ext, text) in &inputs {
        let with = ext.with(Extension::TableSyntax);
        let d1 = pandadown::parse(text, with);
        // the same document but for the attribute
        assert_eq!(unmarked(d1.clone()), pandadown::parse(text, *ext), "{text}");
        if !round_trips(text, *ext) {
            continue;
        }
        checked += 1;
        tables_seen += tables(&d1).len();
        if !round_trips(text, with) {
            bad.push(text.clone());
        }
    }
    eprintln!(
        "{checked} of {} inputs round-trip without table_syntax, {} of them with ({tables_seen} tables)",
        inputs.len(),
        checked - bad.len()
    );
    assert!(tables_seen > 50, "too few tables: {tables_seen}");
    assert!(
        bad.is_empty(),
        "{} do not round-trip with table_syntax:\n{}",
        bad.len(),
        bad.iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n--\n")
    );
}

/// Random pfm documents spliced from the test inputs (as roundtrip.rs's
/// `random_pfm_documents`): each that round-trips without the extension
/// does with it. `PANDADOWN_RANDOM=n` for more (default 2000).
#[test]
fn random_documents_round_trip() {
    let mut inputs: Vec<String> = Vec::new();
    for p in expected::files() {
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
        inputs.extend(suite.cases.into_iter().map(|c| c.markdown));
    }
    inputs.sort();
    inputs.dedup();
    let n: usize = std::env::var("PANDADOWN_RANDOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2000);
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut rand = move |k: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % k as u64) as usize
    };
    let mut bad = Vec::new();
    let (mut checked, mut with_tables) = (0, 0);
    for _ in 0..n {
        let doc: String = if rand(2) == 0 {
            (0..2 + rand(3))
                .map(|_| format!("{}\n", inputs[rand(inputs.len())]))
                .collect()
        } else {
            let mut lines: Vec<&str> = (0..4)
                .flat_map(|_| inputs[rand(inputs.len())].split('\n'))
                .collect();
            for i in (1..lines.len()).rev() {
                lines.swap(i, rand(i + 1));
            }
            lines.truncate(1 + rand(12));
            lines.join("\n") + "\n"
        };
        if !round_trips(&doc, off()) {
            continue;
        }
        checked += 1;
        if !tables(&pandadown::parse(&doc, on())).is_empty() {
            with_tables += 1;
        }
        if !round_trips(&doc, on()) {
            bad.push(doc);
        }
    }
    eprintln!("{checked} of {n} random documents checked, {with_tables} with tables");
    assert!(
        bad.is_empty(),
        "{} do not round-trip with table_syntax:\n{}",
        bad.len(),
        bad.iter()
            .take(5)
            .cloned()
            .collect::<Vec<_>>()
            .join("\n--\n")
    );
}

/// Does the text begin with a grid table's border (after a block quote's
/// `>` and a list item's marker)?
fn grid_first(text: &str) -> bool {
    let mut l = text.lines().next().unwrap_or_default();
    loop {
        let t = l.trim_start_matches([' ', '>']);
        let t = ["- ", "* ", "+ "]
            .iter()
            .find_map(|m| t.strip_prefix(m))
            .unwrap_or(t);
        if t == l {
            return l.starts_with('+');
        }
        l = t;
    }
}

/// Random grid tables (the table model's generator): read with the
/// extension, each is written as a grid table, reads back the same, and
/// is a fixed point; read without it, written with it, it is written as
/// without and reads back marked as written.
#[test]
fn random_tables() {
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
        let doc = pandadown::parse(&grid, on());
        if tables(&doc).is_empty() {
            continue;
        }
        checked += 1;
        let ours = pandadown::to_markdown(&doc, on());
        let back = pandadown::parse(&ours, on());
        if !grid_first(&ours) || back != doc || pandadown::to_markdown(&back, on()) != ours {
            bad.push(format!("{grid}-- written\n{ours}"));
        }
        let plain = pandadown::parse(&grid, off());
        let theirs = pandadown::to_markdown(&plain, on());
        if theirs != pandadown::to_markdown(&plain, off()) {
            bad.push(format!("{grid}-- unlike without\n{theirs}"));
        }
        let back = pandadown::parse(&theirs, on());
        let syntax = if grid_first(&theirs) {
            "grid"
        } else {
            "pipe"
        };
        if unmarked(back.clone()) != plain
            || syntaxes(&back).first().map(|s| s.as_slice()) != Some(&[syntax.to_owned()][..])
        {
            bad.push(format!("{grid}-- read back\n{theirs}"));
        }
    }
    eprintln!("{checked} random tables");
    assert!(checked * 2 >= n, "too few tables checked: {checked}");
    assert!(
        bad.is_empty(),
        "{} failed:\n{}",
        bad.len(),
        bad.iter().take(5).cloned().collect::<Vec<_>>().join("\n")
    );
}

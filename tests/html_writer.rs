//! The HTML writer on ASTs filters and other readers make (DESIGN.md, "The
//! HTML writer on any AST"): each case of tests/html_writer.json (made by
//! scripts/gen_html_writer.py from tests/data/html_writer.txt) is pandoc's
//! AST and pandoc's HTML for it, and `to_html` must write that HTML.
//!
//! Cases listed in tests/html_writer_known.txt are written otherwise on
//! purpose: they must differ (so the list only shrinks), and what pandadown
//! writes for them is pinned in `deliberate` below. A case from markdown
//! is also read by pandadown (pfm), and streaming (`markdown_to_html`) must
//! write what parsing then `to_html` writes.

use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use serde::Deserialize;

#[derive(Deserialize)]
struct Cases {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    name: String,
    ast: serde_json::Value,
    html: String,
    markdown: Option<String>,
}

fn known() -> BTreeMap<String, String> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/html_writer_known.txt");
    fs::read_to_string(path)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| match l.split_once('#') {
            Some((id, why)) => (id.trim().to_owned(), why.trim().to_owned()),
            None => (l.trim().to_owned(), String::new()),
        })
        .collect()
}

fn cases() -> Vec<Case> {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/html_writer.json");
    let c: Cases = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
    c.cases
}

#[test]
fn writer_is_pandocs() {
    let known = known();
    let mut wrong = Vec::new();
    for case in cases() {
        let doc: pandadown::panir::Pandoc = serde_json::from_value(case.ast.clone())
            .unwrap_or_else(|e| panic!("{}: pandoc's JSON: {e}", case.name));
        let got = pandadown::to_html(&doc);
        match (got == case.html, known.contains_key(&case.name)) {
            (true, true) => wrong.push(format!("{}: listed as known, but pandoc's now", case.name)),
            (false, false) => wrong.push(format!(
                "{}:\n  pandoc  {:?}\n  pandadown {:?}",
                case.name, case.html, got
            )),
            _ => {}
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn streaming_writes_the_same() {
    let opts = pandadown::Options::new("pfm".parse().unwrap());
    for case in cases() {
        if let Some(md) = &case.markdown {
            let doc = pandadown::parse_with(md, &opts);
            assert_eq!(
                pandadown::markdown_to_html(md, &opts),
                pandadown::to_html(&doc),
                "{}",
                case.name
            );
        }
    }
}

/// What pandadown writes where it differs from pandoc on purpose (the known
/// cases' ASTs; DESIGN.md, "The HTML writer on any AST").
/// A document written a block at a time is the document, but for empty
/// lines between blocks.
#[test]
fn pieces_are_the_whole() {
    let lines = |s: &str| {
        let kept: Vec<&str> = s.lines().filter(|l| !l.is_empty()).collect();
        kept.join("\n")
    };
    let mut noted = 0;
    let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data");
    let texts = fs::read_dir(data).unwrap().filter_map(|f| {
        let path = f.unwrap().path();
        (path.extension()? == "md").then(|| fs::read_to_string(path).unwrap())
    });
    let read = |text: String| {
        let opts = pandadown::Options::new(pandadown::Extensions::PFM);
        pandadown::parse_with(&text, &opts)
    };
    let two = "a^[n *m*] b[^x]\n\n[^x]: p\n\n    q\n\n- c^[d^[e]]\n\n# h^[i]\n".to_string();
    let docs = (cases().into_iter())
        .map(|c| serde_json::from_value(c.ast).unwrap())
        .chain(texts.chain([two]).map(read));
    for doc in docs {
        let doc: pandadown::panir::Pandoc = doc;
        let (mut all, mut notes) = (Vec::new(), Vec::new());
        for b in &doc.blocks {
            let piece = pandadown::to_html_piece(std::slice::from_ref(b), notes.len());
            all.push(piece.html);
            notes.extend(piece.notes);
        }
        noted += notes.len();
        all.push(pandadown::to_html_notes(&notes));
        assert_eq!(lines(&all.join("\n")), lines(&pandadown::to_html(&doc)));
    }
    assert!(noted > 5, "{noted}");
}

#[test]
fn deliberate() {
    let known = known();
    let want: &[(&str, &str)] = &[
        // a list of no items is no task list
        ("empty-list", "<ul>\n</ul>\n"),
        // a note's body is not in the link its reference is in
        (
            "note-in-link",
            "<p><a href=\"u\">a<a href=\"#fn1\" class=\"footnote-ref\" id=\"fnref1\" role=\"doc-noteref\"><sup>1</sup></a></a></p>\n\
             <section id=\"footnotes\" class=\"footnotes footnotes-end-of-document\" role=\"doc-endnotes\">\n<hr />\n<ol>\n\
             <li id=\"fn1\"><p><a href=\"n\">n</a><a href=\"#fnref1\" class=\"footnote-back\" role=\"doc-backlink\">↩︎</a></p></li>\n</ol>\n</section>\n",
        ),
        // a span's other classes kept, in one `class`
        (
            "span-classes-before",
            "<p><dfn class=\"x\">d</dfn><span class=\"smallcaps x\">s</span></p>\n",
        ),
        // one `class` for two classes
        (
            "slides-duplicate-class",
            "<div class=\"incremental\">\n<ol class=\"incremental example\" type=\"1\">\n<li>a</li>\n</ol>\n\
             <ul class=\"incremental task-list\">\n<li><label><input type=\"checkbox\" />t</label></li>\n</ul>\n</div>\n",
        ),
    ];
    // the same cases as the list
    let mut pinned: Vec<&str> = want.iter().map(|w| w.0).collect();
    pinned.sort_unstable();
    assert_eq!(pinned, known.keys().map(String::as_str).collect::<Vec<_>>());
    let cases = cases();
    for (name, html) in want {
        let case = cases
            .iter()
            .find(|c| c.name == *name)
            .unwrap_or_else(|| panic!("{name}: no case"));
        let doc: pandadown::panir::Pandoc = serde_json::from_value(case.ast.clone()).unwrap();
        assert_eq!(pandadown::to_html(&doc), *html, "{name}");
    }
}

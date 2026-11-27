//! The worked examples (`docs/examples/*.md`), so that they cannot rot:
//!
//! - each reads in pfm to the AST recorded in
//!   `tests/data/examples/NAME.json`;
//! - the pfm writer's text reads back to that AST, and is a fixed point.
//!
//! `PANDADOWN_UPDATE_EXAMPLES=1` writes the records again: read their diff,
//! an example's AST should change only on purpose.

use std::fs;
use std::path::{Path, PathBuf};

use pandadown::{Extensions, panir};

fn examples() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("docs/examples");
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    files.sort();
    assert!(!files.is_empty(), "no examples in docs/examples");
    files
}

fn record(example: &Path) -> PathBuf {
    let name = example.file_stem().unwrap();
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/data/examples")
        .join(name)
        .with_extension("json")
}

#[test]
fn examples_read_to_their_records() {
    let ext = Extensions::from_format("pfm").unwrap();
    let update = std::env::var("PANDADOWN_UPDATE_EXAMPLES").is_ok();
    for example in examples() {
        let name = example.display();
        let text = fs::read_to_string(&example).unwrap();
        let doc = pandadown::parse(&text, ext);
        let rec = record(&example);
        if update {
            // indented as tests/expected/ is, so that a change shows in a
            // diff line by line
            use serde::Serialize;
            let v: serde_json::Value = serde_json::from_str(&panir::to_string(&doc)).unwrap();
            let mut out = Vec::new();
            let fmt = serde_json::ser::PrettyFormatter::with_indent(b" ");
            v.serialize(&mut serde_json::Serializer::with_formatter(&mut out, fmt))
                .unwrap();
            out.push(b'\n');
            fs::write(&rec, out).unwrap();
        }
        let recorded = fs::read_to_string(&rec).unwrap_or_else(|e| {
            panic!(
                "{}: {e} (PANDADOWN_UPDATE_EXAMPLES=1 writes it)",
                rec.display()
            )
        });
        let recorded = panir::from_str(&recorded).unwrap();
        assert!(
            doc == recorded,
            "{name} no longer reads to {} (PANDADOWN_UPDATE_EXAMPLES=1 writes it again)",
            rec.display()
        );

        let written = pandadown::to_markdown(&doc, ext);
        assert!(
            pandadown::parse(&written, ext) == doc,
            "{name}: the pfm writer's text reads otherwise:\n{written}"
        );
        assert_eq!(
            pandadown::to_markdown(&pandadown::parse(&written, ext), ext),
            written,
            "{name}: the pfm writer's text is not a fixed point"
        );
    }
}

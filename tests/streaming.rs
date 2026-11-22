//! The streaming paths (`markdown_to_html`, `markdown_to_json`) give what
//! parsing then writing gives, on every test input.

use std::fs;

use serde::Deserialize;

#[path = "common/expected.rs"]
mod expected;

#[derive(Deserialize)]
struct Suite {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    format: String,
    markdown: String,
}

#[test]
fn streaming_equals_whole() {
    for p in expected::files() {
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
        for c in suite.cases {
            // a format pandadown doesn't read yet (pfm)
            let Ok(ext) = pandadown::Extensions::from_format(&c.format) else {
                continue;
            };
            let opts = pandadown::Options::new(ext);
            let doc = pandadown::parse_with(&c.markdown, &opts);
            assert_eq!(
                pandadown::markdown_to_html(&c.markdown, &opts),
                pandadown::to_html(&doc),
                "{}",
                c.markdown
            );
            let mut json = Vec::new();
            pandadown::markdown_to_json(&c.markdown, &opts, &mut json).unwrap();
            assert_eq!(
                String::from_utf8(json).unwrap(),
                pandadown::panir::to_string(&doc),
                "{}",
                c.markdown
            );
        }
    }
}

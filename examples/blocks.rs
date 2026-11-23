//! The source map of the top level (`markdown_to_html_blocks`), for
//! scripts: each line of standard input is a JSON array `[FORMAT, TEXT]`;
//! each line of output, the pieces' lines, a JSON array of `[FIRST, LAST]`
//! or `null` (the end piece). `scripts/check_sourcepos.py` compares them
//! with pandoc's sourcepos.
//!
//!     cargo run --release --example blocks < documents.jsonl
use std::io::{BufRead, Write};

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let (format, text): (String, String) = serde_json::from_str(&line).unwrap();
        let ext = pandadown::Extensions::from_format(&format).unwrap();
        let blocks = pandadown::markdown_to_html_blocks(&text, &pandadown::Options::new(ext));
        let lines: Vec<Option<(usize, usize)>> = blocks.iter().map(|b| b.lines).collect();
        serde_json::to_writer(&mut out, &lines).unwrap();
        out.write_all(b"\n").unwrap();
    }
}

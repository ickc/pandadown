//! The source spans (`source_spans`), for scripts: each line of standard
//! input is a JSON array `[FORMAT, TEXT]`; each line of output, the
//! spans, a JSON array of `[START, END, KIND]` (byte offsets of the text,
//! the kind's name). `scripts/check_spans.py` compares them with pandoc's
//! sourcepos.
//!
//!     cargo run --release --example spans < documents.jsonl
use std::io::{BufRead, Write};

fn main() {
    let stdin = std::io::stdin();
    let mut out = std::io::BufWriter::new(std::io::stdout());
    for line in stdin.lock().lines() {
        let line = line.unwrap();
        let (format, text): (String, String) = serde_json::from_str(&line).unwrap();
        let ext = pandadown::Extensions::from_format(&format).unwrap();
        let spans: Vec<(usize, usize, String)> =
            pandadown::source_spans(&text, &pandadown::Options::new(ext))
                .into_iter()
                .map(|s| {
                    let name = match s.kind {
                        pandadown::SpanKind::Heading(n) => format!("heading{n}"),
                        k => k.name().to_owned(),
                    };
                    (s.range.start, s.range.end, name)
                })
                .collect();
        serde_json::to_writer(&mut out, &spans).unwrap();
        out.write_all(b"\n").unwrap();
    }
}

//! Time one way of converting a file: `bench MODE FILE [RUNS [FORMAT]]`
//! prints the median ms of RUNS (default 7) in FORMAT (default
//! commonmark_x). MODE: `html` (`markdown_to_html`), `blocks`
//! (`markdown_to_html_blocks`), `spans` (`source_spans`), `parse`
//! (`parse` alone), `json`
//! (`markdown_to_json`), `ast` (`parse`, then `to_html`: the whole AST),
//! `md` and `wrap` (the markdown writer alone, in FORMAT, of the document
//! read first: preserved, and wrapped as pandoc's default).
//! Peak memory: run it with RUNS = 1 under `/usr/bin/time -f %M`.
use std::time::Instant;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let mode = args[1].as_str();
    let input = std::fs::read_to_string(&args[2]).unwrap();
    let runs: usize = args.get(3).map_or(7, |r| r.parse().unwrap());
    let format = args.get(4).map_or("commonmark_x", String::as_str);
    let opts = pandadown::Options::new(pandadown::Extensions::from_format(format).unwrap());
    let doc = matches!(mode, "md" | "none" | "wrap").then(|| pandadown::parse_with(&input, &opts));
    let mut ts: Vec<f64> = (0..runs)
        .map(|_| {
            let t = Instant::now();
            let n = match mode {
                "html" => pandadown::markdown_to_html(&input, &opts).len(),
                "blocks" => pandadown::markdown_to_html_blocks(&input, &opts).len(),
                "spans" => pandadown::source_spans(&input, &opts).len(),
                "parse" => pandadown::parse_with(&input, &opts).blocks.len(),
                "json" => {
                    let mut out = Vec::new();
                    pandadown::markdown_to_json(&input, &opts, &mut out).unwrap();
                    out.len()
                }
                "ast" => pandadown::to_html(&pandadown::parse_with(&input, &opts)).len(),
                "md" => pandadown::to_markdown(doc.as_ref().unwrap(), opts.extensions).len(),
                "none" => pandadown::to_markdown_with(
                    doc.as_ref().unwrap(),
                    opts.extensions,
                    &pandadown::WriteOptions {
                        wrap: pandadown::Wrap::None,
                        columns: 72,
                    },
                )
                .len(),
                "wrap" => pandadown::to_markdown_with(
                    doc.as_ref().unwrap(),
                    opts.extensions,
                    &pandadown::WriteOptions::default(),
                )
                .len(),
                _ => panic!("MODE: html, blocks, spans, parse, json, ast, md or wrap"),
            };
            std::hint::black_box(n);
            t.elapsed().as_secs_f64() * 1000.0
        })
        .collect();
    ts.sort_by(|a, b| a.partial_cmp(b).unwrap());
    println!("{mode} {:.0}", ts[ts.len() / 2]);
}

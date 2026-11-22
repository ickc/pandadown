//! Times pandadown on inputs built to be slow (cmark's pathological tests,
//! and more for the extensions), at two sizes: linear time shows as a time
//! ratio near the size ratio.
//!
//!     cargo run --release --example pathological [filter]
//!
//! `FORMAT=pfm` reads every case in that format instead of its own.

use std::time::Instant;

include!("../tests/common/pathological_cases.rs");

fn time(input: &str, format: &str) -> f64 {
    let mut best = f64::MAX;
    for _ in 0..3 {
        let t = Instant::now();
        let doc = pandadown::parse_format(input, format).unwrap();
        let html = pandadown::to_html(&doc);
        std::hint::black_box(html);
        best = best.min(t.elapsed().as_secs_f64());
    }
    best
}

fn main() {
    let filter = std::env::args().nth(1).unwrap_or_default();
    println!(
        "{:44} {:>10} {:>10} {:>7}",
        "case", "n (s)", "kn (s)", "ratio"
    );
    for (name, format, make) in cases() {
        if !name.contains(&filter) {
            continue;
        }
        let n: usize = std::env::var("N")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(5000);
        let k: usize = std::env::var("K")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(4);
        let forced = std::env::var("FORMAT").ok();
        let format = forced.as_deref().unwrap_or(format);
        let small = make(n);
        let big = make(k * n);
        let t1 = time(&small, format);
        let t4 = time(&big, format);
        println!(
            "{name:44} {:>10.4} {:>10.4} {:>7.1}  ({} -> {} bytes)",
            t1,
            t4,
            t4 / t1.max(1e-9),
            small.len(),
            big.len()
        );
    }
}

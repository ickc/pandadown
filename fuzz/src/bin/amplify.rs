//! Linear time on the fuzzers' inputs: each input, repeated to about
//! 20 KB and to eight times that, read and written as HTML; an input whose
//! time grows much more than eightfold is printed. `cargo run --release
//! --bin amplify -- corpus/read/*`.

use std::time::Instant;

fn time(text: &str, ext: pandadown::Extensions) -> f64 {
    (0..3)
        .map(|_| {
            let t = Instant::now();
            let doc = pandadown::parse(text, ext);
            std::hint::black_box(pandadown::to_html(&doc));
            t.elapsed().as_secs_f64()
        })
        .fold(f64::MAX, f64::min)
}

fn main() {
    let mut worst: Vec<(f64, String, String)> = Vec::new();
    for f in std::env::args().skip(1) {
        let data = std::fs::read(&f).unwrap();
        let Some((format, ext, text)) = pandadown_fuzz::split(&data) else {
            continue;
        };
        if text.is_empty() {
            continue;
        }
        let k = (20_000 / text.len()).max(1);
        let (small, big) = (text.repeat(k), text.repeat(8 * k));
        let (t1, t8) = (time(&small, ext), time(&big, ext));
        let ratio = t8 / (t1 + 2e-4);
        if ratio > 16.0 {
            worst.push((ratio, format, f));
        }
    }
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    for (r, format, f) in worst.iter().take(40) {
        println!("{r:.1}\t{format}\t{f}");
    }
}

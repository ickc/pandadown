//! `ratio FORMAT FILE`: time(160 KB) / time(20 KB) of FILE's text repeated.
use std::time::Instant;
fn time(s: &str, ext: pandadown::Extensions) -> f64 {
    (0..3)
        .map(|_| {
            let t = Instant::now();
            let doc = pandadown::parse(s, ext);
            std::hint::black_box(pandadown::to_html(&doc));
            t.elapsed().as_secs_f64()
        })
        .fold(f64::MAX, f64::min)
}
fn main() {
    let a: Vec<String> = std::env::args().collect();
    let ext = pandadown::Extensions::from_format(&a[1]).unwrap();
    let text = std::fs::read_to_string(&a[2]).unwrap();
    if text.is_empty() {
        println!("0");
        return;
    }
    let k = (20_000 / text.len()).max(1);
    let r = time(&text.repeat(8 * k), ext) / (time(&text.repeat(k), ext) + 1e-4);
    println!("{r:.1}");
}

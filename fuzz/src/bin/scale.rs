//! Time one fuzz input repeated to growing sizes: `scale FILE`.
use std::time::Instant;
fn main() {
    let f = std::env::args().nth(1).unwrap();
    let data = std::fs::read(&f).unwrap();
    let (format, ext, text) = pandadown_fuzz::split(&data).unwrap();
    println!("{format} {:?}", &text.chars().take(80).collect::<String>());
    for kb in [40, 160, 640, 2560] {
        let s = text.repeat((kb * 1000 / text.len()).max(1));
        let t = Instant::now();
        let doc = pandadown::parse(&s, ext);
        std::hint::black_box(pandadown::to_html(&doc));
        println!("{kb:>4} KB  {:.4}s", t.elapsed().as_secs_f64());
    }
}

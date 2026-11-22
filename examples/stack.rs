//! Which pass needs the most stack on deep input? `cargo run --example stack <pass>`
use std::thread;
fn main() {
    let pass = std::env::args().nth(1).unwrap_or_default();
    let kb: usize = std::env::args()
        .nth(2)
        .map(|s| s.parse().unwrap())
        .unwrap_or(1024);
    let inline = "*a **a ".repeat(500) + "b" + &" a** a*".repeat(500);
    let input = "> ".repeat(500) + &inline;
    thread::Builder::new()
        .stack_size(kb << 10)
        .spawn(move || {
            let doc = pandadown::parse_format(&input, "commonmark").unwrap();
            match pass.as_str() {
                "html" => {
                    std::hint::black_box(pandadown::to_html(&doc));
                }
                "json" => {
                    std::hint::black_box(pandadown::panir::to_string(&doc));
                }
                "drop" => {
                    drop(doc);
                }
                _ => {
                    std::mem::forget(doc);
                }
            }
            println!("{pass}: ok");
        })
        .unwrap()
        .join()
        .ok();
}

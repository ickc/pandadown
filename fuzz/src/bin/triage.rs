//! Sort the roundtrip target's artifacts: for each, its format and where
//! the read-back AST first differs (a path of node kinds), one line each:
//! `cargo run --release --bin triage -- artifacts/roundtrip/*`.

use pandadown::panir;

fn kinds(v: &serde_json::Value) -> String {
    v.get("t").and_then(|t| t.as_str()).unwrap_or("").to_owned()
}

/// The path to the first difference between `a` and `b`.
fn first_diff(a: &serde_json::Value, b: &serde_json::Value, path: &mut Vec<String>) -> bool {
    use serde_json::Value::*;
    match (a, b) {
        (Array(x), Array(y)) => {
            for (p, q) in x.iter().zip(y) {
                if first_diff(p, q, path) {
                    return true;
                }
            }
            if x.len() != y.len() {
                path.push(format!("len {}≠{}", x.len(), y.len()));
                return true;
            }
            false
        }
        (Object(_), Object(_)) => {
            let (k1, k2) = (kinds(a), kinds(b));
            if k1 != k2 {
                path.push(format!("{k1}≠{k2}"));
                return true;
            }
            path.push(k1);
            if first_diff(&a["c"], &b["c"], path) {
                return true;
            }
            path.pop();
            false
        }
        _ if a != b => {
            path.push("value".into());
            true
        }
        _ => false,
    }
}

fn main() {
    for f in std::env::args().skip(1) {
        let data = std::fs::read(&f).unwrap();
        let Some((format, ext, text)) = pandadown_fuzz::split(&data) else {
            continue;
        };
        let d1 = pandadown_fuzz::merge_strs(pandadown::parse(&text, ext));
        let m1 = pandadown::to_markdown(&d1, ext);
        let d2 = pandadown_fuzz::merge_strs(pandadown::parse(&m1, ext));
        if d1 == d2 {
            println!("ok\t{format}\t{f}");
            continue;
        }
        let a: serde_json::Value = serde_json::from_str(&panir::to_string(&d1)).unwrap();
        let b: serde_json::Value = serde_json::from_str(&panir::to_string(&d2)).unwrap();
        let mut path = Vec::new();
        first_diff(&a["blocks"], &b["blocks"], &mut path);
        let base = format.split(['+', '-']).next().unwrap_or("");
        println!("{}\t{base}\t{f}", path.join(">"));
    }
}

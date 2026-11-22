//! Each table in pandoc JSON files (pandoc's own tests' tables, say),
//! written as pfm and read back with pfm; prints the tables that do not
//! come back the same, and why. `--without EXT` turns an extension off;
//! `--dump DIR` writes each table's text and JSON there.
//!
//!     cargo run --release --example table_roundtrip -- [--without EXT]... [--dump DIR] FILE.json...

use pandadown::panir::{self, Block, Pandoc};
use pandadown::{Extension, Extensions};

fn tables(bs: &[Block], out: &mut Vec<Block>) {
    for b in bs {
        match b {
            Block::Table(_) => out.push(b.clone()),
            Block::Div(d) => tables(&d.content, out),
            Block::BlockQuote(x) => tables(x, out),
            Block::Figure(f) => tables(&f.content, out),
            _ => {}
        }
    }
}

fn main() {
    let mut ext = Extensions::from_format("pfm").unwrap();
    let mut files = Vec::new();
    let mut dump: Option<String> = None;
    let mut args = std::env::args().skip(1);
    while let Some(a) = args.next() {
        if a == "--without" {
            let e = args.next().unwrap();
            ext = ext.without(Extension::from_name(&e).expect("an extension"));
        } else if a == "--dump" {
            dump = args.next();
        } else {
            files.push(a);
        }
    }
    let (mut ok, mut all) = (0, 0);
    for f in &files {
        let doc = panir::from_str(&std::fs::read_to_string(f).unwrap()).unwrap();
        let mut ts = Vec::new();
        tables(&doc.blocks, &mut ts);
        for (i, t) in ts.into_iter().enumerate() {
            all += 1;
            let one = Pandoc::new(vec![t.clone()]);
            let text = pandadown::to_markdown(&one, ext);
            if let Some(d) = &dump {
                let base = std::path::Path::new(f)
                    .file_name()
                    .unwrap()
                    .to_string_lossy();
                std::fs::write(format!("{d}/{base}.{i}.md"), &text).unwrap();
                std::fs::write(
                    format!("{d}/{base}.{i}.json"),
                    serde_json::to_string(&one).unwrap(),
                )
                .unwrap();
            }
            let back = pandadown::parse(&text, ext);
            if back.blocks == one.blocks {
                ok += 1;
            } else {
                println!("@@ {}", why(&one.blocks[0], back.blocks.first()));
                println!(
                    "== {f} table {i}\n{text}\n-- want\n{}\n-- got\n{}\n",
                    serde_json::to_string(&one.blocks).unwrap(),
                    serde_json::to_string(&back.blocks).unwrap()
                );
            }
        }
    }
    println!("{ok} of {all} tables read back the same");
}

/// The first part of the table that differs.
fn why(want: &Block, got: Option<&Block>) -> String {
    let (Block::Table(a), Some(Block::Table(b))) = (want, got) else {
        return "not a table".into();
    };
    let cells = |rows: &[panir::Row], rows2: &[panir::Row]| -> String {
        if rows.len() != rows2.len() {
            return format!("rows {} vs {}", rows.len(), rows2.len());
        }
        for (r, r2) in rows.iter().zip(rows2) {
            if r.attr != r2.attr {
                return "row attr".into();
            }
            if r.cells.len() != r2.cells.len() {
                return "cell count".into();
            }
            for (c, c2) in r.cells.iter().zip(&r2.cells) {
                if c.attr != c2.attr {
                    return "cell attr".into();
                }
                if c.alignment != c2.alignment {
                    return "cell align".into();
                }
                if (c.row_span, c.col_span) != (c2.row_span, c2.col_span) {
                    return "span".into();
                }
                if c.content != c2.content {
                    return format!(
                        "content {} vs {}",
                        serde_json::to_string(&c.content).unwrap(),
                        serde_json::to_string(&c2.content).unwrap()
                    )
                    .chars()
                    .take(300)
                    .collect();
                }
            }
        }
        String::new()
    };
    if a.attr != b.attr {
        return format!("table attr {:?} vs {:?}", a.attr, b.attr);
    }
    if a.caption != b.caption {
        return format!(
            "caption {} vs {}",
            serde_json::to_string(&a.caption).unwrap(),
            serde_json::to_string(&b.caption).unwrap()
        )
        .chars()
        .take(300)
        .collect();
    }
    if a.col_specs != b.col_specs {
        return "colspecs".into();
    }
    if a.head.attr != b.head.attr {
        return "head attr".into();
    }
    let h = cells(&a.head.rows, &b.head.rows);
    if !h.is_empty() {
        return format!("head: {h}");
    }
    if a.bodies.len() != b.bodies.len() {
        return format!("bodies {} vs {}", a.bodies.len(), b.bodies.len());
    }
    for (x, y) in a.bodies.iter().zip(&b.bodies) {
        if x.attr != y.attr {
            return "body attr".into();
        }
        if x.row_head_columns != y.row_head_columns {
            return "row heads".into();
        }
        let h = cells(&x.head, &y.head);
        if !h.is_empty() {
            return format!("body head: {h}");
        }
        let h = cells(&x.body, &y.body);
        if !h.is_empty() {
            return format!("body: {h}");
        }
    }
    if a.foot.attr != b.foot.attr {
        return "foot attr".into();
    }
    let h = cells(&a.foot.rows, &b.foot.rows);
    if !h.is_empty() {
        return format!("foot: {h}");
    }
    "?".into()
}

//! Round trip: for every test input, read it (with its format), write it
//! back as markdown (same extensions) and read that: the AST must be the
//! same, and writing it again must give the same text.
//!
//! Cases in tests/roundtrip_failures.txt may fail (ratchet, as
//! conformance.rs). `PANDADOWN_UPDATE_KNOWN=1` rewrites the list;
//! `PANDADOWN_SHOW=<id or suite>` prints the failures.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::Deserialize;

#[path = "common/expected.rs"]
mod expected;

#[derive(Deserialize)]
struct Suite {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    example: serde_json::Value,
    format: String,
    markdown: String,
}

#[test]
fn roundtrip() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let known_path = dir.join("roundtrip_failures.txt");
    let known: BTreeSet<String> = fs::read_to_string(&known_path)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| l.split('#').next().unwrap().trim().to_owned())
        .collect();
    let show = std::env::var("PANDADOWN_SHOW").ok();
    let files = expected::files();
    let mut failures = BTreeSet::new();
    let mut wrapped = Vec::new();
    let (mut total, mut ok) = (0, 0);
    for path in files {
        let suite_name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        for case in &suite.cases {
            let ex = match &case.example {
                serde_json::Value::String(s) => s.clone(),
                v => v.to_string(),
            };
            let id = format!("{suite_name}:{ex}");
            let Ok(ext) = pandadown::Extensions::from_format(&case.format) else {
                continue;
            };
            let d1 = pandadown::parse(&case.markdown, ext);
            let m1 = pandadown::to_markdown(&d1, ext);
            let d2 = pandadown::parse(&m1, ext);
            let m2 = pandadown::to_markdown(&d2, ext);
            total += 1;
            let ast_ok = d1 == d2;
            let text_ok = m1 == m2;
            if ast_ok && text_ok {
                ok += 1;
                // wrapped (narrow, for many line starts): the same AST but
                // for spaces and soft breaks, and the same text again
                for columns in [20, 72] {
                    let opts = pandadown::WriteOptions {
                        wrap: pandadown::Wrap::Auto,
                        columns,
                    };
                    let w1 = pandadown::to_markdown_with(&d1, ext, &opts);
                    let e2 = pandadown::parse(&w1, ext);
                    let w2 = pandadown::to_markdown_with(&e2, ext, &opts);
                    if spaced(&e2) != spaced(&d1) || w1 != w2 {
                        wrapped.push(format!(
                            "== {id} ({}, columns {columns})\n{}-- wrapped\n{w1}-- again\n{w2}",
                            case.format, case.markdown
                        ));
                    }
                }
            } else {
                failures.insert(format!("{id}:{}", if ast_ok { "text" } else { "ast" }));
            }
            let showing = match show.as_deref() {
                Some(p) => {
                    (id == p || (id.starts_with(p) && id[p.len()..].starts_with(':')))
                        && !(ast_ok && text_ok)
                }
                None => false,
            };
            if showing {
                eprintln!(
                    "== {id} ({})\n{}-- written\n{m1}",
                    case.format, case.markdown
                );
                eprintln!("-- AST\n{}", serde_json::to_string(&d1.blocks).unwrap());
                eprintln!(
                    "-- AST of written\n{}",
                    serde_json::to_string(&d2.blocks).unwrap()
                );
                if ast_ok {
                    eprintln!("-- written again\n{m2}");
                }
            }
        }
    }
    eprintln!("round trip: {ok} of {total}");
    if std::env::var("PANDADOWN_UPDATE_KNOWN").is_ok() {
        let mut s = String::from("# Inputs that do not round-trip yet (see tests/roundtrip.rs).\n");
        for f in &failures {
            s.push_str(f);
            s.push('\n');
        }
        fs::write(&known_path, s).unwrap();
        return;
    }
    let new: Vec<_> = failures.difference(&known).collect();
    let fixed: Vec<_> = known.difference(&failures).collect();
    assert!(
        new.is_empty() && fixed.is_empty(),
        "new failures: {new:?}\nnow passing: {fixed:?}"
    );
    assert!(
        wrapped.is_empty(),
        "{} wrapped:\n{}",
        wrapped.len(),
        wrapped[..wrapped.len().min(5)].join("\n")
    );
}

/// The document with its soft breaks as spaces (wrapping writes either).
fn spaced(doc: &panir::Pandoc) -> panir::Pandoc {
    struct Spaces;
    impl panir::VisitMut for Spaces {
        fn visit_inline(&mut self, x: &mut panir::Inline) {
            if matches!(x, panir::Inline::SoftBreak) {
                *x = panir::Inline::Space;
            }
            panir::walk_inline(self, x);
        }
    }
    let mut doc = doc.clone();
    panir::VisitMut::visit_pandoc(&mut Spaces, &mut doc);
    doc
}

/// Random documents, spliced from the test inputs: they must round-trip.
/// `PANDADOWN_RANDOM=n` for more (default 2000); `PANDADOWN_RANDOM_DIR=dir`
/// saves the failures.
#[test]
fn random_documents() {
    let mut inputs: Vec<String> = Vec::new();
    for p in expected::files() {
        // pfm's inputs are another dialect's
        let pfm = p
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("pfm."));
        if p.extension().is_some_and(|e| e == "json") && !pfm {
            let suite: Suite = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
            inputs.extend(suite.cases.into_iter().map(|c| c.markdown));
        }
    }
    inputs.sort();
    inputs.dedup();
    let n: usize = std::env::var("PANDADOWN_RANDOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2000);
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut rand = move |k: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % k as u64) as usize
    };
    let formats = ["commonmark", "commonmark_x", "gfm"];
    let mut bad = Vec::new();
    for _ in 0..n {
        let doc: String = if rand(2) == 0 {
            (0..2 + rand(3))
                .map(|_| inputs[rand(inputs.len())].as_str())
                .collect()
        } else {
            let mut lines: Vec<&str> = (0..4)
                .flat_map(|_| inputs[rand(inputs.len())].split('\n'))
                .collect();
            for i in (1..lines.len()).rev() {
                lines.swap(i, rand(i + 1));
            }
            lines.truncate(1 + rand(12));
            lines.join("\n") + "\n"
        };
        let fmt = formats[rand(3)];
        let ext = pandadown::Extensions::from_format(fmt).unwrap();
        let d1 = pandadown::parse(&doc, ext);
        let m1 = pandadown::to_markdown(&d1, ext);
        let d2 = pandadown::parse(&m1, ext);
        if merge_strs(d1.clone()) != merge_strs(d2) {
            // what CommonMark cannot write (DESIGN, "What the writer cannot
            // write", 28): spec example 417's `foo******bar*********baz`
            // with more of its kind in one paragraph
            if !doc.contains("foo******bar*********baz") {
                bad.push((fmt, doc, m1));
            }
        } else if let Some(w) = wrapped_fails(&d1, ext, 20 + doc.len() % 60) {
            bad.push((fmt, doc, w));
        }
    }
    bad.sort_by_key(|b| (!b.2.starts_with("(wrapped"), b.1.len()));
    for (fmt, doc, m1) in bad.iter().take(20) {
        eprintln!("== {fmt}\n{doc}-- written\n{m1}");
    }
    // PANDADOWN_RANDOM_DIR=dir: each failure as dir/N.FORMAT.md
    if let Ok(dir) = std::env::var("PANDADOWN_RANDOM_DIR") {
        fs::create_dir_all(&dir).unwrap();
        for (i, (fmt, doc, _)) in bad.iter().enumerate() {
            fs::write(Path::new(&dir).join(format!("{i}.{fmt}.md")), doc).unwrap();
        }
    }
    let wrapped = bad.iter().filter(|b| b.2.starts_with("(wrapped")).count();
    assert!(
        bad.is_empty(),
        "{} of {n} random documents do not round-trip ({wrapped} only wrapped)",
        bad.len()
    );
}

/// Written wrapped at `columns`: does it read back the same (soft breaks
/// as spaces), and write again the same? If not, what was written.
fn wrapped_fails(d1: &panir::Pandoc, ext: pandadown::Extensions, columns: usize) -> Option<String> {
    let opts = pandadown::WriteOptions {
        wrap: pandadown::Wrap::Auto,
        columns,
    };
    let w1 = pandadown::to_markdown_with(d1, ext, &opts);
    let d2 = pandadown::parse(&w1, ext);
    let w2 = pandadown::to_markdown_with(&d2, ext, &opts);
    let same = merge_strs(spaced(d1)) == merge_strs(spaced(&d2)) && w1 == w2;
    (!same).then(|| format!("(wrapped at {columns})\n{w1}-- again\n{w2}"))
}

/// The document with adjacent `Str`s merged (pandoc's readers can leave
/// them apart, as where delimiters are dropped; the text is the same).
fn merge_strs(mut doc: panir::Pandoc) -> panir::Pandoc {
    use panir::Inline;
    struct V;
    impl panir::VisitMut for V {
        fn visit_inlines(&mut self, xs: &mut Vec<Inline>) {
            panir::walk_inlines(self, xs);
            let mut out: Vec<Inline> = Vec::with_capacity(xs.len());
            for x in xs.drain(..) {
                match (out.last_mut(), x) {
                    (Some(Inline::Str(a)), Inline::Str(b)) => {
                        let mut s = a.to_string();
                        s.push_str(&b);
                        *a = s.into();
                    }
                    (_, x) => out.push(x),
                }
            }
            *xs = out;
        }
    }
    for b in &mut doc.blocks {
        panir::VisitMut::visit_block(&mut V, b);
    }
    doc
}

/// Random pfm documents, spliced from pfm's spec inputs (and the other
/// test inputs): they should round-trip through the pfm writer.
/// `PANDADOWN_RANDOM=n` for more (default 2000); `PANDADOWN_RANDOM_DIR=dir`
/// saves the failures. Not run by default (`--ignored`): about 0.6% fail,
/// for what the writer cannot express or a filed issue
/// (`scripts/roundtrip_causes.py` names each: DESIGN.md, "The writer's
/// fixes").
#[test]
#[ignore]
fn random_pfm_documents() {
    let mut pfm_inputs: Vec<String> = Vec::new();
    let mut other: Vec<String> = Vec::new();
    for p in expected::files() {
        let pfm = p
            .file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("pfm."));
        if p.extension().is_some_and(|e| e == "json") {
            let suite: Suite = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
            let v = if pfm { &mut pfm_inputs } else { &mut other };
            v.extend(suite.cases.into_iter().map(|c| c.markdown));
        }
    }
    for v in [&mut pfm_inputs, &mut other] {
        v.sort();
        v.dedup();
    }
    let n: usize = std::env::var("PANDADOWN_RANDOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2000);
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut rand = move |k: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % k as u64) as usize
    };
    let ext = pandadown::Extensions::from_format("pfm").unwrap();
    let mut bad = Vec::new();
    for _ in 0..n {
        // mostly pfm's inputs, some CommonMark's
        let pick = |rand: &mut dyn FnMut(usize) -> usize| {
            if rand(4) == 0 {
                other[rand(other.len())].as_str()
            } else {
                pfm_inputs[rand(pfm_inputs.len())].as_str()
            }
        };
        let doc: String = if rand(2) == 0 {
            (0..2 + rand(3))
                .map(|_| format!("{}\n", pick(&mut rand)))
                .collect()
        } else {
            let mut lines: Vec<&str> = (0..4).flat_map(|_| pick(&mut rand).split('\n')).collect();
            for i in (1..lines.len()).rev() {
                lines.swap(i, rand(i + 1));
            }
            lines.truncate(1 + rand(12));
            lines.join("\n") + "\n"
        };
        let d1 = pandadown::parse(&doc, ext);
        let m1 = pandadown::to_markdown(&d1, ext);
        let d2 = pandadown::parse(&m1, ext);
        if merge_strs(d1.clone()) != merge_strs(d2) {
            bad.push((doc, m1));
        } else if let Some(w) = wrapped_fails(&d1, ext, 20 + doc.len() % 60) {
            bad.push((doc, w));
        }
    }
    bad.sort_by_key(|b| (!b.1.starts_with("(wrapped"), b.0.len()));
    for (doc, m1) in bad.iter().take(10) {
        eprintln!("== pfm\n{doc}-- written\n{m1}");
    }
    if let Ok(dir) = std::env::var("PANDADOWN_RANDOM_DIR") {
        fs::create_dir_all(&dir).unwrap();
        for (i, (doc, _)) in bad.iter().enumerate() {
            fs::write(Path::new(&dir).join(format!("{i}.pfm.md")), doc).unwrap();
        }
    }
    let wrapped = bad.iter().filter(|b| b.1.starts_with("(wrapped")).count();
    assert!(
        bad.is_empty(),
        "{} of {n} random pfm documents do not round-trip ({wrapped} only wrapped)",
        bad.len()
    );
}

/// With mmd_title_block on, a first block whose first line reads as
/// `Key: value` (a list item `- a: b`, indented code `    a: b`) must not
/// read back as a MultiMarkdown title block.
#[test]
fn mmd_title_block_lookalikes() {
    let ext = pandadown::Extensions::from_format("pfm+mmd_title_block").unwrap();
    let plain = pandadown::Extensions::from_format("pfm").unwrap();
    for text in [
        "- a: b\n",
        "    a: b\n",
        "a\\: b\n\nc\n",
        "1. x: y\n   z: w\n",
    ] {
        let d1 = pandadown::parse(text, plain);
        let m1 = pandadown::to_markdown(&d1, ext);
        let d2 = pandadown::parse(&m1, ext);
        assert_eq!(d1, d2, "{text:?} written as {m1:?}");
        assert_eq!(pandadown::to_markdown(&d2, ext), m1);
    }
    // nothing changes where there is no such line
    let d = pandadown::parse("- a b\n", plain);
    assert_eq!(pandadown::to_markdown(&d, ext), "- a b\n");
}

/// Inputs that random documents found the writer could not write back
/// (issues #19, #20, #21 and the review of 2026-11): each reads back the
/// same, and what was written writes the same again.
#[test]
fn found_by_random_documents() {
    let cases: &[(&str, &str)] = &[
        // #19: a quote whose text begins like an alert
        ("commonmark_x", ">\n>[!NOTE]"),
        ("gfm", ">[o]:l\n[!WARNING]"),
        ("gfm", ">\n>[!note]"),
        // #20: inline content over lines, a later line of which would
        // start a block
        ("commonmark_x", "o<!--\n    * -->"),
        ("commonmark_x", "+ z\n  <!-->\n  >"),
        ("commonmark", "<o\n    >"),
        ("commonmark", "1. <a f=\"\n=\n\">"),
        ("commonmark_x", "[](m \"\n\\# \")"),
        ("commonmark_x", "r\n*\n="),
        ("commonmark", "*t\n    <!-->*"),
        ("commonmark_x", "<a f=\"\n``\">"),
        ("commonmark_x", "[r]:i\n<a h=\"\">\n{.s}"),
        // #21: `~` alone after a paragraph, bullets across a block's
        // attributes, emphasis in emphasis
        ("commonmark_x", "e\n\n[f]:i\n\n~"),
        ("commonmark_x", "{#2}\n-\n*"),
        ("commonmark_x", "__o_-__(__"),
        // blank lines after HTML blocks: one that ended on its line, one
        // left open at an item's end, one that interrupts no paragraph
        ("commonmark_x", "+\n  <!-->\n  !"),
        ("commonmark", "1. <!--\n<"),
        ("commonmark", "* * x\n\n  <a>"),
        ("gfm", "[^other-note]\n[^other-note]:<!--"),
        // notes, and an HTML block left open at the document's end
        ("gfm", "[^foo]\n[^foo]:\n<style"),
        ("gfm", "a[^n]\n\n[^n]: x\n\n<!--\nb"),
        ("commonmark_x", "a[^n]\n\n[^n]: x\n\n<div>\nb"),
        ("pfm", "[^index]\n\n[^index]:\n[\n<div"),
        // a tag that goes on over a line ending starts no block
        ("commonmark", "<a f=\"\n\">"),
        // two definition lists in a row; an empty heading's attributes
        ("commonmark_x", "m\n:\n[f]:\"\nm\n\n:"),
        ("commonmark_x", "{#o}\n#"),
    ];
    let mut bad = Vec::new();
    for (format, input) in cases {
        let ext = pandadown::Extensions::from_format(format).unwrap();
        let d1 = pandadown::parse(input, ext);
        let m1 = pandadown::to_markdown(&d1, ext);
        let d2 = pandadown::parse(&m1, ext);
        let m2 = pandadown::to_markdown(&d2, ext);
        if merge_strs(d1) != merge_strs(d2) || m1 != m2 {
            bad.push(format!(
                "{format}: {input:?}\n  written {m1:?}\n  again   {m2:?}"
            ));
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

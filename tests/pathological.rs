//! Linear time on inputs built to be slow. Timing-based, so only run on
//! request, optimized, and one test at a time (each must have the CPU to
//! itself): `cargo test --release --test pathological -- --ignored
//! --test-threads=1`.

use std::time::Instant;

include!("common/pathological_cases.rs");

/// Did an input 8 times as long take more than linear time, `t8` after `t1`?
/// Linear: 8x; quadratic: 64x; small inputs are noisy, 2 ms allowed. Where
/// the short one fits the CPU's caches and the long one does not, a linear
/// one can pass 24x: then `t32`, of 4 times as long again (linear: 4x;
/// quadratic: 16x), decides.
fn superlinear(t1: f64, t8: f64, t32: impl FnOnce() -> f64) -> bool {
    t8 > 24.0 * t1 + 0.002 && t32() > 10.0 * t8
}

fn time(input: &str, format: &str) -> f64 {
    (0..3)
        .map(|_| {
            let t = Instant::now();
            let doc = pandadown::parse_format(input, format).unwrap();
            std::hint::black_box(pandadown::to_html(&doc));
            t.elapsed().as_secs_f64()
        })
        .fold(f64::MAX, f64::min)
}

#[test]
#[ignore]
fn linear_time() {
    let mut bad = Vec::new();
    for (name, format, make) in cases() {
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (time(&small, format), time(&big, format));
        if superlinear(t1, t8, || time(&make(640_000), format)) {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear: {bad:#?}");
}

/// The same inputs through the source map (`markdown_to_html_blocks`).
#[test]
#[ignore]
fn linear_time_blocks() {
    let time = |input: &str, format: &str| {
        let opts = pandadown::Options::new(pandadown::Extensions::from_format(format).unwrap());
        (0..3)
            .map(|_| {
                let t = Instant::now();
                std::hint::black_box(pandadown::markdown_to_html_blocks(input, &opts));
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    let mut bad = Vec::new();
    for (name, format, make) in cases() {
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (time(&small, format), time(&big, format));
        if superlinear(t1, t8, || time(&make(640_000), format)) {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear source map: {bad:#?}");
}

/// The same inputs through the source spans (`source_spans`), in their
/// format and in pfm.
#[test]
#[ignore]
fn linear_time_spans() {
    let time = |input: &str, format: &str| {
        let opts = pandadown::Options::new(pandadown::Extensions::from_format(format).unwrap());
        (0..3)
            .map(|_| {
                let t = Instant::now();
                std::hint::black_box(pandadown::source_spans(input, &opts));
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    let mut bad = Vec::new();
    for (name, format, make) in cases() {
        let (small, big) = (make(20_000), make(160_000));
        for format in [format, "pfm"] {
            let (t1, t8) = (time(&small, format), time(&big, format));
            if superlinear(t1, t8, || time(&make(640_000), format)) {
                bad.push(format!("{name} ({format}): {t1:.4}s -> {t8:.4}s"));
            }
        }
    }
    assert!(bad.is_empty(), "superlinear source spans: {bad:#?}");
}

/// The same inputs in pfm, whose extensions take other paths (all of
/// markdown's on by default): linear too.
#[test]
#[ignore]
fn linear_time_pfm() {
    let mut bad = Vec::new();
    for (name, format, make) in cases() {
        if format.starts_with("pfm") {
            continue;
        }
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (time(&small, "pfm"), time(&big, "pfm"));
        if superlinear(t1, t8, || time(&make(640_000), "pfm")) {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear in pfm: {bad:#?}");
}

/// Many files (pfm reads a metadata block at the top of each): ones that
/// open a block and never close it, and ones with a block each.
#[test]
#[ignore]
fn linear_time_files() {
    let time = |files: &[(String, String)]| {
        let (text, sources) = pandadown::join_files(files);
        let mut opts = pandadown::Options::new(pandadown::Extensions::PFM);
        opts.sources = sources;
        (0..3)
            .map(|_| {
                let t = Instant::now();
                std::hint::black_box(pandadown::parse_with(&text, &opts));
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    let mut bad = Vec::new();
    for (name, body) in [
        ("unclosed", "---\na: b\n"),
        ("closed", "---\na: b\n---\n\nc\n"),
    ] {
        let files = |n: usize| -> Vec<(String, String)> {
            (0..n)
                .map(|i| (format!("{i}.md"), body.to_owned()))
                .collect()
        };
        let (t1, t8) = (time(&files(2_000)), time(&files(16_000)));
        if superlinear(t1, t8, || time(&files(64_000))) {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear files: {bad:#?}");
}

/// The pfm writer (preserved and wrapped) on the same inputs, and on notes with emphasis inside
/// paragraphs with emphasis (each block's text is read back in several
/// attempts; a note's body was written again in each of its block's):
/// linear too.
#[test]
#[ignore]
fn linear_time_writer() {
    let ext = pandadown::Extensions::from_format("pfm").unwrap();
    // preserved and wrapped
    let write_time = |input: &str| {
        let doc = pandadown::parse(input, ext);
        let wrapped = pandadown::WriteOptions::default();
        (0..3)
            .map(|_| {
                let t = Instant::now();
                std::hint::black_box(pandadown::to_markdown(&doc, ext));
                std::hint::black_box(pandadown::to_markdown_with(&doc, ext, &wrapped));
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    let notes = |n: usize| "*a* _b_ x^[*c* _d_ y^[*e* z]] **f** w\n\n".repeat(n / 36);
    let mut bad = Vec::new();
    type Make = Box<dyn Fn(usize) -> String>;
    let mut all: Vec<(String, Make)> = cases()
        .into_iter()
        .filter(|(_, format, _)| !format.starts_with("pfm"))
        .map(|(name, _, make)| (name.to_string(), make))
        .collect();
    all.push((
        "notes with emphasis in emphasized paragraphs".into(),
        Box::new(notes),
    ));
    for (name, make) in all {
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (write_time(&small), write_time(&big));
        if superlinear(t1, t8, || write_time(&make(640_000))) {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear writer: {bad:#?}");
}

/// source_syntax (DESIGN.md, "The source's labels"): read and written with
/// labels, the same inputs and ones of labels.
#[test]
#[ignore]
fn linear_time_source_syntax() {
    let ext = pandadown::Extensions::from_format("pfm+source_syntax").unwrap();
    let time = |input: &str| {
        (0..3)
            .map(|_| {
                let t = Instant::now();
                let doc = pandadown::parse(input, ext);
                std::hint::black_box(pandadown::to_markdown(&doc, ext));
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    type Make = Box<dyn Fn(usize) -> String>;
    let mut all: Vec<(&str, Make)> = cases()
        .into_iter()
        .filter(|(_, format, _)| !format.starts_with("pfm"))
        .map(|(name, _, make)| (name, make))
        .collect();
    fn each(n: usize, f: impl Fn(usize) -> String) -> String {
        (0..n).map(f).collect()
    }
    let more: Vec<(&str, Make)> = vec![
        (
            "one link definition",
            Box::new(|n| "[l] [a *b*][l] ".repeat(n / 15) + "\n\n[l]: /l\n"),
        ),
        (
            "links after a long word",
            Box::new(|n| "x@".repeat(n / 4) + " " + &"[l] ".repeat(n / 8) + "\n\n[l]: /l\n"),
        ),
        (
            "many link definitions",
            Box::new(|n| each(n / 26, |i| format!("[l{i}]\n\n[l{i}]: /l{i}\n\n"))),
        ),
        (
            "many links in a paragraph",
            Box::new(|n| {
                each(n / 26, |i| format!("[l{i}] "))
                    + "\n\n"
                    + &each(n / 26, |i| format!("[l{i}]: /l\n"))
            }),
        ),
        (
            "one note",
            Box::new(|n| "a[^n] ".repeat(n / 6) + "\n\n[^n]: N @c.\n"),
        ),
        (
            "many notes",
            Box::new(|n| each(n / 26, |i| format!("a[^n{i}]\n\n[^n{i}]: b\n\n"))),
        ),
        (
            "numbered notes backwards",
            Box::new(|n| {
                each(n / 24, |i| format!("a[^{}] ", n - i))
                    + &each(n / 24, |i| format!("\n\n[^{}]: b", n - i))
            }),
        ),
        (
            "examples and their numbers",
            Box::new(|n| each(n / 26, |i| format!("(@e{i}) x @e{i} @e0\n"))),
        ),
        (
            "an example in nested tasks",
            Box::new(|n| {
                each((n / 200).min(400), |i| "  ".repeat(i) + "- [ ] a\n") + "(@e) x\n\n@e\n"
            }),
        ),
        (
            "headings with their identifiers, and links to them",
            Box::new(|n| each(n / 34, |i| format!("# H {i} {{#h-{i}}}\n\n[H {i}]\n\n"))),
        ),
        (
            "headings of links to headings",
            Box::new(|n| each(n / 24, |i| format!("# H{i} [x][H{i}]\n\n"))),
        ),
    ];
    all.extend(more);
    let mut bad = Vec::new();
    for (name, make) in all {
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (time(&small), time(&big));
        eprintln!("{name}: {t1:.4}s -> {t8:.4}s");
        if superlinear(t1, t8, || time(&make(640_000))) {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear source_syntax: {bad:#?}");
}

/// TaskPaper (`pandadown::taskpaper`): the model, the spans, the reader,
/// the HTML, the writer, the edits and some queries, on inputs built to be
/// slow for a trailing-tag scan, for indentation, or for queries.
#[test]
#[ignore]
fn linear_time_taskpaper() {
    use pandadown::taskpaper::{self, Date, DateTime, Outline, Query};
    let now = DateTime::midnight(Date::new(2026, 1, 1).unwrap());
    let queries: Vec<Query> = [
        "//*",
        "//*/following::*",
        "//*/preceding-sibling::*",
        "not @done except @done//*",
        "//@a = [d] today",
        "//count(*) > 1",
        "//*/ancestor-or-self::*",
    ]
    .iter()
    .map(|q| Query::parse(q).unwrap())
    .collect();
    let all = |text: &str| {
        let o = Outline::parse(text);
        std::hint::black_box(taskpaper::spans(text));
        let doc = taskpaper::read(text);
        std::hint::black_box(pandadown::to_html(&doc));
        std::hint::black_box(taskpaper::write(&doc));
        std::hint::black_box(taskpaper::to_html_blocks(text));
        std::hint::black_box(taskpaper::format(&o));
        std::hint::black_box(taskpaper::archive(&o));
        std::hint::black_box(taskpaper::project_counts(&o));
        for q in &queries {
            std::hint::black_box(q.evaluate(&o, now).ok());
        }
    };
    let time = |input: &str| {
        (0..3)
            .map(|_| {
                let t = Instant::now();
                all(input);
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    type Make = Box<dyn Fn(usize) -> String>;
    let cases: Vec<(&str, Make)> = vec![
        ("a line of tags", Box::new(|n| "@a ".repeat(n / 3))),
        (
            "a line of tags with values",
            Box::new(|n| "@a(b c) ".repeat(n / 8)),
        ),
        ("tags, then a word", Box::new(|n| "@a ".repeat(n / 3) + "x")),
        ("open parentheses", Box::new(|n| "@a(".repeat(n / 3) + ")")),
        (
            "close parentheses",
            Box::new(|n| "x".to_owned() + &")".repeat(n)),
        ),
        ("at signs", Box::new(|n| "@".repeat(n))),
        (
            "a word of name characters",
            Box::new(|n| "@".to_owned() + &"a".repeat(n) + ":"),
        ),
        ("flat tasks", Box::new(|n| "- a @done\n".repeat(n / 10))),
        (
            "deepening",
            Box::new(|n| {
                let mut s = String::new();
                let mut k = 0;
                while s.len() < n {
                    s.push_str(&"\t".repeat(k % 200));
                    s.push_str("- a @due(2026-01-01)\n");
                    k += 1;
                }
                s
            }),
        ),
        (
            "projects and dedents",
            Box::new(|n| "P: @done\n\t\t\t- a\n\tb\n\t\tc:\n".repeat(n / 24)),
        ),
        ("blank lines", Box::new(|n| " \t\n".repeat(n / 3))),
        ("line endings", Box::new(|n| "\r".repeat(n))),
    ];
    let mut bad = Vec::new();
    for (name, make) in cases {
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (time(&small), time(&big));
        if superlinear(t1, t8, || time(&make(640_000))) {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    // long queries
    let flat = "- a\n".repeat(1000);
    let o = Outline::parse(&flat);
    let qtime = |n: usize| {
        let q = vec!["a"; n].join(" or ") + " union " + &vec!["(b"; n / 64].join(" and ");
        let t = Instant::now();
        let parsed = Query::parse(&q);
        std::hint::black_box(parsed.map(|q| q.evaluate(&o, now)).ok());
        t.elapsed().as_secs_f64()
    };
    let (t1, t8) = (qtime(5_000), qtime(40_000));
    if superlinear(t1, t8, || qtime(160_000)) {
        bad.push(format!("long queries: {t1:.4}s -> {t8:.4}s"));
    }
    assert!(bad.is_empty(), "superlinear: {bad:#?}");
}

/// The writer's style (DESIGN.md, "The writer's style"): an input built
/// to be slow for each of its rules, through the writer (preserved and
/// wrapped) in pfm and commonmark_x, and the table model where it draws.
#[test]
#[ignore]
fn linear_time_writer_style() {
    type Make = Box<dyn Fn(usize) -> String>;
    // a grid table of `k` one-character columns, then one cell across them
    // all of a code span of `|` (each column edge would fall on one)
    let spanning = |n: usize| {
        let k = (n / 12).max(4);
        let border = "+-".repeat(k) + "+\n";
        let inner = format!(" `{}`", "|".repeat(2 * k - 5));
        format!(
            "{border}{}|\n{border}|{inner:<w$}|\n+{}+\n",
            "|a".repeat(k),
            "-".repeat(2 * k - 1),
            w = 2 * k - 1
        )
    };
    let cases: Vec<(&str, Make)> = vec![
        // identifiers left out when generated
        (
            "headings of the same text",
            Box::new(|n| "# a\n\n".repeat(n / 5)),
        ),
        (
            "headings and the identifiers they would make, given",
            Box::new(|n| {
                (0..n / 16)
                    .map(|i| format!("# a {{#a-{}}}\n\n# a\n\n", i + 1))
                    .collect()
            }),
        ),
        (
            "headings of many texts",
            Box::new(|n| (0..n / 12).map(|i| format!("## h {i}\n\n")).collect()),
        ),
        // a colon escaped only before an emoji
        ("a line of colons", Box::new(|n| ":".repeat(n))),
        ("colons and aliases", Box::new(|n| ":smile".repeat(n / 6))),
        (
            "colons before long words",
            Box::new(|n| (":".to_owned() + &"a".repeat(60)).repeat(n / 61)),
        ),
        // lists side by side
        (
            "bullet lists side by side",
            Box::new(|n| "- a\n\n* b\n\n".repeat(n / 10)),
        ),
        (
            "ordered lists side by side",
            Box::new(|n| "1. a\n\n1) b\n\n".repeat(n / 12)),
        ),
        // text read back with the definitions the document has
        (
            "a heading's text in brackets, escaped",
            Box::new(|n| "# a\n\n".to_owned() + &"\\[a\\] ".repeat(n / 6)),
        ),
        (
            "notes' labels as text",
            Box::new(|n| "x[^n]\n\n[^n]: y\n\n".to_owned() + &"\\[^1\\] ".repeat(n / 7)),
        ),
        // an inline note's text read back on its own
        (
            "inline notes side by side",
            Box::new(|n| "a^[b\\* ^[c]] ".repeat(n / 13)),
        ),
        (
            "inline notes in inline notes",
            Box::new(|n| "a^[b* ".repeat(n / 40) + &"]".repeat(n / 40)),
        ),
        // lean, then escaped as needed, then generously
        (
            "delimiters that pair with nothing",
            Box::new(|n| "\\*a \\[b \\`c \\$d ".repeat(n / 16)),
        ),
        (
            "tables of one word",
            Box::new(|n| "| a |\n|---|\n| 1. |\n\n: b\n3\\. c\n\n".repeat(n / 33)),
        ),
        // rules
        ("rules", Box::new(|n| "---\n\n".repeat(n / 5))),
        (
            "rules in tight items",
            Box::new(|n| "- a\n  ***\n- ***\n".repeat(n / 16)),
        ),
        // tables aligned
        (
            "a pipe table of many rows",
            Box::new(|n| "| a | b |\n|---|--:|\n".to_owned() + &"| 1 | 22 |\n".repeat(n / 11)),
        ),
        (
            "a wide pipe table",
            Box::new(|n| {
                "|a".repeat(n / 6)
                    + "|\n"
                    + &"|-".repeat(n / 6)
                    + "|\n"
                    + &"|b".repeat(n / 6)
                    + "|\n"
            }),
        ),
        ("a spanning grid cell of pipes", Box::new(spanning)),
        // plain YAML
        (
            "a metadata block of many keys",
            Box::new(|n| {
                let mut s = String::from("---\n");
                for i in 0..n / 16 {
                    s.push_str(&format!("k{i}: v {i}\n"));
                }
                s + "---\n\nx\n"
            }),
        ),
        // divs, definitions, line blocks
        (
            "divs of one class",
            Box::new(|n| "::: note\nx\n:::\n\n".repeat(n / 16)),
        ),
        (
            "definitions",
            Box::new(|n| "a\n: b\n\n  c\n\n".repeat(n / 12)),
        ),
        (
            "indented line blocks",
            Box::new(|n| "|    x\n".repeat(n / 7)),
        ),
        // the writer's fixes (2026-12-17): smart's ASCII on one long line,
        // line blocks' empty lines, notes in notes, links in links
        (
            "smart's dashes, apostrophes and ellipses on one line",
            Box::new(|n| "a -- it's ... ".repeat(n / 14)),
        ),
        (
            "line blocks' empty lines and continuations",
            Box::new(|n| "| a\n|\n  b\n".repeat(n / 10)),
        ),
        (
            "inline notes in inline notes",
            Box::new(|n| "a^[b^[c]] ".repeat(n / 10)),
        ),
        (
            "tight items of a div with attributes and two lists",
            Box::new(|n| "- a\n  ::: d\n  b\n  :::\n  - c\n  * d\n".repeat(n / 38)),
        ),
        // example lists (2026-12-17): labels used again and `(#)` items;
        // notes that hold examples placed among the blocks, where their
        // starts are the next number, or where a block needs their count
        (
            "example lists starting at labels used again",
            Box::new(|n| {
                (0..n / 40)
                    .map(|i| format!("(@l{i}) a\n(#) b\n\nT\n\n(@l{i}) c\n\n"))
                    .collect()
            }),
        ),
        (
            "notes with examples read before the body's",
            Box::new(|n| {
                (0..n / 40)
                    .map(|i| format!("[^{i}]: (@) a\n\nT[^{i}].\n\n(@) b\n\n"))
                    .collect()
            }),
        ),
        (
            "notes with examples that a last list needs",
            Box::new(|n| {
                let notes: String = (0..n / 40)
                    .map(|i| format!("T[^{i}].\n\n[^{i}]: (@x) n\n    (@) m\n\n"))
                    .collect();
                format!("(@x) a\n\n{notes}(@) z\n")
            }),
        ),
    ];
    let mut bad = Vec::new();
    for format in ["pfm", "commonmark_x"] {
        let ext = pandadown::Extensions::from_format(format).unwrap();
        let opts = pandadown::Options::new(ext);
        let write_time = |input: &str| {
            let doc = pandadown::parse(input, ext);
            let wrapped = pandadown::WriteOptions::default();
            (0..3)
                .map(|_| {
                    let t = Instant::now();
                    std::hint::black_box(pandadown::to_markdown(&doc, ext));
                    std::hint::black_box(pandadown::to_markdown_with(&doc, ext, &wrapped));
                    for t in pandadown::table::tables(input, &opts) {
                        std::hint::black_box(t.to_grid());
                        std::hint::black_box(t.to_pipe().ok());
                    }
                    t.elapsed().as_secs_f64()
                })
                .fold(f64::MAX, f64::min)
        };
        for (name, make) in &cases {
            let (small, big) = (make(20_000), make(160_000));
            let (t1, t8) = (write_time(&small), write_time(&big));
            eprintln!("{name} ({format}): {t1:.4}s -> {t8:.4}s");
            if superlinear(t1, t8, || write_time(&make(640_000))) {
                bad.push(format!("{name} ({format}): {t1:.4}s -> {t8:.4}s"));
            }
        }
    }
    assert!(bad.is_empty(), "superlinear writer style: {bad:#?}");
}

/// Tables through the CommonMark flavours' writers (DESIGN.md, "Tables in
/// the CommonMark flavours"): pfm's grid tables, read and written as HTML
/// (gfm, commonmark_x, commonmark), flattened into a pipe table
/// (gfm-raw_html) and as text (commonmark-raw_html), preserved and wrapped.
#[test]
#[ignore]
fn linear_time_writer_tables() {
    type Make = Box<dyn Fn(usize) -> String>;
    let cases: Vec<(&str, Make)> = vec![
        (
            "a grid table of many rows with line breaks",
            Box::new(|n| {
                "+----+----+\n| a  | b  |\n+====+====+\n".to_owned()
                    + &"| 1\\ | 2  |\n| x  |    |\n+----+----+\n".repeat(n / 36)
            }),
        ),
        (
            "a grid table of many rows spanning two",
            Box::new(|n| {
                "+----+----+\n| a  | b  |\n+====+====+\n".to_owned()
                    + &"| 1  | 2  |\n+    +----+\n|    | 3  |\n+----+----+\n".repeat(n / 48)
            }),
        ),
        (
            "a wide grid table with a merged cell",
            Box::new(|n| {
                let k = (n / 8).max(2);
                format!(
                    "{b}{h}|\n{b}| x{s}|\n+{d}+\n",
                    b = "+-".repeat(k) + "+\n",
                    h = "|a".repeat(k),
                    s = " ".repeat(2 * k - 3),
                    d = "-".repeat(2 * k - 1)
                )
            }),
        ),
        (
            "a cell of code of blank lines",
            Box::new(|n| {
                format!(
                    "+------+\n| a    |\n+======+\n| ```  |\n| x    |\n{}| ```  |\n+------+\n",
                    "|      |\n| x    |\n".repeat(n / 18)
                )
            }),
        ),
        (
            "tables in tight items",
            Box::new(|n| "- a\n\n  | b |\n  |---|\n  | c |\n- d\n".repeat(n / 30)),
        ),
        (
            "a pipe table of many rows",
            Box::new(|n| "| a | b |\n|---|--:|\n".to_owned() + &"| 1 | 22 |\n".repeat(n / 11)),
        ),
    ];
    let pfm = pandadown::Extensions::from_format("pfm").unwrap();
    let mut bad = Vec::new();
    for format in [
        "gfm",
        "commonmark_x",
        "commonmark",
        "gfm-raw_html",
        "commonmark-raw_html",
    ] {
        let ext = pandadown::Extensions::from_format(format).unwrap();
        let write_time = |input: &str| {
            let doc = pandadown::parse(input, pfm);
            let wrapped = pandadown::WriteOptions::default();
            (0..3)
                .map(|_| {
                    let t = Instant::now();
                    std::hint::black_box(pandadown::to_markdown(&doc, ext));
                    std::hint::black_box(pandadown::to_markdown_with(&doc, ext, &wrapped));
                    t.elapsed().as_secs_f64()
                })
                .fold(f64::MAX, f64::min)
        };
        for (name, make) in &cases {
            let (small, big) = (make(20_000), make(160_000));
            let (t1, t8) = (write_time(&small), write_time(&big));
            eprintln!("{name} ({format}): {t1:.4}s -> {t8:.4}s");
            if superlinear(t1, t8, || write_time(&make(640_000))) {
                bad.push(format!("{name} ({format}): {t1:.4}s -> {t8:.4}s"));
            }
        }
    }
    assert!(bad.is_empty(), "superlinear writer tables: {bad:#?}");
}

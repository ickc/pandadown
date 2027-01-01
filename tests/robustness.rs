//! Deep nesting, odd bytes and big inputs: no panic, no stack overflow:
//! optimized, in a thread with 1 MiB of stack (wasm32's default); without
//! optimization, 2 MiB (Rust's default for a thread).

use std::thread;

fn run_small_stack<F: FnOnce() + Send + 'static>(f: F) {
    thread::Builder::new()
        .stack_size(if cfg!(debug_assertions) {
            2 << 20
        } else {
            1 << 20
        })
        .spawn(f)
        .unwrap()
        .join()
        .expect("no panic, no stack overflow");
}

fn exercise(input: String, format: &'static str) {
    run_small_stack(move || {
        let doc = pandadown::parse_format(&input, format).unwrap();
        let html = pandadown::to_html(&doc);
        let json = pandadown::panir::to_string(&doc);
        assert!(!html.is_empty() || input.trim().is_empty());
        assert!(!json.is_empty());
        drop(doc);
        // and the source map's way
        let opts = pandadown::Options::new(pandadown::Extensions::from_format(format).unwrap());
        let blocks = pandadown::markdown_to_html_blocks(&input, &opts);
        assert!(!blocks.is_empty());
        // and the source spans
        let spans = pandadown::source_spans(&input, &opts);
        assert!(spans.iter().all(|s| s.range.end <= input.len()));
    });
}

#[test]
fn deep_block_quotes() {
    exercise("> ".repeat(100_000) + "a", "commonmark");
}

#[test]
fn deep_lists() {
    let s: String = (0..2000).map(|i| " ".repeat(2 * i) + "- a\n").collect();
    exercise(s, "commonmark");
    exercise("- ".repeat(50_000) + "a", "commonmark");
    exercise("1. ".repeat(50_000) + "a", "commonmark_x");
}

#[test]
fn deep_divs_and_notes() {
    let s: String = (0..2000).map(|i| ":".repeat(3 + i) + " a\n").collect();
    exercise(s, "commonmark_x");
    exercise("[^a]: ".repeat(10_000) + "x\n\n[^a]\n", "commonmark_x");
    exercise(": ".repeat(10_000) + "x", "commonmark_x");
    exercise(
        "a\n".to_owned() + &": ".repeat(10_000) + "x",
        "commonmark_x",
    );
}

#[test]
fn deep_inlines() {
    exercise(
        "*a **a ".repeat(50_000) + "b" + &" a** a*".repeat(50_000),
        "commonmark",
    );
    exercise(
        "[".repeat(50_000) + "a" + &"](b)".repeat(50_000),
        "commonmark",
    );
    exercise(
        "![".repeat(50_000) + "a" + &"](b)".repeat(50_000),
        "commonmark",
    );
    exercise(
        "[".repeat(50_000) + "a" + &"]{.c}".repeat(50_000),
        "commonmark_x",
    );
    exercise(
        "~".repeat(50_000) + "a" + &"~".repeat(50_000),
        "commonmark_x",
    );
    exercise(
        "\"".repeat(50_000) + "a" + &"\"".repeat(50_000),
        "commonmark_x",
    );
}

#[test]
fn odd_bytes() {
    exercise("a\0b\r\nc\rd\u{feff}e\u{2028}".repeat(1000), "commonmark_x");
    exercise("\t> \t- \t1.\t```\t".repeat(1000), "commonmark_x");
    exercise("é\u{301}a\u{308}\u{1F600}".repeat(1000), "gfm");
}

#[test]
fn deep_blocks_and_inlines() {
    let inline = "*a **a ".repeat(500) + "b" + &" a** a*".repeat(500);
    exercise("> ".repeat(500) + &inline, "commonmark");
    exercise(
        "- ".repeat(500) + &"[".repeat(500) + "a" + &"]{.c}".repeat(500),
        "commonmark_x",
    );
    let s: String = (0..500).map(|i| ":".repeat(3 + i) + " a\n").collect();
    exercise(
        s + "> - 1. " + "_a " + &"*".repeat(1000) + "x" + &"*".repeat(1000),
        "commonmark_x",
    );
}

/// Random text from characters markdown cares about (and some it doesn't),
/// with every extension on: no panic in the reader or any writer.
#[test]
fn random_text() {
    const PIECES: &[&str] = &[
        "*",
        "_",
        "**",
        "~",
        "^",
        "`",
        "```",
        "~~~",
        ":::",
        "$",
        "$$",
        "[",
        "]",
        "(",
        ")",
        "![",
        "[^",
        "]:",
        "{",
        "}",
        "{#a .b c=d}",
        "{=html}",
        "<",
        ">",
        "</div>",
        "<div>",
        "<!--",
        "-->",
        "&",
        "&amp;",
        "&#x41;",
        "\\",
        "\n",
        "\n\n",
        "\t",
        " ",
        "    ",
        "-",
        "+",
        "1.",
        "a)",
        "(i)",
        "#",
        "|",
        "|-|",
        ":",
        ":smile:",
        "'",
        "\"",
        "...",
        "--",
        "http://a.b",
        "www.x.y",
        "a@b.c",
        "> [!NOTE]",
        "- [ ]",
        "[[w|x]]",
        "---\nk: v\n---\n",
        "é",
        "\u{301}",
        "日本",
        "\u{a0}",
        "\0",
        "\r\n",
        "\r",
        "x",
        "word ",
    ];
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    let mut rand = move |k: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % k as u64) as usize
    };
    let all = pandadown::Extension::all().fold(pandadown::Extensions::COMMONMARK, |e, x| e.with(x));
    let formats = [
        pandadown::Extensions::COMMONMARK,
        pandadown::Extensions::COMMONMARK_X,
        pandadown::Extensions::GFM,
        all.without(pandadown::Extension::WikilinksTitleBeforePipe),
        all,
    ];
    let n: usize = std::env::var("PANDADOWN_RANDOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(3000);
    for _ in 0..n {
        let len = 1 + rand(40);
        let text: String = (0..len).map(|_| PIECES[rand(PIECES.len())]).collect();
        let ext = formats[rand(formats.len())];
        let opts = pandadown::Options::new(ext);
        let doc = pandadown::parse_with(&text, &opts);
        let _ = pandadown::to_html(&doc);
        let _ = pandadown::to_markdown(&doc, ext);
        let _ = pandadown::markdown_to_html(&text, &opts);
        let mut json = Vec::new();
        pandadown::markdown_to_json(&text, &opts, &mut json).unwrap();
    }
}

/// A grid table indented, then a line whose character straddles that
/// indentation (found by the roundtrip fuzzer, 2026-11-26).
#[test]
fn grid_table_indent_inside_a_character() {
    for input in [
        "  +-------+-------+\n|\u{fffd}Mars  | 2 |\n+-------+-------+\n",
        "  +---+\n|\u{e9}\n",
        "   +---+\n|\u{1f600} a |\n",
    ] {
        exercise(input.to_owned(), "pfm");
        exercise(input.to_owned(), "pfm-grid_tables_x");
    }
}

/// TaskPaper nested as deep as indentation goes (the model stops at 127
/// levels): the reader, the HTML, the writer, the edits.
#[test]
fn taskpaper_deep() {
    use pandadown::taskpaper;
    let deep: String = (0..3000).map(|i| "\t".repeat(i) + "- a @done\n").collect();
    let notes: String = (0..3000).map(|i| " ".repeat(i) + "n:\n").collect();
    for text in [deep, notes, "\t".repeat(100_000) + "x"] {
        run_small_stack(move || {
            let doc = taskpaper::read(&text);
            assert!(!pandadown::to_html(&doc).is_empty());
            let written = taskpaper::write(&doc);
            assert_eq!(taskpaper::read(&written), doc);
            assert!(!taskpaper::to_html_blocks(&text).is_empty());
            let _ = pandadown::panir::to_string(&doc);
            let o = taskpaper::Outline::parse(&text);
            let _ = taskpaper::archive(&o);
            let _ = taskpaper::format(&o);
            let q = taskpaper::Query::parse("//a//* union //*/ancestor::*").unwrap();
            let now = taskpaper::DateTime::midnight(taskpaper::Date::new(2026, 1, 1).unwrap());
            let _ = q.evaluate(&o, now);
        });
    }
}

/// Many small tables, each a wide header over short rows, are filled within
/// bounds of the text, wherever they are.
#[test]
fn many_tables_of_short_rows() {
    let table = |indent: &str, end: &str| {
        let (head, rule) = ("|a".repeat(300), "|-".repeat(300));
        let pad = |s: &str| format!("{indent}{s:<602}{end}\n");
        pad(&(head + "|")) + &pad(&(rule + "|")) + &pad("|b|").repeat(300)
    };
    let short = (format!("{}\n{}\n", "|a".repeat(300) + "|", "|-".repeat(300) + "|")
        + &"|b|\n".repeat(300)
        + "\n")
        .repeat(60);
    let line = format!("+{}+\n", "-".repeat(604));
    let grid = line.clone() + &(table("| ", " |") + &line).repeat(3);
    let yaml = (0..60).fold("---\n".to_string(), |s, k| {
        let value = table("  ", "").replace(" \n", "\n");
        let value: String = value
            .lines()
            .map(|l| format!("{}\n", l.trim_end()))
            .collect();
        s + &format!("k{k}: |\n{value}")
    }) + "---\n\nx\n";
    for (what, text, per_byte) in [
        ("tables", short, 30),
        ("cells", grid, 200),
        ("metadata", yaml, 200),
    ] {
        let doc = pandadown::parse_format(&text, "pfm").unwrap();
        let json = pandadown::panir::to_string(&doc);
        assert!(json.contains("Table"), "{what}");
        println!(
            "{what}: {} KB, {} KB of JSON",
            text.len() / 1000,
            json.len() / 1000
        );
        assert!(
            json.len() < 20_000_000 + per_byte * text.len(),
            "{what}: {} of {}",
            json.len(),
            text.len()
        );
    }
}

/// Files joined, each with a metadata block whose aliases are just within
/// the limit: the later ones share one.
#[test]
fn aliases_in_many_files() {
    let file = |k: usize| {
        let list = |x: &str| vec![x; 8].join(",");
        let first = format!("---\nk{k}a0: &k{k}a0 [{}]\n", list("x"));
        (1..5).fold(first, |s, i| {
            let alias = format!("*k{k}a{}", i - 1);
            s + &format!("k{k}a{i}: &k{k}a{i} [{}]\n", list(&alias))
        }) + "---\n\nw\n"
    };
    let files: Vec<(String, String)> = (0..50).map(|k| (format!("{k}.md"), file(k))).collect();
    let (text, sources) = pandadown::join_files(&files);
    let mut opts = pandadown::Options::new(pandadown::Extensions::PFM);
    opts.sources = sources;
    let json = pandadown::panir::to_string(&pandadown::parse_with(&text, &opts));
    assert!(json.contains("k0a4") && json.contains("k1a4"));
    assert!(json.len() < 10_000_000, "{} of {}", json.len(), text.len());
}

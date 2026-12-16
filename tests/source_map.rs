//! The source map of the top level (`markdown_to_html_blocks`): its pieces
//! joined are `markdown_to_html`'s HTML exactly, and its lines keep their
//! properties, on every test input and on random documents; and the rules
//! for what pandoc's sourcepos cannot show (pfm's syntax), case by case.
//! The comparison with pandoc's sourcepos itself is
//! `scripts/check_sourcepos.py` (DESIGN.md, "Source positions").

use std::fs;

use pandadown::{Extensions, HtmlBlock, Options, markdown_to_html, markdown_to_html_blocks};
use serde::Deserialize;

#[path = "common/expected.rs"]
mod expected;

#[derive(Deserialize)]
struct Suite {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    format: String,
    markdown: String,
}

/// The input's lines as the reader counts them (`\n`, `\r\n`, a lone `\r`).
fn lines_of(text: &str) -> Vec<&str> {
    let mut lines = Vec::new();
    let mut rest = text;
    while let Some(k) = rest.find(['\n', '\r']) {
        lines.push(&rest[..k]);
        let skip = if rest[k..].starts_with("\r\n") { 2 } else { 1 };
        rest = &rest[k + skip..];
    }
    if !rest.is_empty() {
        lines.push(rest);
    }
    lines
}

fn blank(line: &str) -> bool {
    line.bytes().all(|b| b == b' ' || b == b'\t')
}

/// What every input must give; `Err` says what went wrong.
fn check(text: &str, ext: Extensions) -> Result<(), String> {
    let opts = Options::new(ext);
    let blocks = markdown_to_html_blocks(text, &opts);
    let joined: String = blocks.iter().map(|b| b.html.as_str()).collect();
    if joined != markdown_to_html(text, &opts) {
        return Err("the pieces joined are not markdown_to_html's HTML".into());
    }
    // only the last piece may have no lines
    if blocks.iter().rev().skip(1).any(|b| b.lines.is_none()) {
        return Err("a piece without lines before the end".into());
    }
    let lines = lines_of(text);
    let mut covered = vec![false; lines.len()];
    let mut after = 0;
    for b in &blocks {
        let Some((first, last)) = b.lines else {
            continue;
        };
        if first <= after || last < first || last > lines.len() {
            return Err(format!(
                "lines {first}-{last} after {after}, of {}",
                lines.len()
            ));
        }
        if blank(lines[first - 1]) || blank(lines[last - 1]) {
            return Err(format!("lines {first}-{last} begin or end blank"));
        }
        covered[first - 1..last].iter_mut().for_each(|c| *c = true);
        after = last;
    }
    // A line no piece has is part of something that makes no block of its
    // own (metadata, a footnote's or link's definition, an attribute block
    // for nothing): the run of such lines, read alone, makes none either.
    let mut i = 0;
    while i < lines.len() {
        if covered[i] || blank(lines[i]) {
            i += 1;
            continue;
        }
        let start = i;
        while i < lines.len() && !covered[i] {
            i += 1;
        }
        let run = lines[start..i].join("\n") + "\n";
        if let Some(b) = markdown_to_html_blocks(&run, &opts)
            .iter()
            .find(|b| b.lines.is_some())
        {
            return Err(format!(
                "lines {}-{i} are in no piece, but alone they make {:?}",
                start + 1,
                b.html
            ));
        }
    }
    Ok(())
}

fn test_inputs() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for p in expected::files() {
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
        out.extend(suite.cases.into_iter().map(|c| (c.format, c.markdown)));
    }
    out
}

#[test]
fn every_test_input() {
    let mut bad = Vec::new();
    for (format, text) in test_inputs() {
        let Ok(ext) = Extensions::from_format(&format) else {
            continue;
        };
        if let Err(e) = check(&text, ext) {
            bad.push(format!("{format}: {e}\n{text}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} failed:\n{}",
        bad.len(),
        bad.join("\n--\n")
    );
}

/// `PANDADOWN_RANDOM=n` for more (default 2000).
#[test]
fn random_documents() {
    let inputs: Vec<String> = test_inputs().into_iter().map(|(_, t)| t).collect();
    let n: usize = std::env::var("PANDADOWN_RANDOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2000);
    let mut seed: u64 = 0x5851_f42d_4c95_7f2d;
    let mut rand = move |k: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % k as u64) as usize
    };
    let formats = ["commonmark", "commonmark_x", "gfm", "pfm"];
    let endings = ["\n", "\r\n", "\r"];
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
            lines.join(endings[rand(3)]) + "\n"
        };
        let fmt = formats[rand(4)];
        if let Err(e) = check(&doc, Extensions::from_format(fmt).unwrap()) {
            bad.push(format!("{fmt}: {e}\n{doc:?}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} failed:\n{}",
        bad.len(),
        bad.join("\n--\n")
    );
}

/// Each piece's lines, `None` for the end.
fn lines(text: &str, format: &str) -> Vec<Option<(usize, usize)>> {
    let ext = Extensions::from_format(format).unwrap();
    let blocks = markdown_to_html_blocks(text, &Options::new(ext));
    check(text, ext).unwrap();
    blocks.iter().map(|b| b.lines).collect()
}

#[test]
fn pieces() {
    let blocks =
        markdown_to_html_blocks("# A\n\nb[^1]\n\n[^1]: c\n", &Options::new(Extensions::GFM));
    let html: Vec<&str> = blocks.iter().map(|b| b.html.as_str()).collect();
    assert_eq!(html[0], "<h1 id=\"a\">A</h1>");
    assert!(html[1].starts_with("\n<p>b<a href=\"#fn1\""), "{html:?}");
    assert!(
        html[2].starts_with("\n<section id=\"footnotes\""),
        "{html:?}"
    );
    assert_eq!(blocks[2].lines, None);
    // nothing written: one piece, the end
    assert_eq!(
        markdown_to_html_blocks("", &Options::default()),
        [HtmlBlock {
            html: "\n".into(),
            lines: None
        }]
    );
    // raw TeX, which pandoc's HTML leaves out: an empty piece where it is
    let b = markdown_to_html_blocks("a\n\n\\newpage\n\nb\n", &Options::new(pfm()));
    assert_eq!(b[1].html, "");
    assert_eq!(b[1].lines, Some((3, 3)));
}

fn pfm() -> Extensions {
    Extensions::from_format("pfm").unwrap()
}

/// The lines are the input's: line endings of every kind, tabs, a byte
/// order mark and text that NFC changes move nothing.
#[test]
fn lines_of_the_input() {
    let want = [Some((1, 2)), Some((4, 4)), Some((7, 9)), None];
    for nl in ["\n", "\r\n", "\r"] {
        let text = [
            "\u{feff}a",
            "\tb",
            "",
            "# c",
            "",
            "",
            "```",
            "e\u{301}",
            "```",
            "",
        ]
        .join(nl);
        assert_eq!(lines(&text, "commonmark"), want, "{nl:?}");
        // and without a final line ending
        assert_eq!(lines(text.trim_end(), "commonmark"), want, "{nl:?}");
    }
}

/// The rules where pandoc's sourcepos differs (scripts/check_sourcepos.py
/// counts the differences): blank lines at the end are no block's; a
/// setext heading begins with its text; a pipe table with its header; an
/// attribute block's lines are the block's that it is for.
#[test]
fn rules_where_pandoc_differs() {
    // a list, a code block left open, a definition list: to their last
    // line that is not blank
    assert_eq!(
        lines("- a\n\n- b\n\n\npara\n", "gfm"),
        [Some((1, 3)), Some((6, 6)), None]
    );
    assert_eq!(
        lines("x\n\n```\ncode\n\n\n", "gfm"),
        [Some((1, 1)), Some((3, 4)), None]
    );
    // a block that the next interrupts ends before it
    assert_eq!(
        lines("text\n- a\n", "gfm"),
        [Some((1, 1)), Some((2, 2)), None]
    );
    assert_eq!(lines("Title\n=====\n", "gfm"), [Some((1, 2)), None]);
    assert_eq!(lines("| a |\n|---|\n| b |\n", "gfm"), [Some((1, 3)), None]);
    assert_eq!(
        lines("{#x}\n# h\n\n{.c}\n\n    code\n", "commonmark_x"),
        [Some((1, 2)), Some((4, 6)), None]
    );
}

/// What makes no block has no piece: metadata, notes' definitions (their
/// text is in the end piece), link reference definitions, an attribute
/// block before nothing.
#[test]
fn what_has_no_piece() {
    let yaml = "---\ntitle: T\n---\n\n# h\n";
    assert_eq!(lines(yaml, "commonmark_x"), [Some((5, 5)), None]);
    assert_eq!(lines(yaml, "pfm"), [Some((5, 5)), None]);
    assert_eq!(lines("% T\n% A\n\nx\n", "pfm"), [Some((4, 4)), None]);
    assert_eq!(
        lines("a[^1]\n\n[^1]: n\n\n    more\n\nb\n", "commonmark_x"),
        [Some((1, 1)), Some((7, 7)), None]
    );
    assert_eq!(
        lines("a\n\n[x]: /u\n[y]: /v\n\nb [x]\n", "pfm"),
        [Some((1, 1)), Some((6, 6)), None]
    );
    // a definition list whose term comes before a footnote's definition
    // (found by fuzzing: the list before it took the term's line too)
    assert_eq!(
        lines("-\n\x04\n[^1]:\n:\n", "commonmark_x"),
        [Some((1, 1)), Some((2, 4)), None]
    );
    // a paragraph's leading definitions are its (as pandoc's sourcepos)
    assert_eq!(lines("[x]: /u\nb [x]\n", "gfm"), [Some((1, 2)), None]);
    assert_eq!(lines("a\n\n{#x}\n", "commonmark_x"), [Some((1, 1)), None]);
}

/// pfm's own syntax, which has no oracle: the rules, pinned.
#[test]
fn pfm_rules() {
    // a fenced div, to its closing fence
    assert_eq!(
        lines("::: note\na\n\nb\n:::\n\nc\n", "pfm"),
        [Some((1, 5)), Some((7, 7)), None]
    );
    // a table with its caption, before or after it
    let pipe = "| a |\n|---|\n| b |\n";
    assert_eq!(
        lines(&format!("{pipe}\n: Cap\n\nx\n"), "pfm"),
        [Some((1, 5)), Some((7, 7)), None]
    );
    assert_eq!(
        lines(&format!("Table: Cap\n\n{pipe}\nx\n"), "pfm"),
        [Some((1, 5)), Some((7, 7)), None]
    );
    let grid = "+---+\n| a |\n+===+\n| b |\n+---+\n";
    assert_eq!(
        lines(&format!("{grid}: Cap\n\n  more\n"), "pfm"),
        [Some((1, 8)), None]
    );
    // a definition list, from its first term
    assert_eq!(
        lines(
            "x\n\nTerm\n: one\n\nTerm 2\n\n:   two\n\n    more\n\ny\n",
            "pfm"
        ),
        [Some((1, 1)), Some((3, 10)), Some((12, 12)), None]
    );
    // a line block
    assert_eq!(
        lines("| a\n|   b\n  c\n\nd\n", "pfm"),
        [Some((1, 3)), Some((5, 5)), None]
    );
    // raw TeX: an environment, to its end
    assert_eq!(
        lines("\\begin{tabular}{l}\na\n\n\\end{tabular}\n\nb\n", "pfm"),
        [Some((1, 4)), Some((6, 6)), None]
    );
    // a footnote's definition is no piece; its text is in the end piece
    assert_eq!(
        lines("a[^n]\n\n[^n]: one\n\n    two\n\nb\n", "pfm"),
        [Some((1, 1)), Some((7, 7)), None]
    );
    // native_divs: a `<div>` with what it holds, to its `</div>`
    assert_eq!(
        lines("<div class=\"x\">\n\na\n\n</div>\n\nb\n", "pfm"),
        [Some((1, 5)), Some((7, 7)), None]
    );
    // display math over lines is its paragraph's; a line in it that
    // starts a block starts it (commonmark_x's reading)
    assert_eq!(
        lines("$$\nx\ny\n$$\n\nz\n", "pfm"),
        [Some((1, 4)), Some((6, 6)), None]
    );
    assert_eq!(
        lines("$$\nx\n# y\n$$\n\nz\n", "pfm"),
        [Some((1, 2)), Some((3, 3)), Some((4, 4)), Some((6, 6)), None]
    );
    // abbreviations' definitions make no block
    assert_eq!(
        lines("a\n\n*[HTML]: Hyper Text\n\nb HTML\n", "pfm+abbreviations"),
        [Some((1, 1)), Some((5, 5)), None]
    );
    // an example list, and a paragraph that refers to it
    assert_eq!(
        lines("(@a) one\n(@b) two\n\nSee @a.\n", "pfm"),
        [Some((1, 2)), Some((4, 4)), None]
    );
}

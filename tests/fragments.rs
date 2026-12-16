//! A text read in fragments (`Options::fragments`): one document for what a
//! document resolves as a whole (references, notes, identifiers, example
//! numbers), a block structure of its own for each fragment, and the lines
//! between them not read.

use pandadown::{
    Extensions, HtmlBlock, Options, Span, SpanKind, markdown_to_html, markdown_to_html_blocks,
    parse_with, source_spans,
};

fn pfm() -> Extensions {
    Extensions::from_format("pfm").unwrap()
}

fn with(fragments: &[(usize, usize)]) -> Options {
    let mut o = Options::new(pfm());
    o.fragments = fragments.to_vec();
    o
}

/// The text's lines `a..=b` (from 1), each ended.
fn lines(text: &str, (a, b): (usize, usize)) -> String {
    text.lines()
        .skip(a - 1)
        .take(b + 1 - a)
        .map(|l| format!("{l}\n"))
        .collect()
}

/// A notebook-like text: Markdown, a code cell that must not be read, more
/// Markdown.
const CELLS: &str = "\
A claim.[^far] A [link][ref] defined below.[^near]

[^near]: Near note.
```python
[ref]: https://example.org/not-this-one
[^far]: Not this one either.
```
See [link][ref] again and [Heading two].

[^far]: Far note, defined in another fragment.

[ref]: https://example.org/ref

## Heading two
";

#[test]
fn definitions_are_one_documents() {
    let f = [(1, 3), (8, 14)];
    // the same as the fragments joined, read as one document
    let joined = format!("{}\n{}", lines(CELLS, f[0]), lines(CELLS, f[1]));
    let html = markdown_to_html(CELLS, &with(&f));
    assert_eq!(html, markdown_to_html(&joined, &Options::new(pfm())));
    assert!(html.contains(r#"<a href="https://example.org/ref">link</a>"#));
    assert!(html.contains("Far note, defined in another fragment."));
    assert!(!html.contains("not-this-one") && !html.contains("Not this one"));
    // the notes, numbered across the fragments, are written once, at the
    // end
    let blocks = markdown_to_html_blocks(CELLS, &with(&f));
    let end = blocks.last().unwrap();
    assert_eq!(end.lines, None);
    assert!(end.html.contains("Far note") && end.html.contains("Near note"));
    assert_eq!(end.html.matches("<li id=\"fn").count(), 2);
    // the lines are the text's
    let lines: Vec<_> = blocks.iter().filter_map(|b| b.lines).collect();
    assert_eq!(lines, [(1, 1), (8, 8), (14, 14)]);
    // the source spans: the references are a link and notes, and the code
    // between is not read
    let spans = source_spans(CELLS, &with(&f));
    let at = |kind: SpanKind| -> Vec<&str> {
        spans
            .iter()
            .filter(|s| s.kind == kind)
            .map(|s| &CELLS[s.range.clone()])
            .collect()
    };
    assert_eq!(
        at(SpanKind::Link),
        ["[link][ref]", "[link][ref]", "[Heading two]"]
    );
    assert_eq!(at(SpanKind::FootnoteReference), ["[^far]", "[^near]"]);
    assert_eq!(at(SpanKind::LinkDefinition).len(), 1);
    assert!(
        spans
            .iter()
            .all(|s| s.range.end <= CELLS.find("```").unwrap()
                || s.range.start >= CELLS.find("See").unwrap())
    );
}

#[test]
fn a_label_defined_twice_is_as_in_one_document() {
    let text = "[x][r] and [^n]\n\n[r]: /first\n\n[^n]: First.\n\n[r]: /second\n\n[^n]: Second.\n";
    let html = markdown_to_html(text, &with(&[(1, 5), (6, 9)]));
    assert_eq!(html, markdown_to_html(text, &Options::new(pfm())));
    assert!(html.contains("/first") && html.contains("First."));
    assert!(!html.contains("/second") && !html.contains("Second."));
    // a definition in a later fragment, used in an earlier one
    let later = "[x][r]\n\n[r]: /in-the-second\n";
    let html = markdown_to_html(later, &with(&[(1, 1), (3, 3)]));
    assert!(html.contains("/in-the-second"), "{html}");
}

#[test]
fn identifiers_examples_and_headings_run_across() {
    let text = "# Intro\n\n(@a) one\n\n# Intro\n\n(@b) two, after (@a).\n\nSee [Intro].\n";
    let f = [(1, 3), (5, 9)];
    let doc = parse_with(text, &with(&f));
    assert_eq!(doc, parse_with(text, &Options::new(pfm())));
    let html = markdown_to_html(text, &with(&f));
    assert!(html.contains(r#"id="intro-1""#), "{html}");
    assert!(
        html.contains(r#"<ol start="2" class="example" type="1">"#),
        "{html}"
    );
    assert!(html.contains(r##"<a href="#intro">Intro</a>"##), "{html}");
}

#[test]
fn what_a_fragment_leaves_open_ends_with_it() {
    // a fence, a list, a quote, a div, an HTML block, an attribute block,
    // a term with no definition, a table with no caption: each fragment
    // reads as it reads alone
    let text = "\
```
open fence

- item

> quote

::: note
open div

<div>

{#id}

Term

| a | b |
|---|---|
| 1 | 2 |
: not this table's caption
";
    let f: Vec<(usize, usize)> = vec![
        (1, 2),
        (4, 4),
        (6, 6),
        (8, 9),
        (11, 11),
        (13, 13),
        (15, 15),
        (17, 20),
    ];
    let html = markdown_to_html(text, &with(&f));
    // (an attribute block alone is a document of no blocks, whose HTML is
    // a line ending alone)
    let alone: String = f
        .iter()
        .map(|&p| markdown_to_html(&lines(text, p), &Options::new(pfm())))
        .filter(|h| h != "\n")
        .collect();
    assert_eq!(html, alone);
}

#[test]
fn a_metadata_block_only_at_the_start() {
    let text = "---\ntitle: T\n---\n\n*a*\n";
    let at_start = parse_with(text, &with(&[(1, 5)]));
    assert_eq!(at_start, parse_with(text, &Options::new(pfm())));
    assert!(!at_start.meta.is_empty());
    // not at line 1: the lines are read as the body's
    let later = parse_with(text, &with(&[(2, 5)]));
    assert!(later.meta.is_empty());
    // a block that a first fragment does not hold whole is not one
    let cut = parse_with(text, &with(&[(1, 2), (4, 5)]));
    assert!(cut.meta.is_empty());
    // no fragment left: nothing
    assert!(parse_with(text, &with(&[(9, 12)])).blocks.is_empty());
    assert!(parse_with(text, &with(&[(3, 2)])).blocks.is_empty());
}

#[test]
fn overlapping_fragments_are_cut() {
    let text = "a\n\nb\n\nc\n";
    assert_eq!(
        markdown_to_html(text, &with(&[(1, 3), (2, 5)])),
        markdown_to_html(text, &with(&[(1, 3), (4, 5)]))
    );
}

/// Snippets that refer to nothing: read in fragments, each with any other,
/// they are what each is alone.
const SNIPPETS: &[&str] = &[
    "Some *text* and `code`.\n",
    "*open emphasis\n",
    "```\nopen fence\n",
    "~~~ python\nx = 1\n~~~\n",
    "- a\n- b\n",
    "1. one\n\n   more\n",
    "> quote\nlazy\n",
    "::: warning\ninside\n",
    ":::\n",
    "<div>\n",
    "</div>\n",
    "<!-- open comment\n",
    "{.cls}\n",
    "Term\n",
    ": a definition\n",
    "| a | b |\n|---|---|\n| 1 | 2 |\n",
    "Table: a caption\n",
    "$$\nx\n",
    "    indented code\n",
    "---\n",
    "\\begin{equation}\nx\n",
    "[link](/u) and <https://example.org>\n",
    "| line\n| block\n",
    "    \n",
];

struct Rng(u64);
impl Rng {
    fn next(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

/// The pieces with their lines moved by `by`, without the line ending that
/// separates a piece from the one before (a fragment's first has none when
/// it is read alone).
fn shifted(blocks: Vec<HtmlBlock>, by: usize) -> Vec<HtmlBlock> {
    blocks
        .into_iter()
        .map(|mut b| {
            b.lines = b.lines.map(|(x, y)| (x + by, y + by));
            b.html = b.html.trim_start_matches('\n').to_string();
            b
        })
        .collect()
}

#[test]
fn fragments_that_refer_to_nothing_read_as_each_alone() {
    let mut rng = Rng(0x9e37_79b9_7f4a_7c15);
    for round in 0..3000 {
        let mut text = String::new();
        let mut f = Vec::new();
        let mut line = 1;
        let mut heading = 0;
        for _ in 0..1 + rng.next(5) {
            // between fragments, lines that are not read (a code cell)
            if rng.next(2) == 0 {
                text.push_str("```\n[r]: /no\n");
                line += 2;
            }
            let start = line;
            for _ in 0..1 + rng.next(3) {
                let s = match rng.next(SNIPPETS.len() + 1) {
                    k if k < SNIPPETS.len() => SNIPPETS[k].to_string(),
                    _ => {
                        // (headings of their own: identifiers are kept
                        // unique across the fragments)
                        heading += 1;
                        match heading % 2 {
                            0 => format!("## Heading {heading}\n"),
                            _ => format!("Heading {heading}\n===\n"),
                        }
                    }
                };
                if rng.next(2) == 0 && !text.is_empty() {
                    text.push('\n');
                    line += 1;
                }
                line += s.matches('\n').count();
                text.push_str(&s);
            }
            f.push((start, line - 1));
        }
        let mut alone_blocks = Vec::new();
        let mut alone_spans: Vec<Span> = Vec::new();
        let offsets: Vec<usize> = std::iter::once(0)
            .chain(text.match_indices('\n').map(|(i, _)| i + 1))
            .collect();
        for &(a, b) in &f {
            let part = lines(&text, (a, b));
            // (a metadata block only at the text's start)
            let opts = match a {
                1 => Options::new(pfm()),
                _ => Options::new(Extensions::from_format("pfm-yaml_metadata_block").unwrap()),
            };
            let mut blocks = shifted(markdown_to_html_blocks(&part, &opts), a - 1);
            // (each alone has an end of its own: its final line ending)
            if blocks.last().is_some_and(|b| b.lines.is_none()) {
                blocks.pop();
            }
            alone_blocks.extend(blocks);
            let at = offsets[a - 1];
            alone_spans.extend(source_spans(&part, &opts).into_iter().map(|mut s| {
                s.range = s.range.start + at..s.range.end + at;
                s
            }));
        }
        let opts = with(&f);
        let mut blocks = shifted(markdown_to_html_blocks(&text, &opts), 0);
        if blocks.last().is_some_and(|b| b.lines.is_none()) {
            blocks.pop();
        }
        let ctx = || format!("round {round}, fragments {f:?}:\n{text}");
        assert_eq!(blocks, alone_blocks, "{}", ctx());
        assert_eq!(source_spans(&text, &opts), alone_spans, "{}", ctx());
    }
}

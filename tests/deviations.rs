//! What the conformance cases (pandoc's own output) cannot hold: the
//! places where pandadown reads otherwise than pandoc on purpose, each a
//! case of an entry of `DEVIATIONS.md` (by its number), and readings that
//! were wrong and now are pandoc's (`as_pandoc`: the review of 2026-11,
//! DESIGN.md "The review"). The HTML is pandadown's; where the spec
//! decides, commonmark.js 0.31.2 reads the same.
//!
//! `register` checks `DEVIATIONS.md` both ways: every `example deviation`
//! of pfm's specs, every case of `SPEC_OVER_PANDOC`, every test of
//! `OTHER_TESTS` and every `deviation N` line of `known_failures.txt`
//! names an entry, and every entry (but a withdrawn one) has an example,
//! which its "Examples" line lists.

use std::collections::{BTreeMap, BTreeSet};
use std::path::Path;

use pandadown::{Extensions, Options, markdown_to_html};

fn html(input: &str, format: &str) -> String {
    let ext: Extensions = format.parse().expect("a format");
    markdown_to_html(input, &Options::new(ext))
}

#[track_caller]
fn check(cases: &[(&str, &str, &str)]) {
    let mut wrong = Vec::new();
    for (format, input, want) in cases {
        let got = html(input, format);
        if got != *want {
            wrong.push(format!(
                "{format}: {input:?}\n   got {got:?}\n  want {want:?}"
            ));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// (the entry of DEVIATIONS.md, format, input, pandadown's HTML)
const SPEC_OVER_PANDOC: &[(u32, &str, &str, &str)] = &[
    // an item that ends in indented code, then a blank line: loose
    (
        2,
        "commonmark",
        "1.     e\n\n   p\n",
        "<ol type=\"1\">\n<li><pre><code>e</code></pre>\n<p>p</p></li>\n</ol>\n",
    ),
    // a label of a no-break space is a label
    (
        4,
        "commonmark",
        "[\u{a0}]: /u\n\n[\u{a0}]\n",
        "<p><a href=\"/u\">\u{a0}</a></p>\n",
    ),
    // a lone carriage return ends a line
    (5, "commonmark", "# a\r# b\n", "<h1>a</h1>\n<h1>b</h1>\n"),
    // an HTML block of any other tag (the seventh kind) does not
    // interrupt a paragraph, a lazy one neither
    (
        6,
        "commonmark",
        "- o\n<a f=\"\">\n",
        "<ul>\n<li>o\n<a f=\"\"></li>\n</ul>\n",
    ),
    (
        6,
        "commonmark",
        "> o\n</ins>\nfoo\n",
        "<blockquote>\n<p>o\n</ins>\nfoo</p>\n</blockquote>\n",
    ),
    // (one that may interrupt a paragraph still does)
    (
        6,
        "commonmark",
        "> a\n<div>\n",
        "<blockquote>\n<p>a</p>\n</blockquote>\n<div>\n",
    ),
    // a declaration needs no whitespace after its name
    (7, "commonmark", "x <!b>\n", "<p>x <!b></p>\n"),
    (7, "commonmark_x", "<!a~$> y\n", "<!a~$> y\n"),
    // the rule of three asks about the runs' lengths, and a closer
    // partly used is still its run
    (
        9,
        "commonmark",
        "a****r***a\n",
        "<p>a*<em><strong>r</strong></em>a</p>\n",
    ),
    (
        9,
        "commonmark",
        "q**y a* b **c***\n",
        "<p>q*<em>y a* b <strong>c</strong></em></p>\n",
    ),
    (
        9,
        "commonmark+smart",
        "\"\"~\"-\"\"/\n",
        "<p>““~“-””/</p>\n",
    ),
    // flanking by Unicode's classes: a zero-width joiner and a
    // private-use character are no punctuation, a vertical tab no
    // whitespace
    (
        10,
        "commonmark",
        "a*\u{200d}b*\n",
        "<p>a<em>\u{200d}b</em></p>\n",
    ),
    (
        10,
        "commonmark",
        "a*\u{e000}b*\n",
        "<p>a<em>\u{e000}b</em></p>\n",
    ),
    // (the spec's words: commonmark.js takes JavaScript's `\s` for
    // whitespace, a vertical tab too, and reads no emphasis here)
    (10, "commonmark", "*\u{b}a*\n", "<p><em>\u{b}a</em></p>\n"),
    // a closing fence is the innermost div's that the line reaches, and
    // no lazy line of a paragraph in a div it does not
    (
        12,
        "commonmark_x",
        "::: a\n> ::: b\n:::\nx\n",
        "<div class=\"a\">\n<blockquote>\n<div class=\"b\">\n\n</div>\n</blockquote>\n</div>\n<p>x</p>\n",
    ),
    (
        12,
        "commonmark_x",
        "- ::: a\n  b\n:::\n",
        "<ul>\n<li><div class=\"a\">\n<p>b</p>\n</div></li>\n</ul>\n<p>:::</p>\n",
    ),
    // an empty definition does not end the list item it is in
    (
        13,
        "commonmark_x",
        "- d\n\n  :\n  b\n",
        "<ul>\n<li><dl>\n<dt>d</dt>\n<dd>\n\n</dd>\n</dl>\nb</li>\n</ul>\n",
    ),
    // a link label holds no brackets, a heading's reference too
    (
        14,
        "commonmark_x",
        "![[foo]]\n# [Foo]\n[foo]:l\n",
        "<p>![<a href=\"l\">foo</a>]</p>\n<h1 id=\"foo\"><a href=\"l\">Foo</a></h1>\n",
    ),
    // pfm: a definition whose label holds brackets is text
    (
        14,
        "pfm",
        "[[[foo]]]: /url\n\n[[[foo]]]\n",
        "<p>[[[foo]]]: /url</p>\n<p>[[[foo]]]</p>\n",
    ),
    // a heading in a footnote is a heading: an identifier, and a
    // reference to it
    (
        15,
        "commonmark_x",
        "[o] x[^1]\n\n[^1]:\n    # o\n",
        "<p><a href=\"#o\">o</a> x<a href=\"#fn1\" class=\"footnote-ref\" id=\"fnref1\" role=\"doc-noteref\"><sup>1</sup></a></p>\n\
         <section id=\"footnotes\" class=\"footnotes footnotes-end-of-document\" role=\"doc-endnotes\">\n<hr />\n<ol>\n\
         <li id=\"fn1\"><h1 id=\"o\">o</h1>\n<a href=\"#fnref1\" class=\"footnote-back\" role=\"doc-backlink\">↩︎</a></li>\n</ol>\n</section>\n",
    ),
    // YAML that pandoc refuses (a key twice) is no metadata block: the
    // document is read without it
    (
        18,
        "commonmark_x",
        "---\na: 1\na: 2\n---\n\nx\n",
        "<hr />\n<h2 id=\"a-1-a-2\">a: 1\na: 2</h2>\n<p>x</p>\n",
    ),
    (
        18,
        "pfm",
        "---\na: 1\na: 2\n---\n\nx\n",
        "<hr />\n<h2 id=\"a-1-a-2\">a: 1\na: 2</h2>\n<p>x</p>\n",
    ),
    // a list marker's letter is one of `a`-`z`
    (21, "commonmark_x", "é) x\n", "<p>é) x</p>\n"),
    // pfm: a line block in a block quote takes no lazy line
    (
        53,
        "pfm",
        "> | a\nb\n",
        "<blockquote>\n<div class=\"line-block\">a</div>\n</blockquote>\n<p>b</p>\n",
    ),
    // pfm: nor does a raw TeX block in a list item
    (
        53,
        "pfm",
        "- \\x\nb\n",
        "<ul>\n<li></li>\n</ul>\n<p>b</p>\n",
    ),
    // pfm: no simple table (a line of dashes is a thematic break, or a
    // setext underline)
    (
        25,
        "pfm",
        "a   b\n--- ---\n1   2\n",
        "<p>a b</p>\n<hr />\n<p>1 2</p>\n",
    ),
    // pfm: a command takes no argument over a blank line
    (38, "pfm", "a \\b\n\nx\n", "<p>a </p>\n<p>x</p>\n"),
    // pfm: backslash math is read before brackets
    (
        44,
        "pfm+tex_math_single_backslash",
        "a [\\(b] c\\) d\n",
        "<p>a [<span class=\"math inline\">\\(b] c\\)</span> d</p>\n",
    ),
    // pfm: a `*` or `_` that closes nothing in a citation's brackets is text
    (
        50,
        "pfm",
        "[@b x*]\n",
        "<p><span class=\"citation\" data-cites=\"b\">[@b x*]</span></p>\n",
    ),
    // pfm: so is a `_`
    (
        50,
        "pfm",
        "[@b _]\n",
        "<p><span class=\"citation\" data-cites=\"b\">[@b _]</span></p>\n",
    ),
    // fancy_lists: a new list's `i.` or `I.` is roman, after another list
    // too
    (
        54,
        "commonmark_x",
        "1. a\ni. b\n\n- x\n\nI.  c\n",
        "<ol type=\"1\">\n<li>a</li>\n</ol>\n<ol type=\"i\">\n<li>b</li>\n</ol>\n<ul>\n<li>x</li>\n</ul>\n<ol type=\"I\">\n<li>c</li>\n</ol>\n",
    ),
    (
        54,
        "pfm",
        "1. a\ni. b\n\n- x\n\nI.  c\n",
        "<ol type=\"1\">\n<li>a</li>\n</ol>\n<ol type=\"i\">\n<li>b</li>\n</ol>\n<ul>\n<li>x</li>\n</ul>\n<ol type=\"I\">\n<li>c</li>\n</ol>\n",
    ),
    // a task item and a plain one are one list, as GFM's spec has it
    (
        59,
        "commonmark_x",
        "- a\n- [x] b\n",
        "<ul>\n<li>a</li>\n<li><label><input type=\"checkbox\" checked=\"\" />b</label></li>\n</ul>\n",
    ),
    (
        59,
        "gfm",
        "- [ ] a\n- b\n",
        "<ul>\n<li><label><input type=\"checkbox\" />a</label></li>\n<li>b</li>\n</ul>\n",
    ),
    // attributes before a task item: on nothing (commonmark_x's new list)
    (
        59,
        "pfm",
        "- {.x}\n- [ ] a\n",
        "<ul>\n<li></li>\n<li><label><input type=\"checkbox\" />a</label></li>\n</ul>\n",
    ),
    // siunitx's last argument without braces is one argument, not the
    // rest of the line
    (60, "pfm", "a \\SI{1}\\metre b\n", "<p>a b</p>\n"),
    // pfm: `\ ` is a no-break space (escaped_spaces), as pandoc's
    // markdown reads it; commonmark_x reads a backslash and a space
    (
        69,
        "pfm",
        "i.e.\\ the and 5\\ kg\n",
        "<p>i.e.\u{a0}the and 5\u{a0}kg</p>\n",
    ),
    // pfm: a backslash at a paragraph's or a heading's end is a line break
    // (escaped_line_breaks), as pandoc's markdown reads it; commonmark_x
    // reads a backslash
    (
        70,
        "pfm",
        "![a](a.png) \\\n\nb\\\n\n# c\\\n",
        "<p><img src=\"a.png\" alt=\"a\" /><br />\n</p>\n<p>b<br />\n</p>\n<h1 id=\"c\">c<br />\n</h1>\n",
    ),
    // attributes alone in an item go to the next item's first block, not to
    // each of its blocks
    (
        72,
        "commonmark_x",
        "b\n: {.y}\n: c\n\n    # bar\n",
        "<dl>\n<dt>b</dt>\n<dd>\n\n</dd>\n<dd>\nc\n<h1 id=\"bar\">bar</h1>\n</dd>\n</dl>\n",
    ),
    (
        72,
        "pfm",
        "b\n: {.y}\n: c\n\n    # bar\n",
        "<dl>\n<dt>b</dt>\n<dd>\n\n</dd>\n<dd>\nc\n<h1 id=\"bar\">bar</h1>\n</dd>\n</dl>\n",
    ),
    (
        72,
        "commonmark_x",
        "- {#y}\n- c\n\n  d\n",
        "<ul>\n<li></li>\n<li><p id=\"y\">c</p>\n<p>d</p></li>\n</ul>\n",
    ),
    // a command's argument is raw TeX, a `$` in it that closes no math too
    (73, "pfm", "a \\emph{x $ y} z\n", "<p>a  z</p>\n"),
];

/// The tests here that are no case of `SPEC_OVER_PANDOC`, by the entry of
/// DEVIATIONS.md they show.
const OTHER_TESTS: &[(u32, &str)] = &[
    (3, "nesting_is_capped"),
    (16, "references_add_no_more_than_the_document_allows"),
    (18, "yaml_aliases_are_bounded"),
    (20, "a_metadata_value_ends_where_the_spec_says"),
    (49, "a_note_reference_with_no_note_takes_no_number"),
    (63, "a_note_inside_a_note_takes_no_number"),
    (65, "a_cell_and_a_metadata_value_number_examples_apart"),
    (26, "a_metadata_block_at_the_top_of_each_file"),
];

/// pandadown's reading where pandoc's is otherwise (DEVIATIONS.md).
#[test]
fn spec_over_pandoc() {
    let cases: Vec<_> = SPEC_OVER_PANDOC
        .iter()
        .map(|&(_, f, i, w)| (f, i, w))
        .collect();
    check(&cases);
}

/// Readings that were not pandoc's, with no spec to say otherwise.
#[test]
fn as_pandoc() {
    let long = "é".repeat(600);
    check(&[
        // pandoc 3.15 reads these as the spec says (commonmark 0.4,
        // commonmark-extensions 0.3): DEVIATIONS.md 8, 11 and 22, withdrawn
        ("commonmark", "[a](b )\n", "<p><a href=\"b\">a</a></p>\n"),
        ("gfm", "[](a\n)\n", "<p><a href=\"a\"></a></p>\n"),
        ("commonmark", "[a](<b> )\n", "<p><a href=\"b\">a</a></p>\n"),
        ("commonmark", "<!-->\n*a*\n", "<!-->\n\n<p><em>a</em></p>\n"),
        ("commonmark", "<?>\n*a*\n", "<?>\n\n<p><em>a</em></p>\n"),
        ("commonmark_x", "{#id}\n x\n", "<p id=\"id\">x</p>\n"),
        // a label's 999 characters are characters
        (
            "commonmark",
            &format!("[{long}]\n\n[{long}]: /u\n"),
            &format!("<p><a href=\"/u\">{long}</a></p>\n"),
        ),
        // labels are case folded: a dotless ı is no I, ẞ is ss
        ("commonmark", "[ı]\n\n[I]: /u\n", "<p>[ı]</p>\n"),
        (
            "commonmark",
            "[ẞ]\n\n[SS]: /u\n",
            "<p><a href=\"/u\">ẞ</a></p>\n",
        ),
        // no form feed in a tag
        (
            "commonmark",
            "a <a\u{c}b> c\n",
            "<p>a &lt;a\u{c}b&gt; c</p>\n",
        ),
        // gfm: an email's name may hold any letters
        (
            "gfm",
            "aé.x@a.b\n",
            "<p><a href=\"mailto:aé.x@a.b\">aé.x@a.b</a></p>\n",
        ),
        // a tight list's paragraph with attributes is plain in its div
        // (which pandoc's HTML then has no tag to put them on)
        ("commonmark_x", "- {#a}\n  x\n", "<ul>\n<li>x</li>\n</ul>\n"),
        // a note's reference in a note comes to nothing
        (
            "gfm",
            "x[^1]\n\n[^1]: a[^2]\n\n[^2]: b\n",
            "<p>x<a href=\"#fn1\" class=\"footnote-ref\" id=\"fnref1\" role=\"doc-noteref\"><sup>1</sup></a></p>\n\
             <section id=\"footnotes\" class=\"footnotes footnotes-end-of-document\" role=\"doc-endnotes\">\n<hr />\n<ol>\n\
             <li id=\"fn1\"><p>a<a href=\"#fnref1\" class=\"footnote-back\" role=\"doc-backlink\">↩︎</a></p></li>\n</ol>\n</section>\n",
        ),
        // pfm: a span is no bracket in a label
        (
            "pfm",
            "[a <span>b</span>]\n\n[a <span>b</span>]: /u\n",
            "<p><a href=\"/u\">a <span>b</span></a></p>\n",
        ),
        // pfm with all_symbols_escapable: a backslash before a no-break
        // space
        (
            "pfm+all_symbols_escapable",
            "a\\\u{a0}x\n",
            "<p>a\u{a0}x</p>\n",
        ),
        // pfm: a grid table on an item's first line
        (
            "pfm",
            "- +---+\n  | a |\n  +---+\n",
            "<ul>\n<li><table>\n<tbody>\n<tr>\n<td>a</td>\n</tr>\n</tbody>\n</table></li>\n</ul>\n",
        ),
        // pfm: a reference definition over two lines lets a heading follow
        (
            "pfm",
            "[b]:\n-v\n# h\n\n[b]\n",
            "<h1 id=\"h\">h</h1>\n<p><a href=\"-v\">b</a></p>\n",
        ),
        // pfm: an escaped `$` opens no math in a row
        (
            "pfm",
            "| a | b |\n|---|---|\n| \\$a | b$ |\n",
            "<table>\n<thead>\n<tr>\n<th>a</th>\n<th>b</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>$a</td>\n<td>b$</td>\n</tr>\n</tbody>\n</table>\n",
        ),
        // pfm with fancy_lists off: CommonMark's lists; with startnum off,
        // a list starts at 1
        (
            "pfm-fancy_lists",
            "3. a\n",
            "<ol start=\"3\" type=\"1\">\n<li>a</li>\n</ol>\n",
        ),
        (
            "pfm-startnum",
            "3. a\n",
            "<ol type=\"1\">\n<li>a</li>\n</ol>\n",
        ),
        // CRLF in a MultiMarkdown title block; lone CRs around YAML's
        ("pfm+mmd_title_block", "Title: a\r\n\r\nx\r\n", "<p>x</p>\n"),
        ("pfm", "---\ra: b\r---\r\rx\r", "<p>x</p>\n"),
    ]);
}

/// What references copy into a document is bounded by its size
/// (deviation 16): pandoc's AST copies a footnote's blocks and a
/// reference definition's destination to each place that refers to them,
/// so n references to n bytes are n² bytes. Past the bound a reference is
/// text, as in cmark.
#[test]
fn references_add_no_more_than_the_document_allows() {
    // a note of 20 KB, referred to 200 times: 4 MB if all were copied
    let note = "word ".repeat(4000);
    let doc = format!("{}\n[^a]: {note}\n", "x[^a]\n\n".repeat(200));
    let out = html(&doc, "commonmark_x");
    let notes = out.matches("class=\"footnote-ref\"").count();
    let text = out.matches("<p>x[^a]</p>").count();
    assert!((16..100).contains(&notes), "{notes} notes");
    assert_eq!(notes + text, 200);
    assert!(
        out.len() < 40 * doc.len(),
        "{} from {}",
        out.len(),
        doc.len()
    );
    // the same in pfm, where the note may hold a list
    let out = html(&doc, "pfm");
    assert!(out.len() < 40 * doc.len());
    // a destination of 16 KB, referred to 2000 times: 32 MB
    let url = "u".repeat(16_000);
    let doc = format!("{}\n\n[a]: /{url}\n", "[a] ".repeat(2000));
    let out = html(&doc, "commonmark");
    let links = out.matches("<a href").count();
    assert!((16..200).contains(&links), "{links} links");
    assert!(
        out.contains("</a> [a]"),
        "a reference past the bound is text"
    );
    assert!(out.len() < 40 * doc.len());
    // a document as people write them is far from the bound: every
    // reference of a hundred to each of fifty definitions is a link
    let mut doc = String::new();
    for i in 0..50 {
        doc.push_str(&format!("[r{i}] ").repeat(100));
        doc.push_str(&format!(
            "\n\n[r{i}]: https://example.com/a/long/path/to/page/{i}.html\n\n"
        ));
    }
    assert_eq!(html(&doc, "gfm").matches("<a href").count(), 5000);
}

/// YAML's aliases may add 100,000 nodes and characters to a metadata
/// block, as in pandoc (which refuses the document past that; here the
/// block is then no metadata, as any YAML that pandoc refuses).
#[test]
fn yaml_aliases_are_bounded() {
    use pandadown::{Extensions, parse};
    // ten aliases to the line before, nine times: 10^10 nodes
    let mut doc = String::from("---\na0: &a0 [x, x, x, x, x, x, x, x, x, x]\n");
    for i in 1..10 {
        let aliases = vec![format!("*a{}", i - 1); 10].join(", ");
        doc.push_str(&format!("a{i}: &a{i} [{aliases}]\n"));
    }
    doc.push_str("---\n\ntext\n");
    assert!(parse(&doc, Extensions::COMMONMARK_X).meta.is_empty());
    assert!(parse(&doc, Extensions::PFM).meta.is_empty());
    // pandoc's own thresholds: a scalar of 10 characters is 11
    let uses = |k: usize| {
        format!(
            "---\na: &a xxxxxxxxxx\nb: [{}]\n---\n",
            vec!["*a"; k].join(", ")
        )
    };
    assert!(!parse(&uses(9090), Extensions::COMMONMARK_X).meta.is_empty());
    assert!(parse(&uses(9091), Extensions::COMMONMARK_X).meta.is_empty());
}

/// Nesting is capped (128 levels of blocks, 128 of inlines): deeper
/// container markers are text.
#[test]
fn nesting_is_capped() {
    let out = html(&format!("{}a\n", "> ".repeat(200)), "commonmark");
    let quotes = out.matches("<blockquote>").count();
    assert!((100..=128).contains(&quotes), "{quotes} block quotes");
    assert!(out.contains("&gt; &gt; a</p>"), "the rest is text");
}

/// A metadata value's last line is ended by the end of the value, as
/// CommonMark's spec ends a line by the end of the file (Kolen,
/// 2026-12-16; pandoc 3.14 reads it so too).
#[test]
fn a_metadata_value_ends_where_the_spec_says() {
    use pandadown::parse;
    let doc = parse(
        "---\na: \"# h\"\nb: \"-\"\nc: \"***\"\n---\n",
        Extensions::COMMONMARK_X,
    );
    let meta = serde_json::to_value(&doc).unwrap()["meta"].clone();
    assert_eq!(
        meta,
        serde_json::json!({
            "a": {"t": "MetaInlines", "c": [{"t": "Str", "c": "h"}]},
            "b": {"t": "MetaInlines", "c": []},
            "c": {"t": "MetaInlines", "c": []},
        })
    );
}

/// A note reference with no note is text, and takes no citation's note
/// number (pandoc counts it: `@f` would be 3).
#[test]
fn a_note_reference_with_no_note_takes_no_number() {
    use pandadown::parse;
    let doc = parse("@a [^1] @f\n", Extensions::PFM);
    let json = serde_json::to_value(&doc).unwrap();
    let numbers: Vec<_> = json["blocks"][0]["c"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["t"] == "Cite")
        .map(|x| x["c"][0][0]["citationNoteNum"].clone())
        .collect();
    assert_eq!(numbers, [serde_json::json!(1), serde_json::json!(2)]);
}

/// A note inside a note takes no citation's note number (pandoc's
/// markdown counts an inline one: `@z` would be 3, `@x` 4).
#[test]
fn a_note_inside_a_note_takes_no_number() {
    use pandadown::parse;
    let doc = parse("a ^[b ^[c] d [@z]] e [@x]\n", Extensions::PFM);
    let json = serde_json::to_string(&doc).unwrap();
    let numbers: Vec<_> = json
        .match_indices("\"citationNoteNum\":")
        .map(|(i, k)| &json[i + k.len()..i + k.len() + 1])
        .collect();
    assert_eq!(numbers, ["1", "2"]);
}

/// A grid table's cell and a metadata value number their examples apart,
/// from 1 (pandoc's markdown numbers on through them: the cell's lists
/// would start at 2 and 3, the metadata's at 1, the body's at 2, 4, 5).
#[test]
fn a_cell_and_a_metadata_value_number_examples_apart() {
    use pandadown::parse;
    let text = "---\ntitle: |\n  (@) m\n...\n\n(@) a\n\n\
                +-------+-------+\n| (@) b | (@) c |\n+-------+-------+\n\n(@) d\n";
    let json = serde_json::to_string(&parse(text, Extensions::PFM)).unwrap();
    // (the metadata first, then the blocks)
    let starts: Vec<_> = json
        .match_indices("\"t\":\"OrderedList\",\"c\":[[")
        .map(|(i, k)| json[i + k.len()..].split(',').next().unwrap())
        .collect();
    assert_eq!(starts, ["1", "1", "1", "1", "2"]);
}

/// pfm reads a metadata block at the top of each file (a later file's
/// keys winning) and nowhere else: one after the first line of a file is
/// a thematic break and what follows (Kolen, 2026-12-16).
#[test]
fn a_metadata_block_at_the_top_of_each_file() {
    use pandadown::{Options, join_files, parse_with};
    let files = [
        ("a.md", "---\na: 1\nb: 1\n---\n\nx\n\n---\nc: 1\n---\n"),
        ("b.md", "---\na: 2\n---\n\ny\n"),
    ];
    let (text, sources) = join_files(&files);
    let mut opts = Options::new(Extensions::PFM);
    opts.sources = sources;
    let doc = serde_json::to_value(parse_with(&text, &opts)).unwrap();
    let str_of = |k: &str| doc["meta"][k]["c"][0]["c"].clone();
    assert_eq!(str_of("a"), "2");
    assert_eq!(str_of("b"), "1");
    assert!(doc["meta"].get("c").is_none());
    let kinds: Vec<_> = doc["blocks"]
        .as_array()
        .unwrap()
        .iter()
        .map(|b| b["t"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(kinds, ["Para", "HorizontalRule", "Header", "Para"]);
}

/// pfm's own extensions: pandoc has no reading of them, so an example of
/// theirs that pandoc cannot give names the extension, not an entry; and
/// `attributes` where they meet markdown's syntax that commonmark_x
/// lacks, which no pandoc reader has together.
const PFM_OWN: &[&str] = &[
    "attributes",
    "table_width_attributes",
    "grid_tables_x",
    "table_captions_x",
    "smart_x",
    "source_syntax",
    "table_syntax",
];

/// The ids in an entry's "Examples" line: `pfm.core:12`,
/// `regression.commonmark_x:34`.
fn example_ids(line: &str) -> BTreeSet<String> {
    line.split(|c: char| !(c.is_ascii_alphanumeric() || "_.:".contains(c)))
        .map(|w| w.trim_end_matches(['.', ':']))
        .filter(|w| {
            w.split_once(':').is_some_and(|(suite, n)| {
                suite.contains('.') && !n.is_empty() && n.chars().all(|c| c.is_ascii_digit())
            })
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn register() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let text = std::fs::read_to_string(root.join("DEVIATIONS.md")).unwrap();
    // number -> (withdrawn, its Examples line)
    let mut entries: BTreeMap<u32, (bool, String)> = BTreeMap::new();
    let mut current = None;
    for line in text.lines() {
        if let Some(head) = line.strip_prefix("## ") {
            current = head
                .split_once(". ")
                .and_then(|(n, title)| Some((n.parse::<u32>().ok()?, title)))
                .map(|(n, title)| {
                    let withdrawn = title.starts_with("Withdrawn");
                    assert!(
                        entries.insert(n, (withdrawn, String::new())).is_none(),
                        "entry {n} twice"
                    );
                    n
                });
        } else if let (Some(n), Some(ex)) = (current, line.strip_prefix("- **Examples:**")) {
            entries.get_mut(&n).unwrap().1 = ex.to_owned();
        }
    }
    let mut errors = Vec::new();
    let named = |n: u32, by: &str, errors: &mut Vec<String>| match entries.get(&n) {
        None => errors.push(format!("{by}: no entry {n}")),
        Some((true, _)) => errors.push(format!("{by}: entry {n} is withdrawn")),
        Some(_) => {}
    };

    // the specs' `example deviation [html|native] WHAT`
    let mut spec_ids: BTreeMap<u32, BTreeSet<String>> = BTreeMap::new();
    let fence = "`".repeat(32);
    let mut specs: Vec<_> = std::fs::read_dir(root.join("tests/data/pandoc"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    specs.sort();
    for path in specs {
        let stem = path.file_stem().unwrap().to_string_lossy().into_owned();
        let mut n = 0;
        for line in std::fs::read_to_string(&path).unwrap().lines() {
            let Some(marker) = line.strip_prefix(&format!("{fence} example")) else {
                continue;
            };
            n += 1;
            let Some(rest) = marker.strip_prefix(" deviation") else {
                continue;
            };
            let id = format!("pfm.{stem}:{n}");
            let what = rest
                .split_whitespace()
                .find(|w| !matches!(*w, "html" | "native"))
                .unwrap_or("");
            match what.parse::<u32>() {
                Ok(k) => {
                    named(k, &id, &mut errors);
                    spec_ids.entry(k).or_default().insert(id);
                }
                Err(_) if PFM_OWN.contains(&what) => {}
                Err(_) => errors.push(format!(
                    "{id}: a deviation names an entry or pfm's own extension, not {what:?}"
                )),
            }
        }
    }
    // tests/known_failures.txt: `id:kind  # deviation N: ...`
    let known = std::fs::read_to_string(root.join("tests/known_failures.txt")).unwrap();
    for line in known.lines().filter(|l| !l.starts_with('#')) {
        let Some((id, why)) = line.split_once('#') else {
            continue;
        };
        let Some(k) = why.trim().strip_prefix("deviation ") else {
            continue;
        };
        let k: u32 = k
            .split(|c: char| !c.is_ascii_digit())
            .next()
            .and_then(|d| d.parse().ok())
            .unwrap_or_else(|| panic!("known_failures.txt: {line}"));
        let id = id.trim();
        let case = id.rsplit_once(':').map_or(id, |(case, _kind)| case);
        named(k, case, &mut errors);
        spec_ids.entry(k).or_default().insert(case.to_owned());
    }
    // this file's cases and tests
    let source = include_str!("deviations.rs");
    let mut here = BTreeSet::new();
    for &(k, format, input, _) in SPEC_OVER_PANDOC {
        named(
            k,
            &format!("SPEC_OVER_PANDOC {format} {input:?}"),
            &mut errors,
        );
        here.insert(k);
    }
    for &(k, test) in OTHER_TESTS {
        assert!(source.contains(&format!("fn {test}(")), "no test {test}");
        named(k, test, &mut errors);
        here.insert(k);
    }

    // every entry has its examples, and lists them
    for (k, (withdrawn, examples)) in &entries {
        if *withdrawn {
            continue;
        }
        let listed = example_ids(examples);
        let found = spec_ids.get(k).cloned().unwrap_or_default();
        if listed != found {
            errors.push(format!(
                "entry {k}: its Examples line lists {listed:?}, the tests have {found:?}"
            ));
        }
        let says_here = examples.contains("deviations.rs");
        if says_here != here.contains(k) {
            errors.push(format!(
                "entry {k}: its Examples line {} tests/deviations.rs, which {} a case of it",
                if says_here { "names" } else { "does not name" },
                if here.contains(k) { "has" } else { "has no" },
            ));
        }
        if found.is_empty() && !here.contains(k) {
            errors.push(format!("entry {k}: no example"));
        }
    }
    assert!(errors.is_empty(), "DEVIATIONS.md:\n{}", errors.join("\n"));
}

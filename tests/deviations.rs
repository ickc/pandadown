//! What the conformance cases (pandoc's own output) cannot hold: the
//! places where pandadown reads CommonMark's spec and pandoc does not
//! (DESIGN.md, "Deliberate deviations from pandoc", by number), and
//! readings that were wrong and now are pandoc's (the review of 2026-11,
//! DESIGN.md "The review"). The HTML is pandadown's; where the spec decides,
//! commonmark.js 0.31.2 reads the same.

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

/// CommonMark's spec, where commonmark-hs (pandoc) reads otherwise.
#[test]
fn spec_over_pandoc() {
    check(&[
        // 2: an item that ends in indented code, then a blank line: loose
        (
            "commonmark",
            "1.     e\n\n   p\n",
            "<ol type=\"1\">\n<li><pre><code>e</code></pre>\n<p>p</p></li>\n</ol>\n",
        ),
        // 6: an HTML block of any other tag (the seventh kind) does not
        // interrupt a paragraph, a lazy one neither
        (
            "commonmark",
            "- o\n<a f=\"\">\n",
            "<ul>\n<li>o\n<a f=\"\"></li>\n</ul>\n",
        ),
        (
            "commonmark",
            "> o\n</ins>\nfoo\n",
            "<blockquote>\n<p>o\n</ins>\nfoo</p>\n</blockquote>\n",
        ),
        // (one that may interrupt a paragraph still does)
        (
            "commonmark",
            "> a\n<div>\n",
            "<blockquote>\n<p>a</p>\n</blockquote>\n<div>\n",
        ),
        // 7: a declaration needs no whitespace after its name
        ("commonmark", "x <!b>\n", "<p>x <!b></p>\n"),
        ("commonmark_x", "<!a~$> y\n", "<!a~$> y\n"),
        // 8: spaces, tabs and one line ending before an inline link's `)`
        ("commonmark", "[a](b )\n", "<p><a href=\"b\">a</a></p>\n"),
        ("gfm", "[](a\n)\n", "<p><a href=\"a\"></a></p>\n"),
        ("commonmark", "[a](<b> )\n", "<p><a href=\"b\">a</a></p>\n"),
        // 9: the rule of three asks about the runs' lengths, and a closer
        // partly used is still its run
        (
            "commonmark",
            "a****r***a\n",
            "<p>a*<em><strong>r</strong></em>a</p>\n",
        ),
        (
            "commonmark",
            "q**y a* b **c***\n",
            "<p>q*<em>y a* b <strong>c</strong></em></p>\n",
        ),
        ("commonmark+smart", "\"\"~\"-\"\"/\n", "<p>““~“-””/</p>\n"),
        // 10: flanking by Unicode's classes: a zero-width joiner and a
        // private-use character are no punctuation, a vertical tab no
        // whitespace
        (
            "commonmark",
            "a*\u{200d}b*\n",
            "<p>a<em>\u{200d}b</em></p>\n",
        ),
        (
            "commonmark",
            "a*\u{e000}b*\n",
            "<p>a<em>\u{e000}b</em></p>\n",
        ),
        // (the spec's words: commonmark.js takes JavaScript's `\s` for
        // whitespace, a vertical tab too, and reads no emphasis here)
        ("commonmark", "*\u{b}a*\n", "<p><em>\u{b}a</em></p>\n"),
        // 11: an HTML block ends on its first line if the end is there
        ("commonmark", "<!-->\n*a*\n", "<!-->\n\n<p><em>a</em></p>\n"),
        ("commonmark", "<?>\n*a*\n", "<?>\n\n<p><em>a</em></p>\n"),
        // 12: a closing fence is the innermost div's that the line
        // reaches, and no lazy line of a paragraph in a div it does not
        (
            "commonmark_x",
            "::: a\n> ::: b\n:::\nx\n",
            "<div class=\"a\">\n<blockquote>\n<div class=\"b\">\n\n</div>\n</blockquote>\n</div>\n<p>x</p>\n",
        ),
        (
            "commonmark_x",
            "- ::: a\n  b\n:::\n",
            "<ul>\n<li><div class=\"a\">\n<p>b</p>\n</div></li>\n</ul>\n<p>:::</p>\n",
        ),
        // 13: an empty definition does not end the list item it is in
        (
            "commonmark_x",
            "- d\n\n  :\n  b\n",
            "<ul>\n<li><dl>\n<dt>d</dt>\n<dd>\n\n</dd>\n</dl>\nb</li>\n</ul>\n",
        ),
        // 14: a link label holds no brackets, a heading's reference too
        (
            "commonmark_x",
            "![[foo]]\n# [Foo]\n[foo]:l\n",
            "<p>![<a href=\"l\">foo</a>]</p>\n<h1 id=\"foo\"><a href=\"l\">Foo</a></h1>\n",
        ),
        // 15: a heading in a footnote is a heading: an identifier, and a
        // reference to it
        (
            "commonmark_x",
            "[o] x[^1]\n\n[^1]:\n    # o\n",
            "<p><a href=\"#o\">o</a> x<a href=\"#fn1\" class=\"footnote-ref\" id=\"fnref1\" role=\"doc-noteref\"><sup>1</sup></a></p>\n\
             <section id=\"footnotes\" class=\"footnotes footnotes-end-of-document\" role=\"doc-endnotes\">\n<hr />\n<ol>\n\
             <li id=\"fn1\"><h1 id=\"o\">o</h1>\n<a href=\"#fnref1\" class=\"footnote-back\" role=\"doc-backlink\">↩︎</a></li>\n</ol>\n</section>\n",
        ),
        // pfm with fancy_lists off: `#` is that extension's marker (pandoc's
        // manual; pandoc reads `#.` even so), and `1)` is CommonMark's
        ("pfm-fancy_lists", "#. a\n", "<p>#. a</p>\n"),
        ("pfm-fancy_lists", "1) a\n", "<ol>\n<li>a</li>\n</ol>\n"),
        // pfm: a row's backtick run is a code span or text, whole
        (
            "pfm",
            "| a | b |\n|---|---|\n| ``x | y` |\n",
            "<table>\n<thead>\n<tr>\n<th>a</th>\n<th>b</th>\n</tr>\n</thead>\n<tbody>\n<tr>\n<td>``x</td>\n<td>y`</td>\n</tr>\n</tbody>\n</table>\n",
        ),
    ]);
}

/// Readings that were not pandoc's, with no spec to say otherwise.
#[test]
fn as_pandoc() {
    let long = "é".repeat(600);
    check(&[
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
        // pfm: a backslash before a no-break space
        ("pfm", "a\\\u{a0}x\n", "<p>a\u{a0}x</p>\n"),
        // pfm: a grid table on an item's first line
        (
            "pfm",
            "- +---+\n  | a |\n  +---+\n",
            "<ul>\n<li><table>\n<tbody>\n<tr>\n<td>a</td>\n</tr>\n</tbody>\n</table></li>\n</ul>\n",
        ),
        // pfm: reference definitions before a term are no part of it,
        // and one over two lines still lets a heading follow
        (
            "pfm",
            "[a]: /u\nterm\n: def\n\n[a]\n",
            "<dl>\n<dt>term</dt>\n<dd>\ndef\n</dd>\n</dl>\n<p><a href=\"/u\">a</a></p>\n",
        ),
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
        // pfm, found in real documents (issue #22): a note's
        // definition does not interrupt a paragraph (but follows another
        // note's line); `a.` starts a sublist under an item's paragraph;
        // a definition another follows at once is plain
        (
            "pfm",
            "text\n[^1]:\n\n[^1]: note\n[^2]: two\n\nx[^2]\n",
            "<p>text\n<a href=\"#fn1\" class=\"footnote-ref\" id=\"fnref1\" role=\"doc-noteref\"><sup>1</sup></a>:</p>\n\
             <p>x<a href=\"#fn2\" class=\"footnote-ref\" id=\"fnref2\" role=\"doc-noteref\"><sup>2</sup></a></p>\n\
             <section id=\"footnotes\" class=\"footnotes footnotes-end-of-document\" role=\"doc-endnotes\">\n<hr />\n<ol>\n\
             <li id=\"fn1\"><p>note<a href=\"#fnref1\" class=\"footnote-back\" role=\"doc-backlink\">↩︎</a></p></li>\n\
             <li id=\"fn2\"><p>two<a href=\"#fnref2\" class=\"footnote-back\" role=\"doc-backlink\">↩︎</a></p></li>\n</ol>\n</section>\n",
        ),
        (
            "pfm",
            "1.  In:\n    a.  each\n    b.  for\n2.  The\n",
            "<ol type=\"1\">\n<li>In:\n<ol type=\"a\">\n<li>each</li>\n<li>for</li>\n</ol></li>\n<li>The</li>\n</ol>\n",
        ),
        (
            "pfm",
            "T\n\n: d1,\n:   d2\n\nx\n",
            "<dl>\n<dt>T</dt>\n<dd>\nd1,\n</dd>\n<dd>\n<p>d2</p>\n</dd>\n</dl>\n<p>x</p>\n",
        ),
        // pfm with fancy_lists off: a list's numbering is the writer's
        // (no `type`); with startnum off, it starts at 1
        (
            "pfm-fancy_lists",
            "3. a\n",
            "<ol start=\"3\">\n<li>a</li>\n</ol>\n",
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

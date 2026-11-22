//! rebase_relative_paths, with two files (inputs invented here; the
//! expected paths are pandoc 3.14's, `pandoc -f
//! commonmark+rebase_relative_paths -t html notes/birds/index.md
//! notes/trees/index.md`): links and images rebased on the directory of
//! the file their destination is in.

#[test]
fn rebase_relative_paths() {
    let birds = "# Birds\n\nA wren: ![wren](wren.jpg)\n\n\
                 An oak, defined elsewhere: ![oak][oak-photo]\n\n\
                 The map: [map](../../maps/north.pdf)\n\n\
                 A site: [atlas](https://example.org/atlas.html)\n\n\
                 From the root: [root](/srv/pics/gull.png)\n\n\
                 Below: [trees](#trees)\n\nNowhere: [blank]()\n";
    let trees = "# Trees\n\nA beech: ![beech](beech.jpg)\n\n[oak-photo]: oak.jpg\n";
    let (text, sources) = pandadown::join_files(&[
        ("notes/birds/index.md", birds),
        ("notes/trees/index.md", trees),
    ]);
    let mut opts = pandadown::Options::new(
        pandadown::Extensions::from_format("commonmark+rebase_relative_paths").unwrap(),
    );
    opts.sources = sources;
    let html = pandadown::markdown_to_html(&text, &opts);
    for want in [
        r#"<img src="notes/birds/wren.jpg" alt="wren" />"#,
        // (a reference: the directory of the file with its definition)
        r#"<img src="notes/trees/oak.jpg" alt="oak" />"#,
        r#"<a href="notes/birds/../../maps/north.pdf">"#,
        r#"<a href="https://example.org/atlas.html">"#,
        r#"<a href="/srv/pics/gull.png">"#,
        r##"<a href="#trees">"##,
        r#"<a href="">blank</a>"#,
        r#"<img src="notes/trees/beech.jpg" alt="beech" />"#,
    ] {
        assert!(html.contains(want), "{want} not in\n{html}");
    }
    // without the extension, nothing changes
    opts.extensions = pandadown::Extensions::COMMONMARK;
    assert!(pandadown::markdown_to_html(&text, &opts).contains(r#"src="wren.jpg""#));
}

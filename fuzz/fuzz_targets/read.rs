//! Any input, any format: no panic, no stack overflow, and every writer
//! (HTML, JSON, markdown in the format read) runs; the source map's pieces
//! join to `markdown_to_html`'s HTML, their lines in order.
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((_, ext, text)) = pandadown_fuzz::split(data) else {
        return;
    };
    pandadown_fuzz::small_stack(move || {
        let doc = pandadown::parse(&text, ext);
        std::hint::black_box(pandadown::to_html(&doc));
        std::hint::black_box(pandadown::panir::to_string(&doc));
        std::hint::black_box(pandadown::to_markdown(&doc, ext));
        let opts = pandadown::Options::new(ext);
        let blocks = pandadown::markdown_to_html_blocks(&text, &opts);
        let joined: String = blocks.iter().map(|b| b.html.as_str()).collect();
        assert_eq!(joined, pandadown::markdown_to_html(&text, &opts));
        let mut after = 0;
        for (first, last) in blocks.iter().filter_map(|b| b.lines) {
            assert!(after < first && first <= last, "{after} {first} {last}");
            after = last;
        }
    });
});

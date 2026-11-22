//! Any input, any format: no panic, no stack overflow, and every writer
//! (HTML, JSON, markdown in the format read) runs.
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
    });
});

//! pandoc's JSON, as `-f json` reads it: no panic, and what reads is
//! written by every writer.
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let text = String::from_utf8_lossy(data).into_owned();
    pandadown_fuzz::small_stack(move || {
        if let Ok(doc) = pandadown::panir::from_str(&text) {
            let ext = pandadown::Extensions::from_format("pfm").unwrap();
            std::hint::black_box(pandadown::to_html(&doc));
            std::hint::black_box(pandadown::to_markdown(&doc, ext));
        }
    });
});

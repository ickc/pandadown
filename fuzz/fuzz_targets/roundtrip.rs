//! The markdown writer's output reads back to the same AST (pfm, and the
//! CommonMark formats). Fails for what the writer cannot express too
//! (DESIGN, "The pfm writer"): run with `-fork=N -ignore_crashes=1` and
//! sort the artifacts.
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let Some((format, ext, text)) = pandadown_fuzz::split(data) else {
        return;
    };
    pandadown_fuzz::small_stack(move || {
        let d1 = pandadown::parse(&text, ext);
        let m1 = pandadown::to_markdown(&d1, ext);
        let d2 = pandadown::parse(&m1, ext);
        let same = pandadown_fuzz::merge_strs(d1) == pandadown_fuzz::merge_strs(d2);
        assert!(same, "{format}: written as\n{m1}");
    });
});

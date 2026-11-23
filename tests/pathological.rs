//! Linear time on inputs built to be slow. Timing-based, so only run on
//! request, optimized, and one test at a time (each must have the CPU to
//! itself): `cargo test --release --test pathological -- --ignored
//! --test-threads=1`.

use std::time::Instant;

include!("common/pathological_cases.rs");

fn time(input: &str, format: &str) -> f64 {
    (0..3)
        .map(|_| {
            let t = Instant::now();
            let doc = pandadown::parse_format(input, format).unwrap();
            std::hint::black_box(pandadown::to_html(&doc));
            t.elapsed().as_secs_f64()
        })
        .fold(f64::MAX, f64::min)
}

#[test]
#[ignore]
fn linear_time() {
    let mut bad = Vec::new();
    for (name, format, make) in cases() {
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (time(&small, format), time(&big, format));
        // linear: 8x; quadratic: 64x. Small inputs are noisy: allow 2 ms.
        if t8 > 24.0 * t1 + 0.002 {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear: {bad:#?}");
}

/// The same inputs through the source map (`markdown_to_html_blocks`).
#[test]
#[ignore]
fn linear_time_blocks() {
    let time = |input: &str, format: &str| {
        let opts = pandadown::Options::new(pandadown::Extensions::from_format(format).unwrap());
        (0..3)
            .map(|_| {
                let t = Instant::now();
                std::hint::black_box(pandadown::markdown_to_html_blocks(input, &opts));
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    let mut bad = Vec::new();
    for (name, format, make) in cases() {
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (time(&small, format), time(&big, format));
        if t8 > 24.0 * t1 + 0.002 {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear source map: {bad:#?}");
}

/// The same inputs through the source spans (`source_spans`), in their
/// format and in pfm.
#[test]
#[ignore]
fn linear_time_spans() {
    let time = |input: &str, format: &str| {
        let opts = pandadown::Options::new(pandadown::Extensions::from_format(format).unwrap());
        (0..3)
            .map(|_| {
                let t = Instant::now();
                std::hint::black_box(pandadown::source_spans(input, &opts));
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    let mut bad = Vec::new();
    for (name, format, make) in cases() {
        let (small, big) = (make(20_000), make(160_000));
        for format in [format, "pfm"] {
            let (t1, t8) = (time(&small, format), time(&big, format));
            if t8 > 24.0 * t1 + 0.002 {
                bad.push(format!("{name} ({format}): {t1:.4}s -> {t8:.4}s"));
            }
        }
    }
    assert!(bad.is_empty(), "superlinear source spans: {bad:#?}");
}

/// The same inputs in pfm, whose extensions take other paths (all of
/// markdown's on by default): linear too.
#[test]
#[ignore]
fn linear_time_pfm() {
    let mut bad = Vec::new();
    for (name, format, make) in cases() {
        if format.starts_with("pfm") {
            continue;
        }
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (time(&small, "pfm"), time(&big, "pfm"));
        if t8 > 24.0 * t1 + 0.002 {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear in pfm: {bad:#?}");
}

/// The pfm writer (preserved and wrapped) on the same inputs, and on notes with emphasis inside
/// paragraphs with emphasis (each block's text is read back in several
/// attempts; a note's body was written again in each of its block's):
/// linear too.
#[test]
#[ignore]
fn linear_time_writer() {
    let ext = pandadown::Extensions::from_format("pfm").unwrap();
    // preserved and wrapped
    let write_time = |input: &str| {
        let doc = pandadown::parse(input, ext);
        let wrapped = pandadown::WriteOptions::default();
        (0..3)
            .map(|_| {
                let t = Instant::now();
                std::hint::black_box(pandadown::to_markdown(&doc, ext));
                std::hint::black_box(pandadown::to_markdown_with(&doc, ext, &wrapped));
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min)
    };
    let notes = |n: usize| "*a* _b_ x^[*c* _d_ y^[*e* z]] **f** w\n\n".repeat(n / 36);
    let mut bad = Vec::new();
    type Make = Box<dyn Fn(usize) -> String>;
    let mut all: Vec<(String, Make)> = cases()
        .into_iter()
        .filter(|(_, format, _)| !format.starts_with("pfm"))
        .map(|(name, _, make)| (name.to_string(), make))
        .collect();
    all.push((
        "notes with emphasis in emphasized paragraphs".into(),
        Box::new(notes),
    ));
    for (name, make) in all {
        let (small, big) = (make(20_000), make(160_000));
        let (t1, t8) = (write_time(&small), write_time(&big));
        if t8 > 24.0 * t1 + 0.002 {
            bad.push(format!("{name}: {t1:.4}s -> {t8:.4}s"));
        }
    }
    assert!(bad.is_empty(), "superlinear writer: {bad:#?}");
}

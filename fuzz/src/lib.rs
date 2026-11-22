//! What the fuzz targets share: a format and a text from the fuzzer's bytes.

use pandadown::{Extension, Extensions};

const BASES: [&str; 4] = ["commonmark", "commonmark_x", "gfm", "pfm"];

/// The first byte picks a format, the next three turn up to three of its
/// extensions on or off (a high bit: off; `0x7f`: none); the rest is the text. A format
/// pandadown refuses (`+simple_tables`) gives `None`.
pub fn split(data: &[u8]) -> Option<(String, Extensions, String)> {
    if data.len() < 4 {
        return None;
    }
    let base = BASES[usize::from(data[0]) % BASES.len()];
    let pfm = base == "pfm";
    let names: Vec<&str> = Extension::all()
        .filter(|e| {
            if pfm {
                e.for_markdown()
            } else {
                e.for_commonmark()
            }
        })
        .map(Extension::name)
        .collect();
    let mut format = base.to_owned();
    for &b in data[1..4].iter().filter(|&&b| b != 0x7f) {
        let sign = if b & 0x80 == 0 { '+' } else { '-' };
        format.push(sign);
        format.push_str(names[usize::from(b & 0x7f) % names.len()]);
    }
    let ext = Extensions::from_format(&format).ok()?;
    Some((
        format,
        ext,
        String::from_utf8_lossy(&data[4..]).into_owned(),
    ))
}

/// Run `f` in a thread with 1 MiB of stack (wasm32's default), as the
/// robustness tests do, so that deep recursion shows as a crash.
pub fn small_stack<F: FnOnce() + Send + 'static>(f: F) {
    std::thread::Builder::new()
        .stack_size(1 << 20)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap_or_else(|e| std::panic::resume_unwind(e));
}

/// The document with adjacent `Str`s merged (as `tests/roundtrip.rs`: the
/// text is the same).
pub fn merge_strs(mut doc: pandadown::panir::Pandoc) -> pandadown::panir::Pandoc {
    use pandadown::panir::{self, Inline};
    struct V;
    impl panir::VisitMut for V {
        fn visit_inlines(&mut self, xs: &mut Vec<Inline>) {
            panir::walk_inlines(self, xs);
            let mut out: Vec<Inline> = Vec::with_capacity(xs.len());
            for x in xs.drain(..) {
                match (out.last_mut(), x) {
                    (Some(Inline::Str(a)), Inline::Str(b)) => {
                        let mut s = a.to_string();
                        s.push_str(&b);
                        *a = s.into();
                    }
                    (_, x) => out.push(x),
                }
            }
            *xs = out;
        }
    }
    for b in &mut doc.blocks {
        panir::VisitMut::visit_block(&mut V, b);
    }
    doc
}

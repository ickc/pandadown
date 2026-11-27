//! The table model on any input: every table read, written as a grid
//! table and a pipe table, read again and written again (the writer's
//! layout a fixed point), operations on it; and the source spans. No
//! panic, no stack overflow.
#![no_main]
use libfuzzer_sys::fuzz_target;
use pandadown::table::{self, PartKind, Table};
use pandadown::{Options, source_spans};

/// The table that begins at `start` in `doc`.
fn at(doc: &str, start: usize, opts: &Options) -> Option<Table> {
    table::tables(doc, opts)
        .into_iter()
        .find(|t| t.range.start == start)
}

fn replaced(doc: &str, t: &Table, with: &str) -> String {
    format!("{}{with}{}", &doc[..t.range.start], &doc[t.range.end..])
}

fuzz_target!(|data: &[u8]| {
    let Some((format, ext, text)) = pandadown_fuzz::split(data) else {
        return;
    };
    let pick = data.get(4).copied().unwrap_or(0) as usize;
    pandadown_fuzz::small_stack(move || {
        let opts = Options::new(ext);
        let _ = source_spans(&text, &opts);
        for t in table::tables(&text, &opts) {
            let _ = t.to_pipe();
            let doc = replaced(&text, &t, &t.to_grid());
            // the writer's own text, read and written: itself
            if let Some(u) = at(&doc, t.range.start, &opts) {
                let g = u.to_grid();
                let doc2 = replaced(&doc, &u, &g);
                if let Some(v) = at(&doc2, u.range.start, &opts) {
                    assert_eq!(v.to_grid(), g, "{format}: not a fixed point\n{doc2}");
                }
            }
            let (r, c) = (pick % (t.rows.len() + 1), pick / 7 % (t.columns.len() + 1));
            let ops = [
                t.insert_row(r),
                t.insert_column(c),
                t.delete_row(r),
                t.delete_column(c),
                t.move_row(r, 0),
                t.move_column(c, 0),
                t.merge(r.min(1), c.min(1), 2, 2),
                t.split(r, c),
                t.move_row_to(r, PartKind::Head),
                t.move_row_to(r, PartKind::Foot),
            ];
            for u in ops.into_iter().flatten() {
                let _ = u.to_grid();
                let _ = u.to_pipe();
            }
        }
    });
});

//! TaskPaper (`pandadown::taskpaper`) on any text: the input's first line
//! is a query, the rest an outline. No panic, no stack overflow; the spans
//! in order and nested or apart; the reader and the writer round-trip
//! (`read(write(read(x))) == read(x)`, the writer a fixed point); the HTML
//! pieces join to the HTML; the formatter and the archive are fixed points
//! once applied; the query, if it reads, evaluates or says why not.
#![no_main]
use libfuzzer_sys::fuzz_target;
use pandadown::taskpaper::{self, Date, DateTime, Edit, Outline, Query};

fuzz_target!(|data: &[u8]| {
    let Ok(input) = std::str::from_utf8(data) else {
        return;
    };
    let (query, text) = input.split_once('\n').unwrap_or((input, ""));
    let (query, text) = (query.to_owned(), text.to_owned());
    pandadown_fuzz::small_stack(move || {
        let o = Outline::parse(&text);
        let mut open: Vec<usize> = Vec::new();
        let mut prev = (0, usize::MAX);
        for s in taskpaper::spans(&text) {
            let r = s.range;
            assert!(r.start < r.end && r.end <= text.len(), "{r:?}");
            assert!(text.is_char_boundary(r.start) && text.is_char_boundary(r.end));
            assert!((r.start, std::cmp::Reverse(r.end)) >= (prev.0, std::cmp::Reverse(prev.1)));
            prev = (r.start, r.end);
            while open.last().is_some_and(|&e| e <= r.start) {
                open.pop();
            }
            assert!(open.last().is_none_or(|&e| r.end <= e), "{r:?} crosses");
            open.push(r.end);
        }
        let doc = taskpaper::read(&text);
        let written = taskpaper::write(&doc);
        assert_eq!(taskpaper::read(&written), doc, "{text:?}\n{written:?}");
        assert_eq!(taskpaper::write(&taskpaper::read(&written)), written);
        // through markdown and back: the outline, as the writer writes it
        // (but a tag value's whitespace, one space, and the text NFC)
        let md = taskpaper::to_markdown(&text);
        let back = taskpaper::read(&taskpaper::from_markdown(&md));
        let nfc = taskpaper::read(&taskpaper::write(&taskpaper::markdown_ast(&text)));
        assert_eq!(back, nfc, "{text:?}\n{md}");
        let pieces = taskpaper::to_html_blocks(&text);
        let joined: String = pieces.iter().map(|p| p.html.as_str()).collect();
        assert_eq!(joined, taskpaper::to_html(&text));
        let formatted = Edit::apply(&text, &taskpaper::format(&o));
        assert!(taskpaper::format(&Outline::parse(&formatted)).is_empty(), "{text:?}");
        if let Some(e) = taskpaper::archive(&o) {
            let after = Edit::apply(&text, &[e]);
            assert!(taskpaper::archive(&Outline::parse(&after)).is_none(), "{text:?}");
        }
        let today = Date::new(2026, 11, 27).unwrap();
        for i in 0..o.items.len().min(8) {
            let e = taskpaper::toggle_done(&o, i, today);
            let once = Edit::apply(&text, &[e]);
            let o2 = Outline::parse(&once);
            if let Some(j) = o2.item_at_line(o.items[i].line) {
                let back = Edit::apply(&once, &[taskpaper::toggle_done(&o2, j, today)]);
                std::hint::black_box(back);
            }
            std::hint::black_box(taskpaper::toggle_note(&o, i));
            std::hint::black_box(taskpaper::sort_by_due(&o, i));
        }
        std::hint::black_box(taskpaper::project_counts(&o));
        let now = DateTime::new(today, 9, 30, 0, 0).unwrap();
        if let Ok(q) = Query::parse(&query) {
            if let Ok(r) = q.evaluate(&o, now) {
                assert!(r.windows(2).all(|w| w[0] < w[1]));
                assert!(r.iter().all(|&i| i < o.items.len()));
                std::hint::black_box(taskpaper::with_ancestors(&o, &r));
            }
        }
    });
});

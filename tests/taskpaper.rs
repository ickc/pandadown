//! TaskPaper (`pandadown::taskpaper`): the tree-sitter grammar's tests
//! (zed-taskpaper's corpus) against the model; the reader and the writer
//! on the corpus, the demo and random outlines (`read(write(read(x))) ==
//! read(x)`, `write(read(x))` the text normalised); the spans, the HTML
//! pieces and queries on random outlines; any text without a panic.

use pandadown::taskpaper::{self, Date, DateTime, Kind, Outline, Query, SpanKind, State};

const CORPUS: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/data/taskpaper/corpus");
const DEMO: &str = concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/tests/data/taskpaper/demo.taskpaper"
);

/// The corpus's cases: name, input, expected tree.
fn corpus() -> Vec<(String, String, String)> {
    let mut cases = Vec::new();
    let mut files: Vec<_> = std::fs::read_dir(CORPUS)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    files.sort();
    let rule = |l: &str, c: char| l.len() >= 3 && l.chars().all(|x| x == c);
    for f in files {
        let text = std::fs::read_to_string(&f).unwrap();
        let lines: Vec<&str> = text.split('\n').collect();
        let mut k = 0;
        while k < lines.len() {
            if !rule(lines[k], '=') {
                k += 1;
                continue;
            }
            let name = lines[k + 1].to_owned();
            k += 3;
            let start = k;
            while !rule(lines[k], '-') {
                k += 1;
            }
            let input = lines[start..k].join("\n");
            k += 1;
            let start = k;
            while k < lines.len() && !rule(lines[k], '=') {
                k += 1;
            }
            cases.push((name, input, lines[start..k].join("\n")));
        }
    }
    cases
}

fn squash(s: &str) -> String {
    let words: Vec<&str> = s.split_whitespace().collect();
    words.join(" ").replace("( ", "(").replace(" )", ")")
}

/// The model in the grammar's S-expression form.
fn sexp(o: &Outline, i: usize, children: &[Vec<usize>], out: &mut String) {
    let it = &o.items[i];
    let dim = it.parent.is_some_and(|p| o.items[p].state != State::Open);
    out.push('(');
    if dim {
        out.push_str("dim_");
    }
    out.push_str(it.kind.name());
    match it.kind {
        Kind::Project => {
            let colon = it.colon.clone().unwrap();
            if colon.start > it.indent.end {
                out.push_str(" name: (text)");
            }
        }
        Kind::Task => {
            out.push_str(" (marker)");
            if !it.body.is_empty() {
                out.push_str(" (text)");
            }
        }
        Kind::Note => {
            if !it.body.is_empty() {
                out.push_str(" (text)");
            }
        }
    }
    for t in &it.tags {
        out.push_str(" (tag name: (tag_name)");
        if t.value.as_ref().is_some_and(|v| !v.is_empty()) {
            out.push_str(" value: (tag_value)");
        }
        out.push(')');
    }
    for &c in &children[i] {
        out.push(' ');
        sexp(o, c, children, out);
    }
    out.push(')');
}

fn tree(text: &str) -> String {
    let o = Outline::parse(text);
    let mut children = vec![Vec::new(); o.items.len()];
    let mut top = Vec::new();
    for (i, it) in o.items.iter().enumerate() {
        match it.parent {
            Some(p) => children[p].push(i),
            None => top.push(i),
        }
    }
    let mut out = String::from("(document");
    for i in top {
        out.push(' ');
        sexp(&o, i, &children, &mut out);
    }
    out.push(')');
    out
}

#[test]
fn the_grammars_corpus() {
    let cases = corpus();
    assert_eq!(cases.len(), 25);
    let mut bad = Vec::new();
    for (name, input, want) in &cases {
        for text in [
            input.clone(),
            format!("{input}\n"),
            input.replace('\n', "\r\n"),
        ] {
            let got = tree(&text);
            if got != squash(want) {
                bad.push(format!("{name}:\n  got  {got}\n  want {}", squash(want)));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

/// The text as the writer writes it, from the model alone: an item a
/// line, tabs for its depth, its words one space apart, its tags as they
/// are, a blank line before each top-level project but the first.
fn normalised(text: &str) -> String {
    let o = Outline::parse(text);
    let mut out = String::new();
    for (i, it) in o.items.iter().enumerate() {
        if it.kind == Kind::Project && it.depth == 0 && i > 0 {
            out.push('\n');
        }
        out.push_str(&"\t".repeat(it.depth));
        let words: Vec<&str> = o
            .body(i)
            .split([' ', '\t'])
            .filter(|w| !w.is_empty())
            .collect();
        let mut line = match it.kind {
            Kind::Task if words.is_empty() => "-".to_owned(),
            Kind::Task => format!("- {}", words.join(" ")),
            Kind::Project => format!("{}:", words.join(" ")),
            Kind::Note => words.join(" "),
        };
        for t in &it.tags {
            if !line.is_empty() {
                line.push(' ');
            }
            line.push_str(&text[t.range.clone()]);
        }
        out.push_str(&line);
        out.push('\n');
    }
    if out.starts_with('\u{feff}') {
        out.insert(0, '\u{feff}');
    }
    out
}

/// The writer's promises on a text.
fn round_trip(text: &str) -> Result<(), String> {
    let doc = taskpaper::read(text);
    let written = taskpaper::write(&doc);
    if written != normalised(text) {
        return Err(format!(
            "write(read(x)) is not x normalised:\n{text:?}\n{written:?}\n{:?}",
            normalised(text)
        ));
    }
    if taskpaper::read(&written) != doc {
        return Err(format!(
            "read(write(read(x))) differs:\n{text:?}\n{written:?}"
        ));
    }
    if taskpaper::write(&taskpaper::read(&written)) != written {
        return Err(format!("the writer is no fixed point:\n{text:?}"));
    }
    Ok(())
}

#[test]
fn corpus_and_demo_round_trip() {
    let demo = std::fs::read_to_string(DEMO).unwrap();
    // the demo is in the writer's form already
    assert_eq!(taskpaper::write(&taskpaper::read(&demo)), demo);
    round_trip(&demo).unwrap();
    for (name, input, _) in corpus() {
        round_trip(&input).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
}

struct Rng(u64);

impl Rng {
    fn below(&mut self, k: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % k.max(1) as u64) as usize
    }

    fn pick<'a>(&mut self, xs: &[&'a str]) -> &'a str {
        xs[self.below(xs.len())]
    }
}

const WORDS: &[&str] = &[
    "a",
    "buy",
    "milk",
    "b:",
    ":",
    "@",
    "@x",
    "@x(1)",
    "@y()",
    "@z(a b)",
    "@due(2026-07-05)",
    "@done",
    "@cancelled",
    "@done(2026-01-02)",
    "a@b",
    "(",
    ")",
    "x)",
    "@n(a(b))",
    "é",
    "日本",
    "\u{a0}",
    "\u{3000}",
    "-",
    "--",
    "- x",
    "☐",
    "☒",
    "*em*",
    "`c`",
    "<b>",
    "#",
    "&amp;",
    "@é",
    "@a.b-c_d",
    "@(",
    "@)",
    "\u{feff}",
    "\0",
    "\u{301}",
];

fn random_outline(rng: &mut Rng) -> String {
    let mut s = String::new();
    if rng.below(20) == 0 {
        s.push('\u{feff}');
    }
    for _ in 0..rng.below(14) {
        if rng.below(8) == 0 {
            s.push_str(rng.pick(&["", " ", "\t", " \t "]));
        } else {
            for _ in 0..rng.below(4) {
                s.push_str(rng.pick(&["\t", "\t", " "]));
            }
            s.push_str(rng.pick(&["- ", "- ", "-\t", "-", "", "", "", "-x "]));
            for k in 0..rng.below(5) {
                if k > 0 {
                    s.push_str(rng.pick(&[" ", " ", "\t", "  "]));
                }
                s.push_str(rng.pick(WORDS));
            }
            s.push_str(rng.pick(&["", "", ":", " :", ":  ", " ", "\t"]));
            for _ in 0..rng.below(3) {
                s.push_str(rng.pick(&[" ", "\t"]));
                s.push_str(rng.pick(&["@done", "@x", "@due(2026-07-05)", "@w(a b)", "@c()"]));
            }
        }
        s.push_str(rng.pick(&["\n", "\n", "\n", "\r\n", "\r"]));
    }
    if rng.below(3) == 0 {
        s.pop();
    }
    s
}

fn now() -> DateTime {
    DateTime::new(Date::new(2026, 7, 5).unwrap(), 12, 0, 0, 0).unwrap()
}

const QUERIES: &[&str] = &[
    "//*",
    "//@done",
    "project *//task",
    "//not @done and @due < [d] today",
    "//task[0] union //note[-1]",
    "/*/ancestor-or-self::*",
    "//a or (@x and not b:)",
    "(//* except //@done//*)[1:3]",
    "//count(*) > 0",
    "//*/following-sibling::*",
    "//*/preceding::*[0]",
    "//@type = note",
    "//@text beginswith -",
    "//@due = [d] 2026-07-05",
];

/// The spans: in order, nested or apart, on the text's characters, one
/// line span an item, the same state as the model's.
fn check_spans(text: &str) -> Result<(), String> {
    let spans = taskpaper::spans(text);
    let o = Outline::parse(text);
    let mut open: Vec<usize> = Vec::new();
    let mut prev = (0, usize::MAX);
    let mut lines = 0;
    for s in &spans {
        let r = &s.range;
        if r.is_empty() || !text.is_char_boundary(r.start) || !text.is_char_boundary(r.end) {
            return Err(format!("bad span {s:?}"));
        }
        if (r.start, std::cmp::Reverse(r.end)) < (prev.0, std::cmp::Reverse(prev.1)) {
            return Err(format!("out of order: {s:?}"));
        }
        prev = (r.start, r.end);
        while open.last().is_some_and(|&e| e <= r.start) {
            open.pop();
        }
        if open.last().is_some_and(|&e| e < r.end) {
            return Err(format!("crosses its parent: {s:?}"));
        }
        if s.kind.is_line() {
            if !open.is_empty() {
                return Err(format!("a line inside another: {s:?}"));
            }
            let it = &o.items[lines];
            if it.range != *r || it.state != s.state {
                return Err(format!("not its item's: {s:?}"));
            }
            lines += 1;
        } else if open.is_empty() {
            return Err(format!("outside a line: {s:?}"));
        }
        if s.kind == SpanKind::TagValue && !text[r.start - 1..].starts_with('(') {
            return Err(format!("a value not after '(': {s:?}"));
        }
        open.push(r.end);
    }
    if lines != o.items.len() {
        return Err("an item without its line".into());
    }
    Ok(())
}

#[test]
fn random_outlines() {
    let mut rng = Rng(0x5eed_7a5c_9a9e_u64);
    let queries: Vec<Query> = QUERIES.iter().map(|q| Query::parse(q).unwrap()).collect();
    let mut bad = Vec::new();
    for _ in 0..20_000 {
        let text = random_outline(&mut rng);
        if let Err(e) = round_trip(&text).and_then(|()| check_spans(&text)) {
            bad.push(e);
            continue;
        }
        let pieces = taskpaper::to_html_blocks(&text);
        let joined: String = pieces.iter().map(|p| p.html.as_str()).collect();
        if joined != taskpaper::to_html(&text) {
            bad.push(format!("the pieces are not the HTML: {text:?}"));
        }
        let o = Outline::parse(&text);
        for q in &queries {
            let r = q.evaluate(&o, now()).unwrap();
            if r.windows(2).any(|w| w[0] >= w[1]) || r.iter().any(|&i| i >= o.items.len()) {
                bad.push(format!("results out of order: {text:?}"));
            }
            let shown = taskpaper::with_ancestors(&o, &r);
            if !r.iter().all(|i| shown.contains(i)) {
                bad.push(format!("a match not shown: {text:?}"));
            }
        }
        // the edits read back as outlines, the formatter a fixed point
        let formatted = taskpaper::Edit::apply(&text, &taskpaper::format(&o));
        if !taskpaper::format(&Outline::parse(&formatted)).is_empty() {
            bad.push(format!("format twice changes: {text:?}"));
        }
        if let Some(e) = taskpaper::archive(&o) {
            let after = taskpaper::Edit::apply(&text, &[e]);
            let o2 = Outline::parse(&after);
            if taskpaper::archive(&o2).is_some() {
                bad.push(format!("archive twice changes: {text:?}"));
            }
        }
        if bad.len() > 5 {
            break;
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n\n"));
}

/// Queries' results against a direct reading of the model.
#[test]
fn queries_agree_with_the_model() {
    let mut rng = Rng(0x0dd_ba11_u64);
    for _ in 0..3000 {
        let text = random_outline(&mut rng);
        let o = Outline::parse(&text);
        let all = |f: &dyn Fn(usize) -> bool| -> Vec<usize> {
            (0..o.items.len()).filter(|&i| f(i)).collect()
        };
        let eval = |q: &str| Query::parse(q).unwrap().evaluate(&o, now()).unwrap();
        assert_eq!(
            eval("//@done"),
            all(&|i| o.tag(i, "done").is_some()),
            "{text:?}"
        );
        assert_eq!(eval("//task"), all(&|i| o.items[i].kind == Kind::Task));
        assert_eq!(eval("/*"), all(&|i| o.items[i].parent.is_none()));
        assert_eq!(
            eval("//*/..*"),
            all(&|i| o.items.iter().any(|it| it.parent == Some(i)))
        );
        assert_eq!(
            eval("//@done//*"),
            all(&|i| {
                let mut p = o.items[i].parent;
                while let Some(k) = p {
                    if o.tag(k, "done").is_some() {
                        return true;
                    }
                    p = o.items[k].parent;
                }
                false
            })
        );
    }
}

/// Any text: no panic, through every entry point.
#[test]
fn any_text() {
    let mut rng = Rng(0xfeed_u64);
    let alphabet = [
        "\t", " ", "-", ":", "@", "(", ")", "\n", "\r", "a", "é", "\u{301}", "\0", "\u{feff}",
        "日", "😀", "\u{2028}", "\u{a0}", "/", "\"", "[", "]",
    ];
    for _ in 0..20_000 {
        let n = rng.below(60);
        let text: String = (0..n).map(|_| rng.pick(&alphabet)).collect();
        let o = Outline::parse(&text);
        let _ = taskpaper::spans(&text);
        let doc = taskpaper::read(&text);
        let _ = taskpaper::write(&doc);
        let _ = taskpaper::to_html_blocks(&text);
        for i in 0..o.items.len() {
            let _ = taskpaper::toggle_done(&o, i, now().date);
            let _ = taskpaper::toggle_note(&o, i);
            let _ = taskpaper::sort_by_due(&o, i);
        }
        let _ = taskpaper::archive(&o);
        let _ = taskpaper::project_counts(&o);
        // the text as a query
        if let Ok(q) = Query::parse(&text) {
            let _ = q.evaluate(&o, now());
        }
    }
}

/// The text as `from_markdown(to_markdown(x))` gives it: `normalised`,
/// with runs of whitespace inside a tag's value one space.
fn normalised_md(text: &str) -> String {
    use unicode_normalization::UnicodeNormalization;
    let text: String = text.replace('\0', "\u{fffd}").nfc().collect();
    let text = text.as_str();
    let o = Outline::parse(text);
    let mut out = normalised(text);
    // (tags are words in markdown: a value's whitespace is a space)
    for it in &o.items {
        for t in &it.tags {
            let tag = &text[t.range.clone()];
            let words: Vec<&str> = tag.split([' ', '\t']).filter(|w| !w.is_empty()).collect();
            let one = words.join(" ");
            if one != tag {
                out = out.replacen(tag, &one, 1);
            }
        }
    }
    out
}

/// Text that means something in markdown, and outlines deeper than six
/// projects.
const MD_WORDS: &[&str] = &[
    "*",
    "**b**",
    "_u_",
    "[ ]",
    "[x]",
    "[a](b)",
    "#",
    "# h",
    ">",
    "> q",
    "1.",
    "1)",
    "-",
    "+",
    "* x",
    "<a>",
    "<!--",
    "\\",
    "\\@",
    "`code`",
    "```",
    "bob@example.com",
    "@smith",
    "[@smith]",
    "---",
    "|",
    "a | b",
    "~",
    "~~s~~",
    "^",
    "$x$",
    "\"q\"",
    "'s",
    "...",
    "--",
    ":::",
    "{.c}",
    "&",
    "&amp;",
    "<http://x>",
    "http://x.y",
    ":smile:",
    "==m==",
    "[^1]",
    "^[n]",
    "%",
    "@x:",
    "a:",
    "x  ",
    "\u{a0}",
    "日本",
];

fn random_md_outline(rng: &mut Rng) -> String {
    let mut s = String::new();
    for _ in 0..rng.below(16) {
        s.push_str(&"\t".repeat(rng.below(10)));
        s.push_str(rng.pick(&["- ", "- ", "-", "", "", ""]));
        for k in 0..rng.below(5) {
            if k > 0 {
                s.push_str(rng.pick(&[" ", "\t", "  "]));
            }
            s.push_str(if rng.below(2) == 0 {
                rng.pick(MD_WORDS)
            } else {
                rng.pick(WORDS)
            });
        }
        s.push_str(rng.pick(&["", "", ":", ":", " :"]));
        for _ in 0..rng.below(3) {
            s.push(' ');
            s.push_str(rng.pick(&[
                "@done",
                "@x",
                "@due(2026-07-05)",
                "@w(a  b)",
                "@c()",
                "@q(*)",
            ]));
        }
        if rng.below(10) == 0 {
            s.push('\n');
        }
        s.push('\n');
    }
    s
}

/// One direction, losslessly: an outline through markdown and back is the
/// outline (normalised).
fn md_round_trip(text: &str) -> Result<(), String> {
    let md = taskpaper::to_markdown(text);
    let back = taskpaper::from_markdown(&md);
    if back != normalised_md(text) {
        return Err(format!(
            "through markdown:\n{text:?}\n{md}\n{back:?}\n{:?}",
            normalised_md(text)
        ));
    }
    Ok(())
}

#[test]
fn through_markdown_and_back() {
    let demo = std::fs::read_to_string(DEMO).unwrap();
    md_round_trip(&demo).unwrap();
    for (name, input, _) in corpus() {
        md_round_trip(&input).unwrap_or_else(|e| panic!("{name}: {e}"));
    }
    // shapes plain markdown cannot hold
    for text in [
        "A:\n\tB:\n\t\t- x\n\t- y under A\n",
        "1:\n\t2:\n\t\t3:\n\t\t\t4:\n\t\t\t\t5:\n\t\t\t\t\t6:\n\t\t\t\t\t\t7:\n\t\t\t\t\t\t\t- deep\n",
        "- task\n\tUnder a task: @x\n\t\t- sub\n\ta note\n",
        "note with children\n\t- a\n\tb\n",
        "Foo @bar: @x\n\t- a\n",
        "-\n- [ ] x\n# not a heading\n> nor a quote\n1. nor a list\n- - x\n",
    ] {
        md_round_trip(text).unwrap();
    }
    let mut rng = Rng(0xa11_d0c5_u64);
    let mut bad = Vec::new();
    for _ in 0..20_000 {
        let text = if rng.below(2) == 0 {
            random_md_outline(&mut rng)
        } else {
            random_outline(&mut rng)
        };
        if let Err(e) = md_round_trip(&text) {
            bad.push(e);
            if bad.len() > 3 {
                break;
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n\n"));
}

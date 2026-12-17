//! The source spans (`source_spans`): well formed on every test input and
//! on random documents; true to the AST (what the spans show, the AST
//! has, case by case, and each difference said); markers pinned by their
//! properties; offsets of the input as given, through every change the
//! reader makes before it parses; `source_spans_where` the same spans
//! filtered. The comparison with pandoc's sourcepos
//! is `scripts/check_spans.py` (DESIGN.md, "Source positions").

use std::fs;

use pandadown::{Extensions, Options, Span, SpanKind, source_spans, source_spans_where};
use serde::Deserialize;

#[path = "common/expected.rs"]
mod expected;
#[path = "common/random_table.rs"]
#[allow(dead_code)]
mod random_table;

#[derive(Deserialize)]
struct Suite {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    format: String,
    markdown: String,
}

fn test_inputs() -> Vec<(String, String)> {
    let mut out = Vec::new();
    for p in expected::files() {
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
        out.extend(suite.cases.into_iter().map(|c| (c.format, c.markdown)));
    }
    out
}

fn spans(text: &str, format: &str) -> Vec<Span> {
    source_spans(
        text,
        &Options::new(Extensions::from_format(format).unwrap()),
    )
}

/// Markers that belong to the text they are in, which has no element of
/// its own (a paragraph's), and attributes, which may stand alone.
fn free(kind: SpanKind) -> bool {
    matches!(
        kind,
        SpanKind::Escape | SpanKind::Entity | SpanKind::HardBreak | SpanKind::Attributes
    )
}

/// In order, nested or apart, within the text and on its characters'
/// boundaries, not empty; each marker inside an element.
fn well_formed(text: &str, spans: &[Span]) -> Result<(), String> {
    let mut open: Vec<&Span> = Vec::new();
    let mut prev: Option<&Span> = None;
    for s in spans {
        let r = &s.range;
        if !(r.start < r.end && r.end <= text.len()) {
            return Err(format!("{s:?}: empty or out of the text"));
        }
        if !(text.is_char_boundary(r.start) && text.is_char_boundary(r.end)) {
            return Err(format!("{s:?}: not on a character boundary"));
        }
        if let Some(p) = prev
            && (p.range.start, std::cmp::Reverse(p.range.end)) > (r.start, std::cmp::Reverse(r.end))
        {
            return Err(format!("{s:?} after {p:?}"));
        }
        while open.last().is_some_and(|o| o.range.end <= r.start) {
            open.pop();
        }
        if let Some(o) = open.last()
            && o.range.end < r.end
        {
            return Err(format!("{s:?} crosses {o:?}"));
        }
        if s.kind.is_marker() && !free(s.kind) && !open.iter().any(|o| !o.kind.is_marker()) {
            return Err(format!("{s:?}: a marker in no element"));
        }
        open.push(s);
        prev = Some(s);
    }
    Ok(())
}

#[test]
fn every_test_input_is_well_formed() {
    let mut bad = Vec::new();
    for (format, text) in test_inputs() {
        for format in [format.as_str(), "pfm"] {
            let Ok(ext) = Extensions::from_format(format) else {
                continue;
            };
            let s = source_spans(&text, &Options::new(ext));
            if let Err(e) = well_formed(&text, &s) {
                bad.push(format!("{format}: {e}\n{text:?}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} failed:\n{}",
        bad.len(),
        bad.join("\n--\n")
    );
}

/// `source_spans_where` is `source_spans` filtered: for a link scanner's
/// kinds (destinations and wikilinks), markers, elements, and each kind
/// the answer has alone.
fn filtered_agree(text: &str, ext: Extensions, all: &[Span]) -> Result<(), String> {
    let opts = Options::new(ext);
    let check = |name: &str, keep: &dyn Fn(SpanKind) -> bool| {
        let want: Vec<Span> = all.iter().filter(|s| keep(s.kind)).cloned().collect();
        let got = source_spans_where(text, &opts, keep);
        if got == want {
            Ok(())
        } else {
            Err(format!("filtered ({name}): {got:?}, not {want:?}"))
        }
    };
    check("links", &|k| {
        matches!(k, SpanKind::LinkDestination | SpanKind::WikiLink)
    })?;
    check("markers", &|k| k.is_marker())?;
    check("elements", &|k| !k.is_marker())?;
    let mut kinds: Vec<SpanKind> = all.iter().map(|s| s.kind).collect();
    kinds.sort_by_key(|k| k.name());
    kinds.dedup();
    for kind in kinds {
        check(kind.name(), &|k| k == kind)?;
    }
    Ok(())
}

#[test]
fn filtered_on_every_test_input() {
    let mut bad = Vec::new();
    for (format, text) in test_inputs() {
        for format in [format.as_str(), "pfm", "pfm+wikilinks_title_after_pipe"] {
            let Ok(ext) = Extensions::from_format(format) else {
                continue;
            };
            let s = source_spans(&text, &Options::new(ext));
            if let Err(e) = filtered_agree(&text, ext, &s) {
                bad.push(format!("{format}: {e}\n{text:?}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} failed:\n{}",
        bad.len(),
        bad[..bad.len().min(5)].join("\n--\n")
    );
}

/// Counts by kind, as the spans name them.
type Counts = std::collections::BTreeMap<&'static str, usize>;

/// What the AST has, by kind, named as the spans name it. Outside notes:
/// a note's text is its definition's, or its `^[...]`'s, which the spans
/// side leaves out too. Not counted, because the spans do not have it yet
/// (DESIGN.md, "Source spans"): a short caption (an attribute's value).
fn ast_counts(text: &str, ext: Extensions) -> Counts {
    use serde_json::Value;
    let doc = pandadown::parse_with(text, &Options::new(ext));
    let json: Value = serde_json::from_str(&pandadown::panir::to_string(&doc)).unwrap();
    let mut counts = Counts::new();
    fn classes(v: &Value) -> Vec<&str> {
        v[1].as_array()
            .map(|c| c.iter().filter_map(Value::as_str).collect())
            .unwrap_or_default()
    }
    fn wrapper(attr: &Value) -> bool {
        attr[2]
            .as_array()
            .is_some_and(|kv| kv.iter().any(|p| p[0] == "wrapper"))
    }
    /// A span's inline: a `Span`, or what pfm makes of one (`SmallCaps`,
    /// `Underline`); one inside another as its only content is the same
    /// span.
    fn span_like(v: &Value) -> bool {
        match v["t"].as_str() {
            Some("Span") => {
                let cl = classes(&v["c"][0]);
                !(wrapper(&v["c"][0]) || cl.contains(&"mark") || cl.contains(&"emoji"))
            }
            Some("SmallCaps" | "Underline") => true,
            _ => false,
        }
    }
    fn add(counts: &mut Counts, k: &'static str, n: usize) {
        *counts.entry(k).or_insert(0) += n;
    }
    fn walk(v: &Value, counts: &mut Counts) {
        let Value::Object(o) = v else {
            if let Value::Array(xs) = v {
                xs.iter().for_each(|x| walk(x, counts));
            }
            return;
        };
        // a citation's prefix and suffix (whose citations, as pfm reads
        // `[@a @b]`, are no spans of their own: keys in the outer one's)
        if !o.contains_key("t") {
            let mut inner = Counts::new();
            o.values().for_each(|x| walk(x, &mut inner));
            inner.remove("Cite");
            for (k, n) in inner {
                add(counts, k, n);
            }
            return;
        }
        let null = Value::Null;
        let c = o.get("c").unwrap_or(&null);
        let t = o.get("t").and_then(Value::as_str).unwrap_or("");
        let len = |v: &Value| v.as_array().map_or(0, Vec::len);
        match t {
            "Emph" | "Strong" | "Strikeout" | "Superscript" | "Subscript" | "Code" | "Link"
            | "Image" | "Math" | "Cite" | "Header" | "CodeBlock" | "BlockQuote"
            | "HorizontalRule" => add(counts, leak(t), 1),
            "RawInline" | "RawBlock" => add(counts, "Raw", 1),
            "Note" => {
                add(counts, "Note", 1);
                return;
            }
            "LineBlock" => add(counts, "LineBlock", 1),
            "Table" => {
                add(counts, "Table", 1);
                // (the caption's long text, not its short one)
                walk(&c[1][1], counts);
                walk(&Value::Array(c.as_array().unwrap()[2..].to_vec()), counts);
                return;
            }
            "Span" | "SmallCaps" | "Underline" if span_like(v) => {
                add(counts, "Span", 1);
                // (pfm's own kinds of span, inside one: the same span)
                let mut inner = if t == "Span" { &c[1] } else { c };
                while let Some([x]) = inner.as_array().map(Vec::as_slice)
                    && span_like(x)
                {
                    inner = if x["t"] == "Span" {
                        &x["c"][1]
                    } else {
                        &x["c"]
                    };
                }
                return walk(inner, counts);
            }
            "Span" => {
                let cl = classes(&c[0]);
                if cl.contains(&"mark") {
                    add(counts, "Highlight", 1);
                } else if cl.contains(&"emoji") {
                    add(counts, "Emoji", 1);
                }
            }
            "Div" => {
                let alert = c[1][0]["t"] == "Div" && classes(&c[1][0]["c"][0]) == ["title"];
                if alert {
                    // an alert is a block quote; its title, nothing
                    add(counts, "BlockQuote", 1);
                    if let Some(xs) = c[1].as_array() {
                        xs[1..].iter().for_each(|x| walk(x, counts));
                    }
                    return;
                }
                if !wrapper(&c[0]) {
                    add(counts, "Div", 1);
                }
            }
            // (an implicit figure's caption is its image's text again)
            "Figure" => return walk(&c[2], counts),
            "BulletList" => add(counts, "ListItem", len(c)),
            "OrderedList" => add(counts, "ListItem", len(&c[1])),
            "DefinitionList" => add(counts, "DefinitionTerm", len(c)),
            _ => {}
        }
        walk(c, counts);
    }
    walk(&json["blocks"], &mut counts);
    counts
}

fn leak(s: &str) -> &'static str {
    Box::leak(s.to_owned().into_boxed_str())
}

/// The spans' counts, by the AST's names; outside notes, as `ast_counts`;
/// an element split by a grid table cell's lines once (its first piece).
/// Emphasis right after emphasis of its kind is counted with it: the AST
/// melds them into one inline (pandoc's `Builder`: `*a**b*` is one
/// `Emph`).
fn span_counts(text: &str, spans: &[Span]) -> Counts {
    let mut counts = Counts::new();
    let mut skip_to = 0;
    let mut ends: std::collections::HashSet<(&str, usize)> = Default::default();
    for s in spans {
        if s.range.start < skip_to || s.continued {
            continue;
        }
        let key = match s.kind {
            SpanKind::FootnoteDefinition => {
                skip_to = s.range.end;
                continue;
            }
            SpanKind::Emphasis => "Emph",
            SpanKind::Strong => "Strong",
            SpanKind::Strikeout => "Strikeout",
            SpanKind::Superscript => "Superscript",
            SpanKind::Subscript => "Subscript",
            SpanKind::Highlight => "Highlight",
            SpanKind::Emoji => "Emoji",
            SpanKind::Code => "Code",
            SpanKind::Link | SpanKind::Autolink | SpanKind::WikiLink => "Link",
            SpanKind::Image => "Image",
            SpanKind::InlineMath | SpanKind::DisplayMath => "Math",
            SpanKind::RawHtml
            | SpanKind::RawInline
            | SpanKind::RawTex
            | SpanKind::HtmlComment
            | SpanKind::HtmlBlock
            | SpanKind::RawBlock => "Raw",
            SpanKind::FootnoteReference => "Note",
            SpanKind::InlineNote => {
                skip_to = s.range.end;
                "Note"
            }
            SpanKind::Citation => "Cite",
            SpanKind::Heading(_) => "Header",
            SpanKind::CodeBlock => "CodeBlock",
            SpanKind::BlockQuote => "BlockQuote",
            SpanKind::ThematicBreak => "HorizontalRule",
            SpanKind::Table => "Table",
            SpanKind::LineBlock => "LineBlock",
            SpanKind::Span => "Span",
            SpanKind::Div => "Div",
            SpanKind::ListItem => "ListItem",
            SpanKind::DefinitionTerm => "DefinitionTerm",
            _ => continue,
        };
        let _ = text;
        let melds = matches!(
            key,
            "Emph" | "Strong" | "Strikeout" | "Subscript" | "Superscript"
        );
        if melds {
            let melded = ends.contains(&(key, s.range.start));
            ends.insert((key, s.range.end));
            if melded {
                continue;
            }
        }
        *counts.entry(key).or_insert(0) += 1;
    }
    counts
}

/// The AST's constructs and the spans', counted alike: `Err` says which
/// differ.
fn agree(text: &str, ext: Extensions) -> Result<(), String> {
    let spans = source_spans(text, &Options::new(ext));
    // native_divs makes a `Div` of `<div>` and `</div>`, whose spans are
    // HTML blocks (`native_divs_are_html_blocks`)
    let ast_ext = ext.without(pandadown::Extension::NativeDivs);
    let (a, b) = (ast_counts(text, ast_ext), span_counts(text, &spans));
    if a == b {
        return Ok(());
    }
    let keys: std::collections::BTreeSet<_> = a.keys().chain(b.keys()).collect();
    let diff: Vec<String> = keys
        .into_iter()
        .filter(|k| a.get(*k) != b.get(*k))
        .map(|k| format!("{k}: ast {:?}, spans {:?}", a.get(k), b.get(k)))
        .collect();
    Err(diff.join("; "))
}

/// What the AST has, the spans have, kind by kind, on every test input in
/// its format (`agree` says what is not counted, and why).
#[test]
fn true_to_the_ast() {
    let mut bad = Vec::new();
    for (format, text) in test_inputs() {
        let Ok(ext) = Extensions::from_format(&format) else {
            continue;
        };
        if let Err(e) = agree(&text, ext) {
            bad.push(format!("{format}: {e}\n{text:?}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} differ:\n{}",
        bad.len(),
        bad.join("\n--\n")
    );
}

/// Random documents made of the test inputs' lines, in every format and
/// with every kind of line ending: well formed, their markers as they
/// should be, and true to the AST.
/// `PANDADOWN_RANDOM=n` for more (default 2000).
#[test]
fn random_documents() {
    let inputs: Vec<String> = test_inputs().into_iter().map(|(_, t)| t).collect();
    let n: usize = std::env::var("PANDADOWN_RANDOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2000);
    let mut seed: u64 = 0x2545_f491_4f6c_dd1d;
    let mut rand = move |k: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % k as u64) as usize
    };
    let formats = ["commonmark", "commonmark_x", "gfm", "pfm"];
    let endings = ["\n", "\r\n", "\r"];
    let mut bad = Vec::new();
    for _ in 0..n {
        let doc: String = if rand(2) == 0 {
            (0..2 + rand(3))
                .map(|_| inputs[rand(inputs.len())].as_str())
                .collect()
        } else {
            let mut lines: Vec<&str> = (0..4)
                .flat_map(|_| inputs[rand(inputs.len())].split('\n'))
                .collect();
            for i in (1..lines.len()).rev() {
                lines.swap(i, rand(i + 1));
            }
            lines.truncate(1 + rand(12));
            lines.join(endings[rand(3)]) + "\n"
        };
        let fmt = formats[rand(4)];
        let ext = Extensions::from_format(fmt).unwrap();
        let s = source_spans(&doc, &Options::new(ext));
        let r = well_formed(&doc, &s)
            .and_then(|()| markers_hold(&doc, ext, &s))
            .and_then(|()| agree(&doc, ext))
            .and_then(|()| filtered_agree(&doc, ext, &s));
        if let Err(e) = r {
            bad.push(format!("{fmt}: {e}\n{doc:?}"));
        }
    }
    assert!(
        bad.is_empty(),
        "{} failed:\n{}",
        bad.len(),
        bad.join("\n--\n")
    );
}

/// Whether a table of the document has cells that overlap: a row whose
/// cells span more columns than the table has (gridtables' reading of a
/// crooked grid table can make them).
fn overlapping_cells(text: &str, ext: Extensions) -> bool {
    use pandadown::panir::{self, Block};
    struct V(bool);
    impl panir::VisitMut for V {
        fn visit_block(&mut self, b: &mut Block) {
            if let Block::Table(t) = b {
                let n = t.col_specs.len() as i64;
                let bodies = t.bodies.iter().flat_map(|b| b.head.iter().chain(&b.body));
                let rows = t.head.rows.iter().chain(bodies).chain(&t.foot.rows);
                for r in rows {
                    self.0 |= r.cells.iter().map(|c| c.col_span).sum::<i64>() > n;
                }
            }
            panir::walk_block(self, b);
        }
    }
    let mut doc = pandadown::parse_with(text, &Options::new(ext));
    let mut v = V(false);
    for b in &mut doc.blocks {
        panir::VisitMut::visit_block(&mut v, b);
    }
    v.0
}

/// Random grid tables (`common/random_table.rs`: cells merged, of
/// several blocks, wide characters, `|` and `+` in their text, tables in
/// cells, attributes after lines), alone, in a block quote, or between
/// paragraphs: their spans well formed, their markers as they should be,
/// true to the AST. `PANDADOWN_RANDOM=n` for more (default 2000).
#[test]
fn random_grid_tables() {
    use random_table::{Rng, random_table};
    let n: usize = std::env::var("PANDADOWN_RANDOM")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(2000);
    let mut rng = Rng(0x2545_f491_4f6c_dd1d);
    let mut bad = Vec::new();
    for _ in 0..n {
        let t = random_table(&mut rng);
        let mut doc = format!("{}{}\n", t.prefix, t.to_grid());
        // a table in a cell (written by the model too), or in a crooked
        // one (its lines' lengths counted in characters, not columns),
        // and text around
        if rng.below(4) == 0 && t.prefix.is_empty() {
            let one = "+---+\n| x |\n+---+\n";
            let outer = pandadown::table::tables(one, &Options::new(t.extensions)).remove(0);
            doc = outer.set_text(0, 0, doc.trim_end()).unwrap().to_grid() + "\n";
        } else if rng.below(4) == 0 && t.prefix.is_empty() {
            let w = doc.lines().map(|l| l.chars().count()).max().unwrap_or(0);
            let mut outer = format!("+{}+\n", "-".repeat(w + 4));
            for l in doc.lines() {
                let pad = w - l.chars().count();
                outer.push_str(&format!("|   {l}{} |\n", " ".repeat(pad)));
            }
            outer.push_str(&format!("+{}+\n", "-".repeat(w + 4)));
            doc = outer;
        }
        if rng.below(3) == 0 {
            doc = format!("*a* `b`\n\n{doc}\nc **d**\n");
        }
        let ext = Extensions::from_format("pfm").unwrap();
        let s = source_spans(&doc, &Options::new(ext));
        let r = well_formed(&doc, &s)
            .and_then(|()| markers_hold(&doc, ext, &s))
            .and_then(|()| filtered_agree(&doc, ext, &s))
            .and_then(|()| match overlapping_cells(&doc, ext) {
                // (their text is the AST's twice, the spans' once)
                true => Ok(()),
                false => agree(&doc, ext),
            });
        if let Err(e) = r {
            bad.push(format!("{e}\n{doc}"));
            if std::env::var("PANDADOWN_DUMP").is_ok() {
                let _ = std::fs::write(
                    format!(
                        "{}.{}.md",
                        std::env::var("PANDADOWN_DUMP").unwrap(),
                        bad.len()
                    ),
                    &doc,
                );
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} failed:\n{}",
        bad.len(),
        bad[..bad.len().min(5)].join("\n--\n")
    );
}

/// Each span's direct children (the spans inside it, not inside another
/// of them).
fn children(spans: &[Span], i: usize) -> Vec<&Span> {
    let outer = &spans[i].range;
    let mut out: Vec<&Span> = Vec::new();
    for s in &spans[i + 1..] {
        if s.range.start >= outer.end {
            break;
        }
        if out.last().is_some_and(|c| c.range.end > s.range.start) {
            continue;
        }
        out.push(s);
    }
    out
}

/// The markers' properties, which no oracle has: what each kind of
/// marker is made of, and how it sits in its element.
fn markers_hold(text: &str, ext: Extensions, spans: &[Span]) -> Result<(), String> {
    let t = |s: &Span| &text[s.range.clone()];
    for (i, s) in spans.iter().enumerate() {
        // (an element split by a grid table cell's lines has its markers
        // on its first and last pieces)
        if s.continued || s.continues {
            continue;
        }
        let kids = children(spans, i);
        // (escapes and entities in it are its text's)
        let of = |kind: SpanKind| -> Vec<&Span> {
            kids.iter().copied().filter(|k| k.kind == kind).collect()
        };
        let err = |what: &str| Err(format!("{:?} {:?}: {what}", s.kind, t(s)));
        match s.kind {
            SpanKind::Emphasis
            | SpanKind::Strong
            | SpanKind::Strikeout
            | SpanKind::Superscript
            | SpanKind::Subscript
            | SpanKind::Highlight => {
                let n = match s.kind {
                    SpanKind::Strong | SpanKind::Highlight => 2,
                    SpanKind::Strikeout => 2,
                    _ => 1,
                };
                let ok_run = |m: &Span| {
                    let r = t(m);
                    r.len() == n
                        && r.bytes().all(|c| c == r.as_bytes()[0])
                        && "*_~^=".contains(&r[..1])
                };
                match of(SpanKind::EmphasisMarker).as_slice() {
                    // the two delimiters, at the ends, alike; taking them
                    // away leaves the content between
                    [a, b]
                        if a.range.start == s.range.start
                            && b.range.end == s.range.end
                            && t(a) == t(b)
                            && ok_run(a) => {}
                    // short_subsuperscripts: `^` and what follows it
                    [a] if ext.has(pandadown::Extension::ShortSubsuperscripts)
                        && a.range.start == s.range.start
                        && matches!(t(a), "^" | "~")
                        && t(s)[1..].chars().all(char::is_alphanumeric) => {}
                    _ => return err("not two delimiters at its ends"),
                }
            }
            SpanKind::Code | SpanKind::RawInline => {
                let attrs = of(SpanKind::Attributes);
                let end = match (s.kind, attrs.as_slice()) {
                    (SpanKind::Code, []) => s.range.end,
                    (SpanKind::RawInline, [a]) if a.range.end == s.range.end => a.range.start,
                    _ => return err("attributes where there should be none"),
                };
                // (a block quote's `>`s on its later lines are inside it,
                // and in a CommonMark table, `\|`'s backslash)
                let own = kids
                    .iter()
                    .filter(|k| !matches!(k.kind, SpanKind::QuoteMarker | SpanKind::Escape))
                    .count();
                match (own, of(SpanKind::CodeMarker).as_slice()) {
                    (n, [a, b])
                        if n == 2 + attrs.len()
                            && a.range.start == s.range.start
                            && b.range.end == end
                            && t(a) == t(b)
                            && t(a).bytes().all(|c| c == b'`') => {}
                    _ => return err("not two backtick runs at its ends, and nothing else"),
                }
            }
            SpanKind::Heading(level) => {
                let markers = of(SpanKind::HeadingMarker);
                let first = markers.first().map(|m| t(m));
                let atx = first.is_some_and(|m| m.bytes().all(|c| c == b'#'))
                    && markers[0].range.start == s.range.start;
                let setext = markers.last().is_some_and(|m| {
                    let u = t(m);
                    m.range.end == s.range.end
                        && (u.bytes().all(|c| c == b'=') && level == 1
                            || u.bytes().all(|c| c == b'-') && level == 2)
                });
                if atx && first.map(str::len) != Some(level as usize) {
                    return err("its #s are not its level");
                }
                if !(atx || setext) {
                    return err("neither #s at its start nor an underline at its end");
                }
            }
            SpanKind::Link | SpanKind::Image => {
                // its brackets and parts cover it, but for whitespace
                let mut at = s.range.start;
                for k in &kids {
                    if !text[at..k.range.start].trim().is_empty() {
                        return err("a gap between its parts");
                    }
                    at = k.range.end;
                }
                if !text[at..s.range.end].trim().is_empty() {
                    return err("a gap after its parts");
                }
                let open = if s.kind == SpanKind::Image { "![" } else { "[" };
                if kids.first().map(|k| t(k)) != Some(open) {
                    return err("does not begin with its bracket");
                }
            }
            SpanKind::WikiLink => {
                // `[[` and `]]` at its ends; a `|`, if any, between its
                // text and its destination, each at most once and only
                // with a `|`
                let marks = of(SpanKind::LinkMarker);
                let (texts, dests) = (of(SpanKind::LinkText), of(SpanKind::LinkDestination));
                let ends = match (marks.first(), marks.last()) {
                    (Some(a), Some(b)) => {
                        t(a) == "[["
                            && a.range.start == s.range.start
                            && t(b) == "]]"
                            && b.range.end == s.range.end
                    }
                    _ => false,
                };
                if !ends {
                    return err("not between [[ and ]]");
                }
                match marks.as_slice() {
                    [_, _] if texts.is_empty() && dests.is_empty() => {}
                    [_, bar, _] if t(bar) == "|" && texts.len() <= 1 && dests.len() <= 1 => {
                        let before = ext.has(pandadown::Extension::WikilinksTitleBeforePipe);
                        let left = |p: &&Span| p.range.end <= bar.range.start;
                        let right = |p: &&Span| p.range.start >= bar.range.end;
                        let sides = if before {
                            texts.iter().all(left) && dests.iter().all(right)
                        } else {
                            dests.iter().all(left) && texts.iter().all(right)
                        };
                        if !sides {
                            return err("a part on the wrong side of the |");
                        }
                    }
                    _ => return err("parts without one |"),
                }
            }
            _ => {}
        }
        let ok = match s.kind {
            SpanKind::QuoteMarker => t(s) == ">",
            SpanKind::Escape => t(s) == "\\",
            SpanKind::Entity => t(s).starts_with('&') && t(s).ends_with(';'),
            // (spaces, or tabs that the reader made spaces)
            SpanKind::HardBreak => t(s) == "\\" || t(s).bytes().all(|c| matches!(c, b' ' | b'\t')),
            SpanKind::TablePipe => t(s) == "|",
            SpanKind::ListMarker => !t(s).contains(char::is_whitespace),
            SpanKind::FootnoteMarker => {
                matches!(t(s), "[^" | "]") || t(s).starts_with("[^") && t(s).ends_with("]:")
            }
            SpanKind::MathMarker => {
                matches!(
                    t(s),
                    "$" | "$$"
                        | "\\("
                        | "\\)"
                        | "\\["
                        | "\\]"
                        | "\\\\("
                        | "\\\\)"
                        | "\\\\["
                        | "\\\\]"
                )
            }
            SpanKind::CodeMarker => {
                t(s).bytes().all(|c| c == b'`') || t(s).bytes().all(|c| c == b'~')
            }
            _ => true,
        };
        if !ok {
            return Err(format!("{:?} {:?}: not such a marker", s.kind, t(s)));
        }
    }
    Ok(())
}

/// The text of each code span, as the AST has it (CommonMark's: line
/// endings as spaces, the next line's indentation gone, one space off each
/// end if both have one), against the AST's, as multisets.
fn code_agrees(text: &str, ext: Extensions, spans: &[Span]) -> Result<(), String> {
    use serde_json::Value;
    let mut ours = Vec::new();
    let mut cell_end = 0;
    for (i, s) in spans.iter().enumerate() {
        if s.kind == SpanKind::TableCell {
            cell_end = s.range.end;
        }
        if s.kind != SpanKind::Code {
            continue;
        }
        let ticks: Vec<&Span> = children(spans, i)
            .into_iter()
            .filter(|k| k.kind == SpanKind::CodeMarker)
            .collect();
        // (a paragraph's lines lose their indentation before the inlines
        // are read)
        let mut raw = text[ticks[0].range.end..ticks[1].range.start]
            .split('\n')
            .enumerate()
            .map(|(i, l)| {
                if i == 0 {
                    l
                } else {
                    l.trim_start_matches([' ', '\t'])
                }
            })
            .collect::<Vec<_>>()
            .join(" ");
        // (CommonMark's tables take `\|`'s backslash before reading a cell)
        if s.range.start < cell_end {
            raw = raw.replace("\\|", "|");
        }
        ours.push(
            if raw.len() >= 2 && raw.starts_with(' ') && raw.ends_with(' ') && raw.trim() != "" {
                raw[1..raw.len() - 1].to_owned()
            } else {
                raw
            },
        );
    }
    let doc = pandadown::parse_with(text, &Options::new(ext));
    let json: Value = serde_json::from_str(&pandadown::panir::to_string(&doc)).unwrap();
    let mut theirs = Vec::new();
    fn walk(v: &Value, out: &mut Vec<String>) {
        match v {
            Value::Array(xs) => xs.iter().for_each(|x| walk(x, out)),
            Value::Object(o) if o.get("t") == Some(&Value::from("Code")) => {
                out.push(o["c"][1].as_str().unwrap_or("").to_owned());
            }
            Value::Object(o) if o.get("t") == Some(&Value::from("Figure")) => walk(&o["c"][2], out),
            Value::Object(o) => o.values().for_each(|x| walk(x, out)),
            _ => {}
        }
    }
    walk(&json["blocks"], &mut theirs);
    ours.sort();
    theirs.sort();
    // (a note's code is in the AST once per reference: as sets, then)
    ours.dedup();
    theirs.dedup();
    if ours != theirs {
        return Err(format!("code spans {ours:?}, the AST's {theirs:?}"));
    }
    Ok(())
}

/// The markers' properties, on every test input, in its format and pfm;
/// code spans' text against the AST's, where the input has no tab, `\r`
/// or text NFC would change (those are `prepared_text`'s).
#[test]
fn markers_on_every_test_input() {
    let mut bad = Vec::new();
    for (format, text) in test_inputs() {
        for format in [format.as_str(), "pfm"] {
            let Ok(ext) = Extensions::from_format(format) else {
                continue;
            };
            let s = source_spans(&text, &Options::new(ext));
            let mut r = markers_hold(&text, ext, &s);
            let plain = !text.contains(['\t', '\r']) && text.is_ascii();
            // (a code span split by a grid table cell's lines is two)
            let split = s.iter().any(|x| x.continued || x.continues);
            if r.is_ok() && plain && !split {
                r = code_agrees(&text, ext, &s);
            }
            if let Err(e) = r {
                bad.push(format!("{format}: {e}\n{text:?}"));
            }
        }
    }
    assert!(
        bad.is_empty(),
        "{} failed:\n{}",
        bad.len(),
        bad.join("\n--\n")
    );
}

/// The text as the reader prepares it, made here independently of the
/// library, with where each of its byte offsets was in `x` (a byte order
/// mark dropped, `\r\n` and `\r` made `\n`, tabs expanded to stops of 4,
/// NUL made U+FFFD, and the few decomposed pairs the tests use composed).
/// An offset inside what a change made maps to where the change began.
fn prepared(x: &str) -> (String, Vec<usize>) {
    const PAIRS: [(&str, char); 3] = [("e\u{301}", 'é'), ("a\u{30a}", 'å'), ("o\u{308}", 'ö')];
    let mut out = String::new();
    let mut back = Vec::new();
    let skip = if x.starts_with('\u{feff}') { 3 } else { 0 };
    let mut i = skip;
    let mut col = 0;
    let put = |out: &mut String, back: &mut Vec<usize>, s: &str, at: usize, exact: bool| {
        for k in 0..s.len() {
            back.push(if exact { at + k } else { at });
        }
        out.push_str(s);
    };
    while i < x.len() {
        let rest = &x[i..];
        let c = rest.chars().next().unwrap();
        if let Some((from, to)) = PAIRS.iter().find(|p| rest.starts_with(p.0)) {
            put(&mut out, &mut back, &to.to_string(), i, false);
            i += from.len();
            col += 1;
            continue;
        }
        match c {
            '\r' => {
                put(&mut out, &mut back, "\n", i, true);
                i += if rest.starts_with("\r\n") { 2 } else { 1 };
                col = 0;
                continue;
            }
            '\n' => col = 0,
            '\t' => {
                let n = 4 - col % 4;
                put(&mut out, &mut back, &" ".repeat(n), i, false);
                i += 1;
                col += n;
                continue;
            }
            '\0' => {
                put(&mut out, &mut back, "\u{fffd}", i, false);
                i += 1;
                col += 1;
                continue;
            }
            _ => col += 1,
        }
        put(&mut out, &mut back, &c.to_string(), i, true);
        i += c.len_utf8();
    }
    back.push(x.len());
    // (an empty text: its start is the input's end, past a byte order mark)
    if out.is_empty() {
        back = vec![x.len()];
    }
    (out, back)
}

/// `x`'s spans are those of its prepared text, each offset mapped back.
fn maps_back(x: &str, format: &str) -> Result<(), String> {
    let (p, back) = prepared(x);
    let ext = Extensions::from_format(format).unwrap();
    // (the model is the reader's preparation: the same document)
    if pandadown::parse(x, ext) != pandadown::parse(&p, ext) {
        return Err("the model's preparation reads differently".into());
    }
    let got = source_spans(x, &Options::new(ext));
    let mut want: Vec<Span> = source_spans(&p, &Options::new(ext))
        .into_iter()
        .map(|s| Span {
            range: back[s.range.start]..back[s.range.end],
            ..s
        })
        .filter(|s| !s.range.is_empty())
        .collect();
    want.dedup();
    if got != want {
        let first = got.iter().zip(&want).position(|(a, b)| a != b);
        return Err(format!(
            "spans differ at {first:?}: {:?} against {:?}",
            first.map(|k| &got[k]),
            first.map(|k| &want[k])
        ));
    }
    well_formed(x, &got)
}

/// Documents of many constructs, each with its format.
const SAMPLES: [(&str, &str); 6] = [
    (
        "commonmark_x",
        "# Café *très* {#t}\n\n> - item **bold** `code` [link](/u \"t\")\n>   lazy é\\\n>   next &amp; \\*\n\n1. one\n   ```py\n   x = 1\n   ```\n\n    indented\n\n[r]: /url 'T'\n\nSee [x][r], <http://a.b>, $m$ and ~~s~~[^1].\n\n[^1]: Note *n*.\n\n::: {.div}\ntext\n:::\n",
    ),
    (
        "gfm",
        "| a | b é |\n|---|:-:|\n| *1* | `2` \\| 3 |\n\n- [ ] task\n- [x] done\n\nSetext é\n========\n\n<div>\nhtml\n</div>\n\nwww.example.com and **x**  \nbreak\n",
    ),
    (
        "pfm",
        "% Title\n% Author\n\nTerm é\n:   Definition *d*\n\n| line *block*\n|   more\n\nText^[inline *note*] and [span]{.c} @key [p. *4*].\n\n(@ex) Example\n\n- a\n\n      code\n\n$$x$$\n",
    ),
    (
        "commonmark",
        "  *  *  *\n\n   ## Heading ##\n\n> quote\n> > nested `x`\n\n*a **b** c* _d_ __e__\n\n    code\n\tcode\n",
    ),
    (
        "commonmark_x",
        "Term\n:   def\n\n{.c}\n# h\n\n- a\n  - b\n\n    > q\n",
    ),
    (
        "pfm",
        "---\ntitle: T\n---\n\n+---+---+\n| a | b |\n+===+===+\n| 1 | 2 |\n+---+---+\n\n: Caption *c*\n",
    ),
];

/// The reader changes the text before it parses it; the spans' offsets
/// are the input's all the same: a tab and a NUL at every position, every
/// kind of line ending, a byte order mark, characters that NFC composes.
#[test]
fn offsets_of_the_input_as_given() {
    let mut bad = Vec::new();
    let mut check = |x: &str, format: &str| {
        if let Err(e) = maps_back(x, format) {
            bad.push(format!("{format}: {e}\n{x:?}"));
        }
    };
    for (format, doc) in SAMPLES {
        check(doc, format);
        for (i, _) in doc.char_indices() {
            check(&format!("{}\t{}", &doc[..i], &doc[i..]), format);
            check(&format!("{}\0{}", &doc[..i], &doc[i..]), format);
        }
        // tabs in place of the spaces they make, wherever they would
        let tabbed = doc.replace("    ", "\t").replace("\n  ", "\n\t");
        check(&tabbed, format);
        for nl in ["\r\n", "\r"] {
            check(&doc.replace('\n', nl), format);
            check(&tabbed.replace('\n', nl), format);
        }
        check(&format!("\u{feff}{doc}"), format);
        let decomposed = doc.replace('é', "e\u{301}");
        check(&decomposed, format);
        check(
            &format!("\u{feff}{}", decomposed.replace('\n', "\r\n")),
            format,
        );
    }
    assert!(
        bad.is_empty(),
        "{} failed:\n{}",
        bad.len(),
        bad.join("\n--\n")
    );
}

/// The spans as text, a span a line: its kind and its text, indented by
/// how deep it nests (as `pandadown -t spans`, without the offsets); a
/// piece that goes on a span before it (`Span::continued`) after `...`.
fn show(text: &str, format: &str) -> String {
    let s = spans(text, format);
    well_formed(text, &s).unwrap();
    let mut open: Vec<usize> = Vec::new();
    let mut out = Vec::new();
    for x in &s {
        while open.last().is_some_and(|&e| e <= x.range.start) {
            open.pop();
        }
        let level = match x.kind {
            SpanKind::Heading(n) => format!(" {n}"),
            _ => String::new(),
        };
        out.push(format!(
            "{}{}{}{level} {:?}",
            "  ".repeat(open.len()),
            if x.continued { "..." } else { "" },
            x.kind.name(),
            &text[x.range.clone()]
        ));
        open.push(x.range.end);
    }
    out.join("\n")
}

/// A grid table: its attributes after lines, its parts and rows (whole
/// lines), its borders (`|` alone, runs of `+-=:`), and each cell's text
/// as a document of its own, split by the cell's lines: emphasis over two
/// lines is two spans, the second continued; the cell that spans two rows
/// is on lines of both and on the partial border between them.
#[test]
fn grid_tables() {
    let t = "+----+----+ {.t}\n| *a | x  |\n| b* +----+\n|    | `y`|\n+====+====+\n| c       |\n+---------+\n";
    assert_eq!(
        show(t, "pfm"),
        r#"table "+----+----+ {.t}\n| *a | x  |\n| b* +----+\n|    | `y`|\n+====+====+\n| c       |\n+---------+"
  table_border "+----+----+"
  attributes "{.t}"
  table_head "| *a | x  |\n| b* +----+\n|    | `y`|"
    table_row "| *a | x  |"
      table_pipe "|"
      table_cell "*a"
        emphasis "*a"
          emphasis_marker "*"
      table_pipe "|"
      table_cell "x"
      table_pipe "|"
    table_pipe "|"
    ...table_cell "b*"
      ...emphasis "b*"
        emphasis_marker "*"
    table_border "+----+"
    table_row "|    | `y`|"
      table_pipe "|"
      table_pipe "|"
      table_cell "`y`"
        code "`y`"
          code_marker "`"
          code_marker "`"
      table_pipe "|"
  table_border "+====+====+"
  table_body "| c       |"
    table_row "| c       |"
      table_pipe "|"
      table_cell "c"
      table_pipe "|"
  table_border "+---------+""#
    );
    // a cell's attributes, and a table in a cell: its spans in the cell's
    let t = "+-------------+\n| {.c}        |\n| +---+---+   |\n| | a | b |   |\n| +---+---+   |\n+-------------+\n";
    let s = spans(t, "pfm");
    let kinds: Vec<(SpanKind, &str, bool)> = s
        .iter()
        .map(|x| (x.kind, &t[x.range.clone()], x.continued))
        .filter(|x| {
            matches!(
                x.0,
                SpanKind::Attributes | SpanKind::Table | SpanKind::TableCell
            )
        })
        .collect();
    assert_eq!(
        kinds,
        [
            (SpanKind::Table, &t[..t.len() - 1], false),
            (SpanKind::TableCell, "{.c}", false),
            (SpanKind::Attributes, "{.c}", false),
            (SpanKind::TableCell, "+---+---+", true),
            (SpanKind::Table, "+---+---+", false),
            (SpanKind::TableCell, "| a | b |", true),
            (SpanKind::Table, "| a | b |", true),
            (SpanKind::TableCell, "a", false),
            (SpanKind::TableCell, "b", false),
            (SpanKind::TableCell, "+---+---+", true),
            (SpanKind::Table, "+---+---+", true),
        ]
    );
}

/// Examples written for the rules (DESIGN.md, "Source positions"): what
/// belongs to a marker, where an element begins and ends.
#[test]
fn examples() {
    // a heading: its #s and its closing sequence (not before attributes:
    // then text, as pandoc reads it); attributes are in it; a setext
    // heading from its text to its underline
    assert_eq!(
        show("## *a* ##\n\n# c # {#x}\n\nb\n---\n", "commonmark_x"),
        r###"heading 2 "## *a* ##"
  heading_marker "##"
  emphasis "*a*"
    emphasis_marker "*"
    emphasis_marker "*"
  heading_marker "##"
heading 1 "# c # {#x}"
  heading_marker "#"
  attributes "{#x}"
heading 2 "b\n---"
  heading_marker "---""###
    );
    // a block quote and a list item from their markers to their last line
    // that is not blank (a quote's own `>` too); a later line's `>` is
    // inside what spans it
    assert_eq!(
        show("> 1. a\n>    `b\n>    c`\n>\n\nx\n", "gfm"),
        r#"block_quote "> 1. a\n>    `b\n>    c`\n>"
  quote_marker ">"
  list_item "1. a\n>    `b\n>    c`"
    list_marker "1."
    quote_marker ">"
    code "`b\n>    c`"
      code_marker "`"
      quote_marker ">"
      code_marker "`"
  quote_marker ">""#
    );
    // a link's parts: text, destination, title, and its brackets and
    // parentheses; a reference's label; an image
    assert_eq!(
        show(
            "[a *b*](<u> 't') ![i][r] [s][]\n\n[r]: /x\n[s]: /y\n",
            "commonmark"
        ),
        r#"link "[a *b*](<u> 't')"
  link_marker "["
  link_text "a *b*"
    emphasis "*b*"
      emphasis_marker "*"
      emphasis_marker "*"
  link_marker "]"
  link_marker "("
  link_destination "<u>"
  link_title "'t'"
  link_marker ")"
image "![i][r]"
  link_marker "!["
  link_text "i"
  link_marker "]"
  link_marker "["
  link_label "r"
  link_marker "]"
link "[s][]"
  link_marker "["
  link_text "s"
  link_marker "]"
  link_marker "["
  link_marker "]"
link_definition "[r]: /x"
  link_definition_marker "["
  link_label "r"
  link_definition_marker "]:"
  link_destination "/x"
link_definition "[s]: /y"
  link_definition_marker "["
  link_label "s"
  link_definition_marker "]:"
  link_destination "/y""#
    );
    // a wikilink: its brackets; with a `|`, the text shown and the page
    // it names, on the sides the extension says, without the spaces
    // around them (an empty part has no span; the first `|` divides)
    assert_eq!(
        show(
            "[[Page]] [[ Page one | shown ]] [[|x]]\n",
            "commonmark+wikilinks_title_after_pipe"
        ),
        r#"wikilink "[[Page]]"
  link_marker "[["
  link_marker "]]"
wikilink "[[ Page one | shown ]]"
  link_marker "[["
  link_destination "Page one"
  link_marker "|"
  link_text "shown"
  link_marker "]]"
wikilink "[[|x]]"
  link_marker "[["
  link_marker "|"
  link_text "x"
  link_marker "]]""#
    );
    assert_eq!(
        show(
            "[[shown|Page|more]]\n",
            "commonmark+wikilinks_title_before_pipe"
        ),
        r#"wikilink "[[shown|Page|more]]"
  link_marker "[["
  link_text "shown"
  link_marker "|"
  link_destination "Page|more"
  link_marker "]]""#
    );
    // emphasis: the delimiters a match used, the innermost nearest the
    // text; an unmatched one is text
    assert_eq!(
        show("***a** b* c*\n", "commonmark"),
        r#"emphasis "***a** b*"
  emphasis_marker "*"
  strong "**a**"
    emphasis_marker "**"
    emphasis_marker "**"
  emphasis_marker "*""#
    );
    // code: fences, info string, raw blocks; a code span's backticks
    assert_eq!(
        show(
            "~~~~ py {.x}\ncode\n~~~~~\n\n``` {=html}\n<b>\n```\n\n`` a`b ``\n",
            "commonmark_x"
        ),
        r#"code_block "~~~~ py {.x}\ncode\n~~~~~"
  code_marker "~~~~"
  info_string "py {.x}"
  code_marker "~~~~~"
raw_block "``` {=html}\n<b>\n```"
  code_marker "```"
  attributes "{=html}"
  code_marker "```"
code "`` a`b ``"
  code_marker "``"
  code_marker "``""#
    );
    // escapes, entities, hard breaks: markers of the text they are in
    assert_eq!(
        show("\\*a&amp;  \nb\\\nc\n", "commonmark"),
        r#"escape "\\"
entity "&amp;"
hard_break "  "
hard_break "\\""#
    );
    // a pipe table: rows, cells (without their spaces), pipes, the
    // delimiter row; a cell's text (in which `\|` is an escaped `|`)
    assert_eq!(
        show("a | `b\\|c` d\n--|--\n|x|\n", "gfm"),
        r#"table "a | `b\\|c` d\n--|--\n|x|"
  table_row "a | `b\\|c` d"
    table_cell "a"
    table_pipe "|"
    table_cell "`b\\|c` d"
      code "`b\\|c`"
        code_marker "`"
        escape "\\"
        code_marker "`"
  table_delimiter_row "--|--"
  table_row "|x|"
    table_pipe "|"
    table_cell "x"
    table_pipe "|""#
    );
    // pfm: divs, footnotes, inline notes, spans, citations, definitions,
    // line blocks, a title block, an example list, math
    assert_eq!(
        show(
            "% T\n\n::: {.d}\nTerm\n:   def[^1] ^[n] [s]{.c} [see @k, p. 2] $x$\n:::\n\n[^1]: *f*\n\n| l\n\n(@e) ex\n",
            "pfm"
        ),
        r#"title_block "% T"
div "::: {.d}\nTerm\n:   def[^1] ^[n] [s]{.c} [see @k, p. 2] $x$\n:::"
  div_marker "::: {.d}"
  definition_term "Term"
  definition ":   def[^1] ^[n] [s]{.c} [see @k, p. 2] $x$"
    definition_marker ":"
    footnote_reference "[^1]"
      footnote_marker "[^"
      footnote_marker "]"
    inline_note "^[n]"
      link_marker "^["
      link_marker "]"
    span "[s]{.c}"
      link_marker "["
      link_marker "]"
      attributes "{.c}"
    citation "[see @k, p. 2]"
      citation_key "@k"
    inline_math "$x$"
      math_marker "$"
      math_marker "$"
  div_marker ":::"
footnote_definition "[^1]: *f*"
  footnote_marker "[^1]:"
  emphasis "*f*"
    emphasis_marker "*"
    emphasis_marker "*"
line_block "| l"
  line_block_marker "|"
list_item "(@e) ex"
  list_marker "(@e)""#
    );
    // gfm: task items, alerts, autolinks, strikeout
    assert_eq!(
        show("- [x] ~~a~~ www.b.org\n\n> [!TIP]\n> c\n", "gfm"),
        r#"list_item "- [x] ~~a~~ www.b.org"
  list_marker "-"
  task_marker "[x]"
  strikeout "~~a~~"
    emphasis_marker "~~"
    emphasis_marker "~~"
  autolink "www.b.org"
block_quote "> [!TIP]\n> c"
  quote_marker ">"
  alert_marker "[!TIP]"
  quote_marker ">""#
    );
}

/// pfm's task boxes are commonmark_x's: a task item's box is a marker; a
/// definition's `[X]` is text.
#[test]
fn pfm_task_boxes() {
    let text = "- [ ] a\n- [x]\n- [ ]b\n- \\[ ] c\n- [ ](u)\n\nT\n: [X] d\n";
    let boxes: Vec<&str> = spans(text, "pfm")
        .iter()
        .filter(|s| s.kind == SpanKind::TaskMarker)
        .map(|s| &text[s.range.clone()])
        .collect();
    assert_eq!(boxes, ["[ ]", "[x]"]);
    let html =
        pandadown::markdown_to_html(text, &Options::new(Extensions::from_format("pfm").unwrap()));
    let n = html.matches("checkbox").count() + html.matches(['☐', '☒']).count();
    assert_eq!(n, 2, "{html}");
}

/// Where the spans and the AST differ, on purpose: the spans are the
/// source's, the AST pandoc's.
#[test]
fn where_the_spans_and_the_ast_differ() {
    let kinds = |text: &str, format: &str| -> Vec<SpanKind> {
        spans(text, format).iter().map(|s| s.kind).collect()
    };
    // two emphases side by side are two spans; the AST melds them into
    // one `Emph` (pandoc's Builder: `*a*_b_` is `Emph [a, b]`)
    let doc = pandadown::parse("*a*_b_", Extensions::COMMONMARK);
    assert_eq!(pandadown::to_html(&doc), "<p><em>ab</em></p>\n");
    assert_eq!(
        kinds("*a*_b_", "commonmark")
            .iter()
            .filter(|&&k| k == SpanKind::Emphasis)
            .count(),
        2
    );
    // native_divs: `<div>` and `</div>` are HTML blocks in the spans, a
    // `Div` around what is between in the AST
    assert_eq!(
        kinds("<div>\n\na\n\n</div>\n", "pfm"),
        [SpanKind::HtmlBlock, SpanKind::HtmlBlock]
    );
    // tex_math_gfm: a math block is a code block in the spans, display
    // math in the AST
    assert_eq!(
        kinds("```math\nx\n```\n", "gfm"),
        [
            SpanKind::CodeBlock,
            SpanKind::CodeMarker,
            SpanKind::InfoString,
            SpanKind::CodeMarker
        ]
    );
    // a footnote's definition that nothing refers to has its spans; the
    // AST has no note
    assert!(kinds("[^n]: *x*\n", "gfm").contains(&SpanKind::Emphasis));
    // a crooked grid table whose borders trace a cell where an earlier
    // one is: that cell is none (as pandoc reads it, since 2026-12-17,
    // #98), so the AST has the text once, as the spans do
    let t =
        "+-+\n|   +----------+-+\n|   +----------++\n|   |rong** and `e`\n|   +----------+----+\n+";
    let pfm = Extensions::from_format("pfm").unwrap();
    assert!(!overlapping_cells(t, pfm));
    assert_eq!(
        kinds(t, "pfm")
            .iter()
            .filter(|k| **k == SpanKind::Code)
            .count(),
        1
    );
    assert_eq!(
        pandadown::panir::to_string(&pandadown::parse(t, pfm))
            .matches("\"Code\"")
            .count(),
        1
    );
    // a line block's text is read as the converter makes it: its lines
    // joined, a backslash at a line's end escaped by one it adds (so that
    // backslash is text, no escape)
    assert_eq!(
        show("| *a*\n  b\\\n|  c\\\\\n", "pfm"),
        r#"line_block "| *a*\n  b\\\n|  c\\\\"
  line_block_marker "|"
  emphasis "*a*"
    emphasis_marker "*"
    emphasis_marker "*"
  line_block_marker "|"
  escape "\\""#
    );
    // smart punctuation and quotes are text: no span
    assert!(kinds("\"a\" -- b...\n", "pfm").is_empty());
}

//! The markdown writer's spec (DESIGN.md, "The writer's spec"): every
//! example in `tests/data/writer/*.md` is an input and the exact text each
//! flavour's writer writes for it, pinned byte for byte.
//!
//! An example is a block opened by 32 backticks and `example`, then words:
//!
//! - `json`: the input is pandoc's JSON (a document, or its blocks alone),
//!   for an AST no reader makes; else it is Markdown, which each flavour
//!   reads itself;
//! - `flavours=a,b`: the flavours written (default pfm, commonmark_x, gfm,
//!   commonmark); any format with `+ext` or `-ext` may be named;
//! - `wrap=auto|none` and `columns=N`: the layout (default
//!   `--wrap=preserve`; auto at 72 columns);
//! - `cannot=N`: what the written text reads back to differs from the
//!   input's AST, by entry N of DESIGN.md's "What the writer cannot
//!   write";
//! - `issue=N` or `t6`: the example shows a known fault (an issue on
//!   pandadown, or one known for a later fix); its text may read back
//!   otherwise, or not be a fixed point.
//!
//! The input runs to the first line `. FLAVOUR...`; after each such line,
//! the text those flavours write. Where the text reads back otherwise, a
//! line `. reads back` and the blocks read back (pandoc's JSON); where
//! writing that again changes the text, `. written again` and that text;
//! a text with no line ending at its end is followed by a line saying so.
//! pfm and commonmark_x are always shown; gfm and commonmark only where
//! they differ from commonmark_x; flavours with the same results share a
//! section.
//!
//! The test writes each file again from its inputs and compares: any
//! change of a written byte fails. `PANDADOWN_UPDATE_WRITER=1 cargo test
//! --test writer_spec` rewrites the files, so that a deliberate change is
//! one command and a diff. Besides, the examples and DESIGN.md's list of
//! what the writer cannot write are checked both ways: every example whose
//! text reads back otherwise names an entry (or a known fault), and every
//! entry has an example.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

use pandadown::panir::{self, Pandoc};
use pandadown::{Extensions, Wrap, WriteOptions};

const FENCE: &str = "````````````````````````````````";
const FLAVOURS: [&str; 4] = ["pfm", "commonmark_x", "gfm", "commonmark"];

struct Info {
    json: bool,
    flavours: Vec<String>,
    layout: WriteOptions,
    cannot: Option<u32>,
    known_fault: bool,
}

fn info(words: &str, at: &str) -> Info {
    let mut i = Info {
        json: false,
        flavours: FLAVOURS.iter().map(|f| f.to_string()).collect(),
        layout: WriteOptions {
            wrap: Wrap::Preserve,
            columns: 72,
        },
        cannot: None,
        known_fault: false,
    };
    for w in words.split_whitespace() {
        match w.split_once('=') {
            None if w == "json" => i.json = true,
            None if w == "t6" => i.known_fault = true,
            Some(("flavours", v)) => i.flavours = v.split(',').map(str::to_owned).collect(),
            Some(("wrap", "auto")) => i.layout.wrap = Wrap::Auto,
            Some(("wrap", "none")) => i.layout.wrap = Wrap::None,
            Some(("columns", n)) => i.layout.columns = n.parse().expect(at),
            Some(("cannot", n)) => i.cannot = Some(n.parse().expect(at)),
            Some(("issue", n)) => {
                n.parse::<u32>().expect(at);
                i.known_fault = true;
            }
            _ => panic!("{at}: unknown word {w:?} after `example`"),
        }
    }
    i
}

/// What one flavour does with the example: the text written, and (only
/// where they differ) what it reads back to and what writing that gives.
#[derive(PartialEq)]
struct Result {
    written: String,
    reads_back: Option<String>,
    again: Option<String>,
}

fn blocks_json(doc: &Pandoc) -> String {
    if doc.meta.is_empty() {
        serde_json::to_string(&doc.blocks).unwrap()
    } else {
        format!(
            "{{\"meta\":{},\"blocks\":{}}}",
            serde_json::to_string(&doc.meta).unwrap(),
            serde_json::to_string(&doc.blocks).unwrap()
        )
    }
}

/// The document with its soft breaks as spaces (wrapping writes either).
fn spaced(doc: &Pandoc) -> Pandoc {
    struct Spaces;
    impl panir::VisitMut for Spaces {
        fn visit_inline(&mut self, x: &mut panir::Inline) {
            if matches!(x, panir::Inline::SoftBreak) {
                *x = panir::Inline::Space;
            }
            panir::walk_inline(self, x);
        }
    }
    let mut doc = doc.clone();
    panir::VisitMut::visit_pandoc(&mut Spaces, &mut doc);
    doc
}

fn run(input: &str, flavour: &str, i: &Info, at: &str) -> Result {
    let ext = Extensions::from_format(flavour).unwrap_or_else(|e| panic!("{at}: {e:?}"));
    let doc = if i.json {
        let text = if input.trim_start().starts_with('[') {
            format!(
                "{{\"pandoc-api-version\":[1,24],\"meta\":{{}},\"blocks\":{}}}",
                input.trim()
            )
        } else {
            input.to_owned()
        };
        panir::from_str(&text).unwrap_or_else(|e| panic!("{at}: {e}"))
    } else {
        pandadown::parse(input, ext)
    };
    let written = pandadown::to_markdown_with(&doc, ext, &i.layout);
    let back = pandadown::parse(&written, ext);
    // (the document's API version is not the text's matter)
    let same = |a: &Pandoc, b: &Pandoc| a.meta == b.meta && a.blocks == b.blocks;
    let same = if i.layout.wrap == Wrap::Preserve {
        same(&back, &doc)
    } else {
        same(&spaced(&back), &spaced(&doc))
    };
    let again = pandadown::to_markdown_with(&back, ext, &i.layout);
    Result {
        reads_back: (!same).then(|| blocks_json(&back)),
        again: (again != written).then_some(again),
        written,
    }
}

struct Example {
    /// where it starts, `file:line`
    at: String,
    info: Info,
}

/// The file's text with every example's results written as they are now,
/// its examples, and the problems found.
fn render(path: &Path, problems: &mut Vec<String>) -> (String, Vec<Example>) {
    let name = path.file_name().unwrap().to_string_lossy().into_owned();
    let text = fs::read_to_string(path).unwrap();
    let lines: Vec<&str> = text.lines().collect();
    let open = format!("{FENCE} example");
    let mut out = String::new();
    let mut examples = Vec::new();
    let mut k = 0;
    while k < lines.len() {
        let line = lines[k];
        let Some(words) = line.strip_prefix(&open) else {
            out.push_str(line);
            out.push('\n');
            k += 1;
            continue;
        };
        let at = format!("{name}:{}", k + 1);
        let i = info(words, &at);
        let mut input = String::new();
        k += 1;
        while k < lines.len() && !lines[k].starts_with(". ") && lines[k] != FENCE {
            input.push_str(lines[k]);
            input.push('\n');
            k += 1;
        }
        while k < lines.len() && lines[k] != FENCE {
            k += 1;
        }
        assert!(k < lines.len(), "{at}: no closing fence");
        k += 1;
        if i.json {
            // (the JSON may be laid out over lines; the text is the same)
            input = input.trim_end().to_owned();
        }
        let results: Vec<(String, Result)> = i
            .flavours
            .iter()
            .map(|f| (f.clone(), run(&input, f, &i, &at)))
            .collect();
        for (f, r) in &results {
            if !r.written.is_empty() && !r.written.ends_with('\n') && !i.known_fault {
                problems.push(format!("{at}: {f}: the text does not end in a line ending"));
            }
            if r.reads_back.is_some() && i.cannot.is_none() && !i.known_fault {
                problems.push(format!(
                    "{at}: {f}: reads back otherwise, and the example names no entry of \
                     what the writer cannot write (`cannot=N`) or known fault"
                ));
            }
            if r.again.is_some() && !i.known_fault && i.cannot.is_none() {
                problems.push(format!("{at}: {f}: writing again changes the text"));
            }
        }
        if i.cannot.is_some() && results.iter().all(|(_, r)| r.reads_back.is_none()) {
            problems.push(format!(
                "{at}: marked `cannot`, but every flavour reads it back as it was"
            ));
        }
        // the sections: pfm and commonmark_x always, the others where they
        // differ from commonmark_x
        let cx = results.iter().find(|(f, _)| f == "commonmark_x");
        let shown: Vec<&(String, Result)> = results
            .iter()
            .filter(|(f, r)| {
                !(matches!(f.as_str(), "gfm" | "commonmark") && cx.is_some_and(|(_, c)| c == r))
            })
            .collect();
        let mut groups: Vec<(Vec<&str>, &Result)> = Vec::new();
        for (f, r) in shown {
            match groups.iter_mut().find(|(_, g)| *g == r) {
                Some((fs, _)) => fs.push(f),
                None => groups.push((vec![f], r)),
            }
        }
        out.push_str(&open);
        out.push_str(words);
        out.push('\n');
        out.push_str(&input);
        if i.json {
            out.push('\n');
        }
        for (fs, r) in groups {
            out.push_str(&format!(". {}\n", fs.join(" ")));
            push_text(&mut out, &r.written);
            if let Some(b) = &r.reads_back {
                out.push_str(". reads back\n");
                out.push_str(b);
                out.push('\n');
            }
            if let Some(a) = &r.again {
                out.push_str(". written again\n");
                push_text(&mut out, a);
            }
        }
        out.push_str(FENCE);
        out.push('\n');
        examples.push(Example { at, info: i });
    }
    (out, examples)
}

/// A text written, and a line saying so if it does not end in a line
/// ending (the next section's line must start a line).
fn push_text(out: &mut String, text: &str) {
    out.push_str(text);
    if !text.is_empty() && !text.ends_with('\n') {
        out.push_str("\n. no line ending at the end\n");
    }
}

fn spec_files() -> Vec<PathBuf> {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/data/writer");
    let mut files: Vec<_> = fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "md"))
        .collect();
    files.sort();
    files
}

/// The numbered entries of DESIGN.md's "What the writer cannot write".
fn cannot_entries() -> BTreeSet<u32> {
    let design =
        fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join("DESIGN.md")).unwrap();
    let mut inside = false;
    let mut entries = BTreeSet::new();
    for line in design.lines() {
        if line.starts_with('#') {
            inside = line.starts_with("### What the writer cannot write");
            continue;
        }
        // (a withdrawn entry keeps its number and has no example)
        if inside
            && let Some((n, rest)) = line.split_once(". ")
            && let Ok(n) = n.parse::<u32>()
            && !rest.starts_with("*Withdrawn*")
        {
            assert!(entries.insert(n), "DESIGN.md: cannot-write entry {n} twice");
        }
    }
    assert!(
        !entries.is_empty(),
        "DESIGN.md: no \"What the writer cannot write\""
    );
    entries
}

#[test]
fn writer_spec() {
    let update = std::env::var("PANDADOWN_UPDATE_WRITER").is_ok();
    let mut problems = Vec::new();
    let mut changed = Vec::new();
    let mut counts: BTreeMap<String, (usize, BTreeMap<String, usize>)> = BTreeMap::new();
    let mut named: BTreeMap<u32, Vec<String>> = BTreeMap::new();
    for path in spec_files() {
        let (now, examples) = render(&path, &mut problems);
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        let c = counts.entry(name.clone()).or_default();
        c.0 += examples.len();
        for ex in &examples {
            for f in &ex.info.flavours {
                *c.1.entry(f.clone()).or_default() += 1;
            }
            if let Some(n) = ex.info.cannot {
                named.entry(n).or_default().push(ex.at.clone());
            }
        }
        let pinned = fs::read_to_string(&path).unwrap();
        if now != pinned {
            if update {
                fs::write(&path, &now).unwrap();
            } else {
                changed.push(first_difference(&name, &pinned, &now));
            }
        }
    }
    // the list of what the writer cannot write, both ways
    let entries = cannot_entries();
    for (n, ats) in &named {
        if !entries.contains(n) {
            problems.push(format!(
                "{}: names cannot-write entry {n}, which DESIGN.md has not",
                ats[0]
            ));
        }
    }
    for n in &entries {
        if !named.contains_key(n) {
            problems.push(format!("DESIGN.md: cannot-write entry {n} has no example"));
        }
    }
    for (name, (n, per)) in &counts {
        eprintln!("{name}: {n} examples {per:?}");
    }
    assert!(
        changed.is_empty(),
        "the writer writes otherwise than pinned (PANDADOWN_UPDATE_WRITER=1 to accept):\n{}",
        changed.join("\n")
    );
    assert!(problems.is_empty(), "{}", problems.join("\n"));
}

/// Where two versions of a file first differ, with a few lines of each.
fn first_difference(name: &str, pinned: &str, now: &str) -> String {
    let a: Vec<&str> = pinned.lines().collect();
    let b: Vec<&str> = now.lines().collect();
    let k = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let show = |v: &[&str]| v[k.min(v.len())..(k + 8).min(v.len())].join("\n");
    format!(
        "{name}:{}\n-- pinned\n{}\n-- written now\n{}",
        k + 1,
        show(&a),
        show(&b)
    )
}

/// Citations rendered, or written where their syntax is off: their text,
/// escaped as that text is anywhere.
#[test]
fn a_citation_without_its_syntax_is_its_text() {
    let text = "x[@k, p. 3] and [see @k], (@k).";
    let doc = pandadown::parse_format(text, "pfm").unwrap();
    for to in ["pfm-citations", "commonmark_x", "gfm"] {
        let plain = pandadown::parse_format(text, to).unwrap();
        let e = pandadown::Extensions::from_format(to).unwrap();
        assert_eq!(
            pandadown::to_markdown(&doc, e),
            pandadown::to_markdown(&plain, e),
            "{to}"
        );
    }
    let e = pandadown::Extensions::from_format("gfm").unwrap();
    assert_eq!(pandadown::to_markdown(&doc, e), format!("{text}\n"));
}

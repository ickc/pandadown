//! pfm's source_syntax (DESIGN.md, "The source's labels"): read, the
//! labels of notes, links and examples, and an identifier typed, are
//! attributes; the pfm writer writes them so again and never the
//! attributes. With the extension on in both, every text that round-trips
//! without it does with it, the labels included; and the document is the
//! one read without it but for them (`remove_source_marks`).

use std::fs;

use pandadown::panir::{self, Block, Inline, Pandoc};
use pandadown::{Extension, Extensions, Wrap, WriteOptions, remove_source_marks};
use serde::Deserialize;

#[path = "common/expected.rs"]
mod expected;

fn on() -> Extensions {
    Extensions::from_format("pfm+source_syntax").unwrap()
}

fn off() -> Extensions {
    Extensions::from_format("pfm").unwrap()
}

fn write(doc: &Pandoc, ext: Extensions) -> String {
    let opts = WriteOptions {
        wrap: Wrap::Preserve,
        ..WriteOptions::default()
    };
    pandadown::to_markdown_with(doc, ext, &opts)
}

fn format(text: &str) -> String {
    write(&pandadown::parse(text, on()), on())
}

/// Written as typed.
#[track_caller]
fn stays(text: &str) {
    assert_eq!(format(text), text);
    check(text);
}

/// Written as `written`, which stays.
#[track_caller]
fn becomes(text: &str, written: &str) {
    assert_eq!(format(text), written);
    check(text);
    stays(written);
}

/// The AST comes back, labels and all, and is today's without them.
#[track_caller]
fn check(text: &str) {
    let doc = pandadown::parse(text, on());
    assert_eq!(pandadown::parse(&write(&doc, on()), on()), doc, "{text}");
    let mut plain = doc;
    remove_source_marks(&mut plain);
    assert_eq!(plain, pandadown::parse(text, off()), "{text}");
}

#[test]
fn notes() {
    // names, and a number that is not the note's place
    stays("a[^good] b[^7]\n\n[^good]: Good.\n\n[^7]: Seven.\n");
    // one definition for a note referred to twice
    stays("a[^n] b[^n]\n\nc[^n]\n\n[^n]: Once.\n");
    // a label's case is the reference's
    stays("a[^N] b[^n]\n\n[^N]: Once.\n");
    // inline, and in a note
    stays("a^[inline *note*]\n");
    stays("a[^n]\n\n[^n]: x ^[in it]\n");
    // several blocks
    stays("a[^n]\n\n[^n]: One.\n\n    Two.\n\n    - three\n\nb\n");
    // an empty one
    stays("a[^n]\n\n[^n]:\n");
    // text like a reference is none
    becomes("a[^n] \\[^n]\n\n[^n]: x\n", "a[^n] \\[\\^n]\n\n[^n]: x\n");
}

#[test]
fn where_a_note_is_defined() {
    // after the paragraph, or at the end, each as it was
    stays("a[^x]\n\n[^x]: X.\n\nb[^y]\n\nc\n\n[^y]: Y.\n");
    // elsewhere: after the block that first refers to it
    becomes(
        "[^x]: X.\n\na\n\nb[^x]\n\nc[^x]\n",
        "a\n\nb[^x]\n\n[^x]: X.\n\nc[^x]\n",
    );
    // in the block that refers to it: after that block
    becomes(
        "> a[^x]\n>\n> [^x]: X.\n\nb\n",
        "> a[^x]\n\n[^x]: X.\n\nb\n",
    );
    // before the last block that alone refers to it: at the end
    becomes("[^x]: X.\n\na[^x]\n", "a[^x]\n\n[^x]: X.\n");
}

#[test]
fn links() {
    stays("[a link][l], [l], [L] (x) and [l][](x)\n\n[l]: /url \"Title\" {#i .c k=\"v\"}\n");
    stays("![an image][i] and ![i]\n\n[i]: a.png\n");
    stays("[*em* and `code`]\n\n[*em* and `code`]: <a b>\n");
    // a definition keeps its spelling
    stays("[Ref] and [ref]\n\n[ref]: /a\n");
    becomes("[a][Ref]\n\n[ref]: /a\n", "[a][ref]\n\n[ref]: /a\n");
    // a definition nobody refers to is not in the AST
    becomes("[a]\n\n[a]: /a\n[b]: /b\n", "[a]\n\n[a]: /a\n");
    // headings' texts need no definition
    stays("[Intro] and [this][Intro]\n\n# Intro\n");
    // as they are written: an accent or a dash as the writer has them
    stays("[*Big* news] and [it][*Big* news]\n\n# *Big* news\n");
    becomes(
        "[a \u{2014} b\u{2019}s] [c][a \u{2014} b\u{2019}s]\n\n# a \u{2014} b\u{2019}s\n",
        "[a --- b's] [c][a --- b's]\n\n# a --- b's\n",
    );
    // unless it is one of its own
    stays("[Intro]\n\n# Intro\n\n[Intro]: /elsewhere\n");
    // text like a reference is none
    becomes(
        "[a] \\[a] \\[Intro]\n\n# Intro\n\n[a]: /a\n",
        "[a] \\[a\\] \\[Intro\\]\n\n# Intro\n\n[a]: /a\n",
    );
    // in a list item, no task's box
    stays("- [x][] b\n\n[x]: /x\n");
    // an inline link stays one
    stays("[a](/a) and [a]\n\n[a]: /a\n");
}

/// A reference in a paragraph that is filled, where a line may end at each
/// space before it.
#[test]
fn links_in_filled_lines() {
    let text = "one two [x] three @a [x] and\u{a0}so [x]\n\n[x]: /u\n";
    for columns in [10, 72] {
        let options = pandadown::WriteOptions {
            wrap: pandadown::Wrap::Auto,
            columns,
        };
        let doc = pandadown::parse(text, on());
        let written = pandadown::to_markdown_with(&doc, on(), &options);
        assert!(written.contains("[x]"), "{written}");
        assert_eq!(
            off_lines(&pandadown::parse(&written, on())),
            off_lines(&doc),
            "{written}"
        );
    }
}

/// The document with each line ending a space.
fn off_lines(doc: &Pandoc) -> String {
    pandadown::panir::to_string(doc).replace("SoftBreak", "Space")
}

#[test]
fn examples() {
    stays("(@) One.\n(@foo) Two.\n(@bar) Three.\n\nAs (@foo) and @bar show.\n");
    // a label used again
    stays("(@foo) One.\n\nText.\n\n(@foo) One, again.\n\n(@) Two.\n");
    // of several blocks, tight and loose
    stays("(@foo) One.\n\n    More.\n\n(@bar) Two.\n");
    // text like a reference is none
    let doc = pandadown::parse("(@foo) One.\n\nmail\\@foo and @foo\n", on());
    let mut plain = doc.clone();
    remove_source_marks(&mut plain);
    let [_, Block::Para(xs)] = plain.blocks.as_slice() else {
        panic!("{plain:?}")
    };
    assert_eq!(xs[0], Inline::Str("mail@foo".into()));
    check("(@foo) One.\n\nmail\\@foo and @foo\n");
}

#[test]
fn identifiers() {
    // typed, though the reader would make it
    stays("# Results {#results}\n\n## Other {#mine .c}\n\n# Plain\n");
    let doc = pandadown::parse("# Results {#results}\n", off());
    assert_eq!(write(&doc, off()), "# Results\n");
}

#[test]
fn tables_and_metadata() {
    stays("| a     | b   |\n|-------|-----|\n| x[^n] | [l] |\n\n[^n]: N.\n\n[l]: /l\n");
    stays(
        "+-------+---+\n| a     | b |\n+=======+===+\n| - [l] | x |\n| - y   |   |\n+-------+---+\n\n[l]: /l\n",
    );
    // metadata is read apart, and has no labels
    stays("---\ntitle: A ^[note]\n---\n\nx[^n]\n\n[^n]: N.\n");
}

/// The marks an author types are not the reader's.
#[test]
fn an_authors_attributes() {
    let text = "[a](/u){link-label=x} [b]{example-label=y}\n\n# H {id-syntax=explicit}\n";
    let doc = pandadown::parse(text, on());
    let json = panir::to_string(&doc);
    for k in ["link-label", "example-label", "id-syntax"] {
        assert!(!json.contains(k), "{k}: {json}");
    }
    // off, they are attributes like any others
    let json = panir::to_string(&pandadown::parse(text, off()));
    assert!(json.contains("link-label") && json.contains("id-syntax"));
}

/// Each note's blocks, replaced by `f`.
fn edit_notes(doc: &mut Pandoc, f: impl FnMut(usize, &mut Vec<Block>)) {
    struct V<F>(usize, F);
    impl<F: FnMut(usize, &mut Vec<Block>)> panir::VisitMut for V<F> {
        fn visit_inline(&mut self, x: &mut Inline) {
            if let Inline::Note(bs) = x {
                (self.1)(self.0, bs);
                self.0 += 1;
            }
            panir::walk_inline(self, x);
        }
    }
    panir::VisitMut::visit_pandoc(&mut V(0, f), doc);
}

fn para(s: &str) -> Block {
    Block::Para(vec![Inline::Str(s.into())])
}

/// A document that a filter changed: a label stands for one thing.
#[test]
fn an_edited_document() {
    // one of a note's copies, inside its marks: a note of its own
    let text = "a[^n] b[^n] c[^1]\n\n[^n]: x\n\n[^1]: y\n";
    let mut doc = pandadown::parse(text, on());
    edit_notes(&mut doc, |k, bs| {
        if let (1, [Block::Div(d)]) = (k, bs.as_mut_slice()) {
            d.content = vec![para("changed")];
        }
    });
    assert_eq!(
        write(&doc, on()),
        "a[^n] b[^2] c[^1]\n\n[^n]: x\n\n[^2]: changed\n\n[^1]: y\n"
    );
    // a new note, with no marks: the first number that is no label
    let mut doc = pandadown::parse(text, on());
    edit_notes(&mut doc, |k, bs| {
        if k == 0 {
            *bs = vec![para("new")];
        }
    });
    assert_eq!(
        write(&doc, on()),
        "a[^2] b[^n] c[^1]\n\n[^2]: new\n\n[^n]: x\n\n[^1]: y\n"
    );
    // labels that no text could give
    for label in ["", " ", "a b", "a]b", "a\nb", "[", "x\\"] {
        let mut doc = pandadown::parse("a[^n]\n\n[^n]: x\n", on());
        edit_notes(&mut doc, |_, bs| {
            if let [Block::Div(d)] = bs.as_mut_slice() {
                d.attr.attributes[0].1 = label.into();
            }
        });
        let back = pandadown::parse(&write(&doc, on()), off());
        assert_eq!(
            back,
            pandadown::parse("a[^n]\n\n[^n]: x\n", off()),
            "{label:?}"
        );
    }
    // a link's other destination: its own
    let mut doc = pandadown::parse("[a][l] [b][l]\n\n[l]: /l\n", on());
    if let [Block::Para(xs)] = doc.blocks.as_mut_slice()
        && let Some(Inline::Link(l)) = xs.last_mut()
    {
        l.target.url = "/new".into();
    }
    assert_eq!(write(&doc, on()), "[a][l] [b](/new)\n\n[l]: /l\n");
    // a heading renamed: no heading's link, then
    let mut doc = pandadown::parse("[Intro]\n\n# Intro\n", on());
    if let Some(Block::Header(h)) = doc.blocks.last_mut() {
        h.attr.identifier = "start".into();
    }
    assert_eq!(write(&doc, on()), "[Intro](#intro)\n\n# Intro {#start}\n");
    // an example taken away: its number stays as text
    let mut doc = pandadown::parse("(@a) x\n(@b) y\n\nsee @b\n", on());
    if let Some(Block::OrderedList(l)) = doc.blocks.first_mut() {
        l.content.pop();
    }
    assert_eq!(write(&doc, on()), "(@a) x\n\nsee 2\n");
}

/// Read without the extension, a document is written the same with it.
#[test]
fn a_document_without_marks() {
    let text = "a[^x] ^[y] [l]\n\n# H {#h}\n\n(@e) x\n\n@e\n\n[^x]: x\n\n[l]: /l\n";
    let doc = pandadown::parse(text, off());
    assert_eq!(write(&doc, on()), write(&doc, off()));
}

#[test]
fn html_has_no_marks() {
    let text = "a[^x] [l]\n\n# H {#h}\n\n(@e) x\n\n@e\n\n[^x]: x\n\n[l]: /l\n";
    let html = |ext| pandadown::markdown_to_html(text, &pandadown::Options::new(ext));
    assert_eq!(html(on()), html(off()));
    // the JSON straight from the text is the document's
    let mut json = Vec::new();
    pandadown::markdown_to_json(text, &pandadown::Options::new(on()), &mut json).unwrap();
    assert_eq!(
        String::from_utf8(json).unwrap(),
        panir::to_string(&pandadown::parse(text, on()))
    );
}

#[derive(Deserialize)]
struct Suite {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    format: String,
    markdown: String,
}

/// Read and written with `ext`, its lines as they are: the same AST, and
/// the same text again? And with its lines filled, but for where they end?
fn round_trips(text: &str, ext: Extensions) -> [bool; 2] {
    let d1 = pandadown::parse(text, ext);
    let m1 = write(&d1, ext);
    let d2 = pandadown::parse(&m1, ext);
    let options = pandadown::WriteOptions {
        wrap: pandadown::Wrap::Auto,
        columns: 20,
    };
    let fill = |d: &Pandoc| pandadown::to_markdown_with(d, ext, &options);
    let f1 = fill(&d1);
    let d3 = pandadown::parse(&f1, ext);
    [
        d1 == d2 && write(&d2, ext) == m1,
        off_lines(&d1) == off_lines(&d3) && fill(&d3) == f1,
    ]
}

fn marks(doc: &Pandoc) -> usize {
    let json = panir::to_string(doc);
    [
        "\"note-label\"",
        "\"note-syntax\"",
        "\"link-label\"",
        "\"example-label\"",
        "\"id-syntax\"",
    ]
    .iter()
    .map(|k| json.matches(k).count())
    .sum()
}

#[derive(Default)]
struct Tally {
    checked: usize,
    marks: usize,
    /// the document but for the marks is another
    other: Vec<String>,
    /// does not round-trip, though it does without the extension
    lost: Vec<String>,
}

impl Tally {
    fn check(&mut self, text: &str, ext: Extensions) {
        let with = ext.with(Extension::SourceSyntax);
        let doc = pandadown::parse(text, with);
        let n = marks(&doc);
        let mut plain = doc;
        remove_source_marks(&mut plain);
        if plain != pandadown::parse(text, ext) {
            self.other.push(text.to_owned());
        }
        let (plain, marked) = (round_trips(text, ext), round_trips(text, with));
        if plain[0] {
            self.checked += 1;
            self.marks += n;
        }
        if (0..2).any(|k| plain[k] && !marked[k]) {
            self.lost.push(text.to_owned());
        }
    }
    fn report(self, of: usize) {
        eprintln!(
            "{of} documents, {} round-trip without source_syntax, {} of them not with it; {} marks",
            self.checked,
            self.lost.len(),
            self.marks
        );
        let show = |v: &[String]| v.iter().take(8).cloned().collect::<Vec<_>>().join("\n--\n");
        assert!(self.marks > 100, "too few marks: {}", self.marks);
        assert!(
            self.other.is_empty(),
            "{} are read otherwise:\n{}",
            self.other.len(),
            show(&self.other)
        );
        assert!(
            self.lost.is_empty(),
            "{} do not round-trip with source_syntax:\n{}",
            self.lost.len(),
            show(&self.lost)
        );
    }
}

fn cases() -> Vec<(Extensions, String)> {
    let mut inputs = Vec::new();
    for path in expected::files() {
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        for c in suite.cases {
            let ext = match Extensions::from_format(&c.format) {
                Ok(e) if e.is_pfm() => e,
                _ => off(),
            };
            inputs.push((ext, c.markdown));
        }
    }
    inputs
}

/// Every test input read as pfm (pfm's own in their format).
#[test]
fn test_inputs_round_trip() {
    let mut t = Tally::default();
    let inputs = cases();
    for (ext, text) in &inputs {
        t.check(text, *ext);
    }
    t.report(inputs.len());
}

/// Pieces that refer and define, for the random documents: labels meet.
const PIECES: [&str; 28] = [
    "# a---b *c* it's",
    "x [a---b *c* it's] y",
    "[t][a---b *c* it's]",
    "[a\u{2014}b *c* it\u{2019}s] # a\u{2014}b",
    "a[^n]",
    "b[^n] c",
    "[^n]: note",
    "[^n]: note\n\n    more",
    "x^[in *it*]",
    "[^1]: one",
    "d[^1]",
    "[l]",
    "[t *e*][l]",
    "[l][]",
    "[l]: /l",
    "[l]: /l \"T\" {.c}",
    "![i][l]",
    "# l",
    "# Head",
    "[Head] x",
    "(@e) ex",
    "(@) ex",
    "see @e",
    "(@e)",
    "# H {#h}",
    "\\[l\\] \\[^n\\]",
    "[l](/m)",
    "- [l]\n- b[^n]",
];

/// Random pfm documents, from the test inputs and `PIECES`.
/// `PANDADOWN_RANDOM=n` for more (default 3000), `PANDADOWN_SEED`.
#[test]
fn random_documents_round_trip() {
    let mut inputs: Vec<String> = cases().into_iter().map(|c| c.1).collect();
    inputs.sort();
    inputs.dedup();
    let var = |k: &str| std::env::var(k).ok().and_then(|v| v.parse::<u64>().ok());
    let n = var("PANDADOWN_RANDOM").unwrap_or(3000) as usize;
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15
        ^ var("PANDADOWN_SEED")
            .unwrap_or(0)
            .wrapping_mul(0x2545_f491_4f6c_dd1d);
    let mut rand = move |k: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % k as u64) as usize
    };
    let mut t = Tally::default();
    for k in 0..n {
        let mut doc = String::new();
        for _ in 0..2 + rand(6) {
            if k % 3 == 0 && rand(3) == 0 {
                doc.push_str(&inputs[rand(inputs.len())]);
            } else {
                doc.push_str(PIECES[rand(PIECES.len())]);
            }
            doc.push_str(["\n\n", "\n\n", "\n", " "][rand(4)]);
        }
        doc.push('\n');
        t.check(&doc, off());
    }
    t.report(n);
}

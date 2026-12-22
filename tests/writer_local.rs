//! An edit stays local: in a text the writer has written, a letter typed
//! into one word changes, when the text is written again, only the lines of
//! the block that holds the word (DESIGN.md, "The writer as a formatter").
//!
//! Known exceptions. Inside the block: a table's columns, whose widths
//! follow their texts. Outside it: notes' numbers, which move when a note
//! is added or taken away (this test does neither); and what the edit makes
//! the reader read otherwise: a TeX command's or environment's or an HTML
//! tag's name, which this test leaves alone, and in the author's files a word that
//! something elsewhere refers to.
//!
//! `PANDADOWN_LOCAL=n` random documents (default 500);
//! `PANDADOWN_LOCAL_FILES=list`, the files that the file `list` names, a
//! line each, instead, with counts alone; `PANDADOWN_LOCAL_SHOW=1` prints what is not local.

use std::fs;

use serde::Deserialize;

#[path = "common/expected.rs"]
mod expected;

#[derive(Deserialize)]
struct Suite {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    markdown: String,
}

#[derive(Default, Debug)]
struct Counts {
    edits: usize,
    /// written again, the edited text is as edited
    as_edited: usize,
    /// other lines of the block change
    in_block: usize,
    /// lines outside the block change
    elsewhere: usize,
    /// the edited text is not written stably, so says nothing
    unstable: usize,
}

fn extensions() -> pandadown::Extensions {
    pandadown::Extensions::from_format("pfm+table_syntax").unwrap()
}

fn write(text: &str) -> String {
    let ext = extensions();
    pandadown::to_markdown(&pandadown::parse(text, ext), ext)
}

/// Words of three ASCII letters or more, but for the names of TeX
/// commands and environments and of HTML tags: where each begins.
fn words(text: &str) -> Vec<usize> {
    let mut out = Vec::new();
    let mut start = None;
    for (i, c) in text.char_indices().chain([(text.len(), ' ')]) {
        match (c.is_ascii_alphabetic(), start) {
            (true, None) => start = Some(i),
            (false, Some(s)) => {
                let named = ["\\", "\\begin{", "\\end{", "<", "</"];
                if i - s >= 3 && !named.iter().any(|n| text[..s].ends_with(n)) {
                    out.push(s);
                }
                start = None;
            }
            _ => {}
        }
    }
    out
}

/// The lines (from 0, the last excluded) of the block that holds `line`: a
/// top-level block's, or, where none has it (a note's definition,
/// metadata), those up to the blank lines around it.
fn block_lines(text: &str, line: usize) -> (usize, usize) {
    let blocks = pandadown::markdown_to_html_blocks(text, &pandadown::Options::new(extensions()));
    for b in &blocks {
        if let Some((a, z)) = b.lines
            && (a..=z).contains(&(line + 1))
        {
            return (a - 1, z);
        }
    }
    let lines: Vec<&str> = text.split('\n').collect();
    let blank = |k: usize| lines[k].trim().is_empty();
    let first = (0..line).rev().find(|&k| blank(k)).map_or(0, |k| k + 1);
    let last = (line..lines.len())
        .find(|&k| blank(k))
        .unwrap_or(lines.len());
    (first, last)
}

/// Types a letter into the word at `at`, and writes the text again.
fn edit(text: &str, at: usize, counts: &mut Counts) {
    let edited = format!("{}q{}", &text[..at + 1], &text[at + 1..]);
    let again = write(&edited);
    counts.edits += 1;
    if again == edited {
        counts.as_edited += 1;
        return;
    }
    if write(&again) != again {
        counts.unstable += 1;
        return;
    }
    let (a, b): (Vec<&str>, Vec<&str>) =
        (edited.split('\n').collect(), again.split('\n').collect());
    let same = |k: &usize| a.get(*k).is_some() && a.get(*k) == b.get(*k);
    let first = (0..a.len()).take_while(same).count();
    let tail = a
        .iter()
        .rev()
        .zip(b.iter().rev())
        .take_while(|(x, y)| x == y)
        .count()
        .min(a.len() - first);
    let line = edited[..at].matches('\n').count();
    let (from, to) = block_lines(&edited, line);
    let local = from <= first && a.len() - tail <= to;
    if local {
        counts.in_block += 1;
    } else {
        counts.elsewhere += 1;
    }
    if !local && std::env::var("PANDADOWN_LOCAL_SHOW").is_ok() {
        eprintln!(
            "== line {}, block {}-{to}; edited, lines {}-{}:\n{}\n-- again\n{}",
            line + 1,
            from + 1,
            first + 1,
            a.len() - tail,
            a[first..a.len() - tail].join("\n"),
            b[first..b.len() - tail].join("\n")
        );
    }
}

fn inputs() -> Vec<String> {
    let mut v = Vec::new();
    for p in expected::files() {
        if p.file_name()
            .is_some_and(|n| n.to_string_lossy().starts_with("pfm."))
        {
            let suite: Suite = serde_json::from_str(&fs::read_to_string(&p).unwrap()).unwrap();
            v.extend(suite.cases.into_iter().map(|c| c.markdown));
        }
    }
    v.sort();
    v.dedup();
    v
}

fn random() -> impl FnMut(usize) -> usize {
    let mut seed: u64 = 0x9e37_79b9_7f4a_7c15;
    move |k| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        (seed % k as u64) as usize
    }
}

/// `n` edits of the document, as the writer writes it.
fn try_document(doc: &str, n: usize, rand: &mut dyn FnMut(usize) -> usize, counts: &mut Counts) {
    let text = write(doc);
    if write(&text) != text {
        return;
    }
    let words = words(&text);
    if words.is_empty() {
        return;
    }
    for _ in 0..n {
        edit(&text, words[rand(words.len())], counts);
    }
}

#[test]
fn an_edit_stays_local() {
    let mut rand = random();
    let mut counts = Counts::default();
    if let Ok(list) = std::env::var("PANDADOWN_LOCAL_FILES") {
        let list = fs::read_to_string(list).unwrap();
        for p in list.lines() {
            if let Ok(text) = fs::read_to_string(p) {
                try_document(&text, 5, &mut rand, &mut counts);
            }
        }
        eprintln!("{} files: {counts:?}", list.lines().count());
        return;
    }
    let inputs = inputs();
    for doc in &inputs {
        try_document(doc, 3, &mut rand, &mut counts);
    }
    eprintln!("spec inputs: {counts:?}");
    let n: usize = std::env::var("PANDADOWN_LOCAL")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(500);
    let mut many = Counts::default();
    for _ in 0..n {
        let doc: String = (0..2 + rand(4))
            .map(|_| format!("{}\n\n", inputs[rand(inputs.len())]))
            .collect();
        try_document(&doc, 3, &mut rand, &mut many);
    }
    eprintln!("random documents: {many:?}");
    assert_eq!((counts.elsewhere, many.elsewhere), (0, 0));
}

//! CommonMark's spec read as pfm. pfm is commonmark_x as pandoc reads it
//! (CommonMark's spec and commonmark-hs's extension specs: DESIGN.md,
//! "Which reading wins"), so their cases are read here as pfm too, against CommonMark's
//! reading (pandoc's AST for the case's own format): the 652 examples of
//! the spec (`spec.commonmark`), the 37 regressions
//! (`regression.commonmark`) and the cases of the 23 extension specs, each
//! with its `commonmark+X` format (`ext.*`, not their `commonmark_x`
//! runs).
//!
//! The extensions are aligned to the case's format, so that what differs is
//! pfm's reading of shared syntax. By the kinds of
//! `tests/data/pandoc/EXTENSIONS.md` (read from its table):
//!
//! - `same` and `dialect`: as pfm has them (they are pfm's core);
//! - `new` and `pfm` (pfm's own): off; `out`: as pfm has them (inert);
//! - `cmx`: on if the case's format has it, else off.
//!
//! commonmark's extensions that pfm names otherwise are mapped:
//! `attributes` is pfm's `attributes` with markdown's four
//! (`header_attributes`, `fenced_code_attributes`,
//! `inline_code_attributes`, `link_attributes`), and
//! `gfm_auto_identifiers` is markdown's
//! `auto_identifiers` with `gfm_auto_identifiers` (in markdown the second
//! only changes the first's recipe), so `auto_identifiers` is on with it
//! though it is `new`. `strikeout` and the rest have the same name in both.
//!
//! Every case whose AST differs is a line of `tests/pfm_vs_commonmark.txt`
//! with its reason: a name its header defines (a section of `core.md`, a
//! dialect extension's spec, a `cmx` line of EXTENSIONS.md, one of
//! markdown's AST rules), or an issue `#N` for a bug. As
//! `tests/known_failures.txt`: an unlisted difference fails, and so does a
//! listed case that no longer differs, or a reason the header does not
//! define. `PANDADOWN_UPDATE_PFM_CM=1 cargo test --test pfm_vs_commonmark`
//! rewrites the case lines (keeping the header and the reasons; a new line
//! gets `todo`, which is no reason: write it by hand).
//! `PANDADOWN_SHOW=<id or suite>` prints the differing cases, with the
//! format they were read with (pandadown's `-f`).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use pandadown::{Extension, Extensions};
use serde::Deserialize;

#[derive(Deserialize)]
struct Suite {
    cases: Vec<Case>,
}

#[derive(Deserialize)]
struct Case {
    example: serde_json::Value,
    format: String,
    markdown: String,
    ast: serde_json::Value,
}

/// Each extension's kind, from EXTENSIONS.md's table.
fn kinds(root: &Path) -> BTreeMap<String, String> {
    let text = fs::read_to_string(root.join("tests/data/pandoc/EXTENSIONS.md")).unwrap();
    let mut kinds = BTreeMap::new();
    for line in text.lines() {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        // `| name | + | kind | note |`
        if cells.len() >= 6 && matches!(cells[2], "+" | "-") {
            kinds.insert(cells[1].to_owned(), cells[3].to_owned());
        }
    }
    kinds
}

/// pfm's extensions for a case read in `format` (one of commonmark's).
fn pfm_for(format: &str, kinds: &BTreeMap<String, String>) -> Extensions {
    use Extension::*;
    let theirs: Extensions = format.parse().expect("a commonmark format");
    // commonmark's extensions under pfm's names
    let mut wanted = Vec::new();
    for e in theirs.iter() {
        match e {
            Attributes => wanted.extend([
                Attributes,
                HeaderAttributes,
                FencedCodeAttributes,
                InlineCodeAttributes,
                LinkAttributes,
            ]),
            GfmAutoIdentifiers => wanted.extend([AutoIdentifiers, GfmAutoIdentifiers]),
            e => {
                assert!(e.for_markdown(), "{format}: {e} has no pfm name");
                wanted.push(e);
            }
        }
    }
    let mut ext = Extensions::PFM;
    for e in Extension::all().filter(|e| e.for_markdown()) {
        let kind = kinds
            .get(e.name())
            .unwrap_or_else(|| panic!("{e}: no kind in EXTENSIONS.md"));
        let on = match kind.as_str() {
            "same" | "dialect" | "out" => Extensions::PFM.has(e),
            // (pfm's own, but a reading of CommonMark's syntax)
            "pfm" if e == EscapedSpaces => Extensions::PFM.has(e),
            "new" | "pfm" | "cmx" => false,
            k => panic!("{e}: kind {k}?"),
        };
        ext = if on || wanted.contains(&e) {
            ext.with(e)
        } else {
            ext.without(e)
        };
    }
    ext
}

/// The format string for a set (`pfm-citations+...`), as pandadown's `-f`.
fn format_of(ext: Extensions) -> String {
    let mut s = String::from("pfm");
    for e in Extension::all().filter(|e| e.for_markdown()) {
        match (Extensions::PFM.has(e), ext.has(e)) {
            (true, false) => s.push_str(&format!("-{e}")),
            (false, true) => s.push_str(&format!("+{e}")),
            _ => {}
        }
    }
    s
}

/// The list's header defines the reasons: `# name: what (where)`, a name
/// being a word of letters, digits, `-` and `_`.
fn reasons_defined(text: &str) -> BTreeSet<String> {
    text.lines()
        .filter_map(|l| l.strip_prefix("# "))
        .filter_map(|l| l.split_once(':'))
        .map(|(name, _)| name.trim())
        .filter(|n| {
            !n.is_empty()
                && n.chars()
                    .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn commonmark_read_as_pfm() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let kinds = kinds(root);
    let list_path = root.join("tests/pfm_vs_commonmark.txt");
    let list = fs::read_to_string(&list_path).unwrap_or_default();
    let defined = reasons_defined(&list);
    // `id  # reason, reason`
    let listed: BTreeMap<String, String> = list
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| match l.split_once('#') {
            Some((id, why)) => (id.trim().to_owned(), why.trim().to_owned()),
            None => (l.trim().to_owned(), String::new()),
        })
        .collect();
    let show = std::env::var("PANDADOWN_SHOW").ok();

    let mut files: Vec<_> = fs::read_dir(root.join("tests/expected"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| {
            let name = p.file_name().unwrap().to_string_lossy();
            name == "spec.commonmark.json"
                || name == "regression.commonmark.json"
                || (name.starts_with("ext.") && !name.ends_with(".commonmark_x.json"))
        })
        .collect();
    files.sort();
    assert_eq!(files.len(), 25, "the spec, the regressions, 23 extensions");

    let mut differ = BTreeSet::new();
    let mut summary = Vec::new();
    let mut total = 0;
    for path in &files {
        let suite_name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let suite: Suite = serde_json::from_str(&fs::read_to_string(path).unwrap()).unwrap();
        let mut n = 0;
        for case in &suite.cases {
            let ex = match &case.example {
                serde_json::Value::String(s) => s.clone(),
                v => v.to_string(),
            };
            let id = format!("{suite_name}:{ex}");
            let expected: pandadown::panir::Pandoc = serde_json::from_value(case.ast.clone())
                .unwrap_or_else(|e| panic!("{id}: pandoc's JSON: {e}"));
            let ext = pfm_for(&case.format, &kinds);
            let ours = pandadown::parse(&case.markdown, ext);
            if ours == expected {
                continue;
            }
            n += 1;
            let showing = show
                .as_deref()
                .is_some_and(|p| id == p || (id.starts_with(p) && id[p.len()..].starts_with(':')));
            if showing {
                eprintln!("== {id} ({})\n{}", format_of(ext), case.markdown);
                eprintln!(
                    "-- CommonMark (pandoc, {})\n{}",
                    case.format,
                    serde_json::to_string(&expected).unwrap()
                );
                eprintln!("-- pfm\n{}", serde_json::to_string(&ours).unwrap());
            }
            differ.insert(id);
        }
        total += suite.cases.len();
        summary.push(format!(
            "{suite_name:36} {:4} cases {:4} differ",
            suite.cases.len(),
            n
        ));
    }
    eprintln!("{}", summary.join("\n"));
    eprintln!("{} of {total} differ", differ.len());

    if std::env::var("PANDADOWN_UPDATE_PFM_CM").is_ok() {
        let mut s: String = list
            .lines()
            .take_while(|l| l.starts_with('#') || l.trim().is_empty())
            .map(|l| format!("{l}\n"))
            .collect();
        for id in &differ {
            let why = listed
                .get(id)
                .filter(|w| !w.is_empty())
                .map(String::as_str)
                .unwrap_or("todo");
            s.push_str(&format!("{id}  # {why}\n"));
        }
        fs::write(&list_path, s).unwrap();
        return;
    }

    let known: BTreeSet<String> = listed.keys().cloned().collect();
    let new: Vec<_> = differ.difference(&known).collect();
    let gone: Vec<_> = known.difference(&differ).collect();
    let mut undefined = Vec::new();
    for (id, why) in &listed {
        for reason in why.split(',').map(str::trim) {
            let issue = reason
                .strip_prefix('#')
                .is_some_and(|n| !n.is_empty() && n.chars().all(|c| c.is_ascii_digit()));
            if !issue && !defined.contains(reason) {
                undefined.push(format!("{id}: {reason:?}"));
            }
        }
    }
    assert!(
        new.is_empty() && gone.is_empty() && undefined.is_empty(),
        "differ, not listed in tests/pfm_vs_commonmark.txt: {new:?}\n\
         listed, no longer differ: {gone:?}\n\
         reasons the list's header does not define: {undefined:?}"
    );
}

//! Every case in tests/expected/ (pandoc's output, made by
//! scripts/gen_expected.py), and in pandoc's own tests when fetched
//! (`pixi run fetch-pandoc-tests`; skipped, with a note, when not): pandadown's AST must equal pandoc's, and its HTML
//! (from pandoc's AST, and from its own) pandoc's HTML.
//!
//! Cases listed in tests/known_failures.txt may fail; any other failure
//! fails the test, and so does a listed case that passes (so the list only
//! shrinks). `PANDADOWN_UPDATE_KNOWN=1 cargo test --test conformance` rewrites
//! the list. `PANDADOWN_SHOW=<id or suite>[/ast|writer|html]` prints the failing cases.

use std::collections::BTreeSet;
use std::fs;
use std::path::Path;

use serde::Deserialize;

#[path = "common/expected.rs"]
mod expected;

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
    html: String,
}

#[test]
fn conformance() {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests");
    let known_path = dir.join("known_failures.txt");
    // `id:kind  # why`, one per line
    let known_lines: Vec<(String, String)> = fs::read_to_string(&known_path)
        .unwrap_or_default()
        .lines()
        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
        .map(|l| match l.split_once('#') {
            Some((id, why)) => (id.trim().to_owned(), why.trim().to_owned()),
            None => (l.trim().to_owned(), String::new()),
        })
        .collect();
    let known: BTreeSet<String> = known_lines.iter().map(|(id, _)| id.clone()).collect();
    let reasons: std::collections::BTreeMap<String, String> = known_lines.into_iter().collect();
    let show = std::env::var("PANDADOWN_SHOW").ok();

    let files = expected::files();
    let pandoc_tests = expected::pandoc_tests_present();
    // (the known failures of a suite not here, pandoc's own: kept, unchecked)
    let absent = |id: &String| !pandoc_tests && id.starts_with("pandoc:");

    let mut failures = BTreeSet::new();
    let mut summary = Vec::new();
    for path in files {
        let suite_name = path.file_stem().unwrap().to_string_lossy().into_owned();
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        let (mut ast_ok, mut writer_ok, mut html_ok) = (0, 0, 0);
        for case in &suite.cases {
            let ex = match &case.example {
                serde_json::Value::String(s) => s.clone(),
                v => v.to_string(),
            };
            let id = format!("{suite_name}:{ex}");
            let expected: pandadown::panir::Pandoc = serde_json::from_value(case.ast.clone())
                .unwrap_or_else(|e| panic!("{id}: pandoc's JSON: {e}"));
            // a format pandadown doesn't read yet (pfm) fails, as a panic does
            let ours = std::panic::catch_unwind(|| {
                pandadown::parse_format(&case.markdown, &case.format).ok()
            });
            let ours = ours.ok().flatten();
            let ast_pass = ours.as_ref() == Some(&expected);
            let writer_html = pandadown::to_html(&expected);
            let writer_pass = writer_html == case.html;
            let our_html = ours.as_ref().map(pandadown::to_html);
            let html_pass = our_html.as_deref() == Some(case.html.as_str());
            ast_ok += ast_pass as usize;
            writer_ok += writer_pass as usize;
            html_ok += html_pass as usize;
            for (kind, pass) in [
                ("ast", ast_pass),
                ("writer", writer_pass),
                ("html", html_pass),
            ] {
                if !pass {
                    failures.insert(format!("{id}:{kind}"));
                }
            }
            let showing = match show.as_deref() {
                Some(p) => {
                    let (prefix, kind) = p.split_once('/').unwrap_or((p, "any"));
                    let failed = match kind {
                        "ast" => !ast_pass,
                        "writer" => !writer_pass,
                        "html" => !html_pass,
                        _ => !(ast_pass && writer_pass && html_pass),
                    };
                    (id == prefix
                        || (id.starts_with(prefix) && id[prefix.len()..].starts_with(':')))
                        && failed
                }
                None => false,
            };
            if showing {
                eprintln!("== {id} ({})\n{}", case.format, case.markdown);
                eprintln!(
                    "-- pandoc AST\n{}",
                    serde_json::to_string(&expected.blocks).unwrap()
                );
                if let Some(o) = &ours {
                    eprintln!(
                        "-- pandadown AST\n{}",
                        serde_json::to_string(&o.blocks).unwrap()
                    );
                } else {
                    eprintln!("-- pandadown panicked, or can't read {}", case.format);
                }
                eprintln!(
                    "-- pandoc HTML\n{}-- pandadown HTML (pandoc's AST)\n{writer_html}-- pandadown HTML (own AST)\n{}",
                    case.html,
                    our_html.as_deref().unwrap_or("")
                );
            }
        }
        summary.push(format!(
            "{suite_name:48} {:4} cases  ast {:4}  writer {:4}  html {:4}",
            suite.cases.len(),
            ast_ok,
            writer_ok,
            html_ok
        ));
    }
    eprintln!("{}", summary.join("\n"));

    if std::env::var("PANDADOWN_UPDATE_KNOWN").is_ok() {
        let mut s = String::from(
            "# Cases where pandadown differs from pandoc, and why (see tests/conformance.rs).\n\
             # \"deviation N\": on purpose or accepted (DEVIATIONS.md, entry N); \"todo\": not done yet.\n",
        );
        let kept = known.iter().filter(|id| absent(id));
        for f in failures.iter().chain(kept).collect::<BTreeSet<_>>() {
            let why = reasons
                .get(f)
                .filter(|w| !w.is_empty())
                .map(String::as_str)
                .unwrap_or("todo");
            s.push_str(&format!("{f}  # {why}\n"));
        }
        fs::write(&known_path, s).unwrap();
        return;
    }
    let new: Vec<_> = failures.difference(&known).collect();
    let fixed: Vec<_> = known
        .difference(&failures)
        .filter(|id| !absent(id))
        .collect();
    eprintln!("{} failures ({} known)", failures.len(), known.len());
    assert!(
        new.is_empty() && fixed.is_empty(),
        "new failures: {new:?}\nnow passing (remove from known_failures.txt): {fixed:?}"
    );
}

/// The end of the input ends its last line: every test input reads the
/// same without its final line ending as with it (issue #18: a block left
/// open at the end, a metadata block's closing line).
#[test]
fn final_line_ending_does_not_matter() {
    let mut checked = 0;
    for path in expected::files() {
        let suite: Suite = serde_json::from_str(&fs::read_to_string(&path).unwrap()).unwrap();
        for case in &suite.cases {
            let Some(cut) = case.markdown.strip_suffix('\n') else {
                continue;
            };
            let cut = cut.strip_suffix('\r').unwrap_or(cut);
            // (still ended by an earlier line ending: another document)
            if cut.is_empty() || cut.ends_with(['\n', '\r']) {
                continue;
            }
            let Ok(ext) = case.format.parse::<pandadown::Extensions>() else {
                continue;
            };
            assert_eq!(
                pandadown::parse(cut, ext),
                pandadown::parse(&format!("{cut}\n"), ext),
                "{}: {cut:?}",
                case.format
            );
            checked += 1;
        }
    }
    assert!(checked > 2000, "{checked} cases checked");
}

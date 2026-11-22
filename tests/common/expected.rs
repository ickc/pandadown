// The files of expected outputs: tests/expected/*.json, and pandoc's own
// tests when they have been fetched (`pixi run fetch-pandoc-tests`: they
// are GPL, so not committed; scripts/fetch_pandoc_tests.py).

use std::path::{Path, PathBuf};

/// Where scripts/fetch_pandoc_tests.py writes pandoc's own tests.
pub const PANDOC_TESTS: &str = "target/pandoc-tests/pandoc.json";

/// The expected-output files, sorted; pandoc's own tests last, if fetched.
pub fn files() -> Vec<PathBuf> {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let mut files: Vec<_> = std::fs::read_dir(root.join("tests/expected"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "json"))
        .collect();
    files.sort();
    let fetched = root.join(PANDOC_TESTS);
    if fetched.exists() {
        files.push(fetched);
    }
    files
}

/// Whether pandoc's own tests are there (and if not, says how to fetch them).
#[allow(dead_code)]
pub fn pandoc_tests_present() -> bool {
    let there = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join(PANDOC_TESTS)
        .exists();
    if !there {
        // (past the test harness's capture, so that it shows when the test
        // passes too)
        use std::io::Write;
        let _ = writeln!(
            std::io::stderr(),
            "note: pandoc's own tests skipped: {PANDOC_TESTS} is missing \
             (fetch them with `pixi run fetch-pandoc-tests`)"
        );
    }
    there
}

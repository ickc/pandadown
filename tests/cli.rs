//! The command line: `-f json` reads pandoc's JSON; `-f taskpaper` and
//! `-t taskpaper`; `-t spans` prints the source spans.

use std::io::Write;
use std::process::{Command, Output, Stdio};

fn pandadown(args: &[&str], input: &str) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_pandadown"))
        .args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("pandadown runs");
    // (a command that refuses its options exits before it reads: the
    // write may then find the pipe closed, which is no failure)
    match child
        .stdin
        .take()
        .expect("stdin")
        .write_all(input.as_bytes())
    {
        Err(e) if e.kind() != std::io::ErrorKind::BrokenPipe => panic!("writing stdin: {e}"),
        _ => {}
    }
    child.wait_with_output().expect("pandadown ends")
}

fn stdout(o: &Output) -> &str {
    assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
    std::str::from_utf8(&o.stdout).expect("UTF-8")
}

#[test]
fn json_in() {
    let md = "---\ntitle: T\n---\n\n*a* [b]{.c}^[note]\n";
    let json = pandadown(&["-f", "pfm", "-t", "json"], md);
    let json = stdout(&json);
    let html = pandadown(&["-f", "pfm"], md);
    let back = pandadown(&["-f", "json"], json);
    assert_eq!(stdout(&back), stdout(&html));
    let again = pandadown(&["-f", "json", "-t", "json"], json);
    assert_eq!(stdout(&again), json);
    let pfm = pandadown(&["-f", "json", "-t", "pfm"], json);
    let pfm = stdout(&pfm);
    assert!(pfm.starts_with("---\n"), "{pfm}");
    let reread = pandadown(&["-f", "pfm", "-t", "json"], pfm);
    assert_eq!(stdout(&reread), json);
}

#[test]
fn json_errors() {
    let old = pandadown(
        &["-f", "json"],
        r#"{"pandoc-api-version":[1,22],"meta":{},"blocks":[]}"#,
    );
    assert!(!old.status.success());
    assert!(String::from_utf8_lossy(&old.stderr).contains("pandoc-api-version"));
    let bad = pandadown(&["-f", "json"], "not json");
    assert!(!bad.status.success());
    // JSON after the document: an error, not a panic (found by fuzzing)
    let trailing = pandadown(
        &["-f", "json"],
        r#"{"pandoc-api-version":[1,23,1,2],"meta":{},"blocks":[]} x"#,
    );
    assert!(String::from_utf8_lossy(&trailing.stderr).contains("trailing"));
}

#[test]
fn byte_order_marks() {
    // dropped, as the pandoc command drops them: from each file, and from
    // JSON
    let bom = "\u{feff}";
    assert_eq!(
        stdout(&pandadown(&[], &format!("{bom}# Hi\n"))),
        "<h1>Hi</h1>\n"
    );
    let dir = std::env::temp_dir().join(format!("pandadown-cli-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (a, b) = (dir.join("a.md"), dir.join("b.md"));
    std::fs::write(&a, format!("{bom}one\n")).unwrap();
    std::fs::write(&b, format!("{bom}# Two\n")).unwrap();
    let both = pandadown(&[a.to_str().unwrap(), b.to_str().unwrap()], "");
    assert_eq!(stdout(&both), "<p>one</p>\n<h1>Two</h1>\n");
    std::fs::remove_dir_all(&dir).ok();
    let json = r#"{"pandoc-api-version":[1,23,1,2],"meta":{},"blocks":[]}"#;
    let read = pandadown(&["-f", "json", "-t", "json"], &format!("{bom}{json}"));
    assert_eq!(stdout(&read), format!("{json}\n"));
}

/// pfm reads a metadata block at the top of each file, the later file's
/// keys winning (a map replaced whole), as pandoc's markdown merges them;
/// text from stdin is one file. The CommonMark flavours read one only at
/// the top of the first (Kolen, 2026-12-16).
#[test]
fn metadata_of_each_file() {
    let dir = std::env::temp_dir().join(format!("pandadown-cli-meta-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let (a, b) = (dir.join("a.md"), dir.join("b.md"));
    std::fs::write(
        &a,
        "---\na: 1\nm:\n  x: 1\n  y: 2\nonly_a: A\n---\n\nText A\n",
    )
    .unwrap();
    std::fs::write(&b, "---\na: 2\nm:\n  x: 3\n---\n\nText B\n").unwrap();
    let (a, b) = (a.to_str().unwrap(), b.to_str().unwrap());
    let read = |args: &[&str], input: &str| -> serde_json::Value {
        serde_json::from_str(stdout(&pandadown(args, input))).expect("JSON")
    };
    let str_of = |v: &serde_json::Value| v["c"][0]["c"].as_str().unwrap_or("").to_owned();
    let doc = read(&["-f", "pfm", "-t", "json", a, b], "");
    let meta = &doc["meta"];
    assert_eq!(str_of(&meta["a"]), "2");
    assert_eq!(str_of(&meta["only_a"]), "A");
    assert_eq!(str_of(&meta["m"]["c"]["x"]), "3");
    assert!(meta["m"]["c"].get("y").is_none(), "{meta}");
    let blocks = doc["blocks"].as_array().unwrap();
    assert_eq!(blocks.len(), 2, "{blocks:?}");
    assert!(blocks.iter().all(|b| b["t"] == "Para"));
    // stdin, as `-`, is a file of its own
    let doc = read(
        &["-f", "pfm", "-t", "json", a, "-"],
        "---\nb: B\n---\n\nIn\n",
    );
    assert_eq!(str_of(&doc["meta"]["b"]), "B");
    assert_eq!(str_of(&doc["meta"]["a"]), "1");
    // commonmark_x: the second file's block is text (a thematic break...)
    let doc = read(&["-f", "commonmark_x", "-t", "json", a, b], "");
    assert_eq!(str_of(&doc["meta"]["a"]), "1");
    assert_eq!(doc["blocks"][1]["t"], "HorizontalRule");
    std::fs::remove_dir_all(&dir).ok();
}

#[test]
fn help_and_version() {
    let help = pandadown(&["--help"], "");
    assert!(stdout(&help).starts_with("usage: pandadown"));
    let version = pandadown(&["--version"], "");
    assert_eq!(
        stdout(&version),
        format!("pandadown {}\n", env!("CARGO_PKG_VERSION"))
    );
    let bad = pandadown(&["--nope"], "");
    assert_eq!(bad.status.code(), Some(2));
}

/// `-o FILE` writes there (`-o -`: standard output), as pandoc's.
#[test]
fn output_file() {
    // (a directory of its own: the tests run at once)
    let dir = std::env::temp_dir().join(format!("pandadown-cli-out-{}", std::process::id()));
    std::fs::create_dir_all(&dir).expect("a directory");
    let path = dir.join("out.html");
    let o = pandadown(&["-o", path.to_str().expect("UTF-8")], "*a*");
    assert_eq!(stdout(&o), "");
    assert_eq!(
        std::fs::read_to_string(&path).expect("written"),
        "<p><em>a</em></p>\n"
    );
    std::fs::remove_dir_all(&dir).expect("removed");
    let o = pandadown(&["--output=-", "-t", "commonmark"], "*a*");
    assert_eq!(stdout(&o), "*a*\n");
    let o = pandadown(
        &["-o", dir.join("no/such/dir").to_str().expect("UTF-8")],
        "a",
    );
    assert!(!o.status.success());
}

/// `-t spans`: a span a line, its byte range in the input as given (a byte
/// order mark kept, its offsets counted), indented by nesting; `-f json`
/// has none.
#[test]
fn spans() {
    let out = pandadown(&["-f", "gfm", "-t", "spans"], "\u{feff}# *a*\n");
    assert_eq!(
        stdout(&out),
        "3..8 heading 1 \"# *a*\"\n  3..4 heading_marker \"#\"\n  5..8 emphasis \"*a*\"\n    \
         5..6 emphasis_marker \"*\"\n    7..8 emphasis_marker \"*\"\n"
    );
    let json = pandadown(&["-f", "json", "-t", "spans"], "{}");
    assert!(!json.status.success());
}

#[test]
fn taskpaper() {
    let text = "Home: @weekend\n  - milk   @done\n\tnote\n";
    let normal = pandadown(&["-f", "taskpaper", "-t", "taskpaper"], text);
    // (two spaces are two levels; the tab after them is between levels: the
    // top one's)
    assert_eq!(stdout(&normal), "Home: @weekend\n\t- milk @done\nnote\n");
    let html = pandadown(&["-f", "taskpaper"], text);
    assert!(stdout(&html).starts_with("<section class=\"project\">\n<h1>Home"));
    let json = pandadown(&["-f", "taskpaper", "-t", "json"], text);
    let back = pandadown(&["-f", "json", "-t", "taskpaper"], stdout(&json));
    assert_eq!(stdout(&back), stdout(&normal));
    let md = pandadown(&["-f", "gfm", "-t", "taskpaper"], "# A\n\n- [x] b\n- c\n");
    assert_eq!(stdout(&md), "A:\n\t- b @done\n\t- c\n");
    // to markdown: `taskpaper::to_markdown`'s text, and back
    let md = pandadown(&["-f", "taskpaper", "-t", "pfm"], text);
    assert_eq!(stdout(&md), pandadown::taskpaper::to_markdown(text));
    let back = pandadown(
        &["-f", "pfm-implicit_header_references", "-t", "taskpaper"],
        stdout(&md),
    );
    assert_eq!(stdout(&back), stdout(&normal));
    let spans = pandadown(&["-f", "taskpaper", "-t", "spans"], "- a @done\n");
    assert_eq!(
        stdout(&spans),
        "0..9 task done \"- a @done\"\n  0..2 task_marker done \"- \"\n  2..3 body done \"a\"\n  \
         4..9 tag done \"@done\"\n    4..9 tag_name done \"@done\"\n"
    );
}

/// `-t`'s errors: an extension pfm does not read gives the reader's
/// message; pfm without grid tables is refused (it writes a grid table
/// where a pipe table won't do), but read.
#[test]
fn output_format_errors() {
    for (to, says) in [
        (
            "pfm+multiline_tables",
            "convert those tables to pipe or grid tables",
        ),
        (
            "pfm+simple_tables",
            "convert those tables to pipe or grid tables",
        ),
        ("gfm+nonsense", "unknown extension \"nonsense\""),
        ("nonsense", "unknown output format nonsense"),
        (
            "pfm-grid_tables",
            "-t gfm or -t commonmark_x write tables without",
        ),
    ] {
        let o = pandadown(&["-t", to], "x\n");
        assert_eq!(o.status.code(), Some(2), "{to}");
        let err = String::from_utf8_lossy(&o.stderr);
        assert!(err.contains(says), "{to}: {err}");
    }
    let o = pandadown(&["-f", "pfm-grid_tables", "-t", "gfm"], "x\n");
    assert_eq!(stdout(&o), "x\n");
    assert_eq!(
        stdout(&pandadown(&["-t", "pfm-multiline_tables"], "x\n")),
        "x\n"
    );
}

//! pandadown against other markdown parsers, on the same text: markdown to
//! HTML, and to each one's own tree (events for pulldown-cmark), in
//! CommonMark and in GitHub's flavor; the median time of several runs, and
//! the peak memory of one.
//!
//!     cargo run --release --manifest-path bench/Cargo.toml -- [OPTIONS] [FILE...]
//!
//! Options:
//!     --size MB      repeat each text to at least this size (default 10)
//!     --runs N       timed runs per case, after one to warm up (default 5;
//!                    a case slower than a second: its one run)
//!     --only TEXT    only the cases whose name contains TEXT
//!     --skip TEXT    not the cases whose name contains TEXT
//!     --no-memory    skip the memory measurements
//!
//! The texts are pandadown's own: its documentation (`prose`: README,
//! DESIGN, STATUS, the notices), and the CommonMark spec (`spec`:
//! `tests/data/spec.txt`, dense with markup), each repeated to `--size`; or
//! the FILEs given, joined.
//!
//! Memory is the peak resident set of a process that reads the text and
//! runs the case once, less that of one that only reads the text (Linux:
//! `/proc/self/status`), so no allocator is wrapped and no `unsafe` code
//! is needed.
//!
//! The outputs differ: pandadown's HTML is pandoc's, and its tree is pandoc's
//! AST, owned strings and all; the others write CommonMark's reference
//! HTML. What is compared is the work of reading the same text.

use std::process::Command;
use std::time::Instant;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Flavor {
    CommonMark,
    Gfm,
}

impl Flavor {
    fn name(self) -> &'static str {
        match self {
            Flavor::CommonMark => "CommonMark",
            Flavor::Gfm => "GFM",
        }
    }
}

/// A way of reading markdown: its name and what it makes, and a function
/// that does it once and returns something of the result (so that nothing
/// is optimized away).
struct Case {
    parser: &'static str,
    output: &'static str,
    run: fn(&str, Flavor) -> usize,
}

const CASES: &[Case] = &[
    Case {
        parser: "pandadown",
        output: "HTML, streamed",
        run: pandadown_streamed,
    },
    Case {
        parser: "pandadown",
        output: "AST, then HTML",
        run: pandadown_ast_html,
    },
    Case {
        parser: "pandadown",
        output: "AST",
        run: pandadown_ast,
    },
    Case {
        parser: "pulldown-cmark",
        output: "HTML",
        run: pulldown_html,
    },
    Case {
        parser: "pulldown-cmark",
        output: "events",
        run: pulldown_events,
    },
    Case {
        parser: "comrak",
        output: "HTML",
        run: comrak_html,
    },
    Case {
        parser: "comrak",
        output: "AST",
        run: comrak_ast,
    },
    Case {
        parser: "markdown-rs",
        output: "HTML",
        run: markdown_rs_html,
    },
    Case {
        parser: "markdown-rs",
        output: "AST",
        run: markdown_rs_ast,
    },
    Case {
        parser: "markdown-it",
        output: "HTML",
        run: markdown_it_html,
    },
];

fn pandadown_options(flavor: Flavor) -> pandadown::Options {
    pandadown::Options::new(match flavor {
        Flavor::CommonMark => pandadown::Extensions::COMMONMARK,
        Flavor::Gfm => pandadown::Extensions::GFM,
    })
}

fn pandadown_streamed(s: &str, flavor: Flavor) -> usize {
    pandadown::markdown_to_html(s, &pandadown_options(flavor)).len()
}

fn pandadown_ast_html(s: &str, flavor: Flavor) -> usize {
    pandadown::to_html(&pandadown::parse_with(s, &pandadown_options(flavor))).len()
}

fn pandadown_ast(s: &str, flavor: Flavor) -> usize {
    pandadown::parse_with(s, &pandadown_options(flavor))
        .blocks
        .len()
}

fn pulldown_options(flavor: Flavor) -> pulldown_cmark::Options {
    use pulldown_cmark::Options;
    match flavor {
        Flavor::CommonMark => Options::empty(),
        Flavor::Gfm => {
            Options::ENABLE_TABLES
                | Options::ENABLE_STRIKETHROUGH
                | Options::ENABLE_TASKLISTS
                | Options::ENABLE_FOOTNOTES
        }
    }
}

fn pulldown_html(s: &str, flavor: Flavor) -> usize {
    let parser = pulldown_cmark::Parser::new_ext(s, pulldown_options(flavor));
    let mut out = String::with_capacity(s.len() + s.len() / 2);
    pulldown_cmark::html::push_html(&mut out, parser);
    out.len()
}

fn pulldown_events(s: &str, flavor: Flavor) -> usize {
    pulldown_cmark::Parser::new_ext(s, pulldown_options(flavor)).count()
}

fn comrak_options(flavor: Flavor) -> comrak::Options<'static> {
    let mut o = comrak::Options::default();
    if flavor == Flavor::Gfm {
        o.extension.table = true;
        o.extension.strikethrough = true;
        o.extension.tasklist = true;
        o.extension.autolink = true;
        o.extension.footnotes = true;
    }
    o
}

fn comrak_html(s: &str, flavor: Flavor) -> usize {
    comrak::markdown_to_html(s, &comrak_options(flavor)).len()
}

fn comrak_ast(s: &str, flavor: Flavor) -> usize {
    let arena = comrak::Arena::new();
    let root = comrak::parse_document(&arena, s, &comrak_options(flavor));
    root.descendants().count()
}

fn markdown_rs_html(s: &str, flavor: Flavor) -> usize {
    match flavor {
        Flavor::CommonMark => markdown::to_html(s).len(),
        Flavor::Gfm => {
            markdown::to_html_with_options(s, &markdown::Options::gfm()).map_or(0, |h| h.len())
        }
    }
}

fn markdown_rs_ast(s: &str, flavor: Flavor) -> usize {
    let options = match flavor {
        Flavor::CommonMark => markdown::ParseOptions::default(),
        Flavor::Gfm => markdown::ParseOptions::gfm(),
    };
    markdown::to_mdast(s, &options).map_or(0, |n| n.children().map_or(0, Vec::len))
}

fn markdown_it_html(s: &str, flavor: Flavor) -> usize {
    let md = &mut markdown_it::MarkdownIt::new();
    markdown_it::plugins::cmark::add(md);
    if flavor == Flavor::Gfm {
        markdown_it::plugins::extra::tables::add(md);
        markdown_it::plugins::extra::strikethrough::add(md);
    }
    md.parse(s).render().len()
}

/// A text to read, made from files of pandadown's own.
struct Corpus {
    name: String,
    text: String,
}

fn corpora(files: &[String], size: Option<usize>) -> Vec<Corpus> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    let read = |p: &std::path::Path| {
        std::fs::read_to_string(p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    };
    let repeat = |text: String, size: Option<usize>| match size {
        Some(size) if !text.is_empty() => {
            let copies = size.div_ceil(text.len()).max(1);
            vec![text; copies].join("\n\n")
        }
        _ => text,
    };
    if !files.is_empty() {
        let text = files
            .iter()
            .map(|f| read(std::path::Path::new(f)))
            .collect::<Vec<_>>()
            .join("\n\n");
        return vec![Corpus {
            name: "files".into(),
            text: repeat(text, size),
        }];
    }
    let size = size.or(Some(10 << 20));
    let prose = [
        "README.md",
        "DESIGN.md",
        "STATUS.md",
        "THIRD-PARTY-NOTICES.md",
    ]
    .iter()
    .map(|f| read(&root.join(f)))
    .collect::<Vec<_>>()
    .join("\n\n");
    let spec = read(&root.join("tests/data/spec.txt"));
    vec![
        Corpus {
            name: "prose".into(),
            text: repeat(prose, size),
        },
        Corpus {
            name: "spec".into(),
            text: repeat(spec, size),
        },
    ]
}

/// The median of `runs` timed runs, after one to warm up, in seconds; a
/// case whose first run takes more than a second is timed by that run.
fn time(case: &Case, text: &str, flavor: Flavor, runs: usize) -> f64 {
    let t = Instant::now();
    std::hint::black_box((case.run)(text, flavor));
    let first = t.elapsed().as_secs_f64();
    if first > 1.0 {
        return first;
    }
    let mut ts: Vec<f64> = (0..runs)
        .map(|_| {
            let t = Instant::now();
            std::hint::black_box((case.run)(std::hint::black_box(text), flavor));
            t.elapsed().as_secs_f64()
        })
        .collect();
    ts.sort_by(f64::total_cmp);
    ts[ts.len() / 2]
}

/// This process's peak resident set, in bytes (Linux only).
fn peak_rss() -> Option<usize> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with("VmHWM:"))?;
    let kb: usize = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb * 1024)
}

/// The peak memory of a run of the case, in a process of its own: what it
/// takes beyond reading the text.
fn memory(case: Option<usize>, corpus: &str, flavor: Flavor, args: &[String]) -> Option<usize> {
    let exe = std::env::current_exe().ok()?;
    let run = |case: &str| -> Option<usize> {
        let out = Command::new(&exe)
            .args(["--child", case, corpus, flavor.name()])
            .args(args)
            .output()
            .ok()?;
        String::from_utf8(out.stdout).ok()?.trim().parse().ok()
    };
    let base = run("none")?;
    let peak = run(&case?.to_string())?;
    Some(peak.saturating_sub(base))
}

/// `--child CASE CORPUS FLAVOR [args]`: read the corpus, run the case once
/// (`none`: not at all), and print the peak resident set.
fn child(args: &[String]) {
    let (case, corpus, flavor) = (&args[0], &args[1], &args[2]);
    let flavor = if flavor == "GFM" {
        Flavor::Gfm
    } else {
        Flavor::CommonMark
    };
    let Args { files, size, .. } = parse_args(&args[3..]);
    let text = corpora(&files, size)
        .into_iter()
        .find(|c| &c.name == corpus)
        .expect("a corpus")
        .text;
    if let Ok(i) = case.parse::<usize>() {
        std::hint::black_box((CASES[i].run)(&text, flavor));
    }
    println!("{}", peak_rss().unwrap_or(0));
}

/// What to run.
struct Args {
    files: Vec<String>,
    /// bytes
    size: Option<usize>,
    runs: usize,
    only: String,
    skip: Option<String>,
    memory: bool,
}

fn parse_args(args: &[String]) -> Args {
    let mut files = Vec::new();
    let (mut size, mut runs, mut only, mut skip, mut mem) = (None, 5, String::new(), None, true);
    let mut it = args.iter();
    while let Some(a) = it.next() {
        let mut value = || it.next().cloned().unwrap_or_default();
        match a.as_str() {
            "--size" => {
                size = value()
                    .parse::<f64>()
                    .ok()
                    .map(|mb| (mb * 1048576.0) as usize)
            }
            "--runs" => runs = value().parse().unwrap_or(5).max(1),
            "--only" => only = value(),
            "--skip" => skip = Some(value()),
            "--no-memory" => mem = false,
            _ => files.push(a.clone()),
        }
    }
    Args {
        files,
        size,
        runs,
        only,
        skip,
        memory: mem,
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) == Some("--child") {
        return child(&args[1..]);
    }
    let Args {
        files,
        size,
        runs,
        only,
        skip,
        memory: mem,
    } = parse_args(&args);
    // the arguments that make the same corpora again, for the children
    let corpus_args: Vec<String> = {
        let mut a = files.clone();
        if let Some(s) = size {
            a.extend(["--size".into(), format!("{}", s as f64 / 1048576.0)]);
        }
        a
    };
    // (deep inputs recurse in some of the parsers)
    let report = std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(move || {
            for corpus in corpora(&files, size) {
                let mb = corpus.text.len() as f64 / 1e6;
                for flavor in [Flavor::CommonMark, Flavor::Gfm] {
                    println!("\n### {} ({:.1} MB), {}\n", corpus.name, mb, flavor.name());
                    println!("| parser | output | time | MB/s | memory | × input |");
                    println!("|---|---|--:|--:|--:|--:|");
                    for (i, case) in CASES.iter().enumerate() {
                        let name = format!("{} {}", case.parser, case.output);
                        if !name.contains(&only) || skip.as_ref().is_some_and(|s| name.contains(s))
                        {
                            continue;
                        }
                        let t = time(case, &corpus.text, flavor, runs);
                        let m = if mem {
                            memory(Some(i), &corpus.name, flavor, &corpus_args)
                        } else {
                            None
                        };
                        let (m, x) = match m {
                            Some(m) => (
                                format!("{:.0} MB", m as f64 / 1e6),
                                format!("{:.1}×", m as f64 / corpus.text.len() as f64),
                            ),
                            None => ("".into(), "".into()),
                        };
                        println!(
                            "| {} | {} | {:.0} ms | {:.0} | {m} | {x} |",
                            case.parser,
                            case.output,
                            t * 1000.0,
                            mb / t
                        );
                    }
                }
            }
        })
        .expect("a thread");
    report.join().expect("the benchmark runs");
}

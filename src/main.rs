//! `pandadown`: markdown in, pandoc's JSON or HTML out.
//!
//!     pandadown [-f FORMAT|json] [-t html|json|FORMAT] [-o FILE] [--tab-stop N | --preserve-tabs] [--columns N] [--wrap auto|none|preserve] [--source LINE:PATH]... [FILE...]
//!
//! FORMAT is `commonmark`, `commonmark_x`, `gfm` or `pfm`, with
//! `+ext`/`-ext`, as pandoc's `-f`, `taskpaper` (`pandadown::taskpaper`),
//! or `json` (pandoc's JSON, to write it with pandadown's writers).
//! `-t spans` prints where each piece of syntax is instead
//! (`source_spans`, or TaskPaper's spans): a span a line, its byte range
//! in the input, its kind and its text, indented by how deep it nests.
//! With no FILE, standard input; several are joined with a blank line
//! between them, as pandoc does (JSON: their blocks in turn).
//! `--source=LINE:PATH`, once a file, says that standard input is files
//! already joined: the file at PATH begins at line LINE (counted from 1,
//! the lines increasing). rebase_relative_paths rebases links on PATH's
//! directory, and pfm reads a metadata block at the top of each file. The
//! lines and paths are what pandoc tells a custom reader of its sources.
//! It goes with no FILE, and says nothing to `-f json` or `-f taskpaper`.
//! The output goes to standard output, or to `-o FILE`. The options are
//! pandoc's, by its names.

use std::io::{BufWriter, Read, Write};
use std::process::ExitCode;

/// The static Linux command (musl): musl's own allocator is slow. The
/// command's alone, never the library's.
#[cfg(all(target_env = "musl", feature = "mimalloc"))]
#[global_allocator]
static ALLOCATOR: mimalloc::MiMalloc = mimalloc::MiMalloc;

const USAGE: &str = "usage: pandadown [-f FORMAT|taskpaper|json] [-t html|json|spans|taskpaper|FORMAT] [-o FILE] [--tab-stop N | --preserve-tabs] [--columns N] [--wrap auto|none|preserve] [--source LINE:PATH]... [FILE...]";

fn usage() -> ExitCode {
    eprintln!("{USAGE}");
    ExitCode::from(2)
}

fn unknown_output(to: &str) -> ExitCode {
    eprintln!(
        "pandadown: unknown output format {to} (html, json, spans, taskpaper, or a markdown format)"
    );
    ExitCode::from(2)
}

/// `--source`'s `LINE:PATH`, after the sources before it. The path is all
/// after the first colon, so it may hold colons.
fn source(value: &str, before: &[pandadown::Source]) -> Result<pandadown::Source, String> {
    let (line, path) = value
        .split_once(':')
        .ok_or_else(|| format!("--source {value}: not LINE:PATH"))?;
    let first_line = line
        .parse()
        .ok()
        .filter(|&n: &usize| n > 0)
        .ok_or_else(|| format!("--source {value}: {line:?} is no line number (from 1)"))?;
    if let Some(last) = before.last()
        && first_line <= last.first_line
    {
        return Err(format!(
            "--source {value}: its line must be after the source before it, which begins at line {}",
            last.first_line
        ));
    }
    Ok(pandadown::Source {
        first_line,
        path: path.to_owned(),
    })
}

/// What to write: the output's format, as `-t` names it.
enum Output {
    Html,
    Json,
    Markdown(pandadown::Extensions),
    /// the source spans, as text
    Spans,
    Taskpaper,
}

impl Output {
    /// The output `-t` names, or why there is none (`None`: no format of
    /// that name).
    fn parse(to: &str) -> Result<Output, Option<String>> {
        use pandadown::{Extension, FormatError};
        match to {
            "html" | "html5" => Ok(Output::Html),
            "json" => Ok(Output::Json),
            "spans" => Ok(Output::Spans),
            "taskpaper" => Ok(Output::Taskpaper),
            _ => match pandadown::Extensions::from_format(to) {
                // (pfm writes a grid table where a pipe table won't do:
                // without one it could not write those tables)
                Ok(e) if e.is_pfm() && !e.has(Extension::GridTables) => Err(Some(format!(
                    "-t {to}: pfm writes grid tables where a pipe table won't do, so it \
                     cannot be without them; -t gfm or -t commonmark_x write tables without \
                     grid tables"
                ))),
                Ok(e) => Ok(Output::Markdown(e)),
                Err(e @ (FormatError::Unsupported(_) | FormatError::UnknownExtension(_))) => {
                    Err(Some(e.to_string()))
                }
                Err(_) => Err(None),
            },
        }
    }
}

fn main() -> ExitCode {
    let mut format = "commonmark".to_owned();
    let mut to = "html".to_owned();
    let mut tab_stop = 4;
    let mut columns = 72;
    let mut wrap = pandadown::Wrap::Auto;
    // (`--wrap` given: TaskPaper's markdown keeps its lines otherwise)
    let mut wrap_given = false;
    let mut output_file = None;
    let mut files = Vec::new();
    // (`--source`: the files standard input is joined from)
    let mut named = Vec::new();
    // (`--name=value` as `--name value`, as pandoc takes them)
    let mut args = std::env::args()
        .skip(1)
        .flat_map(|a| match a.split_once('=') {
            Some((k, v)) if k.starts_with("--") => vec![k.to_owned(), v.to_owned()],
            _ => vec![a],
        });
    while let Some(a) = args.next() {
        let mut value = |name: &str| match args.next() {
            Some(v) => Ok(v),
            None => {
                eprintln!("pandadown: {name} needs a value");
                Err(usage())
            }
        };
        match a.as_str() {
            "-f" | "--from" | "-r" | "--read" => match value(&a) {
                Ok(v) => format = v,
                Err(e) => return e,
            },
            "-t" | "--to" | "-w" | "--write" => match value(&a) {
                Ok(v) => to = v,
                Err(e) => return e,
            },
            "-o" | "--output" => match value(&a) {
                // (`-` is standard output, as pandoc's)
                Ok(v) => output_file = Some(v).filter(|v| v != "-"),
                Err(e) => return e,
            },
            "--tab-stop" => match value(&a).map(|v| v.parse()) {
                Ok(Ok(n)) => tab_stop = n,
                _ => return usage(),
            },
            "--preserve-tabs" => tab_stop = 0,
            "--columns" => match value(&a).map(|v| v.parse()) {
                Ok(Ok(n)) => columns = n,
                _ => return usage(),
            },
            "--wrap" => match value(&a).as_deref().inspect(|_| wrap_given = true) {
                Ok("auto") => wrap = pandadown::Wrap::Auto,
                Ok("none") => wrap = pandadown::Wrap::None,
                Ok("preserve") => wrap = pandadown::Wrap::Preserve,
                _ => return usage(),
            },
            "--source" => match value(&a) {
                Ok(v) => match source(&v, &named) {
                    Ok(s) => named.push(s),
                    Err(why) => {
                        eprintln!("pandadown: {why}");
                        return ExitCode::from(2);
                    }
                },
                Err(e) => return e,
            },
            "-h" | "--help" => {
                println!("{USAGE}");
                return ExitCode::SUCCESS;
            }
            "-v" | "--version" => {
                println!("pandadown {}", env!("CARGO_PKG_VERSION"));
                return ExitCode::SUCCESS;
            }
            _ if a.starts_with('-') && a != "-" => {
                eprintln!("pandadown: unknown option {a}");
                return usage();
            }
            _ => files.push(a),
        }
    }
    let output = match Output::parse(&to) {
        Ok(o) => o,
        Err(None) => return unknown_output(&to),
        Err(Some(why)) => {
            eprintln!("pandadown: {why}");
            return ExitCode::from(2);
        }
    };
    if !named.is_empty() && !files.is_empty() {
        eprintln!("pandadown: --source names standard input's files; it goes with no FILE");
        return ExitCode::from(2);
    }
    let mut texts = Vec::new();
    let stdin_only = files.is_empty();
    if stdin_only {
        files.push("-".to_owned());
    }
    for f in &files {
        let text = if f == "-" {
            let mut s = String::new();
            std::io::stdin().read_to_string(&mut s).map(|_| s)
        } else {
            std::fs::read_to_string(f)
        };
        match text {
            // (a byte order mark is not text, as pandoc reads files; the
            // spans' offsets are the file's own)
            Ok(t) => texts.push((
                if f == "-" { String::new() } else { f.clone() },
                match t.strip_prefix('\u{feff}') {
                    Some(rest) if !matches!(output, Output::Spans) => rest.to_owned(),
                    _ => t,
                },
            )),
            Err(e) => {
                eprintln!("pandadown: {}: {e}", if f == "-" { "stdin" } else { f });
                return ExitCode::FAILURE;
            }
        }
    }
    // the markdown writers' layout (`--columns` is the readers' too, for
    // tables' widths)
    let layout = pandadown::WriteOptions { wrap, columns };
    let sink: Box<dyn Write> = match &output_file {
        Some(path) => match std::fs::File::create(path) {
            Ok(f) => Box::new(f),
            Err(e) => {
                eprintln!("pandadown: {path}: {e}");
                return ExitCode::FAILURE;
            }
        },
        None => Box::new(std::io::stdout().lock()),
    };
    let mut out = BufWriter::new(sink);
    let written = if format == "json" {
        // pandoc's JSON: the documents' blocks in turn, their metadata
        // merged with the later file's field winning, as pandoc does
        let mut doc = pandadown::panir::Pandoc::new(Vec::new());
        for (name, text) in &texts {
            match pandadown::panir::from_str(text) {
                Ok(d) => {
                    doc.blocks.extend(d.blocks);
                    doc.meta.extend(d.meta);
                }
                Err(e) => {
                    let name = if name.is_empty() { "stdin" } else { name };
                    eprintln!("pandadown: {name}: {e}");
                    return ExitCode::FAILURE;
                }
            }
        }
        match output {
            Output::Html => out.write_all(pandadown::to_html(&doc).as_bytes()),
            Output::Json => serde_json::to_writer(&mut out, &doc)
                .map_err(std::io::Error::from)
                .and_then(|()| out.write_all(b"\n")),
            Output::Markdown(ext) => {
                out.write_all(pandadown::to_markdown_with(&doc, ext, &layout).as_bytes())
            }
            Output::Taskpaper => out.write_all(pandadown::taskpaper::write(&doc).as_bytes()),
            Output::Spans => {
                eprintln!("pandadown: -t spans reads markdown or taskpaper, not json");
                return ExitCode::from(2);
            }
        }
    } else if format == "taskpaper" {
        use pandadown::taskpaper;
        let input = if stdin_only {
            texts.pop().map(|t| t.1).unwrap_or_default()
        } else {
            pandadown::join_files(&texts).0
        };
        match output {
            Output::Html => out.write_all(taskpaper::to_html(&input).as_bytes()),
            Output::Json => serde_json::to_writer(&mut out, &taskpaper::read(&input))
                .map_err(std::io::Error::from)
                .and_then(|()| out.write_all(b"\n")),
            // (`taskpaper::to_markdown`'s text: tags as text, a line a line)
            Output::Markdown(ext)
                if (ext == pandadown::Extensions::from_format("pfm").unwrap_or(ext)
                    || ext
                        == pandadown::Extensions::from_format(
                            "pfm-implicit_header_references",
                        )
                        .unwrap_or(ext))
                    && !wrap_given =>
            {
                out.write_all(taskpaper::to_markdown(&input).as_bytes())
            }
            Output::Markdown(ext) => {
                let doc = taskpaper::markdown_ast(&input);
                let layout = pandadown::WriteOptions {
                    wrap: if wrap_given {
                        wrap
                    } else {
                        pandadown::Wrap::Preserve
                    },
                    columns,
                };
                out.write_all(pandadown::to_markdown_with(&doc, ext, &layout).as_bytes())
            }
            Output::Taskpaper => {
                out.write_all(taskpaper::write(&taskpaper::read(&input)).as_bytes())
            }
            Output::Spans => {
                let spans = taskpaper::spans(&input)
                    .into_iter()
                    .map(|s| {
                        let state = match s.state {
                            taskpaper::State::Open => "",
                            taskpaper::State::Done => " done",
                            taskpaper::State::Cancelled => " cancelled",
                        };
                        (s.range, format!("{}{state}", s.kind.name()))
                    })
                    .collect();
                out.write_all(spans_lines(&input, spans).as_bytes())
            }
        }
    } else {
        let extensions = match pandadown::Extensions::from_format(&format) {
            Ok(e) => e,
            Err(e) => {
                eprintln!("pandadown: {e}");
                return ExitCode::from(2);
            }
        };
        let (input, sources) = if stdin_only {
            (texts.pop().map(|t| t.1).unwrap_or_default(), named)
        } else {
            pandadown::join_files(&texts)
        };
        let opts = pandadown::Options {
            extensions,
            tab_stop,
            columns,
            sources,
            fragments: Vec::new(),
        };
        match output {
            Output::Html => out.write_all(pandadown::markdown_to_html(&input, &opts).as_bytes()),
            // (written as it is made, a top-level block at a time)
            Output::Json => pandadown::markdown_to_json(&input, &opts, &mut out)
                .and_then(|()| out.write_all(b"\n")),
            Output::Markdown(ext) => {
                let doc = pandadown::parse_with(&input, &opts);
                out.write_all(pandadown::to_markdown_with(&doc, ext, &layout).as_bytes())
            }
            Output::Spans => out.write_all(spans_text(&input, &opts).as_bytes()),
            Output::Taskpaper => {
                let doc = pandadown::parse_with(&input, &opts);
                out.write_all(pandadown::taskpaper::write(&doc).as_bytes())
            }
        }
    };
    if let Err(e) = written.and_then(|()| out.flush())
        && e.kind() != std::io::ErrorKind::BrokenPipe
    {
        eprintln!("pandadown: {e}");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

/// The source spans as text, a span a line: `start..end kind "text"`,
/// indented two spaces for each span it is in (a heading's level after its
/// kind; a text of more than 60 characters shortened in the middle).
fn spans_text(input: &str, opts: &pandadown::Options) -> String {
    let spans = pandadown::source_spans(input, opts)
        .into_iter()
        .map(|s| {
            let level = match s.kind {
                pandadown::SpanKind::Heading(n) => format!(" {n}"),
                _ => String::new(),
            };
            (s.range, format!("{}{level}", s.kind.name()))
        })
        .collect();
    spans_lines(input, spans)
}

/// Spans (a range and what it is), in order and nested, a line each.
fn spans_lines(input: &str, spans: Vec<(std::ops::Range<usize>, String)>) -> String {
    use std::fmt::Write;
    let mut out = String::new();
    let mut open: Vec<usize> = Vec::new();
    for (range, kind) in spans {
        while open.last().is_some_and(|&e| e <= range.start) {
            open.pop();
        }
        let text = &input[range.clone()];
        let chars: Vec<char> = text.chars().collect();
        let shown = if chars.len() > 60 {
            let head: String = chars[..30].iter().collect();
            let tail: String = chars[chars.len() - 29..].iter().collect();
            format!("{head}…{tail}")
        } else {
            text.to_owned()
        };
        let _ = writeln!(
            out,
            "{:indent$}{}..{} {kind} {shown:?}",
            "",
            range.start,
            range.end,
            indent = 2 * open.len()
        );
        open.push(range.end);
    }
    out
}

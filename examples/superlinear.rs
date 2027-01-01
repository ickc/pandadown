//! A random search for inputs that take time or give output out of
//! proportion: a few atoms (markdown's special characters, block starts,
//! constructs), put together in one of three shapes at about 20 KB and
//! 160 KB, in a random format, through one of the ways in and out:
//!
//! - `a` n times, then `b` n times;
//! - a square: (`a` s times, then `b`) s times, which finds work that is a
//!   product of two lengths (a wide table's many short rows);
//! - a head, then lines that use it: `a` s times, then `b` n times.
//!
//! A `#` in the constructs `[^#]`, `[l#]`, `@k#`... is a number that goes up.
//! An input whose time grows more than 24x is tried at 16n and printed if
//! that confirms it ("time"); one whose document is over 150x its text, or
//! grows more than 24x, is printed too ("size"), and so is one that
//! panics ("panic").
//!
//!     cargo run --release --example superlinear [SEED [TRIES]]
//!
//! Time is the thread's own on the processor (Linux), so a busy machine
//! matters little; confirm what it prints all the same
//! (`examples/pathological.rs`, or callgrind for where the time goes).
//! Bounded output is no finding: what references copy (DESIGN.md, deviation
//! 16), the cells that short rows are filled with. Each input found belongs
//! in `tests/common/pathological_cases.rs` once fixed.

use std::hint::black_box;
use std::time::Instant;

const ATOMS: &[&str] = &[
    // characters that mean something somewhere
    "*",
    "_",
    "[",
    "]",
    "(",
    ")",
    "!",
    "<",
    ">",
    "&",
    "\\",
    "`",
    "$",
    "^",
    "~",
    "\"",
    "'",
    "-",
    ":",
    "@",
    "{",
    "}",
    "#",
    "|",
    "=",
    "+",
    ".",
    ";",
    "/",
    "%",
    "\n",
    " ",
    "a",
    "w",
    "1",
    // constructs
    "<span>",
    "</span>",
    "<div>",
    "[^a]",
    "^[",
    "www",
    "http://",
    "{.c}",
    "\\(",
    "\\[",
    "$$",
    "```",
    "@a",
    "[@a",
    "\\foo",
    "\\begin{x}",
    "<!--",
    // block starts
    "\n\n",
    "    ",
    "> ",
    "- ",
    "1. ",
    "::: ",
    "\n> ",
    "\n- ",
    "\n* ",
    "\n1. ",
    "\n    ",
    "\n:",
    "\n~~~\n",
    "\n---\n",
    "\n===\n",
    "\n|",
    "\n+---+\n",
    "\n| a |\n",
    "\n</div>\n",
    "\n[^1]: ",
    "\n[a]: /u",
    "\n%",
    "\n@a. ",
    "\n(@) ",
    "\n\\begin{x}\n",
    "\n$$\n",
    "\nTerm\n: ",
    "\n{.a}\n",
    "\n::: x\n",
    "\n:::\n",
    "\n## a {#x}\n",
    "\n- [ ] ",
    "\n> [!NOTE]\n",
    "\n|-|\n",
    "\n  ",
    "\n\t",
    "\n:   ",
    "\n<span>\n",
    "\n+===+\n",
    "\n  > ",
    "\n1) ",
    "\na) ",
    "\n#. ",
    // since: numbered ones, and pfm's own
    "[^#]",
    "[^#]: ",
    "\n\n[^#]: x",
    "[l#]",
    "\n[l#]: /u",
    "@k#",
    "{#i#}",
    "\n# h#\n",
    "\n# h\n",
    "[[w]]",
    "![a](b)",
    "[a](b){width=1}",
    "|a",
    "|-",
    "|b|\n",
    "|a|b|\n|-|-|\n",
    "\n: cap {#t#}\n",
    "\n::: {.table widths=\"1 2\"}\n",
    "\n(@e#) ",
    "(@e#)",
    "*[HTML]: x\n",
    "| a\n",
    "\n+--+--+\n| a | b |\n+--+--+\n",
    "\n+--+--+\n| a    |\n+  +--+\n",
    "\\\n",
    "a\u{301}",
    ":smile:",
    "`a`{=html}",
    "\n```{.x}\na\n```\n",
];

const FORMATS: &[&str] = &[
    "commonmark",
    "commonmark_x",
    "gfm",
    "pfm",
    "pfm",
    "pfm+source_syntax",
    // the extensions off by default, on
    "pfm+mark+short_subsuperscripts+tex_math_single_backslash+tex_math_double_backslash+mmd_link_attributes+spaced_reference_links+abbreviations",
    "commonmark_x+autolink_bare_uris+wikilinks_title_after_pipe+hard_line_breaks",
];

/// xorshift: the same seed, the same search.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0 as usize
    }

    fn atom(&mut self) -> String {
        let k = 1 + self.next() % 4;
        (0..k).map(|_| ATOMS[self.next() % ATOMS.len()]).collect()
    }
}

/// The ways in and out that are timed.
const WAYS: &[&str] = &["html", "pieces", "spans", "write", "wrap"];

/// The time this thread has had on the processor, in seconds.
fn clock(start: Instant) -> f64 {
    std::fs::read_to_string("/proc/thread-self/schedstat")
        .ok()
        .and_then(|s| s.split(' ').next()?.parse::<f64>().ok())
        .map_or_else(|| start.elapsed().as_secs_f64(), |ns| ns / 1e9)
}

/// The best of two runs, in seconds.
fn time(input: &str, ext: pandadown::Extensions, way: &str) -> f64 {
    let opts = pandadown::Options::new(ext);
    let doc = way.starts_with('w').then(|| pandadown::parse(input, ext));
    let start = Instant::now();
    (0..2)
        .map(|_| {
            let t = clock(start);
            match (&doc, way) {
                (Some(d), "write") => drop(black_box(pandadown::to_markdown(d, ext))),
                (Some(d), _) => {
                    let wrapped = pandadown::WriteOptions::default();
                    drop(black_box(pandadown::to_markdown_with(d, ext, &wrapped)));
                }
                (None, "pieces") => {
                    drop(black_box(pandadown::markdown_to_html_blocks(input, &opts)))
                }
                (None, "spans") => drop(black_box(pandadown::source_spans(input, &opts))),
                (None, _) => drop(black_box(pandadown::markdown_to_html(input, &opts))),
            }
            clock(start) - t
        })
        .fold(f64::MAX, f64::min)
}

/// How long the document is as JSON.
fn size(input: &str, ext: pandadown::Extensions) -> usize {
    struct Count(usize);
    impl std::io::Write for Count {
        fn write(&mut self, b: &[u8]) -> std::io::Result<usize> {
            self.0 += b.len();
            Ok(b.len())
        }
        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }
    let mut n = Count(0);
    pandadown::markdown_to_json(input, &pandadown::Options::new(ext), &mut n).expect("counted");
    n.0
}

/// The input of about `len` bytes.
fn make(shape: usize, a: &str, b: &str, len: usize) -> String {
    let (la, lb) = (a.len().max(1), b.len().max(1));
    let text = match shape {
        0 => {
            let n = len / (a.len() + b.len()).max(1);
            a.repeat(n) + &b.repeat(n)
        }
        1 => {
            let s = (len as f64 / la as f64).sqrt() as usize;
            (a.repeat(s) + b + "\n").repeat(s)
        }
        _ => {
            let n = len / 2;
            a.repeat(n / la) + "\n" + &b.repeat(n / lb)
        }
    };
    // (the numbers)
    let mut out = String::with_capacity(text.len() + text.len() / 4);
    let mut k = 0;
    for (i, part) in text.split("#").enumerate() {
        if i > 0 {
            match out.ends_with(['^', 'l', 'k', 'i', 'h', 't', 'e']) {
                true => {
                    k += 1;
                    out += &(k / 2).to_string();
                }
                false => out.push('#'),
            }
        }
        out += part;
    }
    out
}

fn main() {
    let arg = |i: usize, default: usize| {
        std::env::args()
            .nth(i)
            .and_then(|s| s.parse().ok())
            .unwrap_or(default)
    };
    let (seed, tries) = (arg(1, 1), arg(2, 2000));
    let mut rng = Rng((seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..tries {
        let a = rng.atom();
        let b = match rng.next() % 3 {
            0 => String::new(),
            _ => rng.atom(),
        };
        let shape = rng.next() % 3;
        let format = FORMATS[rng.next() % FORMATS.len()];
        let way = WAYS[rng.next() % WAYS.len()];
        let ext = pandadown::Extensions::from_format(format).expect("a format");
        let what = format!("{format} {way} shape {shape} A={a:?} B={b:?}");
        let tried = std::panic::catch_unwind(|| {
            let (small, big) = (make(shape, &a, &b, 20_000), make(shape, &a, &b, 160_000));
            let (s1, s8) = (size(&small, ext), size(&big, ext));
            if s8 > 150 * big.len() || (s8 > 24 * s1 && s8 > 20 * big.len()) {
                let (l1, l8) = (small.len() / 1000, big.len() / 1000);
                println!(
                    "size {what}: {l1} KB -> {} KB, {l8} KB -> {} KB",
                    s1 / 1000,
                    s8 / 1000
                );
            }
            let (t1, t8) = (time(&small, ext, way), time(&big, ext, way));
            // linear: 8x; quadratic: 64x. Small times are noisy, and the clock
            // ticks in milliseconds: 20 ms more.
            if t8 > 24.0 * t1 + 0.02 {
                let t16 = time(&make(shape, &a, &b, 320_000), ext, way);
                if t16 > 2.6 * t8 {
                    println!("time {what}: {t1:.4}s -> {t8:.4}s -> {t16:.4}s");
                }
            }
        });
        if tried.is_err() {
            println!("panic {what}");
        }
    }
}

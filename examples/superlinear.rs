//! A random search for superlinear inputs: a few atoms (markdown's special
//! characters, block starts, constructs), repeated n and 8n times (about
//! 20 KB and 160 KB), in a random format, read (and with `WRITE=1`, also
//! written back as markdown); an input whose time grows more than 24× is
//! tried at 16n, and printed if that confirms it. Found nine on
//! 2026-11-06 (DESIGN.md, "Linear time, again"); each found input belongs
//! in `tests/common/pathological_cases.rs` once fixed.
//!
//!     cargo run --release --example superlinear [SEED [TRIES]]
//!     WRITE=1 cargo run --release --example superlinear 7 500
//!
//! Timing-based: run it on a quiet machine, and confirm what it prints
//! (`examples/pathological.rs`, or callgrind for where the time goes).
//! One kind of hit is no finding: an output much larger than the input,
//! made of what references copy (bounded: DESIGN.md, deviation 16).
//! Check the output's size before the code.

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
];

const FORMATS: &[&str] = &[
    "commonmark",
    "commonmark_x",
    "gfm",
    "pfm",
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

/// The best of two runs, in seconds.
fn time(input: &str, ext: pandadown::Extensions, write: bool) -> f64 {
    let doc = write.then(|| pandadown::parse(input, ext));
    (0..2)
        .map(|_| {
            let t = Instant::now();
            match &doc {
                Some(d) => {
                    let opts = pandadown::WriteOptions::default();
                    std::hint::black_box(pandadown::to_markdown_with(d, ext, &opts));
                }
                None => {
                    std::hint::black_box(pandadown::to_html(&pandadown::parse(input, ext)));
                }
            }
            t.elapsed().as_secs_f64()
        })
        .fold(f64::MAX, f64::min)
}

fn main() {
    let arg = |i: usize, default: usize| {
        std::env::args()
            .nth(i)
            .and_then(|s| s.parse().ok())
            .unwrap_or(default)
    };
    let (seed, tries) = (arg(1, 1), arg(2, 2000));
    let write = std::env::var_os("WRITE").is_some();
    let mut rng = Rng((seed as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1);
    for _ in 0..tries {
        let a = rng.atom();
        let b = if rng.next().is_multiple_of(2) {
            rng.atom()
        } else {
            String::new()
        };
        let format = FORMATS[rng.next() % FORMATS.len()];
        let ext = pandadown::Extensions::from_format(format).expect("a format");
        let n = (20_000 / (a.len() + b.len())).max(1);
        let make = |k: usize| a.repeat(k * n) + &b.repeat(k * n);
        let t1 = time(&make(1), ext, write);
        let t8 = time(&make(8), ext, write);
        // linear: 8×; quadratic: 64×. Small times are noisy: 3 ms more.
        if t8 > 24.0 * t1 + 0.003 {
            let t16 = time(&make(16), ext, write);
            if t16 > 2.6 * t8 {
                println!("{format:?} A={a:?} B={b:?}: {t1:.4}s -> {t8:.4}s -> {t16:.4}s");
            }
        }
    }
}

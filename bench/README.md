# pandadown against other markdown parsers

```sh
cargo run --release --manifest-path bench/Cargo.toml -- [--size MB] [--runs N] [--only TEXT] [--no-memory] [FILE...]
```

Each parser reads the same text, in CommonMark and in GitHub's flavor
(tables, strikethrough, task lists, footnotes, and bare autolinks where
it has them), to HTML and to its own tree:

| parser | version | HTML | tree |
|---|---|---|---|
| pandadown | this repository | `markdown_to_html` (streamed), `parse` then `to_html` | `parse`: pandoc's AST |
| [pulldown-cmark](https://github.com/pulldown-cmark/pulldown-cmark) | 0.13 | `html::push_html` | its events (no tree) |
| [comrak](https://github.com/kivikakk/comrak) | 0.59 | `markdown_to_html` | `parse_document`: an arena |
| [markdown-rs](https://github.com/wooorm/markdown-rs) | 1.0 | `to_html` | `to_mdast` |
| [markdown-it](https://github.com/markdown-it-rust/markdown-it) | 0.6 | `parse` then `render` | (the same) |

The texts are pandadown's own, so that the benchmark needs nothing
downloaded: `prose` (its README, DESIGN, STATUS and notices) and `spec`
(the CommonMark spec, `tests/data/spec.txt`: dense with markup), each
repeated to `--size` (10 MB by default); or the FILEs given.

**Time** is the median of `--runs` runs after one to warm up (a case
slower than a second: that one run). **Memory** is the peak resident set
of a process that reads the text and runs the case once, less that of
one that only reads the text (Linux only), so no allocator is wrapped
and the benchmark needs no `unsafe` code.

The outputs are not the same: pandadown's HTML is pandoc's and its tree is
pandoc's AST, of owned strings and boxed nodes (what a pandoc filter
gets), where pulldown-cmark borrows from the input and streams. What is
compared is the work of reading the same text.

## Results

2026-11-06: a 4-core cloud VM (x86-64), rustc 1.97, release builds;
10.5 MB of `prose` and 10.7 MB of `spec`; the median of 5 runs (memory:
the prose, CommonMark). markdown-rs is slower than the others by orders
of magnitude on these sizes (below): its rows are from an earlier run
that day, and its `spec` rows of 1.2 MB.

Markdown to HTML:

| parser | prose, CommonMark | prose, GFM | spec, CommonMark | spec, GFM | memory |
|---|--:|--:|--:|--:|--:|
| pulldown-cmark | 74 ms | 78 ms | 54 ms | 58 ms | 27 MB (2.5×) |
| comrak | 192 ms | 276 ms | 195 ms | 262 ms | 102 MB (9.7×) |
| **pandadown**, streamed (`markdown_to_html`) | **249 ms** | **401 ms** | **282 ms** | **340 ms** | **40 MB (3.8×)** |
| **pandadown**, `parse` then `to_html` | 323 ms | 445 ms | 294 ms | 337 ms | 158 MB (15.0×) |
| markdown-it | 453 ms | 534 ms | 389 ms | 411 ms | 198 MB (18.7×) |
| markdown-rs | 56.8 s | 57.0 s | 1.3 s (1.2 MB) | 1.7 s (1.2 MB) | 530 MB (50×) |

Markdown to each one's tree:

| parser | tree | prose, CommonMark | prose, GFM | spec, CommonMark | spec, GFM | memory |
|---|---|--:|--:|--:|--:|--:|
| pulldown-cmark | events, no tree | 64 ms | 64 ms | 39 ms | 40 ms | 15 MB (1.4×) |
| comrak | an arena | 158 ms | 226 ms | 171 ms | 224 ms | 82 MB (7.8×) |
| **pandadown** | **pandoc's AST** | **263 ms** | **373 ms** | **242 ms** | **290 ms** | **158 MB (15.0×)** |
| markdown-rs | mdast | 53.5 s | 54.1 s | 1.6 s (1.2 MB) | 1.5 s (1.2 MB) | 529 MB (50×) |

Again on 2027-01-01, on another machine (Ryzen 9 9950X, rustc 1.100, a
single thread, 10.7 MB): pandadown streamed 135 ms on prose and 136 ms on
the spec in CommonMark, 196 and 157 ms in GFM, in 34 to 58 MB;
pulldown-cmark 30 to 35 ms, comrak 89 to 138 ms: the same ratios.

In short: pulldown-cmark reads 3–6× as fast as pandadown, in less memory;
comrak 1.3–1.5× as fast, in about two and a half times the memory of
pandadown's streamed HTML; markdown-it about 0.7× as fast; markdown-rs much
slower, and superlinear (below).

## Reading the numbers

- Timings on a shared machine vary by 10–20% from run to run; run it
  more than once (`--runs 9`) before reading much into a difference. For
  pandadown's own changes, instruction counts are steadier: `valgrind
  --tool=callgrind target/release/pandadown -f gfm FILE` (DESIGN.md,
  "Performance and memory").
- pulldown-cmark and comrak are faster: pulldown-cmark builds no tree
  and copies no text, and both write CommonMark's HTML, which needs less
  than pandoc's AST (pandoc's `Str` and `Space` per word, its melding
  rules, attributes everywhere). pandadown's aim is pandoc's AST exactly,
  in linear time, and then speed (DESIGN.md).
- markdown-rs is superlinear on these texts: 1 MB of `prose` in 0.3 s,
  2 MB in 1.0 s, 4 MB in 5.0 s, 10.5 MB in 57 s (pandadown, streamed, in
  that run: 27 ms at 1 MB, 111 ms at 4 MB, 296 ms at 10.5 MB). The texts
  are one text repeated, so their reference definitions and headings
  repeat too.

# Contract: percent-encoding

In pfm, a link's destination has some characters percent-encoded, as
pandoc's markdown gives them in the AST.

## What to write

`src/scan.rs`:

```rust
pub fn percent_encode_destination(url: &str) -> String
```

`url` is a destination as read (entities and backslash escapes already
resolved; angle brackets around it gone). The result is the destination
as the AST holds it.

## What the callers rely on

- `src/inline.rs` calls it, in pfm only, on every inline link's and
  image's destination, every reference definition's when used, and every
  autolink's. It must be idempotent on its own output's `%XX` (a `%`
  stays `%`), never panic, and take linear time.

## The behaviour

MANUAL: "Links" (the AST's destinations are pandoc's to show). Observed
(`printf '...' | "$PANDOC" -f markdown -t native`, the targets):

```
[a](<b c>) [d](e"f) [g](h|i) [j](é{k}) [l](%41^`) [m](<n⇥q>)
  "b%20c"  "e%22f"  "h%7Ci"  "\233%7Bk%7D"  "%41%5E%60"  "n%20%20%20%20q"   (the tab was expanded first)
[x]⏎⏎[x]: <y z> "t"⏎          "y%20z" (title "t")
<http://a.b/c|d^e>⏎            "http://a.b/c%7Cd%5Ee"
![i](<a b.png>)⏎               "a%20b.png"
[a](<b NBSP c>) [d](<e IDEOGRAPHIC-SPACE f>) [g](h&quot;i) [j](k\[l\])
  "b%C2%A0c"  "e%E3%80%80f"  "h%22i"  "k%5Bl%5D"
```

So: each whitespace character (Unicode's: a no-break space and an
ideographic space too) and each of `<`, `>`, `|`, `"`, `{`, `}`, `[`,
`]`, `^` and the backtick becomes `%` and two upper-case hexadecimal
digits per byte of its UTF-8; every other character, `%` and non-ASCII
letters included, stays as it is.

(A destination with spaces but no angle brackets is no link in pfm, as in
CommonMark: a decided deviation, `core.md`, "Deviation: spaces without
angle brackets"; not this site's.)

## How to check

- `cargo test --test conformance`: `pfm.core` ("Link destinations",
  "Link destinations, percent-encoded").
- Fresh inputs: `printf '[a](<b\tc>) <http://x/{y}>\n' | PANDOC="$PANDOC" scripts/parse-diff`.

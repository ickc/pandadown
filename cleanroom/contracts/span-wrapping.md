# Contract: span-wrapping

In pfm a span (bracketed, `[text]{attributes}`, or native, `<span ...>`)
whose classes or style say small caps or underline becomes those inlines.

## What to write

`src/inline.rs`:

```rust
fn span_inline(attr: Attr, content: Vec<Inline>) -> Inline
```

`attr` is the span's attributes as read (identifier, classes in order,
key-value pairs in order); `content` its inlines. The result is the inline
that stands for the span.

## What the callers rely on

- The inline parser's builder calls it for every bracketed span and every
  native span, in pfm. It returns exactly one inline. No panic; linear.

## The behaviour

MANUAL: "Extension: bracketed_spans" and "Extension: native_spans"
(Divs and Spans), and "Small caps" / "Underline" under "Inline
formatting". Observed (`printf '...' | "$PANDOC" -f markdown -t native`):

```
[a]{.smallcaps}                                   SmallCaps [ Str "a" ]
[b]{.ul .x}                                       Span ( "" , [ "x" ] , [] ) [ Underline [ Str "b" ] ]
[c]{.underline #i}                                Span ( "i" , [] , [] ) [ Underline [ Str "c" ] ]
<span class="smallcaps underline">d</span>        SmallCaps [ Underline [ Str "d" ] ]
<span class="underline smallcaps">d2</span>       Underline [ SmallCaps [ Str "d2" ] ]
[e]{style="font-variant: small-caps;"}            SmallCaps [ Str "e" ]
[e2]{style="FONT-VARIANT:SMALL-CAPS" k=v}         Span ( "" , [] , [ ( "k" , "v" ) ] ) [ SmallCaps [ Str "e2" ] ]
[e3]{style="font-variant: small-caps; color: red"}
                                                  Span ( "" , [] , [ ( "style" , "font-variant: small-caps; color: red" ) ] ) [ Str "e3" ]
[f]{.x .smallcaps}                                Span ( "" , [ "x" ] , [] ) [ SmallCaps [ Str "f" ] ]
[g]{.smallcaps style="font-variant:small-caps"}   SmallCaps [ SmallCaps [ Str "g" ] ]
[h]{}                                             Span ( "" , [] , [] ) [ Str "h" ]
[i]{.SmallCaps}                                   Span ( "" , [ "SmallCaps" ] , [] ) [ Str "i" ]
```

So: the classes `smallcaps` (→ `SmallCaps`), `ul` and `underline` (→
`Underline`) become inlines around the content, the first such class
outermost, and leave the classes; a `style` attribute that is only
`font-variant: small-caps` (any case, spaces and a final `;` aside) becomes
a `SmallCaps` innermost and leaves the attributes; if anything is left
(an identifier, other classes, other attributes), a `Span` with it holds
the result; if nothing was turned into an inline, the span stays a
`Span` (even with no attributes at all).

## How to check

- `cargo test --test conformance`: `pfm.bracketed_spans` (the case
  "Classes that are inlines"), `pfm.native_spans`.
- Fresh inputs: `printf '[a]{.ul .smallcaps #x}\n' | PANDOC="$PANDOC" scripts/parse-diff`.

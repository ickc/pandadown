# span-wrapping: notes

Command: `printf '%s\n' INPUT | pandoc -f markdown-latex_macros -t native`.

The contract's table re-run: the same. Further experiments:

| input | pandoc |
|---|---|
| `[a]{.smallcaps .smallcaps}` | `SmallCaps [SmallCaps [a]]` (each class wraps) |
| `[a]{.ul .underline}` | `Underline [Underline [a]]` |
| `[a]{style="font-variant:small-caps;" .ul}` | `Underline [SmallCaps [a]]` (the style innermost) |
| `[]{.smallcaps}` | `SmallCaps []` |
| `[a]{style="font-variant:small-caps" k=v style="color:red"}` | `Span ("",[],[k=v]) [SmallCaps [a]]`: the first `style` decides, then every `style` goes |
| `[a]{style="color:red" style="font-variant:small-caps"}` | `Span` with both styles: only the first is looked at |
| `[a]{Style="font-variant:small-caps"}` | a `Span`: the key is `style` exactly |

The style's text: `font-variant :small-caps`, `font-variant:  small-caps`,
a tab after `:` or before `:`, `font-variant: small-caps;;`,
`;font-variant:small-caps`, `  font-variant : small-caps ;  `,
`font-variant: small-caps; ;`, `font-variant:Small-Caps` are small caps.
Not: `fontvariant:...`, `font-variant:smallcaps`, `...small caps`,
`...small-caps !important`, `...small-caps;x`, `...small-caps; x:y`,
`...small-caps; :`, `font-variant:: small-caps`, `...small-caps:x`,
`;;`, two `font-variant:small-caps` declarations, and any newline,
no-break space or ideographic space around the parts
(`font-variant\n:small-caps`, `font-variant&#160;: ...`).

So: split on `;`, trim spaces and tabs (only), drop empty pieces; exactly
one piece must be left, of exactly two parts around `:`, trimmed, equal
to `font-variant` and `small-caps` ignoring ASCII case.

Checked with `scripts/parse-diff` on the native-span inputs above: the
same. (Bracketed spans needed pfm-attributes, then a stub; rechecked with
it later: see that site's notes.)

## Bracketed spans (after pfm-attributes)

`scripts/parse-diff` on the contract's table (bracketed forms) and the
cases above: the same, but three that come from `attrs::add_to_attr`
(kept), which merges repeated classes and keys before this site sees
them: `[a]{.smallcaps .smallcaps}` (pandoc: two `SmallCaps`; here one),
`[a]{style="font-variant:small-caps" k=v style="color:red"}` and
`[a]{style="color:red" style="font-variant:small-caps"}` (pandoc keeps
both `style`s; here the last only, so the first case becomes a span
with `style=color:red` and the second small caps).

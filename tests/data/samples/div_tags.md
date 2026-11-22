# Div tags with markdown next to them

Open question 7 (DESIGN.md): pandoc's markdown reads the markdown inside
`<div>` tags; CommonMark (and pfm) take everything from `<div>` to the
next blank line as raw HTML.

## Tag, then markdown on the next line

<div class="note">
Some *emphasis* and a [link](https://example.com).
</div>

## Tag and markdown separated by blank lines

<div class="note">

Some *emphasis* and a [link](https://example.com).

</div>

## Nested, no blank lines

<div class="outer">
<div class="inner">
- a list
- of two
</div>
</div>

## Closing tag right after a paragraph

<div class="warning">

A paragraph that ends at the tag.
</div>

## Markdown on the tag's line

<div class="tip">**Bold** on the tag's line</div>

## An unmatched open tag

<div class="open">

Text after a div that never closes.

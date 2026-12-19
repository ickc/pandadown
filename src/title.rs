//! pfm's `pandoc_title_block`: `%` lines at the very top, the title, the
//! authors (separated by `;` or line endings) and the date, as metadata.
//! The spec is `tests/data/pandoc/pandoc_title_block.md`.

use std::collections::HashMap;

use panir::{Inline, Meta, MetaValue};

use crate::builder::Inlines;
use crate::ext::Extensions;
use crate::inline;

/// The title block at the start of `s`: its metadata, and where the
/// document goes on.
///
/// The clean room's site `title-block`: cleanroom/contracts/title-block.md.
pub(crate) fn title_block(s: &str, ext: Extensions) -> Option<(Meta, usize)> {
    if !s.starts_with('%') {
        return None;
    }
    // up to three fields: a `%` line and the lines after it that begin with
    // a space (and are not blank), joined with their line endings
    let mut fields: Vec<String> = Vec::new();
    let mut pos = 0;
    while pos < s.len() {
        let end = s[pos..].find('\n').map_or(s.len(), |k| pos + k);
        let line = &s[pos..end];
        let next = (end + 1).min(s.len());
        if let Some(rest) = line.strip_prefix('%')
            && fields.len() < 3
        {
            fields.push(rest.to_string());
        } else if line.starts_with(' ')
            && !is_blank(line)
            && let Some(field) = fields.last_mut()
        {
            field.push('\n');
            field.push_str(line);
        } else {
            break;
        }
        pos = next;
    }
    // then the blank lines after it
    while pos < s.len() {
        let end = s[pos..].find('\n').map_or(s.len(), |k| pos + k);
        if !is_blank(&s[pos..end]) {
            break;
        }
        pos = (end + 1).min(s.len());
    }
    let mut fields = fields.into_iter();
    // an empty title or date is none; an empty author line is one author
    let title = fields.next().filter(|t| !t.trim().is_empty());
    let authors = fields.next();
    let date = fields.next().filter(|t| !t.trim().is_empty());
    // in pandoc's order (its metadata keeps its order since pandoc 3.15):
    // date, author, title
    let mut meta = Meta::new();
    if let Some(date) = date {
        meta.insert("date".into(), MetaValue::MetaInlines(inlines(&date, ext)));
    }
    if let Some(authors) = authors {
        let authors = split_authors(inlines(&authors, ext));
        meta.insert(
            "author".into(),
            MetaValue::MetaList(authors.into_iter().map(MetaValue::MetaInlines).collect()),
        );
    }
    if let Some(title) = title {
        meta.insert("title".into(), MetaValue::MetaInlines(inlines(&title, ext)));
    }
    Some((meta, pos))
}

fn is_blank(line: &str) -> bool {
    line.bytes().all(|b| b == b' ' || b == b'\t')
}

/// A field's text as inlines, without the spaces and line endings at its
/// ends. It is read before the body, so it knows no reference, note or
/// example of it.
fn inlines(text: &str, ext: Extensions) -> Vec<Inline> {
    let mut text = text.trim_matches([' ', '\t', '\n']).to_string();
    // a backslash at the end is a backslash, not a hard break (pandoc's
    // reading): escaped, if it is not already
    let backslashes = text.len() - text.trim_end_matches('\\').len();
    if backslashes % 2 == 1 {
        text.push('\\');
    }
    let refmap = HashMap::new();
    let examples = HashMap::new();
    let expansion = inline::Expansion::new(text.len());
    let ctx = inline::Ctx {
        ext,
        refmap: &refmap,
        footnote: &|_| None,
        rebase: None,
        line: 0,
        examples: &examples,
        expansion: &expansion,
    };
    inline::parse_inlines(&text, &ctx)
}

/// The authors in the author field's inlines: separated by a `;` or a line
/// ending that is not inside another inline (`*A; B*`, `` `a;b` ``, a link
/// or a note across them is one author, as pandoc reads them), the spaces
/// and line endings after a `;` skipped. A `;` always begins one more
/// author, even an empty one (`A;` is two). (Not as pandoc: a `;` written
/// `\;` or as an entity separates here; and a hard break made with a
/// backslash ends no author.)
fn split_authors(xs: Vec<Inline>) -> Vec<Vec<Inline>> {
    let mut authors = Vec::new();
    let mut cur = Inlines::new();
    // after a separator: the spaces (and, after a `;`, line endings) that
    // begin the next author are skipped
    let mut skip_breaks = false;
    for x in xs {
        match x {
            Inline::Space => {
                if !cur.0.is_empty() {
                    cur.push(Inline::Space);
                }
            }
            Inline::SoftBreak if skip_breaks && cur.0.is_empty() => {}
            Inline::SoftBreak => {
                authors.push(finish(std::mem::take(&mut cur)));
                skip_breaks = false;
            }
            Inline::Str(s) if s.contains(';') => {
                let mut parts = s.split(';');
                cur.push_str(parts.next().unwrap_or(""));
                for part in parts {
                    authors.push(finish(std::mem::take(&mut cur)));
                    cur.push_str(part);
                    skip_breaks = part.is_empty();
                }
            }
            x => {
                cur.push(x);
                skip_breaks = false;
            }
        }
    }
    authors.push(finish(cur));
    authors
}

/// An author's inlines, without a space at the end.
fn finish(cur: Inlines) -> Vec<Inline> {
    let mut xs = cur.into_vec();
    while matches!(xs.last(), Some(Inline::Space | Inline::SoftBreak)) {
        xs.pop();
    }
    xs
}

/// MultiMarkdown's title block (`mmd_title_block`): `Key: value` lines at
/// the very top (a value may go on, on lines that begin with a space),
/// then a blank line. Keys are lowercased, without spaces; values are
/// text, as metadata.
pub(crate) fn mmd_title_block(s: &str) -> Option<(Meta, usize)> {
    let mut meta = Meta::new();
    let mut pos = 0;
    let mut first = true;
    loop {
        let rest = &s[pos..];
        if rest.is_empty() || rest.starts_with('\n') {
            break;
        }
        let colon = rest.find(':')?;
        let key = &rest[..colon];
        if key.is_empty()
            || !key
                .chars()
                .all(|c| c.is_alphanumeric() || "_- ".contains(c))
        {
            return None;
        }
        // the value: to a line ending before a blank line or a line that
        // begins with something other than a space
        let mut end = colon + 1;
        loop {
            match rest[end..].find('\n') {
                None => {
                    end = rest.len();
                    break;
                }
                Some(k) => {
                    end += k;
                    let next = &rest[end + 1..];
                    let next_line = next.lines().next().unwrap_or("");
                    if next.is_empty()
                        || next_line.trim_matches([' ', '\t', '\n', '\r']).is_empty()
                        || !next.starts_with([' ', '\t'])
                    {
                        break;
                    }
                    end += 1;
                }
            }
        }
        let value = rest[colon + 1..end].trim_matches([' ', '\t', '\n', '\r']);
        if first && value.is_empty() {
            return None;
        }
        first = false;
        let mut ils = Vec::new();
        crate::builder::text_pieces(&mut ils, value);
        let key: String = key.to_lowercase().split_whitespace().collect();
        meta.insert(key.into(), MetaValue::MetaInlines(ils));
        pos += (end + 1).min(rest.len());
    }
    // a blank line after it (or the end)
    if meta.is_empty() {
        return None;
    }
    while s[pos..].starts_with('\n') {
        pos += 1;
    }
    Some((meta, pos))
}

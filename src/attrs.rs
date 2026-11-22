//! Attributes: `{#id .class key=value}` (the `attributes` extension, and
//! fenced divs, bracketed spans, headings, code blocks), and
//! `{=format}` (`raw_attribute`).

use panir::Attr;

use crate::scan::{self, CharClass, char_class};

/// Attributes as parsed, in order: `("id", v)`, `("class", v)` or
/// `(key, value)`.
pub(crate) type Attributes = Vec<(String, String)>;

fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

fn skip_ws(s: &[u8], mut i: usize) -> usize {
    while i < s.len() && is_ws(s[i]) {
        i += 1;
    }
    i
}

/// The end of the run of word characters (letters, numbers, marks) at `i`.
fn word_end(s: &str, i: usize) -> usize {
    let mut j = i;
    for c in s[i..].chars() {
        if char_class(Some(c)) != CharClass::Word {
            break;
        }
        j += c.len_utf8();
    }
    j
}

/// One `{...}` group at `s[i]` (`{`): its attributes and end. In pfm
/// (`pfm`), `{}` is one too, and a class starts with a letter (pandoc's
/// markdown).
fn parse_group(s: &str, i: usize, pfm: bool) -> Option<(Attributes, usize)> {
    let b = s.as_bytes();
    if b.get(i) != Some(&b'{') {
        return None;
    }
    let mut j = skip_ws(b, i + 1);
    if pfm && b.get(j) == Some(&b'}') {
        return Some((Vec::new(), j + 1));
    }
    let mut out = Vec::new();
    loop {
        let (a, end) = match pfm {
            true => pfm_attribute(s, j)?,
            false => parse_attribute(s, j)?,
        };
        out.push(a);
        j = end;
        let k = skip_ws(b, j);
        if b.get(k) == Some(&b'}') {
            return Some((out, k + 1));
        }
        if k == j {
            return None; // attributes are separated by whitespace
        }
        j = k;
    }
}

/// Attributes at `s[i]`: one or more `{...}` groups, back to back (in
/// pfm, `pfm`, a group may be empty).
pub(crate) fn parse_attributes(s: &str, i: usize, pfm: bool) -> Option<(Attributes, usize)> {
    let (mut attrs, mut end) = parse_group(s, i, pfm)?;
    while let Some((more, e)) = parse_group(s, end, pfm) {
        attrs.extend(more);
        end = e;
    }
    Some((attrs, end))
}

/// One attribute at `s[i]`, as CommonMark's attributes extension reads it:
/// `#id`, `.class` or `key=value`; the pair and its end.
fn parse_attribute(s: &str, i: usize) -> Option<((String, String), usize)> {
    let b = s.as_bytes();
    match *b.get(i)? {
        b'#' => id_attribute(s, i),
        b'.' => {
            let mut j = i + 1;
            loop {
                let w = word_end(s, j);
                if w > j {
                    j = w;
                } else if matches!(b.get(j), Some(b'-' | b'_')) {
                    j += 1;
                } else {
                    break;
                }
            }
            if j == i + 1 {
                return None;
            }
            Some((("class".into(), scan::unescape_entities(&s[i + 1..j])), j))
        }
        _ => {
            let name_end = attribute_name_end(s, i)?;
            if b.get(name_end) != Some(&b'=') {
                return None;
            }
            let v = name_end + 1;
            if let Some(&q @ b'"') = b.get(v) {
                let close = b[v + 1..].iter().position(|&c| c == q)? + v + 1;
                let val = scan::unescape_entities(&s[v + 1..close]);
                return Some(((s[i..name_end].to_owned(), val), close + 1));
            }
            let mut e = v;
            while e < b.len()
                && !matches!(
                    b[e],
                    b' ' | b'\t' | b'\n' | b'\r' | b'<' | b'>' | b'=' | b'`' | b'\'' | b'"' | b'}'
                )
            {
                e += 1;
            }
            if e == v {
                return None;
            }
            Some((
                (s[i..name_end].to_owned(), scan::unescape_entities(&s[v..e])),
                e,
            ))
        }
    }
}

/// `#id` at `s[i]`: word characters and `-_:.`, entities read.
fn id_attribute(s: &str, i: usize) -> Option<((String, String), usize)> {
    let b = s.as_bytes();
    let mut j = i + 1;
    loop {
        let w = word_end(s, j);
        if w > j {
            j = w;
        } else if matches!(b.get(j), Some(b'-' | b'_' | b':' | b'.')) {
            j += 1;
        } else {
            break;
        }
    }
    if j == i + 1 {
        return None;
    }
    Some((("id".into(), scan::unescape_entities(&s[i + 1..j])), j))
}

/// One attribute at `s[i]` as pfm reads it: `("id", v)`, `("class", v)` or
/// `(key, value)`, and where it ends; None if there is none at `i`.
///
/// The clean room's site `pfm-attributes`: cleanroom/contracts/pfm-attributes.md.
fn pfm_attribute(s: &str, i: usize) -> Option<((String, String), usize)> {
    let b = s.as_bytes();
    // a name: letters and digits of any script (Haskell's isAlphaNum, not
    // marks) and `-_:.`; a class's and a key's begin with a letter
    let name_end = |j: usize| {
        let mut e = j;
        for c in s[j..].chars() {
            if !(scan::is_alnum(c) || matches!(c, '-' | '_' | ':' | '.')) {
                break;
            }
            e += c.len_utf8();
        }
        e
    };
    let letter_at = |j: usize| {
        s[j..]
            .chars()
            .next()
            .is_some_and(|c| scan::is_alnum(c) && !c.is_numeric())
    };
    match *b.get(i)? {
        b'#' => {
            let e = name_end(i + 1);
            (e > i + 1).then(|| (("id".into(), s[i + 1..e].to_owned()), e))
        }
        b'.' if letter_at(i + 1) => {
            let e = name_end(i + 1);
            Some((("class".into(), s[i + 1..e].to_owned()), e))
        }
        // (`-x` is none: the group then needs whitespace or `}` after `-`)
        b'-' => Some((("class".into(), "unnumbered".into()), i + 1)),
        _ if letter_at(i) => {
            let e = name_end(i);
            if b.get(e) != Some(&b'=') {
                return None;
            }
            let key = s[i..e].to_owned();
            let v = e + 1;
            // a quoted value, else (an unclosed quote, one followed by
            // whitespace) a bare one, from the quote on
            let (value, end) = match b.get(v) {
                Some(&q @ (b'"' | b'\'')) => {
                    quoted_value(s, v + 1, q).unwrap_or_else(|| attribute_value(s, v, None))
                }
                _ => attribute_value(s, v, None),
            };
            Some(((key, value), end))
        }
        _ => None,
    }
}

/// A value in quotes `q`, its text from `s[i]` on: not beginning with
/// whitespace, and closed before a blank line; its text and the end after
/// the closing quote.
fn quoted_value(s: &str, i: usize, q: u8) -> Option<(String, usize)> {
    if matches!(
        s.as_bytes().get(i),
        None | Some(b' ' | b'\t' | b'\n' | b'\r')
    ) {
        return None;
    }
    let (value, end) = attribute_value(s, i, Some(q));
    (s.as_bytes().get(end) == Some(&q)).then_some((value, end + 1))
}

/// An attribute's value from `s[i]` on: in quotes `quote` (to the closing
/// quote, which is not read: the end is at it, or wherever the value
/// failed), or bare (`None`: to whitespace or `}`). A backslash escapes
/// ASCII punctuation and a space, and stays before anything else;
/// entities are read (in a bare value too, as CommonMark's attributes
/// read them: pandoc reads none there, a decided deviation); in quotes a
/// line ending is a space, and a blank line ends the value (unclosed).
fn attribute_value(s: &str, i: usize, quote: Option<u8>) -> (String, usize) {
    let b = s.as_bytes();
    let mut out = String::new();
    let mut j = i;
    while j < b.len() {
        match (b[j], quote) {
            (c, Some(q)) if c == q => break,
            (b' ' | b'\t' | b'\n' | b'\r' | b'}', None) => break,
            (b'\n', Some(_)) => {
                // (a blank line: no closing quote is looked for after it)
                let k = j
                    + 1
                    + b[j + 1..]
                        .iter()
                        .take_while(|&&c| c == b' ' || c == b'\t')
                        .count();
                if matches!(b.get(k), None | Some(b'\n')) {
                    return (out, k);
                }
                out.push(' ');
                j += 1;
            }
            (b'\\', _) => match b.get(j + 1) {
                Some(&c) if c.is_ascii_punctuation() || c == b' ' => {
                    out.push(char::from(c));
                    j += 2;
                }
                _ => {
                    out.push('\\');
                    j += 1;
                }
            },
            (b'&', _) => match scan::scan_entity(b, j) {
                Some((text, len)) => {
                    out.push_str(&text);
                    j += len;
                }
                None => {
                    out.push('&');
                    j += 1;
                }
            },
            _ => {
                let c = s[j..].chars().next().expect("a character at a boundary");
                out.push(c);
                j += c.len_utf8();
            }
        }
    }
    (out, j)
}

/// An HTML attribute name (as commonmark-hs reads one) at `i`: its end.
fn attribute_name_end(s: &str, i: usize) -> Option<usize> {
    let b = s.as_bytes();
    let first = *b.get(i)?;
    let mut j;
    if first == b'_' || first == b':' {
        j = i + 1;
    } else if first.is_ascii_alphabetic() {
        // a whole word token, which must be ASCII
        let w = word_end(s, i);
        if !s[i..w].is_ascii() {
            return None;
        }
        j = w;
    } else {
        return None;
    }
    loop {
        let w = word_end(s, j);
        if w > j {
            if !s[j..w].is_ascii() {
                break;
            }
            j = w;
        } else if matches!(b.get(j), Some(b'_' | b'-' | b'.' | b':')) {
            j += 1;
        } else {
            break;
        }
    }
    Some(j)
}

/// `{=format}` at `s[i]`: the format and the end.
pub(crate) fn parse_raw_attribute(s: &str, i: usize) -> Option<(String, usize)> {
    let b = s.as_bytes();
    if b.get(i) != Some(&b'{') {
        return None;
    }
    let j = skip_ws(b, i + 1);
    if b.get(j) != Some(&b'=') {
        return None;
    }
    let w = word_end(s, j + 1);
    if w == j + 1 {
        return None;
    }
    let k = skip_ws(b, w);
    if b.get(k) != Some(&b'}') {
        return None;
    }
    Some((s[j + 1..w].to_owned(), k + 1))
}

/// Add attributes to an `Attr`, as commonmark-pandoc's `addToPandocAttr`:
/// the first id wins, classes and keys are added once each, in order
/// (before the `Attr`'s own; of a name given twice, the last counts).
pub(crate) fn add_to_attr(attrs: &Attributes, mut attr: Attr) -> Attr {
    let old_classes = std::mem::take(&mut attr.classes);
    let old_keys = std::mem::take(&mut attr.attributes);
    // the new ones, last first
    let mut classes = Vec::new();
    let mut keys = Vec::new();
    {
        let mut seen_classes = Seen::new(old_classes.iter().map(|c| &**c));
        let mut seen_keys = Seen::new(old_keys.iter().map(|(k, _)| &**k));
        for (k, v) in attrs.iter().rev() {
            match k.as_str() {
                "id" => attr.identifier = v.clone().into(),
                // (`class="a b"` is two)
                "class" => {
                    for c in v.split_whitespace().rev() {
                        if seen_classes.insert(c) {
                            classes.push(c.into());
                        }
                    }
                }
                _ => {
                    if seen_keys.insert(k) {
                        keys.push((k.clone().into(), v.clone().into()));
                    }
                }
            }
        }
    }
    classes.reverse();
    classes.extend(old_classes);
    attr.classes = classes;
    keys.reverse();
    keys.extend(old_keys);
    attr.attributes = keys;
    attr
}

/// The names seen so far: looked through while few (attributes are), a
/// set past that (a line may hold thousands of classes).
struct Seen<'a> {
    few: Vec<&'a str>,
    many: Option<std::collections::HashSet<&'a str>>,
}

impl<'a> Seen<'a> {
    fn new(names: impl Iterator<Item = &'a str>) -> Self {
        let mut seen = Seen {
            few: Vec::new(),
            many: None,
        };
        for n in names {
            seen.insert(n);
        }
        seen
    }

    /// Is the name new?
    fn insert(&mut self, name: &'a str) -> bool {
        if let Some(set) = &mut self.many {
            return set.insert(name);
        }
        if self.few.contains(&name) {
            return false;
        }
        self.few.push(name);
        if self.few.len() > 16 {
            self.many = Some(self.few.drain(..).collect());
        }
        true
    }
}

pub(crate) fn to_attr(attrs: &Attributes) -> Attr {
    add_to_attr(attrs, Attr::default())
}

/// An HTML open tag's name (lowercase) and its attributes, as pandoc makes
/// them an `Attr` (native_divs, native_spans): `id`, `class` split at
/// whitespace, the rest in order; values with entities decoded. The tag is
/// one CommonMark accepts as an open tag.
pub(crate) fn html_open_tag(tag: &str) -> (String, Attr) {
    let b = tag.as_bytes();
    let mut i = 1;
    while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'-') {
        i += 1;
    }
    let name = tag[1..i].to_ascii_lowercase();
    let mut attr = Attr::default();
    loop {
        i = skip_ws(b, i);
        let start = i;
        while i < b.len()
            && (b[i].is_ascii_alphanumeric() || matches!(b[i], b'_' | b'.' | b':' | b'-'))
        {
            i += 1;
        }
        if i == start {
            break;
        }
        let key = tag[start..i].to_ascii_lowercase();
        let mut value = String::new();
        let j = skip_ws(b, i);
        if b.get(j) == Some(&b'=') {
            let k = skip_ws(b, j + 1);
            let (vs, ve, end) = match b.get(k) {
                Some(&q @ (b'"' | b'\'')) => {
                    let e = k + 1 + tag[k + 1..].find(q as char).unwrap_or(tag.len() - k - 1);
                    (k + 1, e, e + 1)
                }
                _ => {
                    let mut e = k;
                    while e < b.len()
                        && !is_ws(b[e])
                        && !matches!(b[e], b'>' | b'"' | b'\'' | b'=' | b'<' | b'`')
                    {
                        e += 1;
                    }
                    (k, e, e)
                }
            };
            value = scan::unescape_entities(&tag[vs..ve.min(tag.len())]);
            i = end;
        }
        match key.as_str() {
            "id" => attr.identifier = value.into(),
            "class" => attr
                .classes
                .extend(value.split_whitespace().map(Into::into)),
            _ => attr.attributes.push((key.into(), value.into())),
        }
    }
    (name, attr)
}

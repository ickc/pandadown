//! Scanners shared by the block and inline parsers: each looks at a byte
//! string from a position and says how much of it is a given construct.

use crate::entities::ENTITIES;
use crate::unicode;

#[inline]
pub(crate) fn is_ascii_punct(b: u8) -> bool {
    b.is_ascii_punctuation()
}

#[inline]
pub(crate) fn is_space_or_tab(b: u8) -> bool {
    b == b' ' || b == b'\t'
}

fn in_ranges(table: &[(u32, u32)], c: u32) -> bool {
    table
        .binary_search_by(|&(lo, hi)| {
            if hi < c {
                std::cmp::Ordering::Less
            } else if lo > c {
                std::cmp::Ordering::Greater
            } else {
                std::cmp::Ordering::Equal
            }
        })
        .is_ok()
}

/// How commonmark-hs's tokenizer classes a character: whitespace, a word
/// character, or (everything else) punctuation.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum CharClass {
    Space,
    Word,
    Punct,
}

pub(crate) fn char_class(c: Option<char>) -> CharClass {
    let Some(c) = c else {
        return CharClass::Space;
    };
    if c.is_ascii() {
        if c.is_ascii_alphanumeric() {
            CharClass::Word
        } else if matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c') {
            CharClass::Space
        } else {
            CharClass::Punct
        }
    } else if c == '\u{a0}' || in_ranges(unicode::SPACE, c as u32) {
        CharClass::Space
    } else if in_ranges(unicode::WORD, c as u32) {
        CharClass::Word
    } else {
        CharClass::Punct
    }
}

/// A character's class for a delimiter run's flanking, as CommonMark
/// defines them: Unicode whitespace is Zs, tab, line feed, form feed and
/// carriage return (and the text's ends); Unicode punctuation is the
/// general categories P and S; anything else (`Word` here: letters, but
/// also controls, format characters such as a zero-width joiner,
/// private-use characters) is neither. commonmark-hs takes all that is
/// no letter, digit, mark or space for punctuation: a deviation.
pub(crate) fn flank_class(c: Option<char>) -> CharClass {
    let Some(c) = c else {
        return CharClass::Space;
    };
    if c.is_ascii() {
        if matches!(c, ' ' | '\t' | '\n' | '\r' | '\x0c') {
            CharClass::Space
        } else if c.is_ascii_punctuation() {
            CharClass::Punct
        } else {
            CharClass::Word
        }
    } else if in_ranges(unicode::SPACE, c as u32) {
        CharClass::Space
    } else if in_ranges(unicode::PUNCT, c as u32) {
        CharClass::Punct
    } else {
        CharClass::Word
    }
}

/// Is `c` a letter or a digit in Haskell's sense (`isAlphaNum`: general
/// categories L and N, not marks)? (`CharClass::Word` takes marks too.)
pub(crate) fn is_alnum(c: char) -> bool {
    c.is_ascii_alphanumeric()
        || !c.is_ascii()
            && char_class(Some(c)) == CharClass::Word
            && !unicode_normalization::char::is_combining_mark(c)
}

/// Is `c` a Unicode whitespace character in Haskell's sense (`isSpace`)?
pub(crate) fn is_unicode_space(c: char) -> bool {
    char_class(Some(c)) == CharClass::Space
}

/// Look up a named entity (without `&` and `;`).
pub(crate) fn lookup_entity(name: &str) -> Option<&'static str> {
    ENTITIES
        .binary_search_by(|(n, _)| n.as_bytes().cmp(name.as_bytes()))
        .ok()
        .map(|i| ENTITIES[i].1)
}

/// An entity or numeric character reference at `s[i]` (which is `&`):
/// the text it stands for and its length.
pub(crate) fn scan_entity(s: &[u8], i: usize) -> Option<(String, usize)> {
    debug_assert_eq!(s[i], b'&');
    let rest = &s[i + 1..];
    if rest.first() == Some(&b'#') {
        let (hex, digits_start) = match rest.get(1) {
            Some(b'x' | b'X') => (true, 2),
            _ => (false, 1),
        };
        let max = if hex { 6 } else { 7 };
        let mut j = digits_start;
        let mut v: u32 = 0;
        while j < rest.len() && j - digits_start < max {
            let d = match (hex, rest[j]) {
                (_, b @ b'0'..=b'9') => (b - b'0') as u32,
                (true, b @ b'a'..=b'f') => (b - b'a' + 10) as u32,
                (true, b @ b'A'..=b'F') => (b - b'A' + 10) as u32,
                _ => break,
            };
            v = v * if hex { 16 } else { 10 } + d;
            j += 1;
        }
        if j == digits_start || rest.get(j) != Some(&b';') {
            return None;
        }
        let c = if v == 0 {
            '\u{FFFD}'
        } else {
            char::from_u32(v).unwrap_or('\u{FFFD}')
        };
        return Some((c.to_string(), j + 2));
    }
    let mut j = 0;
    while j < rest.len() && j < 32 && rest[j].is_ascii_alphanumeric() {
        j += 1;
    }
    if j == 0 || rest.get(j) != Some(&b';') {
        return None;
    }
    let name = std::str::from_utf8(&rest[..j]).ok()?;
    lookup_entity(name).map(|v| (v.to_owned(), j + 2))
}

/// Resolve backslash escapes and entities (in link destinations, titles,
/// info strings).
pub(crate) fn unescape(s: &str) -> String {
    let b = s.as_bytes();
    if !b.iter().any(|&c| c == b'\\' || c == b'&') {
        return s.to_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let mut start = 0;
    while i < b.len() {
        match b[i] {
            b'\\' if i + 1 < b.len() && is_ascii_punct(b[i + 1]) => {
                out.push_str(&s[start..i]);
                i += 1;
                start = i;
                i += 1;
            }
            b'&' => {
                if let Some((t, n)) = scan_entity(b, i) {
                    out.push_str(&s[start..i]);
                    out.push_str(&t);
                    i += n;
                    start = i;
                } else {
                    i += 1;
                }
            }
            _ => i += 1,
        }
    }
    out.push_str(&s[start..]);
    out
}

/// A link title's text: backslash escapes and entities resolved; in
/// pandoc's markdown (`md`), a line ending with the spaces and tabs
/// around it is one space (CommonMark keeps the line ending).
pub(crate) fn title_text(raw: &str, md: bool) -> String {
    let t = unescape(raw);
    if !md || !t.contains('\n') {
        return t;
    }
    let mut out = String::with_capacity(t.len());
    for (i, line) in t.split('\n').enumerate() {
        if i > 0 {
            while out.ends_with([' ', '\t', '\r']) {
                out.pop();
            }
            out.push(' ');
        }
        out.push_str(if i > 0 {
            line.trim_start_matches([' ', '\t'])
        } else {
            line
        });
    }
    out
}

/// A link label normalized for matching: case folded, internal whitespace
/// collapsed, trimmed.
pub(crate) fn normalize_label(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut space = false;
    for w in s.split([' ', '\t', '\n', '\r']) {
        if w.is_empty() {
            continue;
        }
        if space {
            out.push(' ');
        }
        case_fold(w, &mut out);
        space = true;
    }
    out
}

/// Unicode's full case folding ("perform the Unicode case fold", the spec
/// says of labels; commonmark-hs's `toCaseFold`): `ẞ` and `ß` are `ss`,
/// and a dotless `ı` is not `I` (as it is to the lowercase of the
/// uppercase, which commonmark.js takes).
fn case_fold(s: &str, out: &mut String) {
    for c in s.chars() {
        if c.is_ascii() {
            out.push(c.to_ascii_lowercase());
            continue;
        }
        match unicode::CASE_FOLD.binary_search_by_key(&(c as u32), |e| e.0) {
            Ok(k) => out.push_str(unicode::CASE_FOLD[k].1),
            Err(_) => out.push(c),
        }
    }
}

// ---------------------------------------------------------------- links

/// A link destination at `s[i..]`: `(destination text, end)`. The text is
/// raw (escapes not yet resolved).
pub(crate) fn scan_link_destination(s: &[u8], i: usize) -> Option<(usize, usize, usize)> {
    // returns (content start, content end, end)
    if s.get(i) == Some(&b'<') {
        let mut j = i + 1;
        while j < s.len() {
            match s[j] {
                b'>' => return Some((i + 1, j, j + 1)),
                b'<' | b'\n' | b'\r' => return None,
                b'\\' if j + 1 < s.len() && is_ascii_punct(s[j + 1]) => j += 2,
                _ => j += 1,
            }
        }
        None
    } else {
        let mut depth = 0usize;
        let mut j = i;
        while j < s.len() {
            let c = s[j];
            if c == b'\\' && j + 1 < s.len() && is_ascii_punct(s[j + 1]) {
                j += 2;
                continue;
            }
            if c == b'(' {
                depth += 1;
                if depth > 32 {
                    return None;
                }
            } else if c == b')' {
                if depth == 0 {
                    break;
                }
                depth -= 1;
            } else if c <= b' ' || c == 0x7f {
                break;
            }
            j += 1;
        }
        if j == i || depth != 0 {
            return None;
        }
        Some((i, j, j))
    }
}

/// A link title at `s[i..]`: `(content start, content end, end)`.
pub(crate) fn scan_link_title(s: &[u8], i: usize) -> Option<(usize, usize, usize)> {
    let open = *s.get(i)?;
    let close = match open {
        b'"' => b'"',
        b'\'' => b'\'',
        b'(' => b')',
        _ => return None,
    };
    let mut j = i + 1;
    while j < s.len() {
        let c = s[j];
        if c == b'\\' && j + 1 < s.len() && is_ascii_punct(s[j + 1]) {
            j += 2;
            continue;
        }
        if c == close {
            return Some((i + 1, j, j + 1));
        }
        if open == b'(' && c == b'(' {
            return None;
        }
        // a blank line ends the title
        if c == b'\n' || c == b'\r' {
            let mut k = j + 1;
            if c == b'\r' && s.get(k) == Some(&b'\n') {
                k += 1;
            }
            while k < s.len() && is_space_or_tab(s[k]) {
                k += 1;
            }
            if k >= s.len() || s[k] == b'\n' || s[k] == b'\r' {
                return None;
            }
        }
        j += 1;
    }
    None
}

/// A link label `[...]` at `s[i..]`: `(content start, content end, end)`.
pub(crate) fn scan_link_label(s: &[u8], i: usize) -> Option<(usize, usize, usize)> {
    if s.get(i) != Some(&b'[') {
        return None;
    }
    let mut j = i + 1;
    // "at most 999 characters inside the square brackets": characters,
    // not bytes
    let mut chars = 0;
    while j < s.len() {
        match s[j] {
            b']' => return Some((i + 1, j, j + 1)),
            b'[' => return None,
            b'\\' if j + 1 < s.len() && is_ascii_punct(s[j + 1]) => {
                j += 2;
                chars += 2;
            }
            c => {
                j += 1;
                chars += usize::from(c & 0xC0 != 0x80);
            }
        }
        if chars > MAX_LABEL_CHARS {
            return None;
        }
    }
    None
}

/// The most characters a link label holds (the spec's limit).
pub(crate) const MAX_LABEL_CHARS: usize = 999;

/// Is `s` too long for a link label? (Its bytes are counted first: most
/// text is short.)
pub(crate) fn label_too_long(s: &str) -> bool {
    s.len() > MAX_LABEL_CHARS
        && (s.len() > 4 * MAX_LABEL_CHARS || s.chars().count() > MAX_LABEL_CHARS)
}

/// Skip spaces, tabs and at most one line ending.
pub(crate) fn skip_spaces_one_newline(s: &[u8], mut i: usize) -> usize {
    while i < s.len() && is_space_or_tab(s[i]) {
        i += 1;
    }
    if i < s.len() && (s[i] == b'\n' || s[i] == b'\r') {
        if s[i] == b'\r' && s.get(i + 1) == Some(&b'\n') {
            i += 1;
        }
        i += 1;
        while i < s.len() && is_space_or_tab(s[i]) {
            i += 1;
        }
    }
    i
}

// ----------------------------------------------------------------- html

/// Whitespace in an HTML tag: "spaces, tabs, and up to one line ending"
/// (no form feed: the spec's tags are not HTML's).
fn is_ws(b: u8) -> bool {
    matches!(b, b' ' | b'\t' | b'\n' | b'\r')
}

/// A tag name at `s[i..]`: its end.
fn scan_tag_name(s: &[u8], i: usize) -> Option<usize> {
    if !s.get(i)?.is_ascii_alphabetic() {
        return None;
    }
    let mut j = i + 1;
    while j < s.len() && (s[j].is_ascii_alphanumeric() || s[j] == b'-') {
        j += 1;
    }
    Some(j)
}

/// Whitespace in a tag: spaces, tabs, and at most one line ending (inline)
/// or any (in a block start line there are none anyway).
fn skip_tag_ws(s: &[u8], mut i: usize) -> usize {
    while i < s.len() && is_ws(s[i]) {
        i += 1;
    }
    i
}

/// An open tag `<name attr...>` at `s[i]` (`<`): its end.
pub(crate) fn scan_open_tag(s: &[u8], i: usize) -> Option<usize> {
    let mut j = scan_tag_name(s, i + 1)?;
    loop {
        let k = skip_tag_ws(s, j);
        match s.get(k) {
            Some(b'>') => return Some(k + 1),
            Some(b'/') => return (s.get(k + 1) == Some(&b'>')).then_some(k + 2),
            _ => {}
        }
        if k == j {
            return None; // an attribute needs whitespace before it
        }
        // attribute name
        let c = *s.get(k)?;
        if !(c.is_ascii_alphabetic() || c == b'_' || c == b':') {
            return None;
        }
        let mut m = k + 1;
        while m < s.len()
            && (s[m].is_ascii_alphanumeric() || matches!(s[m], b'_' | b'.' | b':' | b'-'))
        {
            m += 1;
        }
        j = m;
        // optional value
        let v = skip_tag_ws(s, m);
        if s.get(v) == Some(&b'=') {
            let v = skip_tag_ws(s, v + 1);
            match *s.get(v)? {
                q @ (b'"' | b'\'') => {
                    let end = s[v + 1..].iter().position(|&c| c == q)?;
                    j = v + 1 + end + 1;
                }
                _ => {
                    let mut e = v;
                    while e < s.len()
                        && !is_ws(s[e])
                        && !matches!(s[e], b'"' | b'\'' | b'=' | b'<' | b'>' | b'`')
                    {
                        e += 1;
                    }
                    if e == v {
                        return None;
                    }
                    j = e;
                }
            }
        }
    }
}

/// A closing tag `</name>` at `s[i]`: its end.
pub(crate) fn scan_closing_tag(s: &[u8], i: usize) -> Option<usize> {
    if s.get(i + 1) != Some(&b'/') {
        return None;
    }
    let j = scan_tag_name(s, i + 2)?;
    let k = skip_tag_ws(s, j);
    (s.get(k) == Some(&b'>')).then_some(k + 1)
}

fn find(s: &[u8], from: usize, pat: &[u8]) -> Option<usize> {
    if from > s.len() {
        return None;
    }
    s[from..]
        .windows(pat.len())
        .position(|w| w == pat)
        .map(|p| from + p)
}

/// Caches failed searches for terminators, so that many unterminated
/// constructs cost linear time, not quadratic.
#[derive(Default)]
pub(crate) struct HtmlScanCache {
    /// searched for these from the given position to the end: none
    none_after: [Option<usize>; 4],
}

impl HtmlScanCache {
    fn find(&mut self, s: &[u8], from: usize, which: usize, pat: &[u8]) -> Option<usize> {
        if let Some(p) = self.none_after[which]
            && from >= p
        {
            return None;
        }
        let r = find(s, from, pat);
        if r.is_none() {
            self.none_after[which] = Some(from);
        }
        r
    }
}

/// Raw inline HTML at `s[i]` (`<`): its end.
pub(crate) fn scan_inline_html(s: &[u8], i: usize, cache: &mut HtmlScanCache) -> Option<usize> {
    match s.get(i + 1)? {
        b'!' => {
            if s[i..].starts_with(b"<!--") {
                if s[i..].starts_with(b"<!-->") {
                    return Some(i + 5);
                }
                if s[i..].starts_with(b"<!--->") {
                    return Some(i + 6);
                }
                return cache.find(s, i + 4, 0, b"-->").map(|p| p + 3);
            }
            if s[i..].starts_with(b"<![CDATA[") {
                return cache.find(s, i + 9, 1, b"]]>").map(|p| p + 3);
            }
            if s.get(i + 2)?.is_ascii_alphabetic() {
                return cache.find(s, i + 2, 2, b">").map(|p| p + 1);
            }
            None
        }
        b'?' => cache.find(s, i + 2, 3, b"?>").map(|p| p + 2),
        b'/' => scan_closing_tag(s, i),
        _ => scan_open_tag(s, i),
    }
}

const BLOCK_TAGS: &[&str] = &[
    "address",
    "article",
    "aside",
    "base",
    "basefont",
    "blockquote",
    "body",
    "caption",
    "center",
    "col",
    "colgroup",
    "dd",
    "details",
    "dialog",
    "dir",
    "div",
    "dl",
    "dt",
    "fieldset",
    "figcaption",
    "figure",
    "footer",
    "form",
    "frame",
    "frameset",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "head",
    "header",
    "hr",
    "html",
    "iframe",
    "legend",
    "li",
    "link",
    "main",
    "menu",
    "menuitem",
    "nav",
    "noframes",
    "ol",
    "optgroup",
    "option",
    "p",
    "param",
    "search",
    "section",
    "summary",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "title",
    "tr",
    "track",
    "ul",
];

fn starts_with_ci(s: &[u8], p: &[u8]) -> bool {
    s.len() >= p.len() && s[..p.len()].eq_ignore_ascii_case(p)
}

/// Which kind (1-7) of HTML block starts this line (`s` from the `<`).
pub(crate) fn html_block_start(s: &[u8], can_interrupt_paragraph: bool) -> Option<u8> {
    if s.first() != Some(&b'<') {
        return None;
    }
    let after_name_ok = |j: usize| match s.get(j) {
        None => true,
        Some(&c) => c == b' ' || c == b'\t' || c == b'>' || c == b'\n' || c == b'\r',
    };
    for name in [&b"pre"[..], b"script", b"style", b"textarea"] {
        if starts_with_ci(&s[1..], name) && after_name_ok(1 + name.len()) {
            return Some(1);
        }
    }
    if s.starts_with(b"<!--") {
        return Some(2);
    }
    if s.starts_with(b"<?") {
        return Some(3);
    }
    if s.len() > 2 && s[1] == b'!' && s[2].is_ascii_alphabetic() {
        return Some(4);
    }
    if s.starts_with(b"<![CDATA[") {
        return Some(5);
    }
    let start = if s.get(1) == Some(&b'/') { 2 } else { 1 };
    let mut j = start;
    while j < s.len() && s[j].is_ascii_alphanumeric() {
        j += 1;
    }
    if j > start {
        let name = &s[start..j];
        if BLOCK_TAGS
            .iter()
            .any(|t| t.as_bytes().eq_ignore_ascii_case(name))
        {
            let ok = match s.get(j) {
                None => true,
                Some(&c) => {
                    c == b' '
                        || c == b'\t'
                        || c == b'>'
                        || c == b'\n'
                        || c == b'\r'
                        || (c == b'/' && s.get(j + 1) == Some(&b'>'))
                }
            };
            if ok {
                return Some(6);
            }
        }
    }
    if can_interrupt_paragraph {
        return None;
    }
    let end = if start == 2 {
        scan_closing_tag(s, 0)
    } else {
        scan_open_tag(s, 0)
    }?;
    if s[end..]
        .iter()
        .all(|&c| is_space_or_tab(c) || c == b'\n' || c == b'\r')
    {
        return Some(7);
    }
    None
}

/// Does this line end an HTML block of kind 1-5?
pub(crate) fn html_block_end(kind: u8, line: &[u8]) -> bool {
    let contains_ci = |pat: &[u8]| line.windows(pat.len()).any(|w| w.eq_ignore_ascii_case(pat));
    match kind {
        1 => {
            contains_ci(b"</pre>")
                || contains_ci(b"</script>")
                || contains_ci(b"</style>")
                || contains_ci(b"</textarea>")
        }
        2 => find(line, 0, b"-->").is_some(),
        3 => find(line, 0, b"?>").is_some(),
        4 => line.contains(&b'>'),
        5 => find(line, 0, b"]]>").is_some(),
        _ => false,
    }
}

// ------------------------------------------------------------- autolinks

/// An autolink `<scheme:...>` or `<email>` at `s[i]` (`<`):
/// `(content start, content end, end, is_email)`.
pub(crate) fn scan_autolink(s: &[u8], i: usize) -> Option<(usize, usize, usize, bool)> {
    let start = i + 1;
    // URI: scheme of 2-32 chars [A-Za-z][A-Za-z0-9+.-]*, ':', then no
    // ASCII control, space, < or >
    let mut j = start;
    if s.get(j).is_some_and(|c| c.is_ascii_alphabetic()) {
        j += 1;
        while j < s.len() && (s[j].is_ascii_alphanumeric() || matches!(s[j], b'+' | b'.' | b'-')) {
            j += 1;
        }
        let n = j - start;
        if (2..=32).contains(&n) && s.get(j) == Some(&b':') {
            j += 1;
            while j < s.len() && s[j] > b' ' && s[j] != b'<' && s[j] != b'>' && s[j] != 0x7f {
                j += 1;
            }
            if s.get(j) == Some(&b'>') {
                return Some((start, j, j + 1, false));
            }
            return None;
        }
    }
    // email
    let mut j = start;
    while j < s.len() && (s[j].is_ascii_alphanumeric() || b".!#$%&'*+/=?^_`{|}~-".contains(&s[j])) {
        j += 1;
    }
    if j == start || s.get(j) != Some(&b'@') {
        return None;
    }
    j += 1;
    loop {
        // a label: [a-zA-Z0-9]([a-zA-Z0-9-]{0,61}[a-zA-Z0-9])?
        let ls = j;
        while j < s.len() && (s[j].is_ascii_alphanumeric() || s[j] == b'-') && j - ls < 63 {
            j += 1;
        }
        if j == ls || s[ls] == b'-' || s[j - 1] == b'-' {
            return None;
        }
        match s.get(j) {
            Some(b'.') => j += 1,
            Some(b'>') => return Some((start, j, j + 1, true)),
            _ => return None,
        }
    }
}

/// Resolve entities only (commonmark-hs's `unEntity`).
pub(crate) fn unescape_entities(s: &str) -> String {
    let b = s.as_bytes();
    if !b.contains(&b'&') {
        return s.to_owned();
    }
    let mut out = String::with_capacity(s.len());
    let mut i = 0;
    let mut start = 0;
    while i < b.len() {
        if b[i] == b'&'
            && let Some((t, n)) = scan_entity(b, i)
        {
            out.push_str(&s[start..i]);
            out.push_str(&t);
            i += n;
            start = i;
            continue;
        }
        i += 1;
    }
    out.push_str(&s[start..]);
    out
}

/// pfm: a link's destination with the characters markdown does not keep
/// as they are percent-encoded.
///
/// The clean room's site `percent-encoding`: cleanroom/contracts/percent-encoding.md.
pub fn percent_encode_destination(url: &str) -> String {
    // whitespace in Haskell's sense (ASCII's six, the no-break space and
    // Zs; not U+0085, U+2028 or a zero-width space), and ten ASCII
    // characters; `%` is kept, so encoding twice changes nothing
    let encoded = |c: char| {
        matches!(c, '<' | '>' | '|' | '"' | '{' | '}' | '[' | ']' | '^' | '`')
            || is_unicode_space(c)
    };
    let mut out = String::with_capacity(url.len());
    let mut buf = [0u8; 4];
    for c in url.chars() {
        if encoded(c) {
            for b in c.encode_utf8(&mut buf).bytes() {
                out.push('%');
                out.push(char::from(b"0123456789ABCDEF"[usize::from(b >> 4)]));
                out.push(char::from(b"0123456789ABCDEF"[usize::from(b & 15)]));
            }
        } else {
            out.push(c);
        }
    }
    out
}

//! yaml_metadata_block: a YAML block at the start of the document becomes
//! the document's metadata, as pandoc reads it: YAML (1.2, via
//! saphyr-parser) into values as pandoc resolves them (since 3.13, YAML
//! 1.2's core schema), then strings parsed as markdown.

use panir::{Block, Inline, Meta, MetaValue};

use crate::builder::Inlines;
use saphyr_parser::{Event, Parser, ScalarStyle};

/// A YAML value, as aeson sees it.
#[derive(Clone, Debug)]
enum Value {
    Null,
    Bool(bool),
    Number(Number),
    Str(String),
    List(Vec<Value>),
    Map(Vec<(String, Value)>),
}

/// A number: as pandoc writes it back out (none: NaN, which is null), and
/// what makes two equal (an int never equals a float).
#[derive(Clone, Debug)]
struct Number {
    shown: Option<String>,
    float: bool,
    value: String,
}

/// The front matter at the start of `input`, if there is one: its YAML and
/// where the document's body starts.
pub(crate) fn front_matter(input: &str) -> Option<(&str, usize)> {
    let first_end = input.find('\n')?;
    let first = input[..first_end]
        .strip_suffix('\r')
        .unwrap_or(&input[..first_end]);
    if !first.starts_with("---") || !first[3..].bytes().all(|c| c == b' ' || c == b'\t') {
        return None;
    }
    let body_start = first_end + 1;
    // not followed by a blank line (then it is a thematic break)
    let next_end = input[body_start..].find('\n').map(|i| body_start + i);
    if let Some(e) = next_end
        && input[body_start..e]
            .bytes()
            .all(|c| matches!(c, b' ' | b'\t' | b'\r'))
    {
        return None;
    }
    // lines up to one that is `---` or `...` (then spaces, a line ending)
    let mut pos = body_start;
    loop {
        let end = pos + input[pos..].find('\n')?;
        let line = input[pos..end]
            .strip_suffix('\r')
            .unwrap_or(&input[pos..end]);
        if (line.starts_with("---") || line.starts_with("..."))
            && line[3..].bytes().all(|c| c == b' ' || c == b'\t')
        {
            let yaml = &input[body_start..pos];
            // then any blank lines
            let mut rest = end + 1;
            while let Some(i) = input[rest..].find('\n') {
                let e = rest + i;
                if !input[rest..e]
                    .bytes()
                    .all(|c| matches!(c, b' ' | b'\t' | b'\r'))
                {
                    break;
                }
                rest = e + 1;
            }
            return Some((yaml, rest));
        }
        pos = end + 1;
    }
}

/// Parse the YAML of a metadata block into metadata: `None` if it is not
/// YAML, or not a mapping (pandoc then reads the block as markdown).
pub(crate) fn metadata(
    yaml: &str,
    aliases: &mut usize,
    parse: &dyn Fn(&str, bool) -> Vec<Block>,
) -> Option<Meta> {
    let text = format!("---\n{yaml}...\n");
    let value = parse_yaml(&text, aliases)?;
    match value {
        Value::Map(kvs) => {
            let mut meta = Meta::new();
            for (k, v) in kvs {
                if !k.ends_with('_') {
                    meta.insert(k.into(), to_meta(v, parse));
                }
            }
            Some(meta)
        }
        Value::Null => Some(Meta::new()),
        _ => None,
    }
}

fn to_meta(v: Value, parse: &dyn Fn(&str, bool) -> Vec<Block>) -> MetaValue {
    match v {
        Value::Null => MetaValue::MetaString(panir::Text::new()),
        Value::Bool(b) => MetaValue::MetaBool(b),
        Value::Number(Number { shown: None, .. }) => MetaValue::MetaString(panir::Text::new()),
        Value::Number(Number { shown: Some(s), .. }) | Value::Str(s) => string_value(&s, parse),
        Value::List(xs) => MetaValue::MetaList(xs.into_iter().map(|x| to_meta(x, parse)).collect()),
        Value::Map(kvs) => MetaValue::MetaMap(
            kvs.into_iter()
                .filter(|(k, _)| !k.ends_with('_'))
                .map(|(k, v)| (k.into(), to_meta(v, parse)))
                .collect(),
        ),
    }
}

/// A metadata string (a YAML scalar's text), read as markdown with `parse`:
/// blocks or inlines.
///
/// The clean room's site `meta-strings`: cleanroom/contracts/meta-strings.md.
fn string_value(s: &str, parse: &dyn Fn(&str, bool) -> Vec<Block>) -> MetaValue {
    // a text that ends a line (spaces and tabs after it aside) is a
    // document; any other, inlines (pandoc's reading, see the notes)
    if s.trim_end_matches([' ', '\t']).ends_with('\n') {
        return MetaValue::MetaBlocks(parse(s, false));
    }
    let s = s.trim_start_matches([' ', '\t', '\n']);
    let mut out = Inlines::new();
    blocks_inlines(parse(s, true), &mut out);
    MetaValue::MetaInlines(out.into_vec())
}

/// Blocks run together as inlines, a `LineBreak` between one and the next.
fn blocks_inlines(bs: Vec<Block>, out: &mut Inlines) {
    for (i, b) in bs.into_iter().enumerate() {
        if i > 0 {
            out.push(Inline::LineBreak);
        }
        block_inlines(b, out);
    }
}

/// One block's inlines, for `blocks_inlines`. (Recursive: the blocks the
/// parser makes nest at most 128 deep.)
fn block_inlines(b: Block, out: &mut Inlines) {
    let extend = |xs: Vec<Inline>, out: &mut Inlines| xs.into_iter().for_each(|x| out.push(x));
    match b {
        Block::Plain(xs) | Block::Para(xs) => extend(xs, out),
        Block::Header(h) => extend(h.content, out),
        Block::LineBlock(lines) => {
            for (i, line) in lines.into_iter().enumerate() {
                if i > 0 {
                    out.push(Inline::LineBreak);
                }
                extend(line, out);
            }
        }
        Block::CodeBlock(c) => out.push(Inline::Code(Box::new(panir::Code {
            attr: c.attr,
            text: c.text,
        }))),
        Block::RawBlock(r) => out.push(Inline::RawInline(Box::new(panir::RawInline {
            format: r.format,
            text: r.text,
        }))),
        Block::BlockQuote(bs) => blocks_inlines(bs, out),
        Block::Div(d) => blocks_inlines(d.content, out),
        Block::Figure(f) => blocks_inlines(f.content, out),
        // the items one after another, nothing between them
        Block::BulletList(items) => items.into_iter().for_each(|it| blocks_inlines(it, out)),
        Block::OrderedList(l) => l.content.into_iter().for_each(|it| blocks_inlines(it, out)),
        Block::DefinitionList(items) => {
            for (term, defs) in items {
                extend(term, out);
                out.push_str(":");
                out.push(Inline::Space);
                defs.into_iter().for_each(|d| blocks_inlines(d, out));
            }
        }
        // the rows, a `LineBreak` between them, a row's cells run together
        Block::Table(t) => {
            let t = *t;
            let bodies = t
                .bodies
                .into_iter()
                .flat_map(|b| b.head.into_iter().chain(b.body));
            let rows = t.head.rows.into_iter().chain(bodies).chain(t.foot.rows);
            for (i, row) in rows.enumerate() {
                if i > 0 {
                    out.push(Inline::LineBreak);
                }
                row.cells
                    .into_iter()
                    .for_each(|c| blocks_inlines(c.content, out));
            }
        }
        Block::HorizontalRule => {}
    }
}

// ------------------------------------------------------------- YAML

fn parse_yaml(text: &str, aliases: &mut usize) -> Option<Value> {
    let mut events = Vec::new();
    for ev in Parser::new_from_str(text) {
        let (ev, _) = ev.ok()?;
        events.push(ev);
    }
    let mut it = events.into_iter().peekable();
    let mut anchors = Anchors {
        values: Vec::new(),
        left: *aliases,
    };
    // stream start, document start
    loop {
        match it.next()? {
            Event::DocumentStart(_) => break,
            Event::StreamStart | Event::Nothing => {}
            Event::StreamEnd => return Some(Value::Null),
            _ => return None,
        }
    }
    if matches!(it.peek(), Some(Event::DocumentEnd)) {
        return Some(Value::Null);
    }
    let value = node(&mut it, &mut anchors, 0);
    *aliases = anchors.left;
    value
}

/// What YAML's aliases may add to a metadata block, in nodes and
/// characters: pandoc's limit (since 3.13: "the aliases add more than
/// 100000 nodes and characters" is an error). An alias copies what its
/// anchor names, and anchors may hold aliases: ten lines of ten aliases
/// each, to the line before, are 10^10 nodes from 500 bytes.
pub(crate) const ALIAS_LIMIT: usize = 100_000;

/// The anchored values (a scalar with its text as written), and what
/// aliases may still add.
struct Anchors {
    values: Vec<Option<(Value, String)>>,
    left: usize,
}

impl Anchors {
    fn set(&mut self, id: usize, v: &(Value, String)) {
        if id == 0 {
            return;
        }
        if self.values.len() <= id {
            self.values.resize(id + 1, None);
        }
        self.values[id] = Some(v.clone());
    }

    /// The value an alias names, copied: `None` if there is none, or if
    /// the aliases would add more than the limit (the block is then no
    /// metadata, as for pandoc, which refuses the document).
    fn alias(&mut self, id: usize) -> Option<(Value, String)> {
        let (v, text) = self.values.get(id)?.as_ref()?;
        // (a scalar's characters are its text's, as written)
        let size = match v {
            Value::List(_) | Value::Map(_) => weight(v),
            _ => 1 + text.chars().count(),
        };
        if size > self.left {
            return None;
        }
        self.left -= size;
        Some((v.clone(), text.clone()))
    }
}

/// A value's nodes and characters (a scalar inside a collection by what
/// it holds: its text as written is not kept).
fn weight(v: &Value) -> usize {
    match v {
        Value::Null | Value::Bool(_) => 5,
        Value::Number(n) => 1 + n.shown.as_ref().map_or(4, |s| s.chars().count()),
        Value::Str(s) => 1 + s.chars().count(),
        Value::List(xs) => 1 + xs.iter().map(weight).sum::<usize>(),
        Value::Map(kvs) => {
            1 + kvs
                .iter()
                .map(|(k, v)| 1 + k.chars().count() + weight(v))
                .sum::<usize>()
        }
    }
}

/// One node from the event stream. (Depth is limited: a YAML block nested
/// absurdly deep is not metadata.)
fn node<'a, I: Iterator<Item = Event<'a>>>(
    it: &mut std::iter::Peekable<I>,
    anchors: &mut Anchors,
    depth: usize,
) -> Option<Value> {
    if depth > 64 {
        return None;
    }
    match it.next()? {
        Event::Scalar(s, style, anchor, tag) => {
            let tag = tag.map(|t| {
                let handle = if t.handle == "!!" {
                    "tag:yaml.org,2002:"
                } else {
                    &t.handle
                };
                format!("{handle}{}", t.suffix)
            });
            let v = scalar(&s, style, tag.as_deref())?;
            anchors.set(anchor, &(v.clone(), s.to_string()));
            Some(v)
        }
        Event::SequenceStart(anchor, _) => {
            let mut xs = Vec::new();
            loop {
                if matches!(it.peek(), Some(Event::SequenceEnd)) {
                    it.next();
                    break;
                }
                xs.push(node(it, anchors, depth + 1)?);
            }
            let v = Value::List(xs);
            anchors.set(anchor, &(v.clone(), String::new()));
            Some(v)
        }
        Event::MappingStart(anchor, _) => {
            let mut kvs: Vec<(String, Value)> = Vec::new();
            // the keys so far, by their text and by their value (a hash
            // set each: a mapping of many keys stays linear)
            let mut texts: std::collections::HashSet<String> = Default::default();
            let mut values: std::collections::HashSet<(u8, bool, String)> = Default::default();
            loop {
                if matches!(it.peek(), Some(Event::MappingEnd)) {
                    it.next();
                    break;
                }
                // a key is its text as written; two keys with the same
                // text or the same value are an error (pandoc 3.13)
                let (kv, k) = match it.peek() {
                    Some(Event::Scalar(s, ..)) => {
                        let text = s.to_string();
                        (node(it, anchors, depth + 1)?, text)
                    }
                    Some(Event::Alias(id)) => {
                        let id = *id;
                        it.next();
                        anchors.alias(id)?
                    }
                    _ => return None,
                };
                if matches!(kv, Value::List(_) | Value::Map(_)) {
                    return None;
                }
                if !texts.insert(k.clone()) || !values.insert(key_value(&kv)?) {
                    return None;
                }
                let v = node(it, anchors, depth + 1)?;
                kvs.push((k, v));
            }
            let v = Value::Map(kvs);
            anchors.set(anchor, &(v.clone(), String::new()));
            Some(v)
        }
        Event::Alias(id) => anchors.alias(id).map(|(v, _)| v),
        _ => None,
    }
}

/// A key's value as what makes two the same: scalars of one type, equal
/// (for keys, NaN equals NaN, as pandoc has it). None for a list or map.
fn key_value(v: &Value) -> Option<(u8, bool, String)> {
    match v {
        Value::Null => Some((0, false, String::new())),
        Value::Bool(x) => Some((1, *x, String::new())),
        Value::Str(x) => Some((2, false, x.clone())),
        Value::Number(x) => Some((3, x.float, x.value.clone())),
        Value::List(_) | Value::Map(_) => None,
    }
}

/// A scalar as YAML 1.2's core schema resolves it: a plain one by its
/// form, a quoted or block one as a string, either by its tag if that is
/// one of the core schema's (whose form it must have: else, none); any
/// other tag makes a string.
fn scalar(s: &str, style: ScalarStyle, tag: Option<&str>) -> Option<Value> {
    let core = tag.and_then(|t| t.strip_prefix("tag:yaml.org,2002:"));
    match (tag, core) {
        (None, _) if style == ScalarStyle::Plain => {}
        (None, _) | (Some(_), None | Some("str")) => return Some(Value::Str(s.to_owned())),
        _ => {}
    }
    let null = matches!(s, "null" | "Null" | "NULL" | "~" | "");
    let boolean = match s {
        "true" | "True" | "TRUE" => Some(true),
        "false" | "False" | "FALSE" => Some(false),
        _ => None,
    };
    let int = int(s);
    let float = || float(s);
    match core {
        None => Some(if null {
            Value::Null
        } else if let Some(b) = boolean {
            Value::Bool(b)
        } else if let Some(n) = int.or_else(float) {
            Value::Number(n)
        } else {
            Value::Str(s.to_owned())
        }),
        Some("null") => null.then_some(Value::Null),
        Some("bool") => boolean.map(Value::Bool),
        Some("int") => int.map(Value::Number),
        Some("float") => int
            .map(|n| Number { float: true, ..n })
            .or_else(float)
            .map(Value::Number),
        Some(_) => Some(Value::Str(s.to_owned())),
    }
}

/// An integer: decimal (`[-+]?[0-9]+`), `0o` octal or `0x` hexadecimal.
fn int(s: &str) -> Option<Number> {
    let radix = |p: &str, r: u32| {
        let ds = s.strip_prefix(p)?;
        if ds.is_empty() || !ds.chars().all(|c| c.is_digit(r)) {
            return None;
        }
        let v = u128::from_str_radix(ds, r).ok()?;
        Some(int_or_sci(v.to_string(), 0, false))
    };
    let shown = radix("0x", 16).or_else(|| radix("0o", 8)).or_else(|| {
        let (neg, ds) = sign(s);
        (!ds.is_empty() && ds.bytes().all(|b| b.is_ascii_digit()))
            .then(|| int_or_sci(ds.to_owned(), 0, neg))
    })?;
    Some(Number {
        value: shown.clone(),
        shown: Some(shown),
        float: false,
    })
}

/// A float: `[-+]?(\.[0-9]+|[0-9]+(\.[0-9]*)?)([eE][-+]?[0-9]+)?`, or
/// infinity, or NaN, shown as pandoc shows them (`+inf`, NaN as null).
fn float(s: &str) -> Option<Number> {
    let number = |shown: Option<String>, value: String| Number {
        shown,
        float: true,
        value,
    };
    let (neg, rest) = sign(s);
    if matches!(rest, ".inf" | ".Inf" | ".INF") {
        let shown = if neg { "-inf" } else { "+inf" };
        return Some(number(Some(shown.into()), shown.into()));
    }
    if matches!(s, ".nan" | ".NaN" | ".NAN") {
        return Some(number(None, "nan".into()));
    }
    let b = rest.as_bytes();
    let digits_from = |mut i: usize| {
        while i < b.len() && b[i].is_ascii_digit() {
            i += 1;
        }
        i
    };
    let i = digits_from(0);
    let mut digits = rest[..i].to_owned();
    let mut exp: i64 = 0;
    let mut j = i;
    if b.get(j) == Some(&b'.') {
        let k = digits_from(j + 1);
        digits.push_str(&rest[j + 1..k]);
        exp -= (k - j - 1) as i64;
        j = k;
    }
    if digits.is_empty() {
        return None;
    }
    if matches!(b.get(j), Some(b'e' | b'E')) {
        let (eneg, e) = sign(&rest[j + 1..]);
        if e.is_empty() || e.len() > 9 || !e.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let e: i64 = e.parse().ok()?;
        exp += if eneg { -e } else { e };
    } else if j != b.len() {
        return None;
    }
    // equal floats: the same digits and exponent, normalized (and sign:
    // pandoc tells -0.0 from 0.0)
    let d = digits.trim_start_matches('0');
    let trimmed = d.trim_end_matches('0');
    let value = format!(
        "{}{trimmed}e{}",
        if neg { "-" } else { "" },
        exp + (d.len() - trimmed.len()) as i64
    );
    Some(number(Some(int_or_sci(digits, exp, neg)), value))
}

/// A leading `-` or `+`: whether negative, and the rest.
fn sign(s: &str) -> (bool, &str) {
    match s.as_bytes().first() {
        Some(b'-') => (true, &s[1..]),
        Some(b'+') => (false, &s[1..]),
        _ => (false, s),
    }
}

/// `digits * 10^exp`, as pandoc shows it.
fn int_or_sci(digits: String, exp: i64, neg: bool) -> String {
    // normalize: strip leading zeros, move trailing zeros into the exponent
    let mut d = digits.trim_start_matches('0').to_owned();
    let mut exp = exp;
    while d.ends_with('0') {
        d.pop();
        exp += 1;
    }
    if d.is_empty() {
        return "0".into();
    }
    let sign = if neg { "-" } else { "" };
    // an integer that fits in Int (64 bits)?
    if exp >= 0 && (d.len() as i64 + exp) <= 19 {
        let int = format!("{d}{}", "0".repeat(exp as usize));
        if let Ok(v) = int.parse::<i128>() {
            let v = if neg { -v } else { v };
            if v >= i64::MIN as i128 && v <= i64::MAX as i128 {
                return v.to_string();
            }
        }
    }
    // Data.Scientific's show: value = 0.d1d2... * 10^e
    let e = d.len() as i64 + exp;
    let (first, rest) = d.split_at(1);
    if !(0..=7).contains(&e) {
        let rest = if rest.is_empty() { "0" } else { rest };
        format!("{sign}{first}.{rest}e{}", e - 1)
    } else if e == 0 {
        format!("{sign}0.{d}")
    } else {
        let (ip, fp) = d.split_at((e as usize).min(d.len()));
        let ip = format!("{ip}{}", "0".repeat((e as usize).saturating_sub(d.len())));
        let fp = if fp.is_empty() { "0" } else { fp };
        format!("{sign}{ip}.{fp}")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn shown(s: &str) -> Option<String> {
        int(s).or_else(|| float(s)).and_then(|n| n.shown)
    }

    #[test]
    fn numbers() {
        assert_eq!(shown("42").as_deref(), Some("42"));
        assert_eq!(shown("1.0").as_deref(), Some("1"));
        assert_eq!(shown("1e3").as_deref(), Some("1000"));
        assert_eq!(shown("3.14").as_deref(), Some("3.14"));
        assert_eq!(shown("0.125").as_deref(), Some("0.125"));
        assert_eq!(shown("1e-3").as_deref(), Some("1.0e-3"));
        assert_eq!(shown("1e100").as_deref(), Some("1.0e100"));
        assert_eq!(shown("-2.5").as_deref(), Some("-2.5"));
        assert_eq!(shown("0x1F").as_deref(), Some("31"));
        assert_eq!(shown(".5").as_deref(), Some("0.5"));
        assert_eq!(shown("5.").as_deref(), Some("5"));
        assert_eq!(shown("-.5e-1").as_deref(), Some("-5.0e-2"));
        assert_eq!(shown("-.inf").as_deref(), Some("-inf"));
        assert_eq!(shown(".nan"), None);
        assert_eq!(shown("1."), Some("1".into()));
        assert!(int("abc").is_none() && float("abc").is_none());
        assert!(float(".").is_none() && float("1e").is_none() && float("+").is_none());
    }

    /// What pandoc 3.13 rejects, with its reason: not metadata.
    #[test]
    fn rejected() {
        let ok = |y: &str| parse_yaml(&format!("---\n{y}...\n"), &mut { ALIAS_LIMIT }).is_some();
        for y in [
            "a: 1\na: 2\n",            // duplicate key "a"
            "'a': 1\na: 2\n",          // the same text
            "1: x\n'1': y\n",          // "1" after conversion
            "true: a\n'true': b\n",    // "true" after conversion
            "null: a\n~: b\n",         // the same value
            "1: a\n01: b\n",           // the same value
            "31: a\n0x1F: b\n",        // the same value
            "1e3: a\n1000.0: b\n",     // the same value
            ".inf: a\n.Inf: b\n",      // the same value
            ".nan: a\n.NaN: b\n",      // the same value
            "x: &k a\n*k : b\na: c\n", // an alias's text
            "b:\n  c: 1\n  'c': 2\n",  // nested
            "a: !!bool yes\n",         // a boolean only in YAML 1.1
            "a: !!int 1.0\n",
            "a: !!float x\n",
            "a: !!null x\n",
            "? [1]\n: x\n", // a key that is no scalar
        ] {
            assert!(!ok(y), "{y:?}");
        }
        for y in [
            "1: a\n1.0: b\n", // an int and a float
            "1e3: a\n1000: b\n",
            "1e3: a\n'1000.0': b\n", // the text as written
            "0.0: a\n-0.0: b\n",
            "'': a\n~: b\n",
            "a: !local true\nb: !!str 1\n",
        ] {
            assert!(ok(y), "{y:?}");
        }
    }
}

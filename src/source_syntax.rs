//! source_syntax (pfm only, off by default; DESIGN.md, "The source's
//! labels"): how a note, a link, an example and a heading's identifier were
//! written, which pandoc's AST does not hold, as attributes (the *marks*),
//! so that a formatter can write them so again.
//!
//! | | mark | on |
//! |---|---|---|
//! | `[^x]` | `note-label=x` | a `Div` around the note's blocks, inside the note |
//! | its definition not at the document's end | `note-place=here` | the same `Div` |
//! | `^[...]` | `note-syntax=inline` | a `Div` there |
//! | `[t][x]`, `[x][]`, `[x]` | `link-label=x` | the link or image |
//! | `(@x)` | `example-label=x` | a `Div` around the item's blocks, inside the item |
//! | `@x` | `example-label=x` | a `Span` around the number |
//! | `# H {#h}` | `id-syntax=explicit` | the heading |
//!
//! A label stands for one thing: [`settle`] sees to it, after reading and
//! before writing, in the order of the document (the first use of a label
//! counts; a use with another note or link behind it, an edited copy's,
//! loses the label). So the writer takes a mark it meets at its word.

use std::collections::{HashMap, HashSet};

use panir::{Attr, Block, Div, Inline, ListNumberStyle, Pandoc, Span, Target, VisitMut};

use crate::scan::normalize_label;

pub(crate) const NOTE_LABEL: &str = "note-label";
pub(crate) const NOTE_PLACE: &str = "note-place";
pub(crate) const NOTE_SYNTAX: &str = "note-syntax";
pub(crate) const LINK_LABEL: &str = "link-label";
pub(crate) const EXAMPLE_LABEL: &str = "example-label";
pub(crate) const ID_SYNTAX: &str = "id-syntax";

const MARKS: [&str; 6] = [
    NOTE_LABEL,
    NOTE_PLACE,
    NOTE_SYNTAX,
    LINK_LABEL,
    EXAMPLE_LABEL,
    ID_SYNTAX,
];

/// While a document is read, the reader's marks have a NUL before their
/// name, which no text has (it is read as U+FFFD): what an author typed
/// as `{link-label=x}` is told from them, and dropped, by [`settle`].
pub(crate) fn made(mark: &str) -> String {
    format!("\0{mark}")
}

fn div(marks: Vec<(&str, &str)>, content: Vec<Block>) -> Vec<Block> {
    vec![Block::Div(Box::new(Div {
        attr: attr(marks),
        content,
    }))]
}

fn attr(marks: Vec<(&str, &str)>) -> Attr {
    Attr {
        attributes: marks
            .into_iter()
            .map(|(k, v)| (made(k).into(), v.into()))
            .collect(),
        ..Attr::default()
    }
}

/// The reader's: a note by reference; `here`: its definition is not at the
/// document's end.
pub(crate) fn labelled_note(label: &str, here: bool, content: Vec<Block>) -> Vec<Block> {
    let mut marks = vec![(NOTE_LABEL, label)];
    if here {
        marks.push((NOTE_PLACE, "here"));
    }
    div(marks, content)
}

/// The reader's: `^[...]`.
pub(crate) fn inline_note(content: Vec<Block>) -> Vec<Block> {
    div(vec![(NOTE_SYNTAX, "inline")], content)
}

/// The reader's: an example's item, `(@label)`.
pub(crate) fn example_item(label: &str, content: Vec<Block>) -> Vec<Block> {
    div(vec![(EXAMPLE_LABEL, label)], content)
}

/// The reader's: `@label`, the number it stands for.
pub(crate) fn example_reference(label: &str, number: u64) -> Inline {
    Inline::Span(Box::new(Span {
        attr: attr(vec![(EXAMPLE_LABEL, label)]),
        content: vec![Inline::Str(number.to_string().into())],
    }))
}

/// Is it `example_reference`'s, as the reader has it?
pub(crate) fn is_example_reference(s: &Span) -> bool {
    get(&s.attr, &made(EXAMPLE_LABEL)).is_some()
}

/// A mark's value.
pub(crate) fn get<'a>(a: &'a Attr, mark: &str) -> Option<&'a str> {
    a.attributes
        .iter()
        .find(|(k, _)| k == mark)
        .map(|(_, v)| v.as_str())
}

fn drop_mark(a: &mut Attr, mark: &str) {
    a.attributes.retain(|(k, _)| k != mark);
}

/// The attributes without a mark.
pub(crate) fn without(a: &Attr, mark: &str) -> Attr {
    let mut a = a.clone();
    drop_mark(&mut a, mark);
    a
}

/// A note's marks, if it has any, and its own blocks.
pub(crate) fn peel(blocks: &[Block]) -> (Option<&Attr>, &[Block]) {
    match blocks {
        [Block::Div(d)]
            if get(&d.attr, NOTE_LABEL)
                .or(get(&d.attr, NOTE_SYNTAX))
                .is_some() =>
        {
            (Some(&d.attr), &d.content)
        }
        _ => (None, blocks),
    }
}

/// Takes the marks' `Div` off, if there is one.
fn unwrap(blocks: &mut Vec<Block>, marks: [&str; 2]) -> Option<Attr> {
    match blocks.as_mut_slice() {
        [Block::Div(d)] if marks.iter().any(|m| get(&d.attr, m).is_some()) => {
            let (attr, content) = (std::mem::take(&mut d.attr), std::mem::take(&mut d.content));
            *blocks = content;
            Some(attr)
        }
        _ => None,
    }
}

/// What a link's label stands for.
pub(crate) struct LinkDef {
    /// as first typed
    pub label: String,
    pub target: Target,
    pub attr: Attr,
}

/// A heading that links name by its text.
pub(crate) struct Heading {
    /// its text, as written
    pub label: String,
    pub content: Vec<Inline>,
}

/// The labels of a settled document.
#[derive(Default)]
pub(crate) struct Labels {
    /// the writer's: the headings that a link can name, by the links' destination
    pub headings: HashMap<String, Heading>,
    /// and their destinations, by their label, normalized
    pub heading_keys: HashMap<String, String>,
    /// the notes', normalized
    pub notes: HashSet<String>,
    /// those that are numbers, in order
    numbers: Vec<usize>,
    /// notes defined after the top-level block that first refers to them:
    /// the index of the block their definition goes before
    pub places: HashMap<String, usize>,
    /// the links', in the order of their first use, and by normalized label
    pub links: Vec<LinkDef>,
    pub by_label: HashMap<String, usize>,
}

impl Labels {
    /// The `n`th number (from 1) that is no note's label.
    pub(crate) fn free_number(&self, n: usize) -> usize {
        // (the free numbers below `numbers[i]` are `numbers[i] - 1 - i`)
        let (mut lo, mut hi) = (0, self.numbers.len());
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.numbers[mid] - 1 - mid < n {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        n + lo
    }

    /// A heading's text as the reader makes its identifier from it, before
    /// it knows notes and headings: a note's reference is its text, an
    /// inline note nothing, and `[t][h]` with a heading's `h` text too. A
    /// note with no marks stays.
    pub(crate) fn heading_as_typed(&self, xs: &[Inline]) -> Vec<Inline> {
        struct V<'a>(&'a Labels);
        impl VisitMut for V<'_> {
            fn visit_inline(&mut self, x: &mut Inline) {
                match x {
                    Inline::Note(blocks) => {
                        if let (Some(marks), _) = peel(blocks) {
                            let text = get(marks, NOTE_LABEL).map(|l| format!("[^{l}]"));
                            *x = Inline::Str(text.unwrap_or_default().into());
                        }
                        return;
                    }
                    Inline::Link(l) => self.link(&l.attr, &l.target, &mut l.content),
                    Inline::Image(i) => self.link(&i.attr, &i.target, &mut i.content),
                    _ => {}
                }
                panir::walk_inline(self, x);
            }
        }
        impl V<'_> {
            fn link(&mut self, a: &Attr, target: &Target, content: &mut Vec<Inline>) {
                if get(a, LINK_LABEL) == Some("")
                    && let Some(h) = self.0.headings.get(target.url.as_str())
                    && !alike(&h.content, content)
                {
                    let label = crate::html::inline_text(&h.content);
                    content.push(Inline::Str(label.into()));
                }
            }
        }
        let mut xs = xs.to_vec();
        V(self).visit_inlines(&mut xs);
        xs
    }
}

/// Can labels be written so that they are read as what they stand for? The
/// writer's to say: what is read needs no asking.
pub(crate) trait Check {
    fn note(&self, label: &str) -> bool;
    fn link(&self, def: &LinkDef) -> bool;
}

/// Makes the marks consistent (see the module), and gives the labels.
/// `check`: before writing; without it, after reading.
pub(crate) fn settle(doc: &mut Pandoc, check: Option<&dyn Check>) -> Labels {
    struct Settle<'c> {
        labels: Labels,
        check: Option<&'c dyn Check>,
        /// the destinations of the headings that a link can name
        headings: HashSet<String>,
        /// each note label's first use: its own blocks; none if it cannot
        /// be written
        notes: HashMap<String, Option<Vec<Block>>>,
        bad_links: HashSet<String>,
        /// the top-level block, and how many there are
        at: usize,
        count: usize,
        /// is an identifier marked?
        ids: bool,
        /// an example's label?
        examples: bool,
        in_note: bool,
        /// the keys of the citations `@key` with nothing in brackets, or
        /// in a note (which may be written after the example)
        bare: HashSet<String>,
    }
    impl Settle<'_> {
        /// After reading: the reader's marks by their names, and no others.
        fn name(&self, a: &mut Attr) {
            if self.check.is_none() && !a.attributes.is_empty() {
                a.attributes.retain(|(k, _)| !MARKS.contains(&k.as_str()));
                for (k, _) in &mut a.attributes {
                    if let Some(mark) = k.strip_prefix('\0') {
                        *k = mark.into();
                    }
                }
            }
        }
        /// Does the note keep its label? The first use of one decides.
        fn note(&mut self, label: &str, here: bool, content: &[Block]) -> bool {
            let key = normalize_label(label);
            if let Some(first) = self.notes.get(&key) {
                return first.as_ref().is_some_and(|f| *f == unnumbered(content));
            }
            if self.check.is_some_and(|c| !c.note(label)) {
                self.notes.insert(key, None);
                return false;
            }
            self.notes.insert(key.clone(), Some(unnumbered(content)));
            // (canonical, 1 and not 01: else it is no number the writer gives)
            if let Ok(n) = key.parse::<usize>()
                && n > 0
                && n.to_string() == key
            {
                self.labels.numbers.push(n);
            }
            // (after the last block is at the end)
            if here && self.at + 1 < self.count {
                self.labels.places.insert(key.clone(), self.at + 1);
            }
            self.labels.notes.insert(key);
            true
        }
        fn link(&mut self, a: &mut Attr, target: &Target) {
            self.name(a);
            let Some(label) = get(a, LINK_LABEL) else {
                return;
            };
            if label.is_empty() {
                // a heading's text
                drop_mark(a, LINK_LABEL);
                if attr_is_empty(a)
                    && target.title.is_empty()
                    && self.headings.contains(target.url.as_str())
                {
                    a.attributes.push((LINK_LABEL.into(), "".into()));
                }
                return;
            }
            // (its lines as one, whoever wrote it)
            let label = label.split_ascii_whitespace().collect::<Vec<_>>().join(" ");
            drop_mark(a, LINK_LABEL);
            let key = normalize_label(&label);
            if let Some(&k) = self.labels.by_label.get(&key) {
                let first = &self.labels.links[k];
                if first.target != *target || first.attr != *a {
                    return;
                }
            } else {
                let def = LinkDef {
                    label: label.clone(),
                    target: target.clone(),
                    attr: a.clone(),
                };
                if self.bad_links.contains(&key) || self.check.is_some_and(|c| !c.link(&def)) {
                    self.bad_links.insert(key);
                    return;
                }
                self.labels.by_label.insert(key, self.labels.links.len());
                self.labels.links.push(def);
            }
            a.attributes.push((LINK_LABEL.into(), label.into()));
        }
    }
    impl VisitMut for Settle<'_> {
        fn visit_block(&mut self, b: &mut Block) {
            match b {
                Block::Header(h) => {
                    self.name(&mut h.attr);
                    self.ids |= get(&h.attr, ID_SYNTAX).is_some();
                }
                Block::Div(d) => {
                    self.name(&mut d.attr);
                    self.examples |= get(&d.attr, EXAMPLE_LABEL).is_some();
                }
                // (its attributes are its image's, which a definition would
                // have to have)
                Block::Figure(f) if !attr_is_empty(&f.attr) => {
                    if let [Block::Plain(xs) | Block::Para(xs)] = f.content.as_mut_slice()
                        && let [Inline::Image(i)] = xs.as_mut_slice()
                    {
                        drop_mark(&mut i.attr, &made(LINK_LABEL));
                        unlabel(&mut i.attr);
                    }
                }
                _ => {}
            }
            panir::walk_block(self, b);
        }
        fn visit_inline(&mut self, x: &mut Inline) {
            match x {
                Inline::Note(blocks) => {
                    if let [Block::Div(d)] = blocks.as_mut_slice() {
                        self.name(&mut d.attr);
                    }
                    if let (Some(marks), content) = peel(blocks)
                        && let Some(label) = get(marks, NOTE_LABEL)
                    {
                        let label = label.to_owned();
                        let here = get(marks, NOTE_PLACE).is_some();
                        let keeps = self.note(&label, here, content);
                        if !keeps {
                            unwrap(blocks, [NOTE_LABEL, NOTE_SYNTAX]);
                        } else if here
                            && !self.labels.places.contains_key(&normalize_label(&label))
                            && let [Block::Div(d)] = blocks.as_mut_slice()
                        {
                            drop_mark(&mut d.attr, NOTE_PLACE);
                        }
                    }
                    // (the marks' `Div` is named already)
                    let outer = std::mem::replace(&mut self.in_note, true);
                    match blocks.as_mut_slice() {
                        [Block::Div(d)] => self.visit_blocks(&mut d.content),
                        _ => self.visit_blocks(blocks),
                    }
                    self.in_note = outer;
                    return;
                }
                Inline::Link(l) => self.link(&mut l.attr, &l.target),
                Inline::Image(i) => self.link(&mut i.attr, &i.target),
                Inline::Span(s) => {
                    self.name(&mut s.attr);
                    self.examples |= get(&s.attr, EXAMPLE_LABEL).is_some();
                }
                Inline::Cite(c) => {
                    if let ([k, ..], [Inline::Str(s), rest @ ..]) =
                        (c.citations.as_slice(), c.content.as_slice())
                        && (s.starts_with('@') || s.starts_with("-@"))
                        && (rest.is_empty() || self.in_note)
                    {
                        self.bare.insert(k.id.to_string());
                    }
                }
                _ => {}
            }
            panir::walk_inline(self, x);
        }
    }
    let mut s = Settle {
        labels: Labels::default(),
        check,
        headings: headings(doc),
        notes: HashMap::new(),
        bad_links: HashSet::new(),
        at: 0,
        count: doc.blocks.len(),
        ids: false,
        examples: false,
        in_note: false,
        bare: HashSet::new(),
    };
    for (at, b) in doc.blocks.iter_mut().enumerate() {
        s.at = at;
        s.visit_block(b);
    }
    // (metadata is read apart, and with no marks)
    if check.is_some() {
        for v in doc.meta.values_mut() {
            Remove.visit_meta_value(v);
        }
    }
    // where a heading is not in the flow the writer gives every identifier,
    // typed or not
    if s.ids && crate::markdown::headings_in_flow(doc).is_none() {
        DropIds.visit_blocks(&mut doc.blocks);
    }
    // `@e`, a citation though an example is `(@e)` (before a reference link
    // on the next line; `@e [p. 3]` before the example, in a note): the
    // example can have no label
    if check.is_none() && s.examples {
        s.bare.extend(miscounted(doc));
    }
    if !s.bare.is_empty() {
        DropExamples(&s.bare).visit_blocks(&mut doc.blocks);
    }
    s.labels.numbers.sort_unstable();
    s.labels
}

/// Has a link or an image a label?
pub(crate) fn is_labelled(a: &Attr) -> bool {
    get(a, LINK_LABEL).is_some()
}

/// Takes a link's or an image's label off it.
pub(crate) fn unlabel(a: &mut Attr) {
    drop_mark(a, LINK_LABEL);
}

/// The same text but for the letters' case and where lines end, as
/// reference labels are compared?
fn alike(a: &[Inline], b: &[Inline]) -> bool {
    struct Fold;
    impl VisitMut for Fold {
        fn visit_inline(&mut self, x: &mut Inline) {
            match x {
                Inline::Str(s) => *s = normalize_label(s).into(),
                Inline::SoftBreak => *x = Inline::Space,
                _ => panir::walk_inline(self, x),
            }
        }
    }
    let fold = |xs: &[Inline]| {
        let mut xs = xs.to_vec();
        Fold.visit_inlines(&mut xs);
        xs
    };
    a == b || fold(a) == fold(b)
}

/// A note's blocks, its citations' note numbers aside (each reference's
/// copy has its own).
fn unnumbered(blocks: &[Block]) -> Vec<Block> {
    struct V;
    impl VisitMut for V {
        fn visit_inline(&mut self, x: &mut Inline) {
            if let Inline::Cite(c) = x {
                c.citations.iter_mut().for_each(|k| k.note_num = 0);
            }
            panir::walk_inline(self, x);
        }
    }
    let mut blocks = blocks.to_vec();
    V.visit_blocks(&mut blocks);
    blocks
}

fn attr_is_empty(a: &Attr) -> bool {
    a.identifier.is_empty() && a.classes.is_empty() && a.attributes.is_empty()
}

/// The destinations of the headings that a link can name by their text:
/// none where one is not in the flow (the writer cannot tell which of two
/// alike the reader takes); not one with a note or a line break.
fn headings(doc: &Pandoc) -> HashSet<String> {
    let Some(heads) = crate::markdown::headings_in_flow(doc) else {
        return HashSet::new();
    };
    heads
        .into_iter()
        .filter(|h| nameable(&h.content))
        .map(|h| format!("#{}", h.attr.identifier))
        .collect()
}

/// Can a link name a heading of this text?
pub(crate) fn nameable(xs: &[Inline]) -> bool {
    struct V(bool);
    impl panir::Visit for V {
        fn visit_inline(&mut self, x: &Inline) {
            match x {
                Inline::Note(_) | Inline::LineBreak => self.0 = false,
                _ => panir::walk_inline_ref(self, x),
            }
        }
    }
    let mut v = V(true);
    panir::Visit::visit_inlines(&mut v, xs);
    v.0
}

/// The writer's: takes the marks off the examples' items, and gives each
/// item's label, by its list's address and its place in the list (the
/// item's blocks are then what every other list's are).
pub(crate) fn take_item_labels(blocks: &mut [Block]) -> HashMap<(usize, usize), String> {
    struct V(HashMap<(usize, usize), String>);
    impl VisitMut for V {
        fn visit_block(&mut self, b: &mut Block) {
            if let Block::OrderedList(l) = b
                && l.list_attributes.style == ListNumberStyle::Example
            {
                let list = &**l as *const panir::OrderedList as usize;
                for (n, item) in l.content.iter_mut().enumerate() {
                    if let Some(a) = unwrap(item, [EXAMPLE_LABEL; 2])
                        && let Some(label) = get(&a, EXAMPLE_LABEL)
                    {
                        self.0.insert((list, n), label.to_owned());
                    }
                }
            }
            panir::walk_block(self, b);
        }
    }
    let mut v = V(HashMap::new());
    for b in blocks {
        v.visit_block(b);
    }
    v.0
}

/// The examples' numbers whose marks are `which` as text, joined to the
/// text around them.
fn take_numbers(xs: &mut Vec<Inline>, which: impl Fn(&Attr) -> bool) {
    if !xs
        .iter()
        .any(|x| matches!(x, Inline::Span(s) if which(&s.attr)))
    {
        return;
    }
    let mut out: Vec<Inline> = Vec::with_capacity(xs.len());
    let mut push = |x: Inline| match (out.last_mut(), &x) {
        (Some(Inline::Str(a)), Inline::Str(b)) => *a = format!("{a}{b}").into(),
        _ => out.push(x),
    };
    for x in std::mem::take(xs) {
        match x {
            Inline::Span(mut s) if which(&s.attr) => {
                drop_mark(&mut s.attr, EXAMPLE_LABEL);
                if attr_is_empty(&s.attr) {
                    s.content.into_iter().for_each(&mut push);
                } else {
                    push(Inline::Span(s));
                }
            }
            x => push(x),
        }
    }
    *xs = out;
}

struct DropIds;

impl VisitMut for DropIds {
    fn visit_block(&mut self, b: &mut Block) {
        if let Block::Header(h) = b {
            drop_mark(&mut h.attr, ID_SYNTAX);
        }
        panir::walk_block(self, b);
    }
}

/// The examples' labels that cannot stay: those whose references do not
/// give the number the writer would have the reader give them (`(#)` goes
/// on an example list and is not counted, but is written `(@)`), and those
/// that are the item's own number and that nothing refers to, which are
/// the writer's where it needs one (an item used again).
fn miscounted(doc: &Pandoc) -> HashSet<String> {
    #[derive(Default)]
    struct V {
        count: usize,
        items: HashMap<String, usize>,
        references: HashMap<String, String>,
    }
    impl panir::Visit for V {
        fn visit_block(&mut self, b: &Block) {
            match b {
                Block::OrderedList(l) if l.list_attributes.style == ListNumberStyle::Example => {
                    for item in &l.content {
                        let label = match item.as_slice() {
                            [Block::Div(d)] => get(&d.attr, EXAMPLE_LABEL),
                            _ => None,
                        };
                        if !label.is_some_and(|l| self.items.contains_key(l)) {
                            self.count += 1;
                            if let Some(l) = label {
                                self.items.insert(l.to_owned(), self.count);
                            }
                        }
                        self.visit_blocks(item);
                    }
                }
                _ => panir::walk_block_ref(self, b),
            }
        }
        fn visit_inline(&mut self, x: &Inline) {
            if let Inline::Span(s) = x
                && let Some(l) = get(&s.attr, EXAMPLE_LABEL)
                && let [Inline::Str(n)] = s.content.as_slice()
            {
                self.references.insert(l.to_owned(), n.to_string());
            }
            panir::walk_inline_ref(self, x);
        }
    }
    let mut v = V::default();
    panir::Visit::visit_blocks(&mut v, &doc.blocks);
    let V {
        items, references, ..
    } = v;
    let numbers = items
        .iter()
        .filter(|(l, k)| **l == k.to_string() && !references.contains_key(*l))
        .map(|(l, _)| l.clone());
    let wrong = references
        .iter()
        .filter(|(l, n)| items.get(*l).is_none_or(|k| k.to_string() != **n))
        .map(|(l, _)| l.clone());
    numbers.chain(wrong).collect()
}

/// Takes these labels off the examples and their numbers.
struct DropExamples<'a>(&'a HashSet<String>);

impl DropExamples<'_> {
    fn has(&self, a: &Attr) -> bool {
        get(a, EXAMPLE_LABEL).is_some_and(|l| self.0.contains(l))
    }
}

impl VisitMut for DropExamples<'_> {
    fn visit_block(&mut self, b: &mut Block) {
        if let Block::OrderedList(l) = b
            && l.list_attributes.style == ListNumberStyle::Example
        {
            for item in &mut l.content {
                if matches!(item.as_slice(), [Block::Div(d)] if self.has(&d.attr)) {
                    unwrap(item, [EXAMPLE_LABEL; 2]);
                }
            }
        }
        panir::walk_block(self, b);
    }
    fn visit_inlines(&mut self, xs: &mut Vec<Inline>) {
        take_numbers(xs, |a| self.has(a));
        panir::walk_inlines(self, xs);
    }
}

struct Remove;

impl VisitMut for Remove {
    fn visit_block(&mut self, b: &mut Block) {
        match b {
            Block::Header(h) => drop_mark(&mut h.attr, ID_SYNTAX),
            Block::Table(t) => drop_mark(&mut t.attr, crate::table_attrs::TABLE_SYNTAX),
            Block::OrderedList(l) if l.list_attributes.style == ListNumberStyle::Example => {
                for item in &mut l.content {
                    unwrap(item, [EXAMPLE_LABEL; 2]);
                }
            }
            _ => {}
        }
        panir::walk_block(self, b);
    }
    fn visit_inline(&mut self, x: &mut Inline) {
        match x {
            Inline::Note(blocks) => {
                unwrap(blocks, [NOTE_LABEL, NOTE_SYNTAX]);
            }
            Inline::Link(l) => drop_mark(&mut l.attr, LINK_LABEL),
            Inline::Image(i) => drop_mark(&mut i.attr, LINK_LABEL),
            _ => {}
        }
        panir::walk_inline(self, x);
    }
    fn visit_inlines(&mut self, xs: &mut Vec<Inline>) {
        take_numbers(xs, |a| get(a, EXAMPLE_LABEL).is_some());
        panir::walk_inlines(self, xs);
    }
}

/// Takes off what [`Extension::SourceSyntax`](crate::Extension) and
/// [`Extension::TableSyntax`](crate::Extension) record of the source: the
/// document is then the one read without them, pandoc's.
///
/// ```
/// use pandadown::{Extensions, parse, remove_source_marks};
///
/// let text = "A note[^n] and [a link][l].\n\n[^n]: Its text.\n\n[l]: /url\n";
/// let with = Extensions::from_format("pfm+source_syntax+table_syntax").unwrap();
/// let mut doc = parse(text, with);
/// assert_ne!(doc, parse(text, Extensions::PFM));
/// remove_source_marks(&mut doc);
/// assert_eq!(doc, parse(text, Extensions::PFM));
/// ```
pub fn remove_source_marks(doc: &mut Pandoc) {
    Remove.visit_pandoc(doc);
}

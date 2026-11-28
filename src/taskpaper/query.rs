//! TaskPaper 3's searches ("item paths"): a hand-written parser that
//! follows birch-outline's `item-path-parser.pegjs`, and an evaluator that
//! gives what its `item-path.coffee` gives (both MIT, Jesse Grosjean; the
//! notice is in THIRD-PARTY-NOTICES.md), over an [`Outline`].
//!
//! Where this differs from birch, on purpose: `matches` (regular
//! expressions) is the `regex` crate's with the `taskpaper-regex`
//! feature (linear time: no backreferences, no look-around; the pattern
//! written in the query; case by the modifier) and an error without it;
//! `like` is an error, not evaluated; `@id` is never
//! set (TaskPaper's ids are not in the text); a missing attribute on the
//! right of `beginswith`, `contains` or `endswith` matches nothing (birch
//! looks for the word "undefined"); times are local and naive.
//! `docs/taskpaper.md` describes the language.

use std::collections::HashMap;
use std::fmt;
use std::ops::Range;

use super::date::{DateTime, parse_date_time};
use super::{Kind, Outline};

/// How deep parentheses and `count(...)` may nest in a query.
const MAX_NESTING: usize = 32;
/// The most items an evaluation may visit (each item an axis reaches,
/// each predicate tested): past it, an error rather than a long wait.
const WORK_LIMIT: u64 = 20_000_000;

/// A query that could not be read, or that would take too long.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QueryError {
    /// Where in the query (bytes); the whole query for an evaluation's
    /// error.
    pub range: Range<usize>,
    /// What went wrong, in words.
    pub message: String,
}

impl fmt::Display for QueryError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for QueryError {}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Slice {
    start: i64,
    /// `None` for `[n]` (one item), `Some(i64::MAX)` for `[n:]`.
    end: Option<i64>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Axis {
    AncestorOrSelf,
    Ancestor,
    Child,
    DescendantOrSelf,
    Descendant,
    FollowingSibling,
    Following,
    PrecedingSibling,
    Preceding,
    Parent,
    Itself,
}

#[derive(Clone, Debug)]
struct Step {
    axis: Axis,
    kind: Option<Kind>,
    pred: Pred,
    slice: Option<Slice>,
}

#[derive(Clone, Debug)]
struct Path {
    absolute: bool,
    steps: Vec<Step>,
}

#[derive(Clone, Debug)]
enum ExprKind {
    Path(Path),
    /// `a union b union c`
    Union(Vec<Expr>),
    Intersect(Vec<Expr>),
    /// `a except b except c` is `a except (b except c)`
    Except(Vec<Expr>),
}

#[derive(Clone, Debug)]
struct Expr {
    kind: ExprKind,
    slice: Option<Slice>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Relation {
    BeginsWith,
    Contains,
    EndsWith,
    Like,
    Matches,
    Eq,
    Ne,
    Le,
    Ge,
    Lt,
    Gt,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Modifier {
    S,
    I,
    N,
    D,
}

#[derive(Clone, Debug)]
enum Value {
    /// `@name` (with `:segments`, which birch ignores)
    Attr(String),
    /// `count(path)`, with its number among the query's counts
    Count(Box<Expr>, usize),
    Str(String),
}

#[derive(Clone, Debug)]
struct Cmp {
    /// its number among the query's comparisons (for its constants)
    id: usize,
    left: Value,
    /// `None`: is the left there at all?
    relation: Option<(Relation, Range<usize>)>,
    modifier: Modifier,
    right: Option<Value>,
}

#[derive(Clone, Debug)]
enum Pred {
    Any,
    And(Vec<Pred>),
    Or(Vec<Pred>),
    Not(Box<Pred>),
    Cmp(Box<Cmp>),
}

/// A TaskPaper 3 search, read: [`Query::parse`], then
/// [`Query::evaluate`] on an outline.
///
/// ```
/// use pandadown::taskpaper::{Date, DateTime, Outline, Query};
///
/// let text = "Home:\n\t- milk @done\n\t- bread @due(2026-11-30)\nWork:\n\t- report @due(2026-11-20)\n";
/// let outline = Outline::parse(text);
/// let now = DateTime::midnight(Date::new(2026, 11, 27).unwrap());
/// let q = Query::parse("//@due <[d] today and not @done").unwrap();
/// assert_eq!(q.evaluate(&outline, now).unwrap(), [4]);
/// let q = Query::parse("project Home//task").unwrap();
/// assert_eq!(q.evaluate(&outline, now).unwrap(), [1, 2]);
/// ```
#[derive(Clone, Debug)]
pub struct Query {
    expr: Expr,
    cmps: usize,
    counts: usize,
    /// each `matches` comparison's pattern, compiled when the query was
    /// read (by the comparison's number)
    matchers: Vec<Option<Matcher>>,
}

/// A `matches` pattern, compiled: with the `taskpaper-regex` feature,
/// the `regex` crate's, which matches in time linear in the text (so it
/// has no backreferences and no look-around, which need more).
#[cfg(feature = "taskpaper-regex")]
type Matcher = regex::Regex;
/// Without the feature there is none: `matches` is refused when the
/// query is read.
#[cfg(not(feature = "taskpaper-regex"))]
#[derive(Clone, Debug)]
enum Matcher {}

/// The compiled size a `matches` pattern may reach: a pattern is a
/// person's line in a filter field; `a{1000}{1000}` and its like are
/// refused in words rather than built.
#[cfg(feature = "taskpaper-regex")]
const MATCHER_SIZE: usize = 1 << 20;

/// A `matches` pattern compiled: `fold` for the `[i]` modifier (the
/// default), which here means "case does not count", with the pattern
/// read as it is written. (birch lower-cases the pattern's text itself,
/// which turns `\S` into `\s` and `[A-Z]` into `[a-z]`: not followed.)
#[cfg(feature = "taskpaper-regex")]
fn matcher(pattern: &str, fold: bool) -> Result<Matcher, String> {
    regex::RegexBuilder::new(pattern)
        .case_insensitive(fold)
        .size_limit(MATCHER_SIZE)
        .build()
        .map_err(|e| {
            // the crate's last line says what is wrong; the lines before
            // it draw the pattern again with a caret
            let text = e.to_string();
            let why = text.lines().last().unwrap_or("").trim();
            let why = why.strip_prefix("error: ").unwrap_or(why);
            format!("matches: the pattern cannot be used: {why}")
        })
}

#[cfg(feature = "taskpaper-regex")]
fn is_match(m: &Matcher, text: &str) -> bool {
    m.is_match(text)
}
#[cfg(not(feature = "taskpaper-regex"))]
fn is_match(m: &Matcher, _text: &str) -> bool {
    match *m {}
}

impl std::str::FromStr for Query {
    type Err = QueryError;
    fn from_str(s: &str) -> Result<Query, QueryError> {
        Query::parse(s)
    }
}

// ---------------------------------------------------------------- parsing

const RESERVED: [&str; 11] = [
    "union",
    "except",
    "intersect",
    "and",
    "or",
    "not",
    "beginswith",
    "contains",
    "endswith",
    "like",
    "matches",
];

/// XML's NameStartChar, as the grammar has it (no character outside the
/// Basic Multilingual Plane: JavaScript's strings).
fn name_start(c: char) -> bool {
    matches!(c, ':' | 'A'..='Z' | '_' | 'a'..='z'
        | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}' | '\u{F8}'..='\u{2FF}'
        | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}' | '\u{200C}'..='\u{200D}'
        | '\u{2070}'..='\u{218F}' | '\u{2C00}'..='\u{2FEF}' | '\u{3001}'..='\u{D7FF}'
        | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}')
}

fn name_char(c: char) -> bool {
    name_start(c)
        || matches!(c, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
}

/// The single characters an unquoted string may hold (the grammar's
/// class, `=` and `!` reserved).
fn unquoted_punct(c: char) -> bool {
    matches!(
        c,
        '~' | '`'
            | '#'
            | '$'
            | '%'
            | '^'
            | '&'
            | '*'
            | '+'
            | '{'
            | '}'
            | '|'
            | '\\'
            | ';'
            | '\''
            | ','
            | '.'
            | '?'
            | '-'
    )
}

fn js_trim(s: &str) -> &str {
    s.trim_matches(|c: char| c.is_whitespace() || c == '\u{feff}')
}

struct Parser<'a> {
    s: &'a str,
    pos: usize,
    nesting: usize,
    /// inside a look-ahead: failures are not recorded
    silent: usize,
    /// the furthest place something was expected, and what
    far: usize,
    expected: Vec<&'static str>,
    memo: HashMap<usize, Option<(Pred, usize)>>,
    fatal: Option<QueryError>,
    cmps: usize,
    counts: usize,
}

impl<'a> Parser<'a> {
    fn rest(&self) -> &'a str {
        &self.s[self.pos..]
    }

    fn peek(&self) -> Option<char> {
        self.rest().chars().next()
    }

    fn at(&self, w: &str) -> bool {
        self.rest().starts_with(w)
    }

    fn eat(&mut self, w: &str) -> bool {
        let ok = self.at(w);
        if ok {
            self.pos += w.len();
        }
        ok
    }

    fn ws(&mut self) {
        let r = self.rest();
        self.pos += r.len() - r.trim_start_matches([' ', '\t', '\n', '\r']).len();
    }

    fn expect(&mut self, what: &'static str) {
        self.expect_at(self.pos, what);
    }

    /// Record what was expected at `at`; at the furthest place, only the
    /// most telling (a closing parenthesis over "a predicate").
    fn expect_at(&mut self, at: usize, what: &'static str) {
        fn rank(w: &str) -> u8 {
            if w.starts_with("a predicate") && w != "a predicate"
                || w.starts_with("a path")
                || w.starts_with('\'')
                || w.starts_with("an attribute")
            {
                2
            } else if w.starts_with("a type") {
                1
            } else {
                0
            }
        }
        if self.silent > 0 {
            return;
        }
        if at > self.far {
            self.far = at;
            self.expected.clear();
        }
        if at == self.far && !self.expected.contains(&what) {
            let r = rank(what);
            let top = self.expected.iter().map(|w| rank(w)).max().unwrap_or(0);
            if r > top {
                self.expected.clear();
            }
            if r >= top {
                self.expected.push(what);
            }
        }
    }

    /// One more level of parentheses; false (and a fatal error) past the
    /// limit.
    fn nest(&mut self) -> bool {
        self.nesting += 1;
        if self.nesting > MAX_NESTING {
            self.fatal.get_or_insert(QueryError {
                range: self.pos..self.pos,
                message: format!(
                    "the query nests parentheses or count() more than {MAX_NESTING} deep"
                ),
            });
            return false;
        }
        true
    }

    fn name(&mut self) -> Option<&'a str> {
        let r = self.rest();
        let mut chars = r.char_indices();
        match chars.next() {
            Some((_, c)) if name_start(c) => {}
            _ => return None,
        }
        let end = chars
            .find(|&(_, c)| !name_char(c))
            .map_or(r.len(), |(i, _)| i);
        self.pos += end;
        Some(&r[..end])
    }

    fn integer(&mut self) -> Option<i64> {
        let start = self.pos;
        let negative = self.eat("-");
        let r = self.rest();
        let n = r.len() - r.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if n == 0 {
            self.pos = start;
            return None;
        }
        let v = r[..n].bytes().fold(0i64, |v, c| {
            v.saturating_mul(10).saturating_add(i64::from(c - b'0'))
        });
        self.pos += n;
        Some(if negative { -v } else { v })
    }

    // ItemPathExpression = UnionPaths _
    fn item_path_expression(&mut self) -> Option<Expr> {
        let e = self.union_paths()?;
        self.ws();
        Some(e)
    }

    /// `operand (_ keyword _ operand)*`, the grammar's right recursion as
    /// a list
    fn chain(
        &mut self,
        keyword: &'static str,
        what: &'static str,
        operand: fn(&mut Self) -> Option<Expr>,
        make: fn(Vec<Expr>) -> ExprKind,
    ) -> Option<Expr> {
        let first = operand(self)?;
        let mut items = vec![first];
        loop {
            let save = self.pos;
            self.ws();
            if !self.eat(keyword) {
                self.pos = save;
                break;
            }
            self.ws();
            match operand(self) {
                Some(e) => items.push(e),
                None => {
                    self.expect(what);
                    self.pos = save;
                    break;
                }
            }
        }
        Some(if items.len() == 1 {
            items.pop().unwrap_or_else(|| unreachable!())
        } else {
            Expr {
                kind: make(items),
                slice: None,
            }
        })
    }

    fn union_paths(&mut self) -> Option<Expr> {
        self.chain(
            "union",
            "a path after union",
            Self::except_paths,
            ExprKind::Union,
        )
    }

    fn except_paths(&mut self) -> Option<Expr> {
        self.chain(
            "except",
            "a path after except",
            Self::intersect_paths,
            ExprKind::Except,
        )
    }

    fn intersect_paths(&mut self) -> Option<Expr> {
        self.chain(
            "intersect",
            "a path after intersect",
            Self::path_expression,
            ExprKind::Intersect,
        )
    }

    fn slice(&mut self) -> Option<Slice> {
        let start = self.pos;
        if !self.eat("[") {
            return None;
        }
        let parsed = (|| {
            let first = self.integer()?;
            let end = if self.eat(":") {
                Some(self.integer().unwrap_or(i64::MAX))
            } else {
                None
            };
            self.eat("]").then_some(Slice { start: first, end })
        })();
        if parsed.is_none() {
            self.pos = start;
        }
        parsed
    }

    // PathExpression = !OrPredicates '(' _ UnionPaths _ ')' Slice? / ItemPath
    fn path_expression(&mut self) -> Option<Expr> {
        let start = self.pos;
        if self.at("(") {
            self.silent += 1;
            let predicate = self.or_predicates().is_some();
            self.silent -= 1;
            self.pos = start;
            if !predicate {
                self.pos += 1;
                if !self.nest() {
                    return None;
                }
                self.ws();
                let inner = self.union_paths();
                self.nesting -= 1;
                if let Some(mut e) = inner {
                    self.ws();
                    if self.eat(")") {
                        // (the group's slice replaces any its expression had)
                        e.slice = self.slice();
                        return Some(e);
                    }
                    self.expect("')'");
                }
                self.pos = start;
            }
        }
        self.item_path()
    }

    // ItemPath = '/'? PathStep ItemPathTrailingStep*
    fn item_path(&mut self) -> Option<Expr> {
        let start = self.pos;
        let absolute = self.eat("/");
        let Some((mut first, default_axis)) = self.path_step() else {
            self.pos = start;
            return None;
        };
        if !absolute && default_axis {
            first.axis = Axis::Descendant;
        }
        let mut steps = vec![first];
        loop {
            let save = self.pos;
            if !self.eat("/") {
                break;
            }
            match self.path_step() {
                Some((s, _)) => steps.push(s),
                None => {
                    self.pos = save;
                    break;
                }
            }
        }
        Some(Expr {
            kind: ExprKind::Path(Path { absolute, steps }),
            slice: None,
        })
    }

    fn axis(&mut self) -> Option<Axis> {
        const AXES: [(&str, Axis); 15] = [
            ("ancestor-or-self::", Axis::AncestorOrSelf),
            ("ancestor::", Axis::Ancestor),
            ("child::", Axis::Child),
            ("descendant-or-self::", Axis::DescendantOrSelf),
            ("descendant::", Axis::Descendant),
            ("following-sibling::", Axis::FollowingSibling),
            ("following::", Axis::Following),
            ("preceding-sibling::", Axis::PrecedingSibling),
            ("preceding::", Axis::Preceding),
            ("parent::", Axis::Parent),
            ("self::", Axis::Itself),
            ("//", Axis::DescendantOrSelf),
            ("/", Axis::Descendant),
            ("..", Axis::Parent),
            (".", Axis::Child),
        ];
        AXES.iter().find(|(w, _)| self.eat(w)).map(|&(_, a)| a)
    }

    // PathStep = PathStepAxis? PathStepType? OrPredicates? Slice?, with a
    // type or a predicate; and whether the axis was left out
    fn path_step(&mut self) -> Option<(Step, bool)> {
        let start = self.pos;
        let axis = self.axis();
        let after_axis = self.pos;
        let kind = {
            let save = self.pos;
            match self.name() {
                Some("project") => Some(Kind::Project),
                Some("task") => Some(Kind::Task),
                Some("note") => Some(Kind::Note),
                _ => {
                    self.pos = save;
                    None
                }
            }
        };
        if kind.is_some() {
            self.ws();
        }
        let pred = self.or_predicates();
        let slice = self.slice();
        if kind.is_none() && pred.is_none() {
            self.expect_at(after_axis, "a type (project, task or note) or a predicate");
            self.pos = start;
            return None;
        }
        Some((
            Step {
                axis: axis.unwrap_or(Axis::Child),
                kind,
                pred: pred.unwrap_or(Pred::Any),
                slice,
            },
            axis.is_none(),
        ))
    }

    // OrPredicates = AndPredicates (_ 'or' _ AndPredicates)*, remembered
    // by where it starts (the grammar reads it twice in places: pegjs's
    // cache)
    fn or_predicates(&mut self) -> Option<Pred> {
        let start = self.pos;
        if let Some(found) = self.memo.get(&start) {
            return found.clone().map(|(p, end)| {
                self.pos = end;
                p
            });
        }
        let parsed = self.predicates_chain("or", Self::and_predicates, Pred::Or);
        self.memo
            .insert(start, parsed.clone().map(|p| (p, self.pos)));
        parsed
    }

    fn and_predicates(&mut self) -> Option<Pred> {
        self.predicates_chain("and", Self::not_predicate, Pred::And)
    }

    fn predicates_chain(
        &mut self,
        keyword: &'static str,
        operand: fn(&mut Self) -> Option<Pred>,
        make: fn(Vec<Pred>) -> Pred,
    ) -> Option<Pred> {
        let first = operand(self)?;
        let mut items = vec![first];
        loop {
            let save = self.pos;
            self.ws();
            if !self.eat(keyword) {
                self.pos = save;
                break;
            }
            self.ws();
            match operand(self) {
                Some(p) => items.push(p),
                None => {
                    self.expect(if keyword == "or" {
                        "a predicate after or"
                    } else {
                        "a predicate after and"
                    });
                    self.pos = save;
                    break;
                }
            }
        }
        Some(if items.len() == 1 {
            items.pop().unwrap_or(Pred::Any)
        } else {
            make(items)
        })
    }

    // NotPredicate = (NotKeyword whitespace+)* PredicateExpression
    fn not_predicate(&mut self) -> Option<Pred> {
        let start = self.pos;
        let mut nots = 0usize;
        loop {
            let save = self.pos;
            if self.eat("not") {
                let before = self.pos;
                self.ws();
                if self.pos > before {
                    nots += 1;
                    continue;
                }
            }
            self.pos = save;
            break;
        }
        match self.predicate_expression() {
            Some(p) if nots % 2 == 1 => Some(Pred::Not(Box::new(p))),
            Some(p) => Some(p),
            None => {
                if nots > 0 {
                    self.expect("a predicate after not");
                }
                self.pos = start;
                None
            }
        }
    }

    // PredicateExpression = '(' _ OrPredicates _ ')' / ComparisionPredicate
    fn predicate_expression(&mut self) -> Option<Pred> {
        let start = self.pos;
        if self.eat("(") {
            if !self.nest() {
                return None;
            }
            self.ws();
            let inner = self.or_predicates();
            self.nesting -= 1;
            if let Some(p) = inner {
                self.ws();
                if self.eat(")") {
                    return Some(p);
                }
                self.expect("')'");
            }
            self.pos = start;
        }
        self.comparison()
    }

    fn relation(&mut self) -> Option<(Relation, Range<usize>)> {
        const RELATIONS: [(&str, Relation); 11] = [
            ("beginswith", Relation::BeginsWith),
            ("contains", Relation::Contains),
            ("endswith", Relation::EndsWith),
            ("like", Relation::Like),
            ("matches", Relation::Matches),
            ("=", Relation::Eq),
            ("!=", Relation::Ne),
            ("<=", Relation::Le),
            (">=", Relation::Ge),
            ("<", Relation::Lt),
            (">", Relation::Gt),
        ];
        let start = self.pos;
        RELATIONS
            .iter()
            .find(|(w, _)| self.eat(w))
            .map(|&(_, r)| (r, start..self.pos))
    }

    fn modifier(&mut self) -> Option<Modifier> {
        let start = self.pos;
        if self.eat("[") {
            let m = match self.peek() {
                Some('s') => Some(Modifier::S),
                Some('i') => Some(Modifier::I),
                Some('n') => Some(Modifier::N),
                Some('d') => Some(Modifier::D),
                _ => None,
            };
            if let Some(m) = m {
                self.pos += 1;
                if self.eat("]") {
                    return Some(m);
                }
            }
        }
        self.pos = start;
        None
    }

    // ComparisionPredicate = '*' / PredicateValue? _ Relation? _ Modifier? _ PredicateValue?
    fn comparison(&mut self) -> Option<Pred> {
        if self.eat("*") {
            return Some(Pred::Any);
        }
        let start = self.pos;
        let left = self.predicate_value();
        self.ws();
        let relation = self.relation();
        self.ws();
        let modifier = self.modifier();
        self.ws();
        let right = self.predicate_value();
        let id = self.cmps;
        let text = || Value::Attr("text".into());
        let cmp = match (left, right) {
            (None, None) => {
                self.expect_at(start, "a predicate");
                self.pos = start;
                return None;
            }
            (Some(Value::Attr(name)), None) if relation.is_none() => Cmp {
                id,
                left: Value::Attr(name),
                relation: None,
                modifier: Modifier::I,
                right: None,
            },
            (Some(left), None) if relation.is_none() => Cmp {
                id,
                left: text(),
                relation: Some((Relation::Contains, start..start)),
                modifier: modifier.unwrap_or(Modifier::I),
                right: Some(left),
            },
            (left, right) => Cmp {
                id,
                left: left.unwrap_or_else(text),
                relation: Some(relation.unwrap_or((Relation::Contains, start..start))),
                modifier: modifier.unwrap_or(Modifier::I),
                right,
            },
        };
        self.cmps += 1;
        Some(Pred::Cmp(Box::new(cmp)))
    }

    // PredicateValue = FunctionValue / StringValue
    fn predicate_value(&mut self) -> Option<Value> {
        let start = self.pos;
        if self.eat("@") {
            // AttributePathSegmentName (':' AttributePathSegmentName)*
            let seg = |p: &mut Self| -> Option<&'a str> {
                let r = p.rest();
                let end = r
                    .char_indices()
                    .find(|&(_, c)| c == ':' || !name_char(c))
                    .map_or(r.len(), |(i, _)| i);
                (end > 0).then(|| {
                    p.pos += end;
                    &r[..end]
                })
            };
            if let Some(name) = seg(self) {
                loop {
                    let save = self.pos;
                    if !(self.eat(":") && seg(self).is_some()) {
                        self.pos = save;
                        break;
                    }
                }
                return Some(Value::Attr(name.to_owned()));
            }
            self.expect("an attribute's name after @");
            self.pos = start;
        }
        if self.eat("count(") {
            if !self.nest() {
                return None;
            }
            let inner = self.item_path_expression();
            self.nesting -= 1;
            if let Some(e) = inner {
                if self.eat(")") {
                    self.counts += 1;
                    return Some(Value::Count(Box::new(e), self.counts - 1));
                }
                self.expect("')' to close count(");
            }
            self.pos = start;
        }
        self.string_value().map(Value::Str)
    }

    // StringValue = (_ (QuotedString / UnquotedString) _)+, joined, trimmed
    fn string_value(&mut self) -> Option<String> {
        let mut out = String::new();
        let mut any = false;
        loop {
            let save = self.pos;
            self.ws();
            let lead = &self.s[save..self.pos];
            let Some(s) = self.quoted().or_else(|| self.unquoted()) else {
                self.pos = save;
                break;
            };
            let after = self.pos;
            self.ws();
            out.push_str(lead);
            out.push_str(&s);
            out.push_str(&self.s[after..self.pos]);
            any = true;
        }
        any.then(|| js_trim(&out).to_owned())
    }

    fn quoted(&mut self) -> Option<String> {
        let start = self.pos;
        if self.eat("\"\"") {
            return Some(String::new());
        }
        if !self.eat("\"") {
            return None;
        }
        let mut out = String::new();
        while let Some(c) = self.peek() {
            match c {
                '"' if !out.is_empty() => {
                    self.pos += 1;
                    return Some(out);
                }
                '\\' => {
                    let e = match self.rest()[1..].chars().next() {
                        Some('"') => '"',
                        Some('\\') => '\\',
                        Some('/') => '/',
                        Some('b') => '\u{8}',
                        Some('f') => '\u{c}',
                        Some('n') => '\n',
                        Some('r') => '\r',
                        Some('t') => '\t',
                        _ => break,
                    };
                    out.push(e);
                    self.pos += 2;
                }
                c if c < ' ' || c == '\u{7f}' || c == '"' => break,
                c => {
                    out.push(c);
                    self.pos += c.len_utf8();
                }
            }
        }
        self.expect("'\"' to close the string");
        self.pos = start;
        None
    }

    fn unquoted(&mut self) -> Option<String> {
        let c = self.peek()?;
        if c.is_ascii_digit() || unquoted_punct(c) {
            self.pos += 1;
            return Some(c.to_string());
        }
        let start = self.pos;
        let name = self.name()?;
        if RESERVED.contains(&name) {
            self.pos = start;
            return None;
        }
        Some(name.to_owned())
    }
}

/// What is at `at` in `s`, for an error message: a word, a character, or
/// the end; and its length.
fn found(s: &str, at: usize) -> (String, usize) {
    let r = &s[at..];
    let Some(c) = r.chars().next() else {
        return ("the end of the query".into(), 0);
    };
    let len = if name_char(c) {
        r.char_indices()
            .find(|&(_, c)| !name_char(c) || c == ':')
            .map_or(r.len(), |(i, _)| i)
            .max(c.len_utf8())
    } else {
        c.len_utf8()
    };
    (format!("'{}'", &r[..len]), len)
}

fn list(items: &[&str]) -> String {
    match items {
        [] => String::new(),
        [one] => (*one).to_owned(),
        [init @ .., last] => format!("{} or {last}", init.join(", ")),
    }
}

/// Every comparison of an expression (to check the relations).
/// A `matches` comparison's pattern, compiled, or why it is refused. The
/// pattern is the text written at the right of `matches` in the query
/// (not an attribute's value: an outline's own text is not run as a
/// pattern), and it compares text (`[i]`, the default, or `[s]`). With
/// nothing at its right the comparison only asks whether the left is
/// there, as birch has it, and needs no pattern.
#[cfg(feature = "taskpaper-regex")]
fn compile(c: &Cmp) -> Result<Option<Matcher>, String> {
    match (&c.right, c.modifier) {
        (None, _) => Ok(None),
        (Some(Value::Str(s)), _) if s.is_empty() => Ok(None),
        (Some(Value::Str(pattern)), Modifier::I | Modifier::S) => {
            matcher(pattern, c.modifier == Modifier::I).map(Some)
        }
        (Some(Value::Str(_)), _) => {
            Err("matches compares text: use it with [i] or [s], not [n] or [d]".into())
        }
        _ => Err(
            "matches needs its pattern written in the query (in quotes), not taken from a tag"
                .into(),
        ),
    }
}
#[cfg(not(feature = "taskpaper-regex"))]
fn compile(_: &Cmp) -> Result<Option<Matcher>, String> {
    Err(
        "matches (regular expressions) is not in this build: use contains, beginswith or endswith"
            .into(),
    )
}

fn each_cmp(e: &Expr, f: &mut dyn FnMut(&Cmp)) {
    fn pred(p: &Pred, f: &mut dyn FnMut(&Cmp)) {
        match p {
            Pred::Any => {}
            Pred::And(v) | Pred::Or(v) => v.iter().for_each(|p| pred(p, f)),
            Pred::Not(p) => pred(p, f),
            Pred::Cmp(c) => {
                f(c);
                for v in [Some(&c.left), c.right.as_ref()].into_iter().flatten() {
                    if let Value::Count(e, _) = v {
                        each_cmp(e, f);
                    }
                }
            }
        }
    }
    match &e.kind {
        ExprKind::Path(p) => p.steps.iter().for_each(|s| pred(&s.pred, f)),
        ExprKind::Union(v) | ExprKind::Intersect(v) | ExprKind::Except(v) => {
            v.iter().for_each(|e| each_cmp(e, f))
        }
    }
}

impl Query {
    /// Read a query. The error says where and what was expected.
    ///
    /// ```
    /// use pandadown::taskpaper::Query;
    ///
    /// let e = Query::parse("/ancestor-or-self::").unwrap_err();
    /// assert_eq!(e.range, 19..19);
    /// assert_eq!(e.message, "at the end of the query: expected a type (project, task or note) or a predicate");
    /// ```
    pub fn parse(query: &str) -> Result<Query, QueryError> {
        let mut p = Parser {
            s: query,
            pos: 0,
            nesting: 0,
            silent: 0,
            far: 0,
            expected: Vec::new(),
            memo: HashMap::new(),
            fatal: None,
            cmps: 0,
            counts: 0,
        };
        let parsed = p.item_path_expression();
        if let Some(e) = p.fatal.take() {
            return Err(e);
        }
        let end = p.pos;
        let expr = match parsed {
            Some(e) if end == query.len() => e,
            _ => {
                let parsed_to = if parsed.is_some() { end } else { 0 };
                if parsed.is_some() {
                    p.expect_at(end, "the end of the query");
                }
                let at = p.far.max(parsed_to);
                let (what, len) = found(query, at);
                let place = if at == query.len() {
                    "at the end of the query".to_owned()
                } else {
                    format!("at character {}", query[..at].chars().count() + 1)
                };
                let message = if p.far == at && !p.expected.is_empty() {
                    if at == query.len() {
                        format!("{place}: expected {}", list(&p.expected))
                    } else {
                        format!("{place}: expected {}, found {what}", list(&p.expected))
                    }
                } else {
                    format!("{place}: unexpected {what}")
                };
                return Err(QueryError {
                    range: at..at + len,
                    message,
                });
            }
        };
        let mut refused: Option<(Range<usize>, String)> = None;
        let mut matchers: Vec<Option<Matcher>> = vec![None; p.cmps];
        each_cmp(&expr, &mut |c| {
            if refused.is_some() {
                return;
            }
            match &c.relation {
                Some((Relation::Like, range)) => {
                    refused = Some((
                        range.clone(),
                        "like is not supported (TaskPaper never matches with it): use contains, beginswith or endswith"
                            .into(),
                    ));
                }
                Some((Relation::Matches, range)) => match compile(c) {
                    Ok(m) => matchers[c.id] = m,
                    Err(message) => refused = Some((range.clone(), message)),
                },
                _ => {}
            }
        });
        if let Some((range, message)) = refused {
            return Err(QueryError { range, message });
        }
        Ok(Query {
            expr,
            cmps: p.cmps,
            counts: p.counts,
            matchers,
        })
    }

    /// The items that match, by their index in `outline.items`, in the
    /// outline's order. `now` is what relative dates (`today`, `+1 week`)
    /// count from. An error if evaluating it would visit more than 20
    /// million items (a hostile query on a big outline).
    pub fn evaluate(&self, outline: &Outline, now: DateTime) -> Result<Vec<usize>, QueryError> {
        let mut e = Eval::new(outline, now, self);
        let nodes = e.expr(&self.expr, ROOT)?;
        Ok(nodes
            .into_iter()
            .filter(|&n| n != ROOT)
            .map(|n| n - 1)
            .collect())
    }
}

/// The items to show for a filter: the matches and their ancestors, in
/// the outline's order.
pub fn with_ancestors(outline: &Outline, matches: &[usize]) -> Vec<usize> {
    let mut shown = vec![false; outline.items.len()];
    for &m in matches {
        let mut cur = Some(m);
        while let Some(i) = cur {
            if i >= shown.len() || shown[i] {
                break;
            }
            shown[i] = true;
            cur = outline.items[i].parent;
        }
    }
    (0..shown.len()).filter(|&i| shown[i]).collect()
}

// ------------------------------------------------------------- evaluation

const ROOT: usize = 0;
const NONE: usize = usize::MAX;

/// A value as birch's JavaScript has it: a string or a number (undefined
/// is `None` around it).
#[derive(Clone, Debug)]
enum V {
    S(String),
    N(f64),
}

/// JavaScript's `parseFloat`: the longest number at the start.
fn parse_float(s: &str) -> f64 {
    let t = s.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    let b = t.as_bytes();
    let mut i = 0;
    if matches!(b.first(), Some(b'+' | b'-')) {
        i = 1;
    }
    if t[i..].starts_with("Infinity") {
        return if b[0] == b'-' {
            f64::NEG_INFINITY
        } else {
            f64::INFINITY
        };
    }
    let digits = |i: &mut usize| {
        let s = *i;
        while *i < b.len() && b[*i].is_ascii_digit() {
            *i += 1;
        }
        *i > s
    };
    let mut any = digits(&mut i);
    if i < b.len() && b[i] == b'.' {
        let mut j = i + 1;
        if digits(&mut j) || any {
            any = true;
            i = j;
        }
    }
    if !any {
        return f64::NAN;
    }
    if i < b.len() && (b[i] == b'e' || b[i] == b'E') {
        let mut j = i + 1;
        if j < b.len() && (b[j] == b'+' || b[j] == b'-') {
            j += 1;
        }
        if digits(&mut j) {
            i = j;
        }
    }
    t[..i].parse().unwrap_or(f64::NAN)
}

/// JavaScript's conversion of a string to a number (for `<` between a
/// string and a number): decimal numbers only.
fn to_number(s: &str) -> f64 {
    let t = js_trim(s);
    match t {
        "" => 0.0,
        "Infinity" | "+Infinity" => f64::INFINITY,
        "-Infinity" => f64::NEG_INFINITY,
        _ if t
            .bytes()
            .all(|b| b.is_ascii_digit() || b"+-.eE".contains(&b)) =>
        {
            t.parse().unwrap_or(f64::NAN)
        }
        _ => f64::NAN,
    }
}

/// JavaScript's `<` and its kin: how `a` compares with `b`, `None` where
/// no order holds (NaN).
fn js_cmp(a: &V, b: &V) -> Option<std::cmp::Ordering> {
    match (a, b) {
        (V::S(x), V::S(y)) => Some(x.encode_utf16().cmp(y.encode_utf16())),
        (V::N(x), V::N(y)) => x.partial_cmp(y),
        (V::S(x), V::N(y)) => to_number(x).partial_cmp(y),
        (V::N(x), V::S(y)) => x.partial_cmp(&to_number(y)),
    }
}

fn js_eq(a: &Option<V>, b: &Option<V>) -> bool {
    match (a, b) {
        (None, None) => true,
        (Some(V::S(x)), Some(V::S(y))) => x == y,
        (Some(V::N(x)), Some(V::N(y))) => x == y,
        _ => false,
    }
}

fn relate(left: &Option<V>, relation: Relation, right: &Option<V>) -> bool {
    use std::cmp::Ordering::*;
    let order = || match (left, right) {
        (Some(a), Some(b)) => js_cmp(a, b),
        _ => None,
    };
    let strings = || match (left, right) {
        (Some(V::S(a)), Some(V::S(b))) => Some((a.as_str(), b.as_str())),
        _ => None,
    };
    match relation {
        Relation::Eq => js_eq(left, right),
        Relation::Ne => !js_eq(left, right),
        Relation::Lt => order() == Some(Less),
        Relation::Gt => order() == Some(Greater),
        Relation::Le => matches!(order(), Some(Less | Equal)),
        Relation::Ge => matches!(order(), Some(Greater | Equal)),
        Relation::BeginsWith => strings().is_some_and(|(a, b)| a.starts_with(b)),
        Relation::Contains => strings().is_some_and(|(a, b)| a.contains(b)),
        Relation::EndsWith => strings().is_some_and(|(a, b)| a.ends_with(b)),
        // (`like` is refused when the query is read; `matches` is
        // answered in `Eval::cmp`, with its compiled pattern)
        Relation::Like | Relation::Matches => false,
    }
}

/// The outline as birch's items: node 0 the root, node `i + 1` item `i`.
struct Eval<'a, 'o> {
    o: &'a Outline<'o>,
    now: DateTime,
    parent: Vec<usize>,
    /// the node after the node's subtree
    end: Vec<usize>,
    first_child: Vec<usize>,
    next_sibling: Vec<usize>,
    prev_sibling: Vec<usize>,
    work: u64,
    /// each comparison's two constants, once converted
    consts: Vec<[Option<Option<V>>; 2]>,
    /// counts of paths that do not depend on the item
    counts: Vec<Option<usize>>,
    /// the query's `matches` patterns, by comparison
    matchers: &'a [Option<Matcher>],
}

impl<'a, 'o> Eval<'a, 'o> {
    fn new(o: &'a Outline<'o>, now: DateTime, q: &'a Query) -> Self {
        let n = o.items.len() + 1;
        let mut parent = vec![NONE; n];
        let mut end = vec![n; n];
        let mut first_child = vec![NONE; n];
        let mut next_sibling = vec![NONE; n];
        let mut prev_sibling = vec![NONE; n];
        let mut last_child = vec![NONE; n];
        let mut open: Vec<usize> = Vec::new();
        for (i, it) in o.items.iter().enumerate() {
            let node = i + 1;
            let p = it.parent.map_or(ROOT, |p| p + 1);
            parent[node] = p;
            if last_child[p] == NONE {
                first_child[p] = node;
            } else {
                next_sibling[last_child[p]] = node;
                prev_sibling[node] = last_child[p];
            }
            last_child[p] = node;
            while open
                .last()
                .is_some_and(|&k| o.items[k - 1].depth >= it.depth)
            {
                if let Some(k) = open.pop() {
                    end[k] = node;
                }
            }
            open.push(node);
        }
        Eval {
            o,
            now,
            parent,
            end,
            first_child,
            next_sibling,
            prev_sibling,
            work: 0,
            consts: (0..q.cmps).map(|_| [None, None]).collect(),
            counts: vec![None; q.counts],
            matchers: &q.matchers,
        }
    }

    fn charge(&mut self, n: u64) -> Result<(), QueryError> {
        self.work += n;
        if self.work > WORK_LIMIT {
            return Err(QueryError {
                range: 0..0,
                message: format!(
                    "the query is too costly on this outline (it would look at more than {WORK_LIMIT} items)"
                ),
            });
        }
        Ok(())
    }

    fn expr(&mut self, e: &Expr, ctx: usize) -> Result<Vec<usize>, QueryError> {
        let mut r = match &e.kind {
            ExprKind::Path(p) => self.path(p, ctx)?,
            ExprKind::Union(v) => {
                let mut acc = Vec::new();
                for x in v {
                    let r = self.expr(x, ctx)?;
                    acc = union(&acc, &r);
                }
                acc
            }
            ExprKind::Intersect(v) => {
                let mut acc = self.expr(&v[0], ctx)?;
                for x in &v[1..] {
                    let r = self.expr(x, ctx)?;
                    acc = intersect(&acc, &r);
                }
                acc
            }
            ExprKind::Except(v) => {
                // a except (b except (c ...))
                let mut acc = self.expr(&v[v.len() - 1], ctx)?;
                for x in v[..v.len() - 1].iter().rev() {
                    let r = self.expr(x, ctx)?;
                    acc = except(&r, &acc);
                }
                acc
            }
        };
        slice(e.slice, &mut r);
        Ok(r)
    }

    fn path(&mut self, p: &Path, ctx: usize) -> Result<Vec<usize>, QueryError> {
        let mut contexts = vec![if p.absolute { ROOT } else { ctx }];
        for step in &p.steps {
            contexts = self.step(step, &contexts)?;
            if contexts.is_empty() {
                break;
            }
        }
        Ok(contexts)
    }

    fn step(&mut self, s: &Step, contexts: &[usize]) -> Result<Vec<usize>, QueryError> {
        if s.slice.is_none() && contexts.len() > 1 {
            return self.step_all(s, contexts);
        }
        let mut out = Vec::new();
        for &c in contexts {
            let mut r = Vec::new();
            for n in self.axis(s.axis, c) {
                self.charge(1)?;
                if self.test(s, n)? {
                    r.push(n);
                }
            }
            slice(s.slice, &mut r);
            out.extend(r);
        }
        if contexts.len() > 1 {
            out.sort_unstable();
            out.dedup();
        }
        Ok(out)
    }

    /// The nodes on `axis` from `c`, in the outline's order.
    fn axis(&self, axis: Axis, c: usize) -> Vec<usize> {
        let n = self.parent.len();
        let chain = |first: usize, next: &Vec<usize>| {
            let mut v = Vec::new();
            let mut k = first;
            while k != NONE {
                v.push(k);
                k = next[k];
            }
            v
        };
        match axis {
            Axis::AncestorOrSelf | Axis::Ancestor => {
                let first = if axis == Axis::Ancestor {
                    self.parent[c]
                } else {
                    c
                };
                let mut v = chain(first, &self.parent);
                v.reverse();
                v
            }
            Axis::Child => chain(self.first_child[c], &self.next_sibling),
            Axis::DescendantOrSelf => (c..self.end[c]).collect(),
            Axis::Descendant => (c + 1..self.end[c]).collect(),
            Axis::FollowingSibling => chain(self.next_sibling[c], &self.next_sibling),
            Axis::PrecedingSibling => {
                let mut v = chain(self.prev_sibling[c], &self.prev_sibling);
                v.reverse();
                v
            }
            Axis::Following => (c + 1..n).collect(),
            Axis::Preceding => (1..c.max(1)).collect(),
            Axis::Parent if self.parent[c] != NONE => vec![self.parent[c]],
            Axis::Parent => Vec::new(),
            Axis::Itself => vec![c],
        }
    }

    /// A step from many contexts at once, without a slice: the union of
    /// what each would give, in one pass over the outline.
    fn step_all(&mut self, s: &Step, contexts: &[usize]) -> Result<Vec<usize>, QueryError> {
        let n = self.parent.len();
        let mut ctx = vec![false; n];
        for &c in contexts {
            ctx[c] = true;
        }
        let mut hit = vec![false; n];
        match s.axis {
            Axis::Itself => hit.clone_from(&ctx),
            Axis::Child => (1..n).for_each(|k| hit[k] = ctx[self.parent[k]]),
            Axis::Parent => contexts
                .iter()
                .filter(|&&c| self.parent[c] != NONE)
                .for_each(|&c| hit[self.parent[c]] = true),
            Axis::Descendant | Axis::DescendantOrSelf => {
                let mut reach = 0;
                for k in 0..n {
                    let inside = k < reach;
                    if ctx[k] {
                        reach = reach.max(self.end[k]);
                    }
                    hit[k] = inside || (s.axis == Axis::DescendantOrSelf && ctx[k]);
                }
            }
            Axis::Ancestor | Axis::AncestorOrSelf => {
                // (a node walked up from has had its ancestors marked)
                let mut up = vec![false; n];
                for &c in contexts {
                    if s.axis == Axis::AncestorOrSelf {
                        hit[c] = true;
                    }
                    let mut p = self.parent[c];
                    while p != NONE && !up[p] {
                        up[p] = true;
                        hit[p] = true;
                        p = self.parent[p];
                    }
                }
            }
            Axis::Following => {
                let first = contexts.iter().copied().min().unwrap_or(n);
                (first + 1..n).for_each(|k| hit[k] = true);
            }
            Axis::Preceding => {
                let last = contexts.iter().copied().max().unwrap_or(0);
                (1..last).for_each(|k| hit[k] = true);
            }
            Axis::FollowingSibling => {
                let mut seen = vec![false; n];
                for k in 1..n {
                    let p = self.parent[k];
                    hit[k] = seen[p];
                    if ctx[k] {
                        seen[p] = true;
                    }
                }
            }
            Axis::PrecedingSibling => {
                let mut seen = vec![false; n];
                for k in (1..n).rev() {
                    let p = self.parent[k];
                    hit[k] = seen[p];
                    if ctx[k] {
                        seen[p] = true;
                    }
                }
            }
        }
        self.charge(n as u64)?;
        let mut out = Vec::new();
        for k in (0..n).filter(|&k| hit[k]) {
            self.charge(1)?;
            if self.test(s, k)? {
                out.push(k);
            }
        }
        Ok(out)
    }

    fn test(&mut self, s: &Step, node: usize) -> Result<bool, QueryError> {
        if let Some(kind) = s.kind
            && (node == ROOT || self.o.items[node - 1].kind != kind)
        {
            return Ok(false);
        }
        self.pred(&s.pred, node)
    }

    fn pred(&mut self, p: &Pred, node: usize) -> Result<bool, QueryError> {
        Ok(match p {
            Pred::Any => true,
            Pred::And(v) => {
                for p in v {
                    if !self.pred(p, node)? {
                        return Ok(false);
                    }
                }
                true
            }
            Pred::Or(v) => {
                for p in v {
                    if self.pred(p, node)? {
                        return Ok(true);
                    }
                }
                false
            }
            Pred::Not(p) => !self.pred(p, node)?,
            Pred::Cmp(c) => self.cmp(c, node)?,
        })
    }

    fn cmp(&mut self, c: &Cmp, node: usize) -> Result<bool, QueryError> {
        let left = self.value(c, 0, &c.left, node)?;
        let (Some((relation, _)), Some(right)) = (&c.relation, &c.right) else {
            return Ok(left.is_some());
        };
        if matches!(right, Value::Str(s) if s.is_empty()) {
            return Ok(left.is_some());
        }
        if *relation == Relation::Matches {
            // the pattern was compiled when the query was read; the left
            // is matched as it is written (the pattern says how case
            // counts), anywhere in it, as JavaScript's `match` does
            let Some(m) = self.matchers.get(c.id).and_then(Option::as_ref) else {
                return Ok(false);
            };
            let text = self.raw(&c.left, node)?;
            return Ok(text.is_some_and(|t| is_match(m, &t)));
        }
        let right = self.value(c, 1, right, node)?;
        Ok(relate(&left, *relation, &right))
    }

    /// A side of a comparison as text, not converted by the modifier.
    fn raw(&mut self, v: &Value, node: usize) -> Result<Option<String>, QueryError> {
        Ok(match v {
            Value::Str(s) => (!s.is_empty()).then(|| s.clone()),
            Value::Attr(name) => self.attribute(name, node),
            Value::Count(e, _) => Some(self.expr(e, node)?.len().to_string()),
        })
    }

    fn convert(&self, s: &str, m: Modifier) -> Option<V> {
        Some(match m {
            Modifier::I => V::S(s.to_lowercase()),
            Modifier::S => V::S(s.to_owned()),
            Modifier::N => V::N(parse_float(s)),
            Modifier::D => V::N(parse_date_time(s, self.now)?),
        })
    }

    /// A side of a comparison, converted by its modifier (an empty string
    /// is left as it is, as birch).
    fn value(
        &mut self,
        c: &Cmp,
        side: usize,
        v: &Value,
        node: usize,
    ) -> Result<Option<V>, QueryError> {
        let raw = match v {
            Value::Str(s) => {
                if s.is_empty() {
                    return Ok(None);
                }
                if let Some(k) = &self.consts[c.id][side] {
                    return Ok(k.clone());
                }
                let k = self.convert(s, c.modifier);
                self.consts[c.id][side] = Some(k.clone());
                return Ok(k);
            }
            Value::Attr(name) => match self.attribute(name, node) {
                Some(s) => s,
                None => return Ok(None),
            },
            Value::Count(e, id) => {
                let n = match self.counts[*id] {
                    Some(n) => n,
                    None => {
                        let n = self.expr(e, node)?.len();
                        if absolute(e) {
                            self.counts[*id] = Some(n);
                        }
                        n
                    }
                };
                n.to_string()
            }
        };
        Ok(if raw.is_empty() {
            Some(V::S(raw))
        } else {
            self.convert(&raw, c.modifier)
        })
    }

    /// An attribute of a node: `text` (the line after its indentation),
    /// `type`, or a tag's value (`""` without one).
    fn attribute(&self, name: &str, node: usize) -> Option<String> {
        if node == ROOT {
            return (name == "text").then(String::new);
        }
        let i = node - 1;
        let it = &self.o.items[i];
        match name {
            "text" => Some(self.o.text[it.indent.end..it.range.end].to_owned()),
            "type" => Some(it.kind.name().to_owned()),
            "id" => None,
            _ => self.o.tag_value(i, name).map(str::to_owned),
        }
    }
}

/// Does the expression not depend on the item it is evaluated from?
fn absolute(e: &Expr) -> bool {
    match &e.kind {
        ExprKind::Path(p) => p.absolute,
        ExprKind::Union(v) | ExprKind::Intersect(v) | ExprKind::Except(v) => v.iter().all(absolute),
    }
}

fn union(a: &[usize], b: &[usize]) -> Vec<usize> {
    let mut out = Vec::with_capacity(a.len() + b.len());
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => {
                out.push(a[i]);
                i += 1;
            }
            std::cmp::Ordering::Greater => {
                out.push(b[j]);
                j += 1;
            }
            std::cmp::Ordering::Equal => {
                out.push(a[i]);
                i += 1;
                j += 1;
            }
        }
    }
    out.extend_from_slice(&a[i..]);
    out.extend_from_slice(&b[j..]);
    out
}

fn intersect(a: &[usize], b: &[usize]) -> Vec<usize> {
    let mut out = Vec::new();
    let (mut i, mut j) = (0, 0);
    while i < a.len() && j < b.len() {
        match a[i].cmp(&b[j]) {
            std::cmp::Ordering::Less => i += 1,
            std::cmp::Ordering::Greater => j += 1,
            std::cmp::Ordering::Equal => {
                out.push(a[i]);
                i += 1;
                j += 1;
            }
        }
    }
    out
}

fn except(a: &[usize], b: &[usize]) -> Vec<usize> {
    let mut out = Vec::new();
    let mut j = 0;
    for &x in a {
        while j < b.len() && b[j] < x {
            j += 1;
        }
        if j >= b.len() || b[j] != x {
            out.push(x);
        }
    }
    out
}

/// birch's `sliceResultsFrom`.
fn slice(s: Option<Slice>, r: &mut Vec<usize>) {
    let Some(Slice { start, end }) = s else {
        return;
    };
    let len = r.len() as i64;
    if len == 0 {
        return;
    }
    let mut end = end.map(|e| e.min(len));
    let mut start = start;
    if start == 0 && end == Some(len) {
        return;
    }
    if start < 0 {
        start = (start + len).max(0);
    }
    start = start.min(len - 1);
    match &mut end {
        None => {
            let one = r[start as usize];
            r.clear();
            r.push(one);
        }
        Some(e) => {
            if *e < 0 {
                *e += len;
            }
            let e = (*e).max(start);
            r.truncate(e as usize);
            r.drain(..start as usize);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::taskpaper::Date;

    /// birch's fixture: one, two, three @t, four @t, five, six @t(23)
    const FIXTURE: &str = "one\n\ttwo\n\t\tthree @t\n\t\tfour @t\n\tfive\n\t\tsix @t(23)\n";

    fn now() -> DateTime {
        DateTime::new(Date::new(2012, 10, 31).unwrap(), 9, 0, 0, 0).unwrap()
    }

    /// The names (first words) of what a query finds in `text`.
    fn names(text: &str, q: &str) -> Vec<String> {
        let o = Outline::parse(text);
        let query = Query::parse(q).unwrap_or_else(|e| panic!("{q}: {e}"));
        query
            .evaluate(&o, now())
            .unwrap()
            .into_iter()
            .map(|i| o.body(i).split(' ').next().unwrap_or("").to_owned())
            .collect()
    }

    fn check(q: &str, want: &[&str]) {
        assert_eq!(names(FIXTURE, q), want, "{q}");
    }

    /// `matches`, with the `taskpaper-regex` feature: the `regex` crate's
    /// patterns, found anywhere in the text; case by the modifier.
    #[cfg(feature = "taskpaper-regex")]
    #[test]
    fn matches_regular_expressions() {
        let e = |q: &str| Query::parse(q).unwrap_err();
        // anywhere in the text, case not counting by default
        check("//@text matches \"^t\"", &["two", "three"]);
        check("//@text matches \"^T\"", &["two", "three"]);
        check("//@text matches[s] \"^T\"", &[]);
        check("//@text matches \"e$\"", &["one", "five"]);
        check("//@text matches \"@t\\\\(\\\\d+\\\\)\"", &["six"]);
        // the pattern as written: a class of capitals still means capitals
        // when case counts, and `\S` stays `\S` when it does not
        check("//@text matches[s] \"[A-Z]\"", &[]);
        check("//@text matches \"^\\\\S+$\"", &["one", "two", "five"]);
        // a tag's value; a tag that is not there matches nothing
        check("//@t matches \"^2\"", &["six"]);
        check("//@nothing matches \".*\"", &[]);
        // unquoted words are a pattern too; with `not`, `and`
        check("//@text matches fo.r", &["four"]);
        check("//not @text matches \"^t\" and @t", &["four", "six"]);
        // nothing at the right: is the left there (birch)
        check("//@t matches \"\"", &["three", "four", "six"]);
        // refused in words, at the relation
        let bad = e("//@text matches \"(?<=a)b\"");
        assert!(
            bad.message
                .starts_with("matches: the pattern cannot be used: "),
            "{}",
            bad.message
        );
        assert!(bad.message.contains("look-around"), "{}", bad.message);
        assert!(!bad.message.contains('\n'));
        assert_eq!(bad.range, 8..15);
        assert!(
            e("//@text matches \"(a)\\\\1\"")
                .message
                .contains("backreferences")
        );
        assert!(e("//@text matches \"a(\"").message.starts_with("matches: "));
        assert!(
            e("//@text matches \"a{1000}{1000}{1000}\"")
                .message
                .starts_with("matches: ")
        );
        assert!(e("//@text matches[n] \"1\"").message.contains("[i] or [s]"));
        assert!(e("//@text matches @t").message.contains("in the query"));
        // linear: a pattern that makes a backtracking engine take forever
        let text = format!("- {}!\n", "a".repeat(100_000));
        let o = Outline::parse(&text);
        let q = Query::parse("//@text matches \"^- (a+)+$\"").unwrap();
        let start = std::time::Instant::now();
        assert!(q.evaluate(&o, now()).unwrap().is_empty());
        assert!(start.elapsed() < std::time::Duration::from_secs(5));
    }

    /// birch's `item-path-spec.coffee`, on its fixture written as text
    /// (an item's text holds its tags here: `three @t`).
    #[test]
    fn birch_spec() {
        check("/one", &["one"]);
        check("//one union //e", &["one", "three", "five"]);
        check("/* union //two", &["one", "two"]);
        check("//three intersect //@t", &["three"]);
        check("//* except //@t", &["one", "two", "five"]);
        check("(//three except //two)", &["three"]);
        check("(//cantfindme except //two)", &[]);
        check(
            "(//one union //two union //three except //two)",
            &["one", "two", "three"],
        );
        check(
            "((//one union //two union //three) except //two)",
            &["one", "three"],
        );
        check("(//@t)[0]", &["three"]);
        check("(//@t union //e)[0]", &["one"]);
        check("one", &["one"]);
        check("child::*", &["one"]);
        check(
            "descendant-or-self::*",
            &["one", "two", "three", "four", "five", "six"],
        );
        check("/one//*", &["two", "three", "four", "five", "six"]);
        check(
            "/one/descendant::*",
            &["two", "three", "four", "five", "six"],
        );
        check("/one///*", &["one", "two", "three", "four", "five", "six"]);
        check("/one/two/following-sibling::*", &["five"]);
        check("/one/two/following::*", &["three", "four", "five", "six"]);
        check("/one/five/preceding-sibling::*", &["two"]);
        check("/one/five/preceding::*", &["one", "two", "three", "four"]);
        check("/one/five/self::*", &["five"]);
        check("//three/ancestor-or-self::*", &["one", "two", "three"]);
        check("//three/ancestor::*", &["one", "two"]);
        check("/one/two/..*", &["one"]);
        check("/one/two/parent::*", &["one"]);
        check("//count(*) = 0", &["three", "four", "six"]);
        check("//@text = \"one\"[0]", &["one"]);
        check("//@text = \"one\"", &["one"]);
        check("//@text = \"oNe\"", &["one"]);
        check("//@text one", &["one"]);
        check("//one", &["one"]);
        check("//= one", &["one"]);
        check("//@t 23", &["six"]);
        check("//@t", &["three", "four", "six"]);
        check("//w and o", &["two"]);
        check("//w or i", &["two", "five", "six"]);
        check("//not e", &["two", "four", "six"]);
        check("/one/two", &["two"]);
        check("/one/not two", &["five"]);
        check("/one/not not two", &["two"]);
        check("/one/not not not two", &["five"]);
        check("//(@text e and not @t) or @t = 23", &["one", "five", "six"]);
        check("//e and @t or not @t", &["one", "two", "three", "five"]);
        check("//(e and @t) or not @t", &["one", "two", "three", "five"]);
        check("//e and (@t or not v)", &["one", "three"]);
        check("//(not @t)", &["one", "two", "five"]);
        check("//((not @t))", &["one", "two", "five"]);
        check("//(((not @t)) or @t = 23)", &["one", "two", "five", "six"]);
        check("//not (@t or e)", &["two"]);
        check("//@t = 23", &["six"]);
        check("//\"\"", &["one", "two", "three", "four", "five", "six"]);
        check("//@t != 23", &["one", "two", "three", "four", "five"]);
        check("//@t < 23", &["three", "four"]);
        check("//@t <= 23", &["three", "four", "six"]);
        check("//@t > 09", &["six"]);
        check("//@t >= 09", &["six"]);
        check("//beginswith o", &["one"]);
        check("//contains ne", &["one"]);
        check("//endswith ne", &["one"]);
        check("//@t[0]", &["three"]);
        check("//@t[1]", &["four"]);
        check("//@t[2]", &["six"]);
        check("//@t[300]", &["six"]);
        check("//@t[-1]", &["six"]);
        check("//@t[-2]", &["four"]);
        check("//@t[-3]", &["three"]);
        check("//@t[-300]", &["three"]);
        check("//@t[0:1]", &["three"]);
        check("//@t[0:2]", &["three", "four"]);
        check("//@t[0:3]", &["three", "four", "six"]);
        check("//@t[0:300]", &["three", "four", "six"]);
        check("//@t[0:-1]", &["three", "four"]);
        check("//@t[0:-2]", &["three"]);
        check("//@t[0:-3]", &[]);
        check("//@t[0:]", &["three", "four", "six"]);
        check("//@t1 = v1", &[]);
        check("\"one\"", &["one"]);
        check("0", &[]);
        // from several contexts, merged
        check("//one or two/ancestor::*", &["one"]);
        check(
            "/descendant::one or two/descendant::*",
            &["two", "three", "four", "five", "six"],
        );
    }

    /// The same on items of birch's that set their text.
    #[test]
    fn birch_spec_values() {
        let t = |text: &str, q: &str, want: &[&str]| assert_eq!(names(text, q), want, "{q}");
        t(
            "Being all INSENSITIVE\n",
            "@text contains insensitive",
            &["Being"],
        );
        t(
            "Being all INSENSITIVE\n",
            "@text contains [s] insensitive",
            &[],
        );
        t(
            "Being all INSENSITIVE\n",
            "@text contains [s] INSENSITIVE",
            &["Being"],
        );
        t("INSENSITIVE\n", "@text insensitive", &["INSENSITIVE"]);
        t("INSENSITIVE\n", "@text [s] insensitive", &[]);
        t("INSENSITIVE\n", "[s] INSENSITIVE", &["INSENSITIVE"]);
        t("INSENSITIVE\n", "= insensitive", &["INSENSITIVE"]);
        t("INSENSITIVE\n", "= [s] insensitive", &[]);
        t("1.0\n", "@text = 1.0", &["1.0"]);
        t("1.0\n", "@text = 1", &[]);
        t("1.0\n", "@text = [n] 1", &["1.0"]);
        t("1.0\n", "@text beginswith[n] 1.0", &[]);
        t("1.0\n", "@text contains[n] 1.0", &[]);
        let dated = "2012-11-01\nx @due(tomorrow 2pm)\n";
        t(dated, "@text = 2012-11-01", &["2012-11-01"]);
        t(dated, "@text = 2012-11-1", &[]);
        t(dated, "@text = [d] 2012-11-1", &["2012-11-01"]);
        t(dated, "@due = [d] tomorrow 2pm +1s -1s", &["x"]);
        t(dated, "@due = [d] today 2pm +1d +1s -1s", &["x"]);
        t(dated, "@due = [d] tomorrow 2pm + 1s", &[]);
        t("find this string\n", "find this string", &["find"]);
        t("notandor\n", "notandor", &["notandor"]);
        t(
            "one is here\ntwo is here\none is here or two is here\n",
            "//one is here or two is here",
            &["one", "two", "one"],
        );
        t(
            "one is here\ntwo is here\none is here or two is here\n",
            "//\"one is here or two is here\"",
            &["one"],
        );
        t("0one\n", "0", &["0one"]);
        t("0one\n", "0one", &["0one"]);
        t("x @t1(v1)\n", "//@t1 = v1", &["x"]);
        t("find a ü\n", "//\"ü\"", &["find"]);
        t("find a ü\n", "//find a ü", &["find"]);
        t(
            "find in chinese 其為人也孝弟\n",
            "//find in chinese 其為人也孝弟",
            &["find"],
        );
        t(
            "a @t @m\nb @t(1) @m(2)\nc @t(5) @m(5)\n",
            "//@t and (@t = @m)",
            &["a", "c"],
        );
        t("a @m(1)\n\tb\n", "//@m = count(.*)", &["a"]);
    }

    #[test]
    fn types() {
        let text = "Inbox:\n\t- call @phone\n\ta note\n\tSub:\n\t\t- deep @done\n";
        let t = |q: &str, want: &[&str]| assert_eq!(names(text, q), want, "{q}");
        t("//project", &["Inbox", "Sub"]);
        t("project Inbox//task", &["call", "deep"]);
        t("//task", &["call", "deep"]);
        t("//note", &["a"]);
        t("//@type = task and not @done", &["call"]);
        t("//project Sub/task", &["deep"]);
        t("//projects", &[]);
    }

    #[test]
    fn errors_say_where() {
        let e = |q: &str| Query::parse(q).unwrap_err();
        assert_eq!(e("/ancestor-or-self::").range, 19..19);
        assert_eq!(e("(a").message, "at the end of the query: expected ')'");
        assert_eq!(
            e("a union").message,
            "at the end of the query: expected a path after union"
        );
        assert_eq!(
            e("//task and @done").message,
            "at character 8: expected a predicate or the end of the query, found 'and'"
        );
        assert_eq!(
            e("\"open").message,
            "at the end of the query: expected '\"' to close the string"
        );
        #[cfg(not(feature = "taskpaper-regex"))]
        {
            assert!(e("//@text matches \"a.*\"").message.starts_with("matches"));
            assert_eq!(e("//@text matches \"a.*\"").range, 8..15);
        }
        assert!(e("x like y").message.starts_with("like"));
        let deep = "(".repeat(100) + "a" + &")".repeat(100);
        assert!(e(&deep).message.contains("nests"));
        assert!(Query::parse("/////union").is_err());
        assert!(Query::parse("").is_err());
    }

    #[test]
    fn not_quadratic_on_long_queries() {
        let q = vec!["a"; 50_000].join(" or ");
        assert!(Query::parse(&q).is_ok());
        let q = vec!["//a"; 20_000].join(" except ");
        let o = Outline::parse(FIXTURE);
        assert!(Query::parse(&q).unwrap().evaluate(&o, now()).is_ok());
    }

    /// birch's performance case: a tree of 3905 items.
    #[test]
    fn union_and_except_efficiently() {
        fn branch(out: &mut String, depth: usize, level: usize) {
            for _ in 0..5 {
                out.push_str(&"\t".repeat(level));
                out.push_str(if depth == 2 {
                    "hello @done\n"
                } else {
                    "hello\n"
                });
                if depth > 0 {
                    branch(out, depth - 1, level + 1);
                }
            }
        }
        let mut text = String::new();
        branch(&mut text, 4, 0);
        let o = Outline::parse(&text);
        assert_eq!(o.items.len(), 3905);
        let count = |q: &str| Query::parse(q).unwrap().evaluate(&o, now()).unwrap().len();
        assert_eq!(count("not @done"), 3905 - 125);
        assert_eq!(count("@done//*"), 125 * 30);
        // what is neither done nor under a done item: the first two levels
        // (birch's spec says 36 here; its tree, as read, gives 30)
        assert_eq!(count("not @done except @done//*"), 30);
    }

    #[test]
    fn hostile_queries_are_bounded() {
        let text = "- x\n".repeat(100_000);
        let o = Outline::parse(&text);
        let t = std::time::Instant::now();
        // following from every item, a slice keeping each apart: quadratic
        let r = Query::parse("//*/following::*[0:]")
            .unwrap()
            .evaluate(&o, now());
        assert!(r.is_err());
        // a count from every item: quadratic too
        let r = Query::parse("//count(following::*) > 1")
            .unwrap()
            .evaluate(&o, now());
        assert!(r.is_err());
        // without a slice, from all at once: linear
        let r = Query::parse("//*/following::*")
            .unwrap()
            .evaluate(&o, now());
        assert_eq!(r.unwrap().len(), 99_999);
        // an absolute count is counted once
        let r = Query::parse("//count(//*) > 1")
            .unwrap()
            .evaluate(&o, now());
        assert_eq!(r.unwrap().len(), 100_000);
        assert!(t.elapsed().as_secs() < 30);
    }

    #[test]
    fn ancestors_of_matches() {
        let o = Outline::parse("A:\n\t- a\n\tB:\n\t\t- b @x\n- c @x\n");
        let q = Query::parse("//@x").unwrap();
        let m = q.evaluate(&o, now()).unwrap();
        assert_eq!(m, [3, 4]);
        assert_eq!(with_ancestors(&o, &m), [0, 2, 3, 4]);
    }

    #[test]
    fn js_numbers() {
        assert_eq!(parse_float("1.5abc"), 1.5);
        assert_eq!(parse_float(" -2e3x"), -2000.0);
        assert_eq!(parse_float(".5"), 0.5);
        assert!(parse_float("abc").is_nan());
        assert_eq!(to_number(""), 0.0);
        assert!(to_number("1x").is_nan());
        assert_eq!(to_number(" 12 "), 12.0);
    }
}

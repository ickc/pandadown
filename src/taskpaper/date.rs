//! Dates without a clock: civil dates (the proleptic Gregorian calendar),
//! and the date-time expressions of TaskPaper 3's queries (birch-outline's
//! `date-time-parser.pegjs`, MIT, Jesse Grosjean), evaluated against a
//! "now" the caller gives. Times are local and naive: no time zones, no
//! daylight saving (a day is always 24 hours).

use std::fmt;

/// A day: year, month (1–12) and day (1–31) of the proleptic Gregorian
/// calendar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Date {
    year: i32,
    month: u8,
    day: u8,
}

/// A moment of a day, to the millisecond: the "now" that queries compare
/// relative dates (`today`, `+1 week`) against.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DateTime {
    pub date: Date,
    /// Milliseconds since midnight (below 86,400,000).
    ms: u32,
}

fn is_leap(y: i64) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}

fn days_in_month(y: i64, m: u32) -> u32 {
    match m {
        2 if is_leap(y) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// Days since 1970-01-01 (Howard Hinnant's `days_from_civil`).
fn days_from_civil(y: i64, m: u32, d: u32) -> i64 {
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let m = i64::from(m);
    let doy = (153 * (if m > 2 { m - 3 } else { m + 9 }) + 2) / 5 + i64::from(d) - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    era * 146_097 + doe - 719_468
}

/// The civil date of a day count (`civil_from_days`).
fn civil_from_days(z: i64) -> (i64, u32, u32) {
    let z = z + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let d = (doy - (153 * mp + 2) / 5 + 1) as u32;
    let m = if mp < 10 { mp + 3 } else { mp - 9 } as u32;
    (yoe + era * 400 + i64::from(m <= 2), m, d)
}

const DAY_MS: i64 = 86_400_000;
/// JavaScript's dates reach 100,000,000 days either side of 1970: beyond,
/// a date is invalid (as birch's, which are JavaScript's).
const MAX_MS: i64 = 8_640_000_000_000_000;

impl Date {
    /// The date, if it is one (month 1–12, day in the month; a year within
    /// ±200,000).
    pub fn new(year: i32, month: u32, day: u32) -> Option<Date> {
        ((1..=12).contains(&month)
            && day >= 1
            && day <= days_in_month(i64::from(year), month)
            && (-200_000..=200_000).contains(&year))
        .then_some(Date {
            year,
            month: month as u8,
            day: day as u8,
        })
    }

    pub fn year(self) -> i32 {
        self.year
    }

    pub fn month(self) -> u32 {
        u32::from(self.month)
    }

    pub fn day(self) -> u32 {
        u32::from(self.day)
    }

    /// `YYYY-MM-DD` at the start of `s` (after spaces), as a tag's value
    /// begins: `2026-07-05`, `2026-07-05 17:00`; anything else is `None`.
    pub fn parse_prefix(s: &str) -> Option<Date> {
        let b = s.trim_start().as_bytes().get(..10)?;
        let digits = |r: std::ops::Range<usize>| {
            b[r].iter().try_fold(0u32, |n, &c| {
                c.is_ascii_digit().then(|| n * 10 + u32::from(c - b'0'))
            })
        };
        if b[4] != b'-' || b[7] != b'-' {
            return None;
        }
        Date::new(digits(0..4)? as i32, digits(5..7)?, digits(8..10)?)
    }

    /// Days since 1970-01-01.
    pub fn days(self) -> i64 {
        days_from_civil(i64::from(self.year), self.month(), self.day())
    }

    /// The date `n` days later (earlier if negative), if it is one.
    pub fn add_days(self, n: i64) -> Option<Date> {
        let (y, m, d) = civil_from_days(self.days().checked_add(n)?);
        Date::new(i32::try_from(y).ok()?, m, d)
    }
}

impl fmt::Display for Date {
    /// `YYYY-MM-DD`.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{:04}-{:02}-{:02}", self.year, self.month, self.day)
    }
}

impl DateTime {
    /// A moment of `date`, if the time is one (hour below 24, minute and
    /// second below 60, millisecond below 1000).
    pub fn new(date: Date, hour: u32, minute: u32, second: u32, ms: u32) -> Option<DateTime> {
        (hour < 24 && minute < 60 && second < 60 && ms < 1000).then_some(DateTime {
            date,
            ms: ((hour * 60 + minute) * 60 + second) * 1000 + ms,
        })
    }

    /// The start of `date`.
    pub fn midnight(date: Date) -> DateTime {
        DateTime { date, ms: 0 }
    }

    /// Milliseconds since 1970-01-01 00:00 (local, naive).
    fn epoch_ms(self) -> i64 {
        self.date.days() * DAY_MS + i64::from(self.ms)
    }
}

/// A moment as birch's moment.js holds it: milliseconds since 1970 (local,
/// naive), or invalid.
#[derive(Clone, Copy, Debug)]
struct M(Option<i64>);

fn valid(ms: i64) -> M {
    M((-MAX_MS..=MAX_MS).contains(&ms).then_some(ms))
}

/// moment.js's units.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Ms,
    Second,
    Minute,
    Hour,
    Day,
    Week,
    IsoWeek,
    Month,
    Quarter,
    Year,
}

/// A duration: moment.js's three parts, added in this order.
#[derive(Clone, Copy, Debug, Default)]
struct Duration {
    ms: i64,
    days: i64,
    months: i64,
}

impl Duration {
    fn of(n: i64, unit: Unit) -> Duration {
        let mut d = Duration::default();
        let ms = |k: i64| n.saturating_mul(k);
        match unit {
            Unit::Ms => d.ms = n,
            Unit::Second => d.ms = ms(1000),
            Unit::Minute => d.ms = ms(60_000),
            Unit::Hour => d.ms = ms(3_600_000),
            Unit::Day => d.days = n,
            Unit::Week | Unit::IsoWeek => d.days = n.saturating_mul(7),
            Unit::Month => d.months = n,
            Unit::Quarter => d.months = n.saturating_mul(3),
            Unit::Year => d.months = n.saturating_mul(12),
        }
        d
    }
}

impl M {
    fn parts(self) -> Option<(i64, u32, u32, i64)> {
        let ms = self.0?;
        let days = ms.div_euclid(DAY_MS);
        let (y, m, d) = civil_from_days(days);
        Some((y, m, d, ms.rem_euclid(DAY_MS)))
    }

    fn from_parts(y: i64, m: u32, d: u32, time: i64) -> M {
        if !(-300_000..=300_000).contains(&y) {
            return M(None);
        }
        valid(days_from_civil(y, m, d) * DAY_MS + time)
    }

    /// `moment([y, m0, d])`: invalid unless the date is one.
    fn civil(y: i64, m0: i64, d: i64) -> M {
        if !(0..12).contains(&m0) || d < 1 || !(-300_000..=300_000).contains(&y) {
            return M(None);
        }
        let m = m0 as u32 + 1;
        if d > i64::from(days_in_month(y, m)) {
            return M(None);
        }
        M::from_parts(y, m, d as u32, 0)
    }

    /// The day of the week, Sunday 0.
    fn weekday(self) -> Option<i64> {
        Some((self.0?.div_euclid(DAY_MS) + 4).rem_euclid(7))
    }

    fn start_of(self, unit: Unit) -> M {
        let Some((y, m, d, t)) = self.parts() else {
            return self;
        };
        let floor = |k: i64| M::from_parts(y, m, d, t - t.rem_euclid(k));
        match unit {
            Unit::Ms => self,
            Unit::Second => floor(1000),
            Unit::Minute => floor(60_000),
            Unit::Hour => floor(3_600_000),
            Unit::Day => M::from_parts(y, m, d, 0),
            Unit::Week | Unit::IsoWeek => {
                // the locale's week (en: from Sunday), or ISO's (Monday)
                let back =
                    (self.weekday().unwrap_or(0) - i64::from(unit == Unit::IsoWeek)).rem_euclid(7);
                M::from_parts(y, m, d, 0).add(Duration::of(-back, Unit::Day))
            }
            Unit::Month => M::from_parts(y, m, 1, 0),
            Unit::Quarter => M::from_parts(y, (m - 1) / 3 * 3 + 1, 1, 0),
            Unit::Year => M::from_parts(y, 1, 1, 0),
        }
    }

    /// moment.js's `add`: the milliseconds, then the days (the date moves,
    /// the time stays), then the months (the day kept, or the month's last).
    fn add(self, dur: Duration) -> M {
        let mut m = self;
        if dur.ms != 0 {
            m = match m.0.and_then(|x| x.checked_add(dur.ms)) {
                Some(x) => valid(x),
                None => M(None),
            };
        }
        if dur.days != 0 {
            m = match m
                .0
                .and_then(|x| dur.days.checked_mul(DAY_MS)?.checked_add(x))
            {
                Some(x) => valid(x),
                None => M(None),
            };
        }
        if dur.months != 0 {
            let Some((y, mo, d, t)) = m.parts() else {
                return m;
            };
            let Some(total) = (y * 12 + i64::from(mo) - 1).checked_add(dur.months) else {
                return M(None);
            };
            let (y, mo) = (total.div_euclid(12), total.rem_euclid(12) as u32 + 1);
            if !(-300_000..=300_000).contains(&y) {
                return M(None);
            }
            m = M::from_parts(y, mo, d.min(days_in_month(y, mo)), t);
        }
        m
    }

    /// `.month(m0)` then `.date(day)`: day overflows into the months after
    /// (as JavaScript's `setDate`).
    fn set_month_day(self, m0: u32, day: i64) -> M {
        let Some((y, _, _, t)) = self.parts() else {
            return self;
        };
        M::from_parts(y, m0 + 1, 1, t).add(Duration::of(day - 1, Unit::Day))
    }
}

/// A cursor over a date-time expression, matched without regard to case.
struct P<'a> {
    s: &'a str,
    i: usize,
    now: M,
}

impl P<'_> {
    fn rest(&self) -> &str {
        &self.s[self.i..]
    }

    /// Does the rest begin with `w` (ASCII, any case)?
    fn at(&self, w: &str) -> bool {
        let r = self.rest().as_bytes();
        r.len() >= w.len() && r[..w.len()].eq_ignore_ascii_case(w.as_bytes())
    }

    fn eat(&mut self, w: &str) -> bool {
        let ok = self.at(w);
        if ok {
            self.i += w.len();
        }
        ok
    }

    /// The first of `words` that the rest begins with, taken.
    fn eat_any<'w>(&mut self, words: &[&'w str]) -> Option<&'w str> {
        words.iter().copied().find(|w| self.eat(w))
    }

    fn ws(&mut self) {
        let r = self.rest();
        self.i += r.len() - r.trim_start_matches([' ', '\t', '\n', '\r']).len();
    }

    /// `[0-9]+`, saturating.
    fn integer(&mut self) -> Option<i64> {
        let r = self.rest();
        let n = r.len() - r.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        if n == 0 {
            return None;
        }
        let v = r[..n].bytes().fold(0i64, |v, c| {
            v.saturating_mul(10).saturating_add(i64::from(c - b'0'))
        });
        self.i += n;
        Some(v)
    }

    fn duration_unit(&mut self) -> Option<Unit> {
        if self
            .eat_any(&["milliseconds", "millisecond", "ms"])
            .is_some()
        {
            return Some(Unit::Ms);
        }
        if self.eat_any(&["seconds", "second", "sec"]).is_some()
            || (!self.at("sa") && !self.at("su") && self.eat("s"))
        {
            return Some(Unit::Second);
        }
        if self
            .eat_any(&["minutes", "minute", "mins", "min"])
            .is_some()
            || (!self.at("mo") && !self.at("ma") && self.eat("m"))
        {
            return Some(Unit::Minute);
        }
        if self.eat_any(&["hours", "hour", "h"]).is_some() {
            return Some(Unit::Hour);
        }
        if self.eat_any(&["days", "day"]).is_some() || (!self.at("de") && self.eat("d")) {
            return Some(Unit::Day);
        }
        if self.eat_any(&["weeks", "week"]).is_some() || (!self.at("we") && self.eat("w")) {
            return Some(Unit::Week);
        }
        if self.eat_any(&["isoweeks", "isoweek"]).is_some()
            || (!self.at("isowe") && self.eat("isow"))
        {
            return Some(Unit::IsoWeek);
        }
        if self.eat_any(&["months", "month"]).is_some() || (!self.at("oc") && self.eat("o")) {
            return Some(Unit::Month);
        }
        if self.eat_any(&["quarters", "quarter", "q"]).is_some() {
            return Some(Unit::Quarter);
        }
        if self.eat_any(&["years", "year", "y"]).is_some() {
            return Some(Unit::Year);
        }
        None
    }

    fn period(&mut self) -> Option<bool> {
        if self.eat("pm") {
            Some(true)
        } else if self.eat("am") {
            Some(false)
        } else {
            None
        }
    }

    /// Is the rest a duration unit or a period (a look-ahead)?
    fn at_unit(&mut self) -> bool {
        let i = self.i;
        let found = self.duration_unit().is_some();
        self.i = i;
        found
    }

    fn at_period(&mut self) -> bool {
        let i = self.i;
        let found = self.period().is_some();
        self.i = i;
        found
    }

    fn absolute_date(&mut self) -> Option<M> {
        let start = self.i;
        let year = self.integer()?;
        self.ws();
        let ok = !self.at_unit()
            && {
                self.ws();
                !self.at_period()
            }
            && {
                self.ws();
                !self.at(":")
            };
        if !ok {
            self.i = start;
            return None;
        }
        let part = |p: &mut Self| {
            let at = p.i;
            if p.eat("-")
                && let Some(n) = p.integer()
            {
                return Some(n);
            }
            p.i = at;
            None
        };
        let month = part(self).map_or(0, |m| m - 1);
        let day = part(self).unwrap_or(1);
        Some(M::civil(year, month, day))
    }

    fn specifier(&mut self) -> Option<&'static str> {
        self.eat_any(&["this", "next", "last"])
    }

    fn relative_month(&mut self) -> Option<M> {
        const MONTHS: [&str; 23] = [
            "january",
            "jan",
            "february",
            "feb",
            "march",
            "mar",
            "april",
            "apr",
            "may",
            "june",
            "jun",
            "july",
            "jul",
            "august",
            "aug",
            "september",
            "sep",
            "october",
            "oct",
            "november",
            "nov",
            "december",
            "dec",
        ];
        let start = self.i;
        let spec = self.specifier();
        self.ws();
        let Some(k) = MONTHS.iter().position(|m| self.eat(m)) else {
            self.i = start;
            return None;
        };
        // (two names a month but May's one)
        let month = if k <= 8 { k / 2 } else { k.div_ceil(2) } as u32;
        self.ws();
        let day = self.integer().unwrap_or(1);
        let m = self.now.start_of(Unit::Day).set_month_day(month, day);
        Some(match spec {
            Some("next") => m.add(Duration::of(1, Unit::Year)),
            Some("last") => m.add(Duration::of(-1, Unit::Year)),
            _ => m,
        })
    }

    fn relative_day_of_week(&mut self) -> Option<M> {
        let start = self.i;
        let spec = self.specifier();
        self.ws();
        let day = if self.eat("monday") || (!self.at("mont") && self.eat("mon")) {
            1
        } else if self.eat_any(&["tuesday", "tue"]).is_some() {
            2
        } else if self.eat_any(&["wednesday", "wed"]).is_some() {
            3
        } else if self.eat_any(&["thursday", "thu"]).is_some() {
            4
        } else if self.eat_any(&["friday", "fri"]).is_some() {
            5
        } else if self.eat_any(&["saturday", "sat"]).is_some() {
            6
        } else if self.eat_any(&["sunday", "sun"]).is_some() {
            0
        } else {
            self.i = start;
            return None;
        };
        let today = self.now.start_of(Unit::Day);
        let m = today.add(Duration::of(day - today.weekday().unwrap_or(0), Unit::Day));
        Some(match spec {
            Some("next") => m.add(Duration::of(1, Unit::Week)),
            Some("last") => m.add(Duration::of(-1, Unit::Week)),
            _ => m,
        })
    }

    fn relative_duration(&mut self) -> Option<M> {
        let start = self.i;
        let spec = self.specifier()?;
        self.ws();
        let Some(unit) = self.duration_unit() else {
            self.i = start;
            return None;
        };
        let m = self.now.start_of(unit);
        Some(match spec {
            "next" => m.add(Duration::of(1, unit)),
            "last" => m.add(Duration::of(-1, unit)),
            _ => m,
        })
    }

    fn date(&mut self) -> Option<M> {
        if let Some(m) = self.absolute_date() {
            return Some(m);
        }
        if self.eat("now") {
            return Some(self.now);
        }
        let day = self.now.start_of(Unit::Day);
        if self.eat("yesterday") {
            return Some(day.add(Duration::of(-1, Unit::Day)));
        }
        if self.eat("today") {
            return Some(day);
        }
        if self.eat("tomorrow") {
            return Some(day.add(Duration::of(1, Unit::Day)));
        }
        self.relative_month()
            .or_else(|| self.relative_day_of_week())
            .or_else(|| self.relative_duration())
    }

    /// A time of day, as a duration.
    fn time(&mut self) -> Option<Duration> {
        let start = self.i;
        // `at 2pm`, `2 am`
        self.ws();
        self.eat("at");
        self.ws();
        if let Some(h) = self.integer() {
            self.ws();
            if let Some(pm) = self.period() {
                let h = if pm { h.saturating_add(12) } else { h };
                return Some(Duration::of(h, Unit::Hour));
            }
        }
        // `2:15`, `2:15:32`, `2:15:32:500`, then a period
        self.i = start;
        let colon = |p: &mut Self| {
            let at = p.i;
            if p.eat(":")
                && let Some(n) = p.integer()
            {
                return Some(n);
            }
            p.i = at;
            None
        };
        let h = self.integer()?;
        let Some(min) = colon(self) else {
            self.i = start;
            return None;
        };
        let sec = colon(self).unwrap_or(0);
        let ms = colon(self).unwrap_or(0);
        self.ws();
        let h = if self.period() == Some(true) {
            h.saturating_add(12)
        } else {
            h
        };
        let mut d = Duration::of(h, Unit::Hour);
        for part in [
            Duration::of(min, Unit::Minute),
            Duration::of(sec, Unit::Second),
            Duration::of(ms, Unit::Ms),
        ] {
            d.ms = d.ms.saturating_add(part.ms);
        }
        Some(d)
    }

    fn duration(&mut self) -> Option<Duration> {
        let start = self.i;
        let negative = if self.eat("-") {
            true
        } else {
            self.eat("+");
            false
        };
        self.ws();
        let parsed = self.integer().and_then(|n| {
            self.ws();
            Some(Duration::of(
                if negative { -n } else { n },
                self.duration_unit()?,
            ))
        });
        if parsed.is_none() {
            self.i = start;
        }
        parsed
    }
}

/// An ISO 8601 date with a time after a `T` (`2026-07-05T10:30`,
/// seconds and fractions optional), or a week date (`2026-W27`,
/// `2026-W27-3`): moment.js's strict ISO 8601, which birch falls back to,
/// without time zones.
fn iso(s: &str) -> Option<M> {
    let b = s.as_bytes();
    let num = |r: std::ops::Range<usize>| -> Option<i64> {
        let x = b.get(r)?;
        x.iter()
            .all(u8::is_ascii_digit)
            .then(|| x.iter().fold(0, |n, &c| n * 10 + i64::from(c - b'0')))
    };
    let year = num(0..4)?;
    if b.get(4) != Some(&b'-') {
        return None;
    }
    if b.get(5) == Some(&b'W') {
        let week = num(6..8)?;
        let day = match b.len() {
            8 => 1,
            10 if b[8] == b'-' => num(9..10)?,
            _ => return None,
        };
        // week 1 holds the 4th of January; weeks begin on Monday
        let jan4 = M::civil(year, 0, 4);
        let monday = jan4.add(Duration::of(-(jan4.weekday()? + 6) % 7, Unit::Day));
        let weeks = {
            // a year has 53 weeks if it begins on a Thursday, or is leap
            // and begins on a Wednesday
            let jan1 = M::civil(year, 0, 1).weekday()?;
            if jan1 == 4 || (jan1 == 3 && is_leap(year)) {
                53
            } else {
                52
            }
        };
        if !(1..=weeks).contains(&week) || !(1..=7).contains(&day) {
            return None;
        }
        return Some(monday.add(Duration::of((week - 1) * 7 + day - 1, Unit::Day)));
    }
    let (month, day) = (num(5..7)?, num(8..10)?);
    if b.get(7) != Some(&b'-') || b.get(10) != Some(&b'T') {
        return None;
    }
    let date = M::civil(year, month - 1, day);
    date.0?;
    let rest = &s[11..];
    let mut parts = rest.splitn(2, ['.', ',']);
    let hms = parts.next()?;
    let frac = parts.next();
    let fields: Vec<&str> = hms.split(':').collect();
    if fields.is_empty() || fields.len() > 3 || fields.iter().any(|f| f.len() != 2) {
        return None;
    }
    let mut v = [0i64; 3];
    for (k, f) in fields.iter().enumerate() {
        v[k] = f.parse().ok()?;
    }
    if v[0] > 24 || v[1] > 59 || v[2] > 59 || (v[0] == 24 && (v[1] != 0 || v[2] != 0)) {
        return None;
    }
    let ms = match frac {
        None => 0,
        Some(f) if fields.len() == 3 && !f.is_empty() && f.bytes().all(|c| c.is_ascii_digit()) => {
            let f = format!("{f:0<3}");
            f[..3].parse::<i64>().ok()?
        }
        Some(_) => return None,
    };
    Some(date.add(Duration {
        ms: ((v[0] * 60 + v[1]) * 60 + v[2]) * 1000 + ms,
        ..Duration::default()
    }))
}

/// A date-time expression (`2026-07-05`, `today`, `next week`, `jul 7 at
/// 2pm`, `tomorrow 2pm +1d -30 min`) as milliseconds since 1970 (local,
/// naive): `None` if it is not one, NaN if it names no date (`2026-13-01`),
/// as birch's `DateTime.parse(...)?.getTime()`.
pub(crate) fn parse_date_time(s: &str, now: DateTime) -> Option<f64> {
    let mut p = P {
        s,
        i: 0,
        now: valid(now.epoch_ms()),
    };
    let date = p.date();
    p.ws();
    let time = p.time();
    p.ws();
    let mut durations = Vec::new();
    while let Some(d) = p.duration() {
        durations.push(d);
        p.ws();
    }
    let m = if p.i == s.len() {
        let mut m = date.unwrap_or(p.now);
        if let Some(t) = time {
            m = m.start_of(Unit::Day).add(t);
        }
        for d in durations {
            m = m.add(d);
        }
        m
    } else {
        iso(s)?
    };
    Some(m.0.map_or(f64::NAN, |x| x as f64))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(y: i32, m: u32, day: u32) -> Date {
        Date::new(y, m, day).unwrap()
    }

    /// 1976-11-27 is a Saturday; "now" is 14:30:05 then.
    fn now() -> DateTime {
        DateTime::new(d(1976, 11, 27), 14, 30, 5, 0).unwrap()
    }

    fn at(y: i32, m: u32, day: u32, h: u32, min: u32, s: u32) -> f64 {
        DateTime::new(d(y, m, day), h, min, s, 0)
            .unwrap()
            .epoch_ms() as f64
    }

    fn p(s: &str) -> Option<f64> {
        parse_date_time(s, now())
    }

    #[test]
    fn civil_round_trip() {
        for z in [-800_000, -1, 0, 1, 59, 365, 11_016, 2_932_896] {
            let (y, m, dd) = civil_from_days(z);
            assert_eq!(days_from_civil(y, m, dd), z);
        }
        assert_eq!(d(1970, 1, 1).days(), 0);
        assert_eq!(d(2026, 11, 27).add_days(5), Some(d(2026, 12, 2)));
        assert_eq!(Date::parse_prefix(" 2026-07-05 17:00"), Some(d(2026, 7, 5)));
        assert_eq!(Date::parse_prefix("2026-13-40"), None);
        assert_eq!(Date::parse_prefix("soon"), None);
        assert_eq!(d(2026, 2, 3).to_string(), "2026-02-03");
        assert!(Date::new(2025, 2, 29).is_none() && Date::new(2024, 2, 29).is_some());
    }

    /// birch's `date-time-parser-spec.coffee`, against a fixed now.
    #[test]
    fn birch_cases() {
        assert_eq!(
            p("1976-11-27 at 2pm +2s -1sec +2s"),
            Some(at(1976, 11, 27, 14, 0, 3))
        );
        assert_eq!(
            p("1976-11-27 2pm +2s -1sec +2s"),
            Some(at(1976, 11, 27, 14, 0, 3))
        );
        assert_eq!(p("1976-11-27"), Some(at(1976, 11, 27, 0, 0, 0)));
        assert_eq!(p("1976-11"), Some(at(1976, 11, 1, 0, 0, 0)));
        assert_eq!(p("2012"), Some(at(2012, 1, 1, 0, 0, 0)));
        assert_eq!(p("today"), Some(at(1976, 11, 27, 0, 0, 0)));
        assert_eq!(p("yesterday"), Some(at(1976, 11, 26, 0, 0, 0)));
        assert_eq!(p("Tomorrow"), Some(at(1976, 11, 28, 0, 0, 0)));
        assert_eq!(p("now"), Some(at(1976, 11, 27, 14, 30, 5)));
        assert_eq!(p("last year"), Some(at(1975, 1, 1, 0, 0, 0)));
        assert_eq!(p("last quarter"), Some(at(1976, 7, 1, 0, 0, 0)));
        assert_eq!(p("this quarter"), Some(at(1976, 10, 1, 0, 0, 0)));
        assert_eq!(p("next month"), Some(at(1976, 12, 1, 0, 0, 0)));
        assert_eq!(p("next Month"), Some(at(1976, 12, 1, 0, 0, 0)));
        // weeks from Sunday (the 21st), ISO weeks from Monday (the 22nd)
        assert_eq!(p("this week"), Some(at(1976, 11, 21, 0, 0, 0)));
        assert_eq!(p("next isoweek"), Some(at(1976, 11, 29, 0, 0, 0)));
        assert_eq!(p("last day"), Some(at(1976, 11, 26, 0, 0, 0)));
        assert_eq!(p("this hour"), Some(at(1976, 11, 27, 14, 0, 0)));
        assert_eq!(p("jul 7"), Some(at(1976, 7, 7, 0, 0, 0)));
        assert_eq!(p("JuLy 7"), Some(at(1976, 7, 7, 0, 0, 0)));
        assert_eq!(p("next JuLy 7"), Some(at(1977, 7, 7, 0, 0, 0)));
        assert_eq!(p("last JuLy 7"), Some(at(1975, 7, 7, 0, 0, 0)));
        assert_eq!(p("may"), Some(at(1976, 5, 1, 0, 0, 0)));
        assert_eq!(p("monday"), Some(at(1976, 11, 22, 0, 0, 0)));
        assert_eq!(p("mon"), Some(at(1976, 11, 22, 0, 0, 0)));
        assert_eq!(p("next mon"), Some(at(1976, 11, 29, 0, 0, 0)));
        assert_eq!(p("last mon"), Some(at(1976, 11, 15, 0, 0, 0)));
        assert_eq!(p("sunday"), Some(at(1976, 11, 21, 0, 0, 0)));
        assert_eq!(p("2:15"), Some(at(1976, 11, 27, 2, 15, 0)));
        assert_eq!(p("2:15:32 PM"), Some(at(1976, 11, 27, 14, 15, 32)));
        assert_eq!(p("2 am"), Some(at(1976, 11, 27, 2, 0, 0)));
        assert_eq!(p("2pm"), Some(at(1976, 11, 27, 14, 0, 0)));
        assert_eq!(
            p("3 ms").map(|x| x - at(1976, 11, 27, 14, 30, 5)),
            Some(3.0)
        );
        assert_eq!(p("3 s"), Some(at(1976, 11, 27, 14, 30, 8)));
        assert_eq!(p("3 m"), Some(at(1976, 11, 27, 14, 33, 5)));
        assert_eq!(p("3 h"), Some(at(1976, 11, 27, 17, 30, 5)));
        assert_eq!(p("2d"), Some(at(1976, 11, 29, 14, 30, 5)));
        assert_eq!(p("4 w"), Some(at(1976, 12, 25, 14, 30, 5)));
        assert_eq!(p("4 o"), Some(at(1977, 3, 27, 14, 30, 5)));
        assert_eq!(p("3 q"), Some(at(1977, 8, 27, 14, 30, 5)));
        assert_eq!(p("- 3 years"), Some(at(1973, 11, 27, 14, 30, 5)));
        assert_eq!(p("+3years"), Some(at(1979, 11, 27, 14, 30, 5)));
        // a number before a unit is no year
        assert_eq!(p("2012 seconds"), Some(at(1976, 11, 27, 15, 3, 37)));
        assert_eq!(p("2012s"), Some(at(1976, 11, 27, 15, 3, 37)));
        assert_eq!(p("tomorrow 2pm +1s -1s"), Some(at(1976, 11, 28, 14, 0, 0)));
        assert_eq!(p("today 2pm +1d +1s -1s"), Some(at(1976, 11, 28, 14, 0, 0)));
    }

    #[test]
    fn not_dates() {
        assert_eq!(p("soon"), None);
        assert_eq!(p("2"), Some(at(2, 1, 1, 0, 0, 0)));
        assert_eq!(p("at 2:15"), None);
        assert!(p("2026-13-01").unwrap().is_nan());
        assert!(p("2026-02-30").unwrap().is_nan());
        assert!(p("99999999999").unwrap().is_nan());
        assert_eq!(p("nowhere"), None);
    }

    #[test]
    fn month_arithmetic_clamps_and_overflows() {
        // a month later than the 31st of January is the end of February
        let n = DateTime::new(d(2024, 1, 31), 0, 0, 0, 0).unwrap();
        assert_eq!(
            parse_date_time("+1 month", n),
            Some(at(2024, 2, 29, 0, 0, 0))
        );
        // a day past the month's end runs into the next
        assert_eq!(p("feb 30"), Some(at(1976, 3, 1, 0, 0, 0)));
    }

    #[test]
    fn iso_fallback() {
        assert_eq!(p("1976-11-27T10:30"), Some(at(1976, 11, 27, 10, 30, 0)));
        assert_eq!(
            p("1976-11-27T10:30:15.5"),
            Some(at(1976, 11, 27, 10, 30, 15) + 500.0)
        );
        assert_eq!(p("2016-W51-4"), Some(at(2016, 12, 22, 0, 0, 0)));
        assert_eq!(p("2016-W51"), Some(at(2016, 12, 19, 0, 0, 0)));
        assert_eq!(p("1976-11-27T10:30Z"), None);
    }
}

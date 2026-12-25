//! The tokens used over a time, and what they cost at list prices: written, new to the model, read again; when, by which session, by which model; what a
//! piece of each session's work cost that came into the game.
use std::collections::BTreeMap;

use super::runs::Span;
use super::week::begun;
use super::{Read, branches, first_large, many};
use crate::clock::{Clock, DAY, HOUR};
use crate::read::prices::{Cost, cost};
use crate::read::tokens::{Of, Spent};

/// How many marks a curve has at most.
const MOST: i64 = 40;

/// Merges of a session's branch under this many tell nothing of what one costs.
pub(super) const FEW: usize = 3;

/// A session's part, or a model's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub name: String,
    pub spent: Spent,
    pub cost: Cost,
    /// What its helpers cost of it.
    pub helpers: f64,
    /// The model it ran on, the one that cost the most, and how hard that was told to think.
    pub model: String,
    /// What a merge of its branch cost; and the same over as long a time before.
    pub piece: Option<f64>,
    pub before: Option<f64>,
    /// What it cost over as long a time before, where the records go back that far.
    pub was: Option<f64>,
    /// All of it, in words.
    pub tip: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stretch {
    pub when: String,
    pub cost: Cost,
    pub tip: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Used {
    pub all: Spent,
    pub cost: Cost,
    pub helpers: f64,
    /// Answers whose price is not known, left out of the cost.
    pub unpriced: i64,
    pub stretches: Vec<Stretch>,
    /// Those that cost the most first.
    pub sessions: Vec<Part>,
    pub models: Vec<Part>,
    /// By what the sessions work on, their names' first word; by what the answers were at.
    pub categories: Vec<Part>,
    pub acts: Vec<Part>,
    /// How much of the records is read, percent; none, all.
    pub part: Option<u8>,
}

/// Dollars as they are read: "$0.02", "$14.30", "$1,240".
pub fn money(d: f64) -> String {
    if d < 99.995 {
        return format!("${d:.2}");
    }
    let n = d.round() as i64;
    if n < 1000 { format!("${n}") } else { format!("${},{:03}", n / 1000, n % 1000) }
}
/// A number of tokens as it is read: "850", "12.4 k", "3.4 M", "1.20 billion".
pub fn count(n: i64) -> String {
    let v = n as f64;
    match n {
        ..1_000 => n.to_string(),
        1_000..999_950 => format!("{:.1} k", v / 1e3),
        999_950..999_950_000 => format!("{:.1} M", v / 1e6),
        _ => format!("{:.2} billion", v / 1e9),
    }
}
/// "claude-opus-5-6": "Opus 5.6"; its date, where it has one, left out.
fn model(id: &str) -> String {
    let words: Vec<&str> = id.trim_start_matches("claude-").split(['-', '[']).filter(|w| w.len() < 8 || !w.bytes().all(|b| b.is_ascii_digit())).collect();
    let (name, figures): (Vec<&str>, Vec<&str>) = words.into_iter().partition(|w| !w.bytes().all(|b| b.is_ascii_digit()));
    first_large(format!("{} {}", name.first().unwrap_or(&""), figures.join(".")).trim())
}
fn words(s: &Spent, c: &Cost) -> String {
    let one = |what: &str, n: i64, d: f64| format!("{what}: {}, {} tokens", money(d), count(n));
    [one("Written", s.written, c.written), one("New to the model", s.fresh(), c.new), one("Read again", s.again, c.again), many(s.answers as usize, "answer")].join("\n")
}

/// The merges of each session's branch in the game's own, by its title: as far back as they are known, from when that is.
fn merges(r: &Read) -> (i64, Vec<(i64, String)>) {
    let by: BTreeMap<&str, String> = r.trunk.branches.iter().filter_map(|b| Some((b.name.as_str(), branches::session(r, b)?.title.clone()))).collect();
    let all = r.trunk.merges.iter().filter_map(|(at, b)| Some((*at, by.get(b.as_str())?.clone())));
    (r.trunk.merges.iter().map(|m| m.0).min().unwrap_or(i64::MAX), all.collect())
}

/// What a session works on, by its name's first word: "World - Suns".
pub(super) fn category(title: Option<&String>) -> &'static str {
    title.and_then(|t| t.split_once(" - ")).and_then(|(tag, _)| super::TAGS.into_iter().find(|t| *t == tag)).unwrap_or("No category")
}
/// A session's title, one deleted by the title it had; those with none together.
pub(super) fn titled(r: &Read, who: &str) -> String {
    r.tokens.names.get(who).cloned().unwrap_or_else(|| "Sessions deleted, or long idle".into())
}
/// The round sum a scale ends at.
pub fn nice(most: f64) -> f64 {
    let ten = 10f64.powf(most.max(0.01).log10().floor());
    [1.0, 2.0, 4.0, 6.0, 8.0, 10.0].map(|k| k * ten).into_iter().find(|n| *n >= most).unwrap_or(10.0 * ten)
}
/// The parts of a time by one thing each answer has, those that cost the most first; `within`, by another: told with each.
fn ranked<'a>(of: &[(&'a Of, &Spent, Cost)], before: Option<&[(&'a Of, f64)]>, by: impl Fn(&Of) -> String, within: impl Fn(&Of) -> String) -> Vec<Part> {
    let mut all: BTreeMap<String, (Part, BTreeMap<String, f64>)> = BTreeMap::new();
    for (o, s, c) in of {
        let (p, parts) = all.entry(by(o)).or_default();
        p.spent += **s;
        p.cost += *c;
        p.helpers += if o.helper { c.all() } else { 0.0 };
        *parts.entry(within(o)).or_default() += c.all();
    }
    let mut was: BTreeMap<String, f64> = BTreeMap::new();
    for (o, c) in before.unwrap_or_default() {
        *was.entry(by(o)).or_default() += c;
    }
    let told = |(name, (mut p, parts)): (String, (Part, BTreeMap<String, f64>))| {
        let mut parts: Vec<(String, f64)> = parts.into_iter().collect();
        parts.sort_by(|a, b| b.1.total_cmp(&a.1));
        let first: Vec<String> = parts.iter().take(8).map(|(n, d)| format!("{n}: {}", money(*d))).collect();
        p.was = before.map(|_| was.get(&name).copied().unwrap_or(0.0));
        let then = p.was.map_or(String::new(), |w| format!("\n\nOver as long a time before: {}", money(w)));
        p.tip = format!("{}\n\n{}{then}", words(&p.spent, &p.cost), first.join("\n"));
        Part { name, ..p }
    };
    let mut all: Vec<Part> = all.into_iter().map(told).collect();
    all.sort_by(|a, b| b.cost.all().total_cmp(&a.cost.all()));
    all
}

pub fn used(r: &Read, over: Span, clock: Clock, now: i64) -> Used {
    // (All time: from the first hour kept.)
    let plan = (over == Span::Plan).then(|| begun(r, now)).flatten();
    let from = plan.map_or_else(|| over.from(clock, now), |p| p.0).max(r.tokens.by.keys().next().map_or(0, |o| o.hour));
    // (Kept by the hour: the one a time begins in is whole.)
    let of: Vec<(&Of, &Spent, Cost)> = r.tokens.by.iter().filter(|(o, _)| o.hour > from - HOUR).map(|(o, s)| (o, s, cost(o, s).unwrap_or_default())).collect();
    let mut out = Used { part: r.tokens.part, ..Used::default() };
    let (mut sessions, mut models): (BTreeMap<String, Part>, BTreeMap<String, Part>) = Default::default();
    // (By session, what each model at each effort cost.)
    let mut by: BTreeMap<String, BTreeMap<String, f64>> = BTreeMap::new();
    for (o, s, c) in &of {
        out.all += **s;
        out.cost += *c;
        out.unpriced += if cost(o, s).is_none() { s.answers } else { 0 };
        let helped = if o.helper { c.all() } else { 0.0 };
        out.helpers += helped;
        let who = titled(r, &o.who);
        let ran = if o.effort.is_empty() { model(&o.model) } else { format!("{}, {}", model(&o.model), o.effort) };
        *by.entry(who.clone()).or_default().entry(ran).or_default() += c.all();
        for (list, name) in [(&mut sessions, who), (&mut models, model(&o.model))] {
            let p = list.entry(name.clone()).or_insert_with(|| Part { name, ..Part::default() });
            p.spent += **s;
            p.cost += *c;
            p.helpers += helped;
        }
    }
    // (As long a time before, if it is kept whole; the plan's week against the one before it, up to the same hour.)
    let (since, until) = if plan.is_some() { (from - 7 * DAY, now - 7 * DAY) } else { (from.saturating_mul(2).saturating_sub(now), from) };
    let whole = over != Span::All && r.tokens.by.keys().next().is_some_and(|o| o.hour <= since);
    let before: Option<Vec<(&Of, f64)>> = whole.then(|| {
        let first = Of { hour: since - HOUR + 1, ..Of::default() };
        r.tokens.by.range(first..).take_while(|(o, _)| o.hour <= until - HOUR).map(|(o, s)| (o, cost(o, s).unwrap_or_default().all())).collect()
    });
    let session = |o: &Of| titled(r, &o.who);
    out.categories = ranked(&of, before.as_deref(), |o| category(r.tokens.names.get(&o.who)).into(), session);
    out.acts = ranked(&of, before.as_deref(), |o| o.act.name().into(), |o| category(r.tokens.names.get(&o.who)).into());
    let (known, merged) = merges(r);
    // (A time that begins before the merges known is told from the first of them.)
    let since = from.max(known);
    // (Whose each sum is, asked once: they are thousands, and this is reckoned at every look.)
    let mut each: BTreeMap<&str, Vec<(i64, f64)>> = BTreeMap::new();
    for (o, s) in r.tokens.by.range(Of { hour: since.saturating_mul(2).saturating_sub(now).max(known) - HOUR, ..Of::default() }..) {
        if let (Some(t), Some(c)) = (r.tokens.names.get(&o.who), cost(o, s)) {
            each.entry(t).or_default().push((o.hour, c.all()));
        }
    }
    let piece = |name: &str, from: i64, to: i64| {
        let n = merged.iter().filter(|(at, t)| t == name && (from..to).contains(at)).count();
        let spent = each.get(name).into_iter().flatten().filter(|(hour, _)| *hour > from - HOUR && *hour <= to - HOUR);
        (n >= FEW).then(|| spent.map(|s| s.1).sum::<f64>() / n as f64)
    };
    for p in sessions.values_mut() {
        let mut ran: Vec<(String, f64)> = by.remove(&p.name).unwrap_or_default().into_iter().collect();
        ran.sort_by(|a, b| b.1.total_cmp(&a.1));
        p.model = ran.first().map_or(String::new(), |m| m.0.clone());
        if known <= now {
            p.piece = piece(&p.name, since, now + HOUR);
            p.before = p.piece.and_then(|_| Some(2 * since - now).filter(|b| *b >= known)).and_then(|b| piece(&p.name, b, since));
        }
        let ran: Vec<String> = ran.iter().map(|(m, d)| format!("{m}: {}", money(*d))).collect();
        p.tip = format!("{}\n\n{}", words(&p.spent, &p.cost), ran.join("\n"));
        if p.helpers > 0.0 {
            p.tip += &format!("\n\nIts helpers: {} of it", money(p.helpers));
        }
        if let Some(d) = p.piece {
            p.tip += &format!("\n\nA merged piece: {}{}", money(d), p.before.map_or(String::new(), |b| format!("; {} over as long a time before", money(b))));
        }
    }
    for p in models.values_mut() {
        p.tip = words(&p.spent, &p.cost);
    }
    let sorted = |list: BTreeMap<String, Part>| {
        let mut all: Vec<Part> = list.into_values().collect();
        all.sort_by(|a, b| b.cost.all().total_cmp(&a.cost.all()));
        all
    };
    (out.sessions, out.models) = (sorted(sessions), sorted(models));
    let Some(first) = of.first().map(|o| o.0.hour.max(from)) else { return out };
    let step = [HOUR, 2 * HOUR, 6 * HOUR, 12 * HOUR, DAY, 2 * DAY, 7 * DAY, 28 * DAY].into_iter().find(|s| (now - first) / s < MOST).unwrap_or(28 * DAY);
    let cut = |at: i64| (at + clock.ahead).div_euclid(step) * step - clock.ahead;
    let mut at = cut(first);
    while at <= now {
        let (mut spent, mut dear) = (Spent::default(), Cost::default());
        of.iter().filter(|o| cut(o.0.hour) == at).for_each(|(_, s, c)| {
            spent += **s;
            dear += *c;
        });
        let when = if step >= DAY { clock.day(at) } else { clock.when(at, now) };
        let long = if step >= DAY { clock.day(at) } else { format!("{}, {} to {}", clock.day(at), clock.hour(at), clock.hour(at + step)) };
        out.stretches.push(Stretch { when, cost: dear, tip: format!("{long}\n\n{} in all\n{}", money(dear.all()), words(&spent, &dear)) });
        at += step;
    }
    out
}

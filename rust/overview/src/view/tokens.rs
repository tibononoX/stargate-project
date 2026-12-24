//! The tokens used over a time, and what they cost at list prices: written, new to the model, read again; when, by which session, by which model; what a
//! piece of each session's work cost that came into the game.
use std::collections::BTreeMap;

use super::runs::Span;
use super::{Read, branches, first_large, many};
use crate::clock::{Clock, DAY, HOUR};
use crate::read::prices::{Cost, cost};
use crate::read::tokens::{Of, Spent};

/// How many marks a curve has at most.
const MOST: i64 = 40;

/// Merges of a session's branch under this many tell nothing of what one costs.
const FEW: usize = 3;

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

pub fn used(r: &Read, over: Span, clock: Clock, now: i64) -> Used {
    // (All time: from the first hour kept.)
    let from = over.from(clock, now).max(r.tokens.by.keys().next().map_or(0, |o| o.hour));
    let title = |who: &str| r.tokens.names.get(who).cloned();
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
        let who = title(&o.who).unwrap_or_else(|| "Sessions deleted, or long idle".into());
        let ran = if o.effort.is_empty() { model(&o.model) } else { format!("{}, {}", model(&o.model), o.effort) };
        *by.entry(who.clone()).or_default().entry(ran).or_default() += c.all();
        for (list, name) in [(&mut sessions, who), (&mut models, model(&o.model))] {
            let p = list.entry(name.clone()).or_insert_with(|| Part { name, ..Part::default() });
            p.spent += **s;
            p.cost += *c;
            p.helpers += helped;
        }
    }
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

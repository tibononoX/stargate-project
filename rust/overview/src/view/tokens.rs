//! The tokens used over a time, in words: how many were written, new to the model, read again; when, by which session, by which model.
use std::collections::BTreeMap;

use super::runs::Span;
use super::{Read, first_large, many};
use crate::clock::{Clock, DAY, HOUR};
use crate::read::tokens::{Of, Spent};

/// How many marks a curve has at most.
const MOST: i64 = 40;

/// A session's part, or a model's.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub name: String,
    pub spent: Spent,
    /// What its helpers wrote of it.
    pub helpers: i64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stretch {
    pub when: String,
    pub spent: Spent,
    pub tip: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Used {
    pub all: Spent,
    pub helpers: i64,
    pub stretches: Vec<Stretch>,
    /// Those that wrote the most first.
    pub sessions: Vec<Part>,
    pub models: Vec<Part>,
    /// How much of the records is read, percent; none, all.
    pub part: Option<u8>,
}

/// A number of tokens as it is read: "850", "12.4 k", "3.42 M", "1.2 G" as thousands of millions are written on this computer's other pages.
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
fn words(s: &Spent) -> String {
    format!("{} written, in {}\n{} new to the model\n{} read again", count(s.written), many(s.answers as usize, "answer"), count(s.new), count(s.again))
}

pub fn used(r: &Read, over: Span, clock: Clock, now: i64) -> Used {
    let from = over.from(clock, now);
    // (Kept by the hour: the one a time begins in is whole.)
    let of: Vec<(&Of, &Spent)> = r.tokens.by.iter().filter(|(o, _)| o.hour > from - HOUR).collect();
    let mut out = Used { part: r.tokens.part, ..Used::default() };
    let (mut sessions, mut models): (BTreeMap<String, Part>, BTreeMap<String, Part>) = Default::default();
    let gone = "Sessions deleted since".to_string();
    for (o, s) in &of {
        out.all += **s;
        let helped = if o.helper { s.written } else { 0 };
        out.helpers += helped;
        let who = r.tokens.names.get(&o.who).cloned().unwrap_or_else(|| gone.clone());
        for (list, name) in [(&mut sessions, who), (&mut models, model(&o.model))] {
            let p = list.entry(name.clone()).or_insert_with(|| Part { name, ..Part::default() });
            p.spent += **s;
            p.helpers += helped;
        }
    }
    let sorted = |list: BTreeMap<String, Part>| {
        let mut all: Vec<Part> = list.into_values().collect();
        all.sort_by_key(|p| -p.spent.written);
        all
    };
    (out.sessions, out.models) = (sorted(sessions), sorted(models));
    let Some(first) = of.first().map(|o| o.0.hour.max(from)) else { return out };
    let step = [HOUR, 2 * HOUR, 6 * HOUR, 12 * HOUR, DAY].into_iter().find(|s| (now - first) / s < MOST).unwrap_or(DAY);
    let cut = |at: i64| (at + clock.ahead).div_euclid(step) * step - clock.ahead;
    let mut at = cut(first);
    while at <= now {
        let mut spent = Spent::default();
        of.iter().filter(|(o, _)| cut(o.hour) == at).for_each(|(_, s)| spent += **s);
        let when = if step >= DAY { clock.day(at) } else { clock.when(at, now) };
        let long = if step >= DAY { clock.day(at) } else { format!("{}, {} to {}", clock.day(at), clock.hour(at), clock.hour(at + step)) };
        out.stretches.push(Stretch { when, spent, tip: format!("{long}\n\n{}", words(&spent)) });
        at += step;
    }
    out
}

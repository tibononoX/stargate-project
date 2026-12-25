//! The trends of the tokens (the owner, 2026-12-25: "I'd like to have trends for tokens too"): a time against as long a time before it, what a day costs,
//! what an answer and a merged piece do, how long the conversations are; and which kinds of work, which doings and which sessions moved it.
use std::collections::BTreeMap;

use super::Read;
use super::runs::Span;
use super::tokens::{FEW, category, count, money, titled};
use super::week::begun;
use crate::clock::{Clock, DAY, HOUR};
use crate::read::prices::{Cost, cost};
use crate::read::tokens::{Of, Spent};

/// How many marks a side has at most; how many of a list's lines are told, those that moved the most.
const MOST: i64 = 14;
const LINES: usize = 12;
/// Under this much a day on both sides, it moved nothing, $.
const LITTLE: f64 = 0.5;

/// How a figure is read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Money,
    Count,
}
impl Kind {
    pub fn told(self, v: f64) -> String {
        match self {
            Kind::Money => money(v),
            Kind::Count => count(v.round() as i64),
        }
    }
}
/// One thing followed: before, now, and by each mark of the two times.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Measure {
    pub name: &'static str,
    pub kind: Kind,
    /// Less of it is better: the same work for less. Of the others neither is.
    pub better: bool,
    pub before: Option<f64>,
    pub after: Option<f64>,
    pub each: Vec<Option<f64>>,
}
/// A part of the whole that moved, $ a day.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Moved {
    pub name: String,
    pub before: f64,
    pub after: f64,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trend {
    /// What is held against what.
    pub told: String,
    /// When each mark was, long and short: the first `earlier` of them of the time before.
    pub marks: Vec<[String; 2]>,
    pub earlier: usize,
    pub measures: Vec<Measure>,
    /// By category, by what was done, by session: those that moved the most first.
    pub lists: [Vec<Moved>; 3],
}

/// What a stretch of time held.
#[derive(Clone, Copy, Debug, Default)]
struct Sum {
    cost: Cost,
    spent: Spent,
    priced: i64,
    merged: usize,
    long: i64,
}
impl Sum {
    fn add(mut self, o: &Sum) -> Sum {
        self.cost += o.cost;
        self.spent += o.spent;
        (self.priced, self.merged, self.long) = (self.priced + o.priced, self.merged + o.merged, self.long + o.long);
        self
    }
    fn days(&self) -> f64 {
        self.long.max(1) as f64 / DAY as f64
    }
    fn measures(&self) -> [Option<f64>; 5] {
        let some = self.spent.answers > 0;
        [
            Some(self.cost.all() / self.days()),
            Some(self.spent.answers as f64 / self.days()),
            (self.priced > 0).then(|| self.cost.all() / self.priced as f64),
            some.then(|| self.spent.held() as f64),
            (self.merged >= FEW).then(|| self.cost.all() / self.merged as f64),
        ]
    }
}
const MEASURES: [(&str, Kind, bool); 5] = [
    ("Cost a day", Kind::Money, false),
    ("Answers a day", Kind::Count, false),
    ("Cost of an answer", Kind::Money, true),
    ("Conversation held", Kind::Count, true),
    ("Cost of a merged piece", Kind::Money, true),
];

/// The two times, each from and to, by whole hours (they are kept so), and how they are told; none, with too little kept to compare.
fn sides(r: &Read, over: Span, clock: Clock, now: i64) -> Option<([[i64; 2]; 2], String)> {
    let floor = |at: i64| at.div_euclid(HOUR) * HOUR;
    let first = r.tokens.by.keys().next()?.hour;
    let plan = (over == Span::Plan).then(|| begun(r, now)).flatten();
    let from = floor(plan.map_or_else(|| over.from(clock, now), |p| p.0).max(first));
    let back = if plan.is_some() { 7 * DAY } else { (now - from).div_euclid(HOUR).max(1) * HOUR };
    if over != Span::All && from - back >= first {
        // (The plan's week: the one before it, up to the same hour.)
        let until = if plan.is_some() { floor(now - 7 * DAY).max(from - back + HOUR) } else { from };
        let told = match over {
            Span::Plan if plan.is_some() => "This week against the last one, up to the same hour".into(),
            Span::Hour => "The last hour against the one before it".into(),
            Span::Today => "Today against as long a time before it".into(),
            Span::Day => "The last 24 hours against the 24 before them".into(),
            Span::Month => "The last 30 days against the 30 before them".into(),
            _ => "The last 7 days against the 7 before them".into(),
        };
        return Some(([[from - back, until], [from, now]], told));
    }
    let half = floor(from + (now - from) / 2);
    (half - from >= HOUR).then(|| ([[from, half], [half, now]], format!("Kept since {}: the later half of that time against the earlier half", clock.day(from))))
}

/// None, where there is too little to hold against each other.
pub fn trend(r: &Read, over: Span, clock: Clock, now: i64) -> Option<Trend> {
    let (sides, told) = sides(r, over, clock, now)?;
    let longest = sides.iter().map(|s| s[1] - s[0]).max().unwrap_or(HOUR);
    let step = [1, 2, 3, 6, 12, 24, 48, 72].map(|h| h * HOUR).into_iter().find(|s| longest <= s * MOST).unwrap_or(7 * DAY);
    let mut sums: [Vec<Sum>; 2] = sides.map(|[a, b]| (0..).map(|k| a + k * step).take_while(|at| *at < b).map(|at| Sum { long: step.min(b - at), ..Sum::default() }).collect());
    let place = |at: i64| sides.iter().position(|[a, b]| (*a..*b).contains(&at)).map(|s| (s, ((at - sides[s][0]) / step) as usize));
    let mut lists: [BTreeMap<String, [f64; 2]>; 3] = Default::default();
    for (o, s) in r.tokens.by.range(Of { hour: sides[0][0], ..Of::default() }..) {
        let Some((side, k)) = place(o.hour) else { continue };
        let priced = cost(o, s);
        let dear = priced.unwrap_or_default();
        let sum = &mut sums[side][k];
        sum.cost += dear;
        sum.spent += *s;
        sum.priced += if priced.is_some() { s.answers } else { 0 };
        for (list, name) in lists.iter_mut().zip([category(r.tokens.names.get(&o.who)).to_string(), o.act.name().to_string(), titled(r, &o.who)]) {
            list.entry(name).or_default()[side] += dear.all();
        }
    }
    // (Before the first merge known, how many there were is not.)
    let known = r.trunk.merges.iter().map(|m| m.0).min().unwrap_or(i64::MAX);
    for (at, _) in &r.trunk.merges {
        if let Some((side, k)) = place(*at) {
            sums[side][k].merged += 1;
        }
    }
    let whole = [0, 1].map(|s| sums[s].iter().fold(Sum::default(), |a, b| a.add(b)));
    let held = |side: usize, sum: &Sum| {
        let mut all = sum.measures();
        all[4] = all[4].filter(|_| known < sides[side][0] + step);
        all
    };
    let ends = [0, 1].map(|s| held(s, &whole[s]));
    let each: Vec<[Option<f64>; 5]> = [0, 1].into_iter().flat_map(|s| sums[s].iter().map(move |one| (s, one))).map(|(s, one)| held(s, one)).collect();
    let measures = MEASURES
        .iter()
        .enumerate()
        .map(|(k, (name, kind, better))| Measure { name, kind: *kind, better: *better, before: ends[0][k], after: ends[1][k], each: each.iter().map(|e| e[k]).collect() })
        .collect();
    let marks = sides.iter().zip(&sums).flat_map(|([a, _], of)| (0..of.len() as i64).map(move |k| a + k * step)).map(|at| {
        let (short, day) = (if step >= DAY { clock.day(at) } else { clock.when(at, now) }, clock.day(at));
        [short, if step >= DAY { day } else { format!("{day}, {} to {}", clock.hour(at), clock.hour(at + step)) }]
    });
    let days = whole.map(|w| w.days());
    let lists = lists.map(|list| {
        let mut all: Vec<Moved> =
            list.into_iter().map(|(name, [a, b])| Moved { name, before: a / days[0], after: b / days[1] }).filter(|m| m.before.max(m.after) >= LITTLE).collect();
        all.sort_by(|a, b| (b.after - b.before).abs().total_cmp(&(a.after - a.before).abs()));
        all.truncate(LINES);
        all
    });
    Some(Trend { told, marks: marks.collect(), earlier: sums[0].len(), measures, lists })
}

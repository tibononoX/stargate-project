//! The week of the Claude plan (the owner, 2026-12-24: "make sure I don't run out before the reset but also don't waste ANY of it as it renews"): how much of
//! it is used, where that leads at the pace of the last two days, the last six hours weighing more, and what a day may take from now to end at the goal. The Claude app alone knows how much is
//! used: a session tells it once an hour (`scripts/workflowHook.mjs`); since, it is reckoned by what the sessions cost, a percent for so many dollars
//! (`percent`).
use std::collections::BTreeMap;

use super::order;
use super::pace::{Today, lands, level, turned};
use super::runs::Span;
use super::Read;
use crate::clock::{Clock, DAY, HOUR, MINUTE, ago, span};
use crate::read::prices::cost;
use crate::read::told::Limit;
use crate::read::turns::{Level, Pace};

/// What the goals are to pick from, percent; the one there is until the owner picks.
pub const GOALS: [i64; 5] = [90, 95, 98, 99, 100];
pub const GOAL: i64 = 98;
const WEEK: i64 = 7 * DAY;
/// So near the goal is on pace, percent.
const NEAR: f64 = 5.0;

/// What the sessions are told is written anew this often.
const ANEW: i64 = 10 * MINUTE;
/// What a percent costs is measured over this long, and by so many percent at least; the pace is that of as long, a quarter of it that of the last hours, so that what the sessions
/// change is seen the same day (a third and a day, before 2026-12-26: it followed the hour of the day).
const MEASURED: i64 = 2 * DAY;
const ENOUGH: f64 = 5.0;
const LATELY: i64 = 6 * HOUR;

/// When what is used counts so many times less on the plan: from when, until when. From Claude's help page, "Holiday 2026 usage promotion", read on 2026-12-30; the
/// next one is a line more here.
const OFFERS: [(i64, i64, f64); 1] = [(1_797_879_600_000, 1_799_020_800_000, 2.0)];
/// How many times less it counts at a time, and until when.
fn offered(at: i64) -> Option<(f64, i64)> {
    OFFERS.iter().find(|o| (o.0..o.1).contains(&at)).map(|o| (o.2, o.1))
}
fn times(at: i64) -> f64 {
    offered(at).map_or(1.0, |o| o.0)
}
/// The days from one time to another, those of an offer as so many times fewer: the same work a day takes of the plan by them.
pub fn weight(from: i64, to: i64) -> f64 {
    let less: f64 = OFFERS.iter().map(|o| (o.1.min(to) - o.0.max(from)).max(0) as f64 * (1.0 - 1.0 / o.2)).sum();
    ((to - from) as f64 - less) / DAY as f64
}
/// When so many of these days will have gone.
fn after(now: i64, days: f64) -> i64 {
    // (Each step halves what is left to go, or better.)
    (0..40).fold(now, |at, _| at + ((days - weight(now, at)) * DAY as f64) as i64)
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Leads {
    /// Used up before it starts again.
    Out,
    Right,
    /// Some of it lost.
    #[default]
    Spare,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Week {
    /// Percent of the plan: used by now, where an even pace to the goal would stand, where the pace of now ends (`goes`), the goal.
    pub used: f64,
    pub even: f64,
    pub ends: f64,
    pub goal: i64,
    pub leads: Leads,
    warned: bool,
    /// When it starts again.
    pub resets: String,
    /// Where it leads, in a line; what a day takes and may take; the models' own limits, and when all was told.
    pub says: String,
    pub days: String,
    pub others: String,
    /// What the sessions are told by it; none, until the records are read. The sessions in the owner's order, by it.
    pub pace: Option<Pace>,
    pub order: Vec<order::Place>,
}

impl Week {
    /// Whether the owner is to be told wherever they are: used up more than two hours too soon, or a tenth of it about to be lost with under two days left.
    pub fn warns(&self) -> bool {
        self.warned
    }
}

/// The percent a dollar takes, by what was told of the last two days: what the plan counts is not what the list prices say, and moves from week to week (on
/// 2026-12-25 the week as a whole said 8 % a thousand dollars, those 17 hours 16 %: the pace was told at half of what it was). None, while too little is told.
fn percent(readings: &[Limit], last: &Limit, spent: impl Fn(i64, i64) -> f64) -> Option<f64> {
    let told: Vec<&Limit> = readings.iter().filter(|l| l.at > last.at - MEASURED && l.at <= last.at).collect();
    let (mut used, mut cost) = (0.0, 0.0);
    // (Within a week alone: it starts again from nothing.)
    for two in told.windows(2).filter(|t| (t[1].resets - t[0].resets).abs() < HOUR) {
        used += two[1].used - two[0].used;
        cost += spent(two[0].at, two[1].at);
    }
    (used >= ENOUGH && cost > 0.0).then(|| used / cost)
}

/// When the plan's week in hand began, and when it starts again: one that started again since it was told goes on by weeks.
pub fn begun(r: &Read, now: i64) -> Option<(i64, i64)> {
    let last = r.told.limits.iter().find(|l| l.of.is_empty())?;
    let gone = if now >= last.resets { (now - last.resets) / WEEK + 1 } else { 0 };
    let resets = last.resets + gone * WEEK;
    Some((resets - WEEK, resets))
}

/// When a time looked back over began. The plan's week, where it is not known, is the last seven days.
pub fn began(r: &Read, over: Span, clock: Clock, now: i64) -> i64 {
    (over == Span::Plan).then(|| begun(r, now)).flatten().map_or_else(|| over.from(clock, now), |p| p.0)
}

/// What the sessions cost: by the hour, whose, dollars.
struct Costs<'a> {
    of: Vec<(i64, &'a str, f64)>,
    now: i64,
}
impl<'a> Costs<'a> {
    fn of(r: &Read<'a>, first: i64, now: i64) -> Costs<'a> {
        let since = crate::read::tokens::Of { hour: first, ..Default::default() };
        Costs { of: r.tokens.by.range(since..).filter_map(|(o, s)| Some((o.hour, o.who.as_str(), cost(o, s)?.all()))).collect(), now }
    }
    /// (Sums are kept by the hour: a time takes its part of each, the hour in hand being as long as it has lasted.)
    fn part(&self, hour: i64, from: i64, to: i64) -> f64 {
        let end = (hour + HOUR).min(self.now).max(hour + 1);
        ((end.min(to) - hour.max(from)).max(0)) as f64 / (end - hour) as f64
    }
    /// As the plan counts it: dollars of an offer as so many times fewer.
    fn spent(&self, from: i64, to: i64) -> f64 {
        self.of.iter().map(|(hour, _, c)| c / times(*hour) * self.part(*hour, from, to)).sum()
    }
    /// What it cost, whatever was counted.
    fn real(&self, from: i64, to: i64) -> f64 {
        self.of.iter().map(|(hour, _, c)| c * self.part(*hour, from, to)).sum()
    }
    /// Each session's, since then.
    fn took(&self, from: i64) -> BTreeMap<&'a str, f64> {
        let mut took = BTreeMap::new();
        for (hour, who, c) in &self.of {
            *took.entry(*who).or_default() += c * self.part(*hour, from, self.now);
        }
        took
    }
}

/// Where the week stands: used; what goes a day, at full price; how many times it what may; the percent of a dollar; when the Claude app's figures were told; when the
/// week starts again; the figures written.
struct Going {
    used: f64,
    goes: f64,
    times: f64,
    each: f64,
    at: i64,
    resets: i64,
    whole: [i64; 5],
}
/// What the sessions are told by it, and which of them wait.
fn told(r: &Read, costs: &Costs, g: Going, today: &Today, now: i64) -> Pace {
    let was = r.turns.pace.as_ref();
    let land = lands(g.used, g.goes / times(now), was);
    // (What counts half until a time before the week's end is worth most then: used as far as the sessions can.)
    let half = offered(now).map(|o| o.1).filter(|until| *until < g.resets && !land);
    let (level, asks) = match half {
        Some(_) => (Level::More, None),
        None => turned(if land { Level::Land } else { level(g.times, was, now) }, was, g.at),
    };
    let order = (half.is_none() && level != Level::Land && level != Level::More).then(|| {
        // (A percent a day, at what it counts for now.)
        let a_day = g.each / times(now) * DAY as f64 / MEASURED as f64;
        let took = costs.took(now - MEASURED).into_iter().map(|(who, c)| (who, c * a_day)).collect();
        order::waiting(r, &took, today.room(now, weight) - g.each * costs.spent(today.from, now), now)
    });
    // (Where there is enough for all, it holds only until nobody waits any more.)
    let order = order.filter(|o| level <= Level::Save || (o.held && was.is_some_and(|p| p.waits.as_ref().is_some_and(|w| !w.is_empty()))));
    let waits = order.map(|o| o.waits);
    let same = was.filter(|p| p.level == level);
    // (The same one until it is due again: it is written for each that differs.)
    if let Some(p) = same.filter(|p| now - p.at < ANEW && p.asks == asks && p.waits == waits && p.half == half) {
        return p.clone();
    }
    let times = (g.times.min(9.0) * 100.0).round() as i64;
    Pace { level, since: same.map_or(now, |p| p.since), at: now, figures: g.whole, times, asks, half, waits }
}

pub fn week(r: &Read, clock: Clock, now: i64) -> Option<Week> {
    let last = r.told.limits.iter().find(|l| l.of.is_empty())?;
    let goal = r.told.goal.unwrap_or(GOAL);
    let costs = Costs::of(r, (last.resets - WEEK).min(last.at - MEASURED) - HOUR, now);
    let spent = |from: i64, to: i64| costs.spent(from, to);
    let before = spent(last.resets - WEEK, last.at);
    let each = percent(&r.told.readings, last, spent).unwrap_or(if before > 0.0 { last.used / before } else { 0.0 });
    // (Started again since it was told: from nothing, a week each.)
    let (begun, resets) = begun(r, now)?;
    let used = if resets > last.resets { each * spent(begun, now) } else { last.used + each * spent(last.at, now) }.min(100.0);
    let left = (resets - now) as f64 / DAY as f64;
    let day = each * spent(now - DAY, now);
    // (What goes a day is told at full price, and what is ahead of it by days of as much: `weight`.)
    let ahead = weight(now, resets).max(1.0 / 24.0);
    let lately = each * costs.real(now - LATELY, now) * (DAY / LATELY) as f64;
    let two = each * costs.real(now - MEASURED, now) * (DAY as f64 / MEASURED as f64);
    let goes = (two * 3.0 + lately) / 4.0;
    let ends = used + goes * weight(now, resets);
    let may = ((goal as f64 - used) / left.max(1.0 / 24.0)).max(0.0);
    let out = after(now, (100.0 - used) / goes.max(0.1));
    let leads = if ends > 100.0 {
        Leads::Out
    } else if ends >= goal as f64 - NEAR {
        Leads::Right
    } else {
        Leads::Spare
    };
    // (While the records are still being read, a day of them may lack: nothing is foreseen by it.)
    let reading = r.tokens.part.is_some();
    let says = match leads {
        _ if reading => "Where it leads is known once all the records are read".to_string(),
        Leads::Out => {
            format!("Used up {} at {}, {} before it starts again", clock.day(out), clock.hour(out), span(resets - out))
        }
        Leads::Right => format!("On pace: ends at {ends:.0} %"),
        Leads::Spare => format!("Ends at {ends:.0} %: {:.0} % of the plan lost", 100.0 - ends),
    };
    let pace = (!reading).then(|| {
        let whole = [used, ends, goal as f64, day, may].map(|f| f.round() as i64);
        let today = Today::of(clock.midnight(now), (begun, resets), weight, |from| goal as f64 - used + each * spent(from.min(now), now));
        told(r, &costs, Going { used, goes, times: ((goal as f64 - used) / ahead).max(0.0) / goes.max(0.1), each, at: last.at, resets, whole }, &today, now)
    });
    // (Of this week alone, as all that stands beside it: what went before it started again is none of it.)
    let midnight = clock.midnight(now);
    let today = if begun > midnight { used } else { (each * spent(midnight, now)).min(used) };
    let took = match () {
        _ if reading => String::new(),
        _ if begun > midnight => format!("{today:.0} % since it started again at {}. ", clock.hour(begun)),
        _ if now - begun < DAY => format!("{today:.0} % today. "),
        _ => format!("{day:.0} % in the last 24 hours, {today:.0} % today. "),
    };
    let others: Vec<String> = r.told.limits.iter().filter(|l| !l.of.is_empty() && l.resets > now).map(|l| format!("{} alone {:.0} %", l.of, l.used)).collect();
    Some(Week {
        used,
        even: goal as f64 * weight(begun, now) / weight(begun, resets),
        ends: if reading { used } else { ends },
        goal,
        leads,
        warned: !reading
            && match leads {
                Leads::Out => out < resets - 2 * HOUR,
                Leads::Right => false,
                Leads::Spare => ends < 90.0 && resets - now < 2 * DAY,
            },
        resets: format!("{} at {}{}", clock.day(resets), clock.hour(resets), offered(now).map_or(String::new(), |o| format!("; all counts half until {} at {}", clock.day(o.1), clock.hour(o.1)))),
        says,
        days: format!("{took}To reach the goal: {may:.0} % a day for {left:.1} days"),
        order: order::places(r, pace.as_ref().and_then(|p| p.waits.as_ref()), now),
        others: [others, vec![format!("told {}", ago(now - last.at))]].concat().join(", "),
        pace,
    })
}

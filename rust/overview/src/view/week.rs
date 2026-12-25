//! The week of the Claude plan (the owner, 2026-12-24: "make sure I don't run out before the reset but also don't waste ANY of it as it renews"): how much of
//! it is used, where that leads at the pace of the last 24 hours, the last six weighing more, and what a day may take from now to end at the goal. The Claude app alone knows how much is
//! used: a session tells it once an hour (`scripts/workflowHook.mjs`); since, it is reckoned by what the sessions cost, a percent for so many dollars
//! (`percent`).
use super::Read;
use super::runs::Span;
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

/// A level holds this long at least, and what the sessions are told is written anew this often.
const HOLDS: i64 = HOUR;
const ANEW: i64 = 10 * MINUTE;
/// What a percent costs is measured over this long, and by so many percent at least; the pace is that of a day, a third of it that of the last hours, so that
/// what the sessions change is seen the same day.
const MEASURED: i64 = 2 * DAY;
const ENOUGH: f64 = 5.0;
const LATELY: i64 = 6 * HOUR;

/// How freely the sessions are to use the plan: by how many times what goes now may go (`times`), with a margin before it goes back, so that it does not come
/// and go; at once, where there is less of it.
pub fn level(times: f64, was: Option<&Pace>, now: i64) -> Level {
    let old = was.map_or(Level::Usual, |p| p.level);
    let tight = if old == Level::Tight { 0.75 } else { 0.65 };
    let save = if old <= Level::Save { 1.0 } else { 0.9 };
    let more = if old == Level::More { 1.05 } else { 1.15 };
    let new = if times < tight {
        Level::Tight
    } else if times < save {
        Level::Save
    } else if times > more {
        Level::More
    } else {
        Level::Usual
    };
    if new > old && was.is_some_and(|p| now - p.since < HOLDS) { old } else { new }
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
    /// What the sessions are told by it; none, until the records are read.
    pub pace: Option<Pace>,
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

pub fn week(r: &Read, clock: Clock, now: i64) -> Option<Week> {
    let last = r.told.limits.iter().find(|l| l.of.is_empty())?;
    let goal = r.told.goal.unwrap_or(GOAL);
    // (Sums are kept by the hour: a time takes its part of each, the hour in hand being as long as it has lasted.)
    let first = (last.resets - WEEK).min(last.at - MEASURED) - HOUR;
    let since = crate::read::tokens::Of { hour: first, ..Default::default() };
    let costs: Vec<(i64, &str, f64)> = r.tokens.by.range(since..).filter_map(|(o, s)| Some((o.hour, o.who.as_str(), cost(o, s)?.all()))).collect();
    let part = |hour: i64, from: i64, to: i64| {
        let end = (hour + HOUR).min(now).max(hour + 1);
        ((end.min(to) - hour.max(from)).max(0)) as f64 / (end - hour) as f64
    };
    let spent = |from: i64, to: i64| costs.iter().map(|(hour, _, c)| c * part(*hour, from, to)).sum::<f64>();
    let before = spent(last.resets - WEEK, last.at);
    let each = percent(&r.told.readings, last, spent).unwrap_or(if before > 0.0 { last.used / before } else { 0.0 });
    // (Started again since it was told: from nothing, a week each.)
    let (begun, resets) = begun(r, now)?;
    let used = if resets > last.resets { each * spent(begun, now) } else { last.used + each * spent(last.at, now) }.min(100.0);
    let left = (resets - now) as f64 / DAY as f64;
    let day = each * spent(now - DAY, now);
    let lately = each * spent(now - LATELY, now) * (DAY / LATELY) as f64;
    let goes = (day * 2.0 + lately) / 3.0;
    let ends = used + goes * left;
    let may = ((goal as f64 - used) / left.max(1.0 / 24.0)).max(0.0);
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
            let out = now + ((100.0 - used) / goes * DAY as f64) as i64;
            format!("Used up {} at {}, {} before it starts again", clock.day(out), clock.hour(out), span(resets - out))
        }
        Leads::Right => format!("On pace: ends at {ends:.0} %"),
        Leads::Spare => format!("Ends at {ends:.0} %: {:.0} % of the plan lost", 100.0 - ends),
    };
    let was = r.turns.pace.as_ref();
    let pace = (!reading).then(|| {
        let times = may / goes.max(0.1);
        let level = level(times, was, now);
        let same = was.filter(|p| p.level == level);
        let whole = [used, ends, goal as f64, day, may].map(|f| f.round() as i64);
        // (The same one until it is due again: it is written for each that differs.)
        same.filter(|p| now - p.at < ANEW).cloned().unwrap_or_else(|| {
            let mut took = std::collections::BTreeMap::<&str, f64>::new();
            for (hour, who, c) in &costs {
                *took.entry(who).or_default() += each * c * part(*hour, now - DAY, now);
            }
            let took = took.into_iter().map(|(who, t)| (who.to_string(), (t * 10.0).round() as i64)).filter(|t| t.1 > 0).collect();
            Pace { level, since: same.map_or(now, |p| p.since), at: now, figures: whole, times: (times.min(9.0) * 100.0).round() as i64, took }
        })
    });
    let today = each * spent(clock.midnight(now), now);
    let others: Vec<String> = r.told.limits.iter().filter(|l| !l.of.is_empty() && l.resets > now).map(|l| format!("{} alone {:.0} %", l.of, l.used)).collect();
    Some(Week {
        used,
        even: goal as f64 * (now - begun) as f64 / WEEK as f64,
        ends: if reading { used } else { ends },
        goal,
        leads,
        warned: !reading
            && match leads {
                Leads::Out => (100.0 - used) / goes * (DAY as f64) < (resets - now - 2 * HOUR) as f64,
                Leads::Right => false,
                Leads::Spare => ends < 90.0 && resets - now < 2 * DAY,
            },
        resets: format!("{} at {}", clock.day(resets), clock.hour(resets)),
        says,
        days: format!("{}To reach the goal: {may:.0} % a day for {left:.1} days", if reading { String::new() } else { format!("{day:.0} % in the last 24 hours, {today:.0} % today. ") }),
        others: [others, vec![format!("told {}", ago(now - last.at))]].concat().join(", "),
        pace,
    })
}

//! The week of the Claude plan (the owner, 2026-12-24: "make sure I don't run out before the reset but also don't waste ANY of it as it renews"): how much of
//! it is used, where that leads at the pace of the last 24 hours, and what a day may take from now to end at the goal. The Claude app alone knows how much is
//! used: a session tells it once an hour (`scripts/workflowHook.mjs`); since, it is reckoned by what the sessions cost, a percent for so many dollars of
//! this week's.
use super::Read;
use crate::clock::{Clock, DAY, HOUR, MINUTE, ago, span};
use crate::read::prices::cost;
use crate::read::turns::{Level, Pace};

/// What the goals are to pick from, percent; the one there is until the owner picks.
pub const GOALS: [i64; 5] = [90, 95, 98, 99, 100];
pub const GOAL: i64 = 98;
const WEEK: i64 = 7 * DAY;
/// So near the goal is on pace, percent.
const NEAR: f64 = 5.0;

/// A level holds this long at least, and what the sessions are told is written anew this often.
const HOLDS: i64 = 2 * HOUR;
const ANEW: i64 = 30 * MINUTE;

/// How freely the sessions are to use the plan: by how many times what the last 24 hours took a day may take (`times`), with a margin before it goes back, so
/// that it does not come and go; at once, where the plan is about to run out.
pub fn level(times: f64, was: Option<&Pace>, now: i64) -> Level {
    let old = was.map_or(Level::Usual, |p| p.level);
    let new = match old {
        Level::More if times > 1.1 => Level::More,
        Level::Save if times < 0.9 => Level::Save,
        _ if times > 1.2 => Level::More,
        _ if times < 0.8 => Level::Save,
        _ => Level::Usual,
    };
    if new != Level::Save && was.is_some_and(|p| now - p.since < HOLDS) { old } else { new }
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
    /// Percent of the plan: used by now, where an even pace to the goal would stand, where the pace of the last 24 hours ends, the goal.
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

pub fn week(r: &Read, clock: Clock, now: i64) -> Option<Week> {
    let last = r.told.limits.iter().find(|l| l.of.is_empty())?;
    let goal = r.told.goal.unwrap_or(GOAL);
    // (Sums are kept by the hour: a time takes its part of each, the hour in hand being as long as it has lasted.)
    let costs: Vec<(i64, f64)> = r.tokens.by.range(crate::read::tokens::Of { hour: last.resets - WEEK - HOUR, ..Default::default() }..).filter_map(|(o, s)| Some((o.hour, cost(o, s)?.all()))).collect();
    let spent = |from: i64, to: i64| {
        let part = |hour: i64| {
            let end = (hour + HOUR).min(now).max(hour + 1);
            ((end.min(to) - hour.max(from)).max(0)) as f64 / (end - hour) as f64
        };
        costs.iter().map(|(hour, c)| c * part(*hour)).sum::<f64>()
    };
    let before = spent(last.resets - WEEK, last.at);
    let each = if before > 0.0 { last.used / before } else { 0.0 };
    // (Started again since it was told: from nothing, a week each.)
    let gone = if now >= last.resets { (now - last.resets) / WEEK + 1 } else { 0 };
    let resets = last.resets + gone * WEEK;
    let begun = resets - WEEK;
    let used = if gone > 0 { each * spent(begun, now) } else { last.used + each * spent(last.at, now) }.min(100.0);
    let left = (resets - now) as f64 / DAY as f64;
    let day = each * spent(now - DAY, now);
    let ends = used + day * left;
    let may = ((goal as f64 - used) / left.max(1.0 / 24.0)).max(0.0);
    let leads = if ends > 100.0 {
        Leads::Out
    } else if ends >= goal as f64 - NEAR {
        Leads::Right
    } else {
        Leads::Spare
    };
    // (While the records are still being read, a day of them may lack: nothing is foreseen by it.)
    let part = r.tokens.part.is_some();
    let says = match leads {
        _ if part => "Where it leads is known once all the records are read".to_string(),
        Leads::Out => {
            let out = now + ((100.0 - used) / day * DAY as f64) as i64;
            format!("Used up {} at {}, {} before it starts again", clock.day(out), clock.hour(out), span(resets - out))
        }
        Leads::Right => format!("On pace: ends at {ends:.0} %"),
        Leads::Spare => format!("Ends at {ends:.0} %: {:.0} % of the plan lost", 100.0 - ends),
    };
    let was = r.turns.pace.as_ref();
    let pace = (!part).then(|| {
        // (All but there: what is left is little, and at a hundred everybody stops.)
        let times = if used >= (goal - 2) as f64 { 0.0 } else { may / day.max(0.1) };
        let level = level(times, was, now);
        let same = was.filter(|p| p.level == level);
        let whole = [used, ends, goal as f64, day, may].map(|f| f.round() as i64);
        // (The same one until it is due again: it is written for each that differs.)
        same.filter(|p| now - p.at < ANEW).copied().unwrap_or(Pace { level, since: same.map_or(now, |p| p.since), at: now, figures: whole })
    });
    let today = each * spent(clock.midnight(now), now);
    let others: Vec<String> = r.told.limits.iter().filter(|l| !l.of.is_empty() && l.resets > now).map(|l| format!("{} alone {:.0} %", l.of, l.used)).collect();
    Some(Week {
        used,
        even: goal as f64 * (now - begun) as f64 / WEEK as f64,
        ends: if part { used } else { ends },
        goal,
        leads,
        warned: !part
            && match leads {
                Leads::Out => (100.0 - used) / day * (DAY as f64) < (resets - now - 2 * HOUR) as f64,
                Leads::Right => false,
                Leads::Spare => ends < 90.0 && resets - now < 2 * DAY,
            },
        resets: format!("{} at {}", clock.day(resets), clock.hour(resets)),
        says,
        days: format!("{}To reach the goal: {may:.0} % a day for {left:.1} days", if part { String::new() } else { format!("{day:.0} % in the last 24 hours, {today:.0} % today. ") }),
        others: [others, vec![format!("told {}", ago(now - last.at))]].concat().join(", "),
        pace,
    })
}

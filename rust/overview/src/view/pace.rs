//! How freely the sessions are to use the Claude plan (the owner, 2026-12-24: "Some kind of automatic throttling of each sessions"), by the week's sums (`week`):
//! the level they are told, and how much of a day's plan may have gone; which of them go on by it: `order`. What was measured of it and why it is so: docs/workflow/13-the-plans-pace.md.
use crate::clock::{DAY, HOUR};
use crate::read::turns::{Level, Pace};

/// A level holds this long at least.
const HOLDS: i64 = HOUR;
/// At 100 % every session stops where it stands: from this much used, or once what is left would last under so many hours, the plan is landed; one that lands goes on only past
/// the second. The hook has it so too, as it must know it with the overview closed (scripts/workflowHook.mjs, `LANDS`).
const LANDS: f64 = 97.0;
const HOURS: [f64; 2] = [3.0, 5.0];

pub fn lands(used: f64, a_day: f64, was: Option<&Pace>) -> bool {
    let least = HOURS[usize::from(was.is_some_and(|p| p.level == Level::Land))];
    used >= LANDS || (100.0 - used) / a_day.max(0.1) * 24.0 < least
}
/// By how many times what goes now may go (`times`), with a margin before it goes back, so that it does not come and go; at once, where there is less of it.
pub fn level(times: f64, was: Option<&Pace>, now: i64) -> Level {
    let was = was.filter(|p| p.level != Level::Land);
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
/// The level there is once `new` is reckoned with the plan as it was told at `told`: it turns when two of the Claude app's figures say so, one after the other, the same way; at once
/// for a tight one or a landing, and out of one. With it, what one alone asks for so far.
pub fn turned(new: Level, was: Option<&Pace>, told: i64) -> (Level, Option<(Level, i64)>) {
    let Some(p) = was.filter(|p| p.level != new && p.level != Level::Land && !(new < p.level && new <= Level::Tight)) else { return (new, None) };
    match p.asks.filter(|a| (a.0 < p.level) == (new < p.level)) {
        Some((_, at)) if at < told => (new, None),
        Some(asked) => (p.level, Some(asked)),
        None => (p.level, Some((new, told))),
    }
}

/// A day of the week's plan: from when to when, and all that may go in it, percent.
pub struct Today {
    pub from: i64,
    pub till: i64,
    pub all: f64,
}
/// Of a day's plan, what may go before its time: some six hours of it, so that a piece may begin at midnight, and enough is left for the evening.
pub const HEAD: f64 = 0.25;
impl Today {
    /// The day that began at midnight, or as the week did; `left`, of the plan to its goal as the day began; `days`, how many there are between two times.
    pub fn of(midnight: i64, (begun, resets): (i64, i64), days: fn(i64, i64) -> f64, left: impl Fn(i64) -> f64) -> Today {
        let from = midnight.max(begun);
        let till = (midnight + DAY).min(resets);
        Today { from, till, all: left(from).max(0.0) * days(from, till) / days(from, resets).max(1e-6) }
    }
    /// How much of it may have gone by now, percent.
    pub fn room(&self, now: i64, days: fn(i64, i64) -> f64) -> f64 {
        self.all * (days(self.from, now) / days(self.from, self.till).max(1e-6) + HEAD).min(1.0)
    }
}

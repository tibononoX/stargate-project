//! Which sessions go on when the plan has not enough for all (the owner, 2026-12-30: "Build all three", the third of them fewer sessions at once, in their order): the first
//! of that order at full care, the others once there is room. Why, and what it is held against: docs/workflow/13-the-plans-pace.md.
use std::collections::BTreeMap;

use super::pace::HEAD;
use super::{Doing, Read, doing};
use crate::clock::DAY;
use crate::read::sessions::Session;

/// The others' work passes through these two, so they always go on and have no place in the order.
const ALWAYS: [&str; 2] = ["Tool - Merging", "Stargate Galaxy"];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    Always,
    Goes,
    Waits,
}
/// A session in its place, by its name in the Claude app.
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub id: String,
    pub stands: Stands,
    /// It has something to do: at work, or stopped until there is room.
    pub live: bool,
}
/// Those told to wait, by their records' names; whether one of them has something to do.
#[derive(Debug, Default, PartialEq)]
pub struct Waiting {
    pub waits: Vec<String>,
    pub held: bool,
}

/// One of the order: whether it has something to do, what it takes of the plan until its next look (percent), whether it went on so far.
#[derive(Clone, Copy, Debug)]
pub struct One {
    pub live: bool,
    pub claim: f64,
    pub went: bool,
}
/// Whether each waits, from the first down, with that much room. The first always goes on; one that waited goes once all it takes has room, one that went as long as there is any, so that
/// none comes and goes; those after one that waits do too, or they would take its room as it comes.
pub fn waits(mut room: f64, all: &[One]) -> Vec<bool> {
    let mut first = true;
    let each = |o: &One| {
        let goes = (first && o.live) || if o.went { room > 0.0 } else { room > 0.0 && room >= o.claim };
        if o.live {
            first = false;
            room = if goes { room - o.claim } else { 0.0 };
        }
        !goes
    };
    all.iter().map(each).collect()
}

fn always(s: &Session) -> bool {
    ALWAYS.contains(&s.title.as_str())
}
/// All of them in the owner's order; those they gave no place yet after them, by name.
fn ordered<'a>(r: &Read<'a>) -> Vec<&'a Session> {
    let mut all: Vec<&Session> = r.sessions.iter().collect();
    let place = |s: &Session| r.told.order.iter().position(|id| *id == s.id).unwrap_or(usize::MAX);
    all.sort_by(|a, b| (!always(a), place(a)).cmp(&(!always(b), place(b))).then_with(|| a.title.cmp(&b.title)));
    all
}
/// The records a session has.
fn records<'a>(r: &Read<'a>, s: &'a Session) -> impl Iterator<Item = &'a String> {
    r.tokens.names.iter().filter(|(_, title)| **title == s.title).map(|(id, _)| id)
}
/// Whether it was told to wait.
fn waited(r: &Read, s: &Session) -> bool {
    r.turns.pace.as_ref().and_then(|p| p.waits.as_ref()).is_some_and(|w| records(r, s).any(|id| w.contains(id)))
}
/// Whether it stopped for it, and goes on by itself once there is room.
pub fn awaits(r: &Read, s: &Session) -> bool {
    waited(r, s) && records(r, s).any(|id| r.turns.awaits.contains(id))
}

/// Whether it has something to do: at work, or stopped until there is room.
fn live(r: &Read, s: &Session, now: i64) -> bool {
    doing(r, s, now).0 != Doing::Quiet || records(r, s).any(|id| r.turns.awaits.contains(id))
}

/// Those that wait with that much room, by what each session took a day (percent, by its record's name).
pub fn waiting(r: &Read, took: &BTreeMap<&str, f64>, mut room: f64, now: i64) -> Waiting {
    let own = |s: &Session| records(r, s).filter_map(|id| took.get(id.as_str())).sum::<f64>();
    let some: Vec<f64> = r.sessions.iter().map(own).filter(|t| *t > 0.0).collect();
    // (One that took little, or nothing yet, will take as much as another once it goes on.)
    let mean = some.iter().sum::<f64>() / some.len().max(1) as f64;
    let one = |s: &Session| One { live: live(r, s, now), claim: own(s).max(mean) * HEAD, went: !waited(r, s) };
    let (passed, all): (Vec<&Session>, Vec<&Session>) = ordered(r).into_iter().partition(|s| always(s));
    room -= passed.into_iter().map(one).filter(|o| o.live).map(|o| o.claim).sum::<f64>();
    let ones: Vec<One> = all.iter().map(|s| one(s)).collect();
    let waits = waits(room, &ones);
    Waiting {
        held: waits.iter().zip(&ones).any(|(w, o)| *w && o.live),
        waits: all.iter().zip(&waits).filter(|(_, w)| **w).flat_map(|(s, _)| records(r, s)).cloned().collect(),
    }
}

/// All of them as the page of the sessions shows them, `waits` being those told to.
pub fn places(r: &Read, waits: Option<&Vec<String>>, now: i64) -> Vec<Place> {
    let stands = |s: &Session| match () {
        _ if always(s) => Stands::Always,
        _ if waits.is_some_and(|w| records(r, s).any(|id| w.contains(id))) => Stands::Waits,
        _ => Stands::Goes,
    };
    ordered(r).into_iter().map(|s| Place { id: s.id.clone(), stands: stands(s), live: live(r, s, now) }).collect()
}
/// The order there is until the owner makes theirs: those that cost the most these last seven days first, for that is where they had the work go. Kept as theirs is, so that it
/// never moves by itself; none, while it is not known.
pub fn first(r: &Read, now: i64) -> Vec<String> {
    if !r.told.order.is_empty() || r.tokens.part.is_some() || r.sessions.is_empty() {
        return Vec::new();
    }
    let mut took: BTreeMap<&str, f64> = BTreeMap::new();
    for (of, spent) in r.tokens.by.iter().filter(|(of, _)| of.hour > now - 7 * DAY) {
        *took.entry(of.who.as_str()).or_default() += crate::read::prices::cost(of, spent).map_or(0.0, |c| c.all());
    }
    let own = |s: &Session| records(r, s).filter_map(|id| took.get(id.as_str())).sum::<f64>();
    let mut all: Vec<(&Session, f64)> = r.sessions.iter().filter(|s| !always(s)).map(|s| (s, own(s))).collect();
    all.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.title.cmp(&b.0.title)));
    if all.iter().all(|a| a.1 == 0.0) { Vec::new() } else { all.into_iter().map(|a| a.0.id.clone()).collect() }
}

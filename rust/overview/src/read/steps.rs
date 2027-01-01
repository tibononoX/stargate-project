//! How far a turn is (the owner, 2026-12-25: "to actually show the progression of the current thing being done in the turn instead of it being a simple timer", then
//! "mix both in one bar? Progression of the turn mixed with time estimation so it doesn't stay hanging sometimes?"). What it went through and what it is at come
//! from the programs that run (scripts/turnCap.ps1, `Steps`), what is still to come from its scripts' words (scripts/turnSteps.mjs, `plan`), how long each takes
//! from its session's last ones; the time then leads from one thing known to the next.
use serde_json::Value;

use super::guess::MORE;
use super::text;
use super::turns::{Done, PARTS, Ticket};

/// One of them: "check", "build", "test" or "game"; since when; what was over in it, a crate or a program of tests, and when. Ms since the turn began.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Step {
    pub kind: String,
    pub from: i64,
    pub marks: Vec<(String, i64)>,
}
pub fn steps(v: &Value) -> Vec<Step> {
    let mark = |m: &Value| Some((m.get(0)?.as_str()?.to_string(), m.get(1)?.as_i64()?));
    let one = |s: &Value| Step { kind: text(s, "kind"), from: super::whole(s, "from").unwrap_or(0), marks: s.get("marks").and_then(Value::as_array).into_iter().flatten().filter_map(mark).collect() };
    v.get("steps").and_then(Value::as_array).into_iter().flatten().map(one).collect()
}

/// What is known of a turn at the last thing that was over in it.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Way {
    /// "Building the land, 2 of 4", "Testing the land, 3 of 4: walls".
    pub says: String,
    /// When that was; what the step in hand should still have taken then, what those after it should take, ms.
    at: i64,
    step: i64,
    later: i64,
    /// How much it counts beside the time told, of 1. Little: tried on 700 jobs of three days, asked each minute what was left of them, the time told alone was off by 2.4 min, by half
    /// and more of the steps' (until 2027-01-01) 2.5, by this 2.3; of those known by their tests 2.8, 3.9 and 2.8.
    sure: f64,
}

/// Where none of its kind was ever seen, ms: a check, a build, tests, the game open.
const NEW: [(&str, i64); 4] = [("check", 40_000), ("build", 60_000), ("test", 60_000), ("game", 90_000)];
/// What is sent to the laptop before it begins there, ms.
const SENDS: i64 = 20_000;
/// So many of the last ones tell how long one takes.
const LAST: usize = 5;

/// Those of that kind in the turns that went well, the last first: whose, the step, how long.
fn like<'a>(done: &'a [Done], kind: &'a str) -> impl Iterator<Item = (&'a str, &'a Step, i64)> {
    done.iter().rev().filter(|d| d.good && !d.ticket.play && !d.ticket.away).flat_map(move |d| {
        let all = &d.ticket.steps;
        let ended = d.ended - d.ticket.started.unwrap_or(d.ended);
        let one = move |(k, s): (usize, &'a Step)| (d.ticket.who.as_str(), s, all.get(k + 1).map_or(ended, |n| n.from) - s.from);
        all.iter().enumerate().rev().map(one).filter(move |o| o.1.kind == kind && o.2 > 0)
    })
}
/// How long a step of that kind takes: the middle one of its session's last, else of everybody's; and whether it is its session's.
fn usual(done: &[Done], who: &str, kind: &str) -> (i64, bool) {
    let middle = |mut all: Vec<i64>| {
        all.sort_unstable();
        all.get(all.len() / 2).copied()
    };
    let own: Vec<i64> = like(done, kind).filter(|o| o.0 == who).map(|o| o.2).take(LAST).collect();
    if own.len() >= 2 {
        return (middle(own).unwrap_or(0), true);
    }
    let new = NEW.iter().find(|n| n.0 == kind).map_or(NEW[1].1, |n| n.1);
    (middle(like(done, kind).map(|o| o.2).take(4 * LAST).collect()).unwrap_or(new), false)
}

/// Where the last step it went through is in its plan; none, where that says nothing of it.
fn reached(plan: &[String], steps: &[Step]) -> Option<usize> {
    let mut at = None;
    for s in steps {
        let from = at.map_or(0, |a| a + 1);
        // (One that comes back for a moment, or that was not foreseen, leaves it where it is.)
        if let Some(k) = plan.iter().skip(from).position(|p| *p == s.kind) {
            at = Some(from + k);
        }
    }
    at
}

pub fn way(done: &[Done], t: &Ticket) -> Option<Way> {
    // (Its own words, where it does neither: "> Sending its files, 12 of 53 MB", to the laptop; scripts/laptopThere.mjs. The owner, 2026-12-29: "add more verbose to the card for laptops".)
    let own_words = t.now.strip_prefix("> ");
    if let (Some(says), Some(started), None) = (own_words, t.started, t.steps.last()) {
        return Some(Way { says: says.into(), at: started, step: SENDS, later: t.plan.iter().map(|k| usual(done, &t.who, k).0).sum(), sure: 0.08 });
    }
    let (started, s) = (t.started?, t.steps.last()?);
    let (usual_one, own) = usual(done, &t.who, &s.kind);
    // (What was over last, met in a step like it: how far that one was then, by how much this one is slower or faster.)
    let met = s.marks.last().and_then(|(name, at)| {
        let same = |whose: bool| like(done, &s.kind).filter(move |o| !whose || o.0 == t.who).find_map(|(_, of, long)| Some((of.marks.iter().find(|m| m.0 == *name)?.1 - of.from, long)));
        let (then, long) = same(true).or_else(|| same(false))?;
        let pace = ((at - s.from) as f64 / then.max(1) as f64).clamp(0.5, 2.0);
        Some((*at, ((long - then).max(0) as f64 * pace) as i64))
    });
    let (at, step) = met.unwrap_or((s.from, usual_one));
    let place = reached(&t.plan, &t.steps);
    // (Past the last it was to go through, at another again: scripts that go on by others of theirs. It is not at the last of them.)
    let over = |k: usize| k + 1 == t.plan.len() && t.plan[k] != s.kind;
    let after = place.map_or(&[][..], |k| &t.plan[k + 1..]);
    let later: Vec<(i64, bool)> = after.iter().map(|k| usual(done, &t.who, k)).collect();
    let known = own && later.iter().all(|l| l.1);
    // (Its own name, world-saved_families, last: where there is no room, that is what is cut. The crate's own tests have none.)
    let test = t.now.split_once('-').filter(|_| s.kind == "test").map_or(String::new(), |n| format!(": {}", n.1.replace('_', " ")));
    Some(Way {
        says: own_words.map_or_else(|| says(s, &t.now), str::to_string) + &place.filter(|k| t.plan.len() > 1 && !over(*k)).map_or(String::new(), |k| format!(", {} of {}", k + 1, t.plan.len())) + &test,
        at: started + at,
        step,
        later: later.iter().map(|l| l.0).sum(),
        sure: if met.is_some() { 0.2 } else if known { 0.15 } else { 0.08 },
    })
}
fn says(s: &Step, now: &str) -> String {
    // (A program of tests is its crate's name, then its own.)
    let name = now.trim_end_matches('+').split('-').next().unwrap_or("");
    let of = PARTS.iter().find(|p| p.0 == name).map_or(String::new(), |p| format!(" {}", p.1));
    match s.kind.as_str() {
        "check" => format!("Checking{}", if of.is_empty() { " the code".into() } else { of }),
        "build" => format!("Building{of}"),
        "test" => format!("Testing{of}"),
        _ => "In the game".into(),
    }
}

impl Way {
    /// What is left at `now`, ms, `told` being what is left by the time told. What is late is reckoned to go on as those before it did, so that it is never nothing.
    pub fn left(&self, told: Option<i64>, now: i64) -> i64 {
        let since = (now - self.at).max(0);
        let step = (self.step - since).max((since as f64 * (MORE - 1.0)) as i64) + self.later;
        let step = step.max(1000) as f64;
        told.map_or(step, |t| (step.ln() * self.sure + (t.max(1000) as f64).ln() * (1.0 - self.sure)).exp()) as i64
    }
}
/// The part done, of 1, of what ran for `ran` with `left` to go; and what is shown of it: never back from `shown`, drawn `since` ms before, but slower for a while.
pub fn part(ran: i64, left: i64, shown: Option<(f32, i64)>) -> f32 {
    let true_one = ran as f32 / (ran + left).max(1) as f32;
    let Some((was, since)) = shown else { return true_one };
    if true_one >= was {
        return true_one;
    }
    was + (1.0 - was) * (0.4 * since.max(0) as f32 / left.max(1) as f32).min(0.5)
}

//! The plans as they are looked at: those in hand, those ahead, those finished; the one followed now first of all.
use super::Doing;
use crate::read::plans;
use crate::read::record::At;
use crate::read::told::{Phase, Plan};

/// A plan and what is said of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Planned {
    pub plan: Plan,
    /// In hand, once a phase of it is.
    pub at: At,
    /// "7 of 8 phases", or its steps where its phases have some.
    pub count: String,
    /// What is in hand of it, else what comes next.
    pub next: String,
    /// The hours guessed for the rest; none where a phase left has no guess.
    pub left: String,
    /// Told step by step: the gate is its own, a chevron a phase.
    pub told: bool,
    /// The one the first page shows, as the owner chose.
    pub pinned: bool,
    /// The sessions it is given to, those at work first; none once it is done.
    pub hands: Vec<Hand>,
}
/// A session a plan is given to: whether it is at work now, in words too.
#[derive(Clone, Debug, PartialEq)]
pub struct Hand {
    pub who: String,
    pub doing: Doing,
    pub tag: String,
    /// The phases of it that are its own, by their names, those done left out; none, where the whole plan is.
    pub phases: Vec<String>,
}
impl Hand {
    pub fn at_work(&self) -> bool {
        self.doing != Doing::Quiet
    }
}
impl Planned {
    /// Whose a phase is, and whether that session is on it now: at work, the phase in hand.
    pub fn of<'a>(&'a self, one: &'a Phase) -> impl Iterator<Item = (&'a str, bool)> {
        self.hands.iter().filter(|h| h.phases.contains(&one.name)).map(|h| (h.who.as_str(), h.at_work() && one.at() == At::Now))
    }
    /// The gate's nine chevrons: a phase each where it has nine; else the share of them that is done, and the next in hand.
    pub fn chevrons(&self) -> Vec<At> {
        let phases = &self.plan.phases;
        if phases.len() == 9 {
            return phases.iter().map(Phase::at).collect();
        }
        let done = 9 * phases.iter().filter(|p| p.at() == At::Done).count() / phases.len().max(1);
        (0..9)
            .map(|k| match k {
                _ if k < done => At::Done,
                _ if k == done && self.at == At::Now => At::Now,
                _ => At::Ahead,
            })
            .collect()
    }
}
/// The one the first page shows: the one pinned, else the one followed now.
pub fn first(all: &[Planned]) -> Option<&Planned> {
    all.iter().find(|p| p.pinned).or_else(|| all.iter().find(|p| p.told)).or(all.first())
}

fn planned(plan: &Plan, told: bool) -> Planned {
    let of = |at: At| plan.phases.iter().filter(move |p| p.at() == at);
    let (done, all) = (of(At::Done).count(), plan.phases.len());
    let at = if of(At::Now).next().is_some() {
        At::Now
    } else if done == all && all > 0 {
        At::Done
    } else {
        At::Ahead
    };
    let steps = || plan.phases.iter().flat_map(|p| &p.steps);
    let count = if at != At::Done && steps().next().is_some() {
        format!("{} of {} steps", steps().filter(|s| s.at == At::Done).count(), steps().count())
    } else {
        format!("{done} of {all} phases")
    };
    let names = |at: At, most: usize| of(at).take(most).map(|p| p.name.clone()).collect::<Vec<_>>().join(", ");
    let next = match at {
        At::Now => format!("In hand: {}", names(At::Now, 9)),
        At::Ahead => format!("Next: {}", names(At::Ahead, 1)),
        At::Done => String::new(),
    };
    let next = if plan.early { format!("New, not merged yet. {next}") } else { next };
    let rest: Vec<&Phase> = plan.phases.iter().filter(|p| p.at() != At::Done).collect();
    let hours: Option<Vec<(f32, f32)>> = rest.iter().map(|p| p.hours.map(|(lo, hi)| (lo as f32 * (1.0 - p.part()), hi as f32 * (1.0 - p.part())))).collect();
    let left = hours.filter(|h| !h.is_empty()).map(|h| h.iter().fold((0.0, 0.0), |a, h| (a.0 + h.0, a.1 + h.1)));
    Planned { plan: plan.clone(), at, count, next, left: left.map_or(String::new(), |(lo, hi)| format!("{lo:.0} to {hi:.0} h guessed")), told, pinned: false, hands: Vec::new() }
}

/// Whose a plan is, of what the docs say of all, and what each of them does (`doing`).
fn handed(p: &Planned, of: &[plans::Hand], doing: &impl Fn(&str) -> (Doing, String)) -> Vec<Hand> {
    let mut out: Vec<Hand> = Vec::new();
    let done = |phase: &str| p.plan.phases.iter().any(|x| x.name == phase && x.at() == At::Done);
    for h in of.iter().filter(|h| p.at != At::Done && h.plan == p.plan.name && !done(&h.phase)) {
        let k = out.iter().position(|x| x.who == h.who).unwrap_or_else(|| {
            let (doing, tag) = doing(&h.who);
            out.push(Hand { who: h.who.clone(), doing, tag, phases: Vec::new() });
            out.len() - 1
        });
        if !h.phase.is_empty() {
            out[k].phases.push(h.phase.clone());
        }
    }
    out.sort_by_key(|h| h.doing);
    out
}

pub fn all(told: &[Plan], read: &[Plan], pinned: Option<&str>, hands: &[plans::Hand], doing: impl Fn(&str) -> (Doing, String)) -> Vec<Planned> {
    let mut out: Vec<Planned> = told.iter().map(|p| planned(p, true)).chain(read.iter().map(|p| planned(p, false))).collect();
    if let Some(p) = out.iter_mut().find(|p| Some(p.plan.name.as_str()) == pinned) {
        p.pinned = true;
    }
    for p in &mut out {
        p.hands = handed(p, hands, &doing);
    }
    out.sort_by_key(|p| [At::Now, At::Ahead, At::Done].iter().position(|at| *at == p.at));
    out
}

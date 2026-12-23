//! The plans as they are looked at: those in hand, those ahead, those finished; the one followed now first of all.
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
    let rest: Vec<&Phase> = plan.phases.iter().filter(|p| p.at() != At::Done).collect();
    let hours: Option<Vec<(f32, f32)>> = rest.iter().map(|p| p.hours.map(|(lo, hi)| (lo as f32 * (1.0 - p.part()), hi as f32 * (1.0 - p.part())))).collect();
    let left = hours.filter(|h| !h.is_empty()).map(|h| h.iter().fold((0.0, 0.0), |a, h| (a.0 + h.0, a.1 + h.1)));
    Planned { plan: plan.clone(), at, count, next, left: left.map_or(String::new(), |(lo, hi)| format!("{lo:.0} to {hi:.0} h guessed")), told }
}

pub fn all(told: &[Plan], read: &[Plan]) -> Vec<Planned> {
    let mut out: Vec<Planned> = told.iter().map(|p| planned(p, true)).chain(read.iter().map(|p| planned(p, false))).collect();
    out.sort_by_key(|p| [At::Now, At::Ahead, At::Done].iter().position(|at| *at == p.at));
    out
}

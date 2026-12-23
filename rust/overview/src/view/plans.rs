//! The plans as they are looked at: "Finishing the game", the sum of all those left, first of all, its nine categories the gate's nine chevrons; then
//! each category's own, those in hand first; then those finished before.
use super::Doing;
use crate::read::plans::{self, Category};
use crate::read::record::At;
use crate::read::told::{Phase, Plan, Step, Sum, Under, WHOLE};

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
    /// The hours guessed for the rest, and how many of it nobody guessed.
    pub left: String,
    /// The gate is its own, a chevron a phase: the sum of all, and the first plan, told step by step.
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
    /// "Finishing the game", made of the others.
    pub fn sums(&self) -> bool {
        self.plan.name == WHOLE
    }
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
/// The one the first page shows: the one pinned, else the sum of all.
pub fn first(all: &[Planned]) -> Option<&Planned> {
    all.iter().find(|p| p.pinned).or_else(|| all.iter().find(|p| p.sums())).or_else(|| all.iter().find(|p| p.told)).or(all.first())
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
    let left = left(&plan.phases);
    // (One nobody guessed anything of says nothing of hours; the sum of all says it.)
    let words = if left.known == 0 && plan.name != WHOLE { String::new() } else { left.words() };
    Planned { plan: plan.clone(), at, count, next, left: words, told, pinned: false, hands: Vec::new() }
}

/// How a phase or a category stands, in a word: "Ahead" only where nothing of it is done.
pub fn standing(p: &Phase) -> &'static str {
    match p.at() {
        At::Done => "Done",
        At::Now => "In hand",
        At::Ahead if p.part() > 0.0 => "Part done",
        At::Ahead => "Ahead",
    }
}

/// What is left of some phases: its hours, by those that have a guess; how many have one, how many none.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Left {
    hours: (f32, f32),
    known: usize,
    none: usize,
}
impl Left {
    fn words(&self) -> String {
        let hours = guessed((self.hours.0.round() as i64, self.hours.1.round() as i64));
        match (self.known, self.none) {
            (0, 0) => String::new(),
            (0, n) => format!("{n} not guessed"),
            (_, 0) => hours,
            (_, n) => format!("{hours}, {n} not guessed"),
        }
    }
}
fn left(phases: &[Phase]) -> Left {
    let mut out = Left::default();
    for p in phases.iter().filter(|p| p.at() != At::Done) {
        // (A category's hours are those left of it already, its plans' steps weighed by their own.)
        let rest = if p.sum.is_some() { 1.0 } else { 1.0 - p.part() };
        if let Some((lo, hi)) = p.hours {
            out.hours = (out.hours.0 + lo as f32 * rest, out.hours.1 + hi as f32 * rest);
        }
        out.known += usize::from(p.hours.is_some());
        out.none += p.sum.map_or(usize::from(p.hours.is_none()), |s| s.none);
    }
    out
}
/// "3 h", "3 to 5 h".
pub fn guessed((lo, hi): (i64, i64)) -> String {
    if lo == hi { format!("{lo} h") } else { format!("{lo} to {hi} h") }
}

/// Every plan left as one, a category a phase, each phase of its plans a step of it (the owner, 2026-12-23: "a total of all the plans left, if new plan
/// is made it should react accordingly [...] 9 main categories (for the gate's chevrons matching)"). A step weighs its hours; one nobody guessed, the
/// mean of its plan's, else of all.
fn summed(categories: &[Category], read: &[Plan]) -> Option<Plan> {
    let hours = |p: &Phase| p.hours.map(|(lo, hi)| (lo + hi) as f32 / 2.0);
    let mean = |of: &mut dyn Iterator<Item = &Phase>| {
        let (sum, n) = of.filter_map(hours).fold((0.0, 0), |a, h| (a.0 + h, a.1 + 1));
        (n > 0).then(|| sum / n as f32)
    };
    let within = |n: i64| read.iter().filter(move |p| p.under == Under::Category(n));
    let every = mean(&mut categories.iter().flat_map(|c| within(c.n)).flat_map(|p| &p.phases)).unwrap_or(1.0);
    let phase = |c: &Category| {
        let mut sum = Sum::default();
        for plan in within(c.n) {
            let own = mean(&mut plan.phases.iter()).unwrap_or(every);
            for p in &plan.phases {
                let weighs = hours(p).unwrap_or(own);
                sum.all += weighs;
                sum.done += weighs * p.part();
                sum.none += usize::from(p.hours.is_none() && p.at() != At::Done);
            }
        }
        let steps = || within(c.n).flat_map(|p| &p.phases);
        let rest: Vec<Phase> = steps().cloned().collect();
        let left = left(&rest);
        Phase {
            n: c.n,
            name: c.name.clone(),
            plain: c.line.clone(),
            hours: (left.known > 0).then(|| (left.hours.0.round() as i64, left.hours.1.round() as i64)),
            steps: steps().map(|p| Step { id: String::new(), name: p.name.clone(), at: p.at(), note: String::new(), since: None }).collect(),
            closed: !rest.is_empty() && rest.iter().all(|p| p.at() == At::Done),
            hand: rest.iter().any(|p| p.at() == At::Now),
            sum: Some(sum),
            ..Phase::default()
        }
    };
    let line = "The sum of every plan left, in nine categories, one a chevron.";
    (!categories.is_empty()).then(|| Plan { name: WHOLE.into(), line: line.into(), phases: categories.iter().map(phase).collect(), ..Plan::default() })
}
/// Whose the sum is: whoever has a plan of it, for that plan's category.
fn whose(categories: &[Category], of: &[Planned]) -> Vec<Hand> {
    let mut out: Vec<Hand> = Vec::new();
    for c in categories {
        for h in of.iter().filter(|p| p.plan.under == Under::Category(c.n)).flat_map(|p| &p.hands) {
            let k = out.iter().position(|x| x.who == h.who).unwrap_or_else(|| {
                out.push(Hand { phases: Vec::new(), ..h.clone() });
                out.len() - 1
            });
            if !out[k].phases.contains(&c.name) {
                out[k].phases.push(c.name.clone());
            }
        }
    }
    out.sort_by_key(|h| h.doing);
    out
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

/// The plans of a checkout's docs, and the first of all, told step by step; under which categories.
pub struct Of<'a> {
    pub told: &'a [Plan],
    pub read: &'a [Plan],
    pub categories: &'a [Category],
    pub hands: &'a [plans::Hand],
}
pub fn all(of: &Of, pinned: Option<&str>, doing: impl Fn(&str) -> (Doing, String)) -> Vec<Planned> {
    let Of { told, read, categories, hands } = *of;
    let mut out: Vec<Planned> = told.iter().map(|p| planned(p, true)).chain(read.iter().map(|p| planned(p, false))).collect();
    for p in &mut out {
        p.hands = handed(p, hands, &doing);
    }
    if let Some(sum) = summed(categories, read) {
        out.push(Planned { hands: whose(categories, &out), ..planned(&sum, true) });
    }
    if let Some(p) = out.iter_mut().find(|p| Some(p.plan.name.as_str()) == pinned) {
        p.pinned = true;
    }
    // (One in no category is said so before all the others: its row is in the wrong place.)
    let group = |p: &Planned| match p.plan.under {
        _ if categories.is_empty() || p.sums() => 0,
        Under::Before => i64::MAX - 1,
        _ if p.told => i64::MAX,
        Under::Nothing => 1,
        Under::Category(n) => n + 1,
    };
    out.sort_by_key(|p| (group(p), [At::Now, At::Ahead, At::Done].iter().position(|at| *at == p.at)));
    out
}

//! What shows over a job pointed at, the same on every page (the owner, 2027-01-01: "Reorganize the hover tooltips/descriptions for better layout, better info,
//! colored text and icons"): whose it is, what it is for, then a fact a line. Drawn by `pages/tips.rs`.
use super::laptop::{Far, gave, may};
use super::{Job, job};
use crate::clock::{between, counted, left, near, since, took};
use crate::read::far::Dials;
use crate::read::guess::said;
use crate::read::steps::Way;
use crate::read::turns::{Done, Load, Past, Ticket, heavy, plain};

/// The icon a fact has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Waits,
    Starts,
    Paused,
    Takes,
    Now,
    After,
    Heavy,
    Laptop,
    Open,
    Good,
    Bad,
    Processor,
    Card,
    Memory,
}
/// What its colour says: a plain figure, one to mind by its icon alone, when it starts, that it is held or went wrong, that it went well, the laptop's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tone {
    #[default]
    Plain,
    Minds,
    Soon,
    Warns,
    Well,
    Far,
}
/// A fact's words; a time is counted as it is drawn.
#[derive(Clone, Debug, PartialEq)]
pub enum Says {
    Words(String),
    Since(i64),
    /// It should begin at.
    At(i64),
    /// It should take so many ms, and began at.
    Usual(i64, i64),
}
impl Says {
    pub fn words(&self, now: i64) -> String {
        match self {
            Says::Words(w) => w.clone(),
            Says::Since(at) => since(*at, now),
            Says::At(at) => left(at - now),
            Says::Usual(ms, from) => between(*ms, now - from).trim_start_matches("for ").trim_end_matches(" (estimated)").into(),
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Fact {
    pub mark: Mark,
    pub name: &'static str,
    pub says: Says,
    pub tone: Tone,
}
fn fact(mark: Mark, name: &'static str, tone: Tone, says: impl Into<String>) -> Fact {
    Fact { mark, name, says: Says::Words(says.into()), tone }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tip {
    pub job: Option<Job>,
    pub who: String,
    /// What one of its kind does.
    pub kind: &'static str,
    /// What it is for, as its session said it: never its command, a script's name, which says nothing.
    pub what: String,
    pub facts: Vec<Fact>,
    /// What the whole computer did while it ran.
    pub meanwhile: Vec<Fact>,
}
impl Tip {
    fn of(job: Job, who: &str, what: &str) -> Tip {
        let kind = match job {
            Job::Yours => "Your own game: the sessions wait until you close it",
            Job::Timing => "A timing: it takes all turns, or its figures would be wrong",
            Job::Pictures => "Pictures, taken in the game",
            Job::Tests => "Tests or checks",
            Job::Build => "Builds a program",
            Job::Merge => "Brings finished work into the game: built, tested, looked at",
            Job::Copy => "A copy of the game or the editor, for the session to drive",
            Job::Other => "",
        };
        Tip { job: Some(job), who: who.into(), kind, what: untimed(what).into(), ..Tip::default() }
    }
    /// With the hours it ran from and to, first.
    pub fn when(mut self, hours: String) -> Tip {
        self.facts.insert(0, fact(Mark::Takes, "When", Tone::Plain, hours));
        self
    }
    /// All of it in plain words, a line each.
    pub fn words(&self, now: i64) -> String {
        let facts = self.facts.iter().chain(&self.meanwhile).map(|f| format!("{}: {}", f.name, f.says.words(now)));
        [self.who.clone(), self.kind.into(), self.what.clone()].into_iter().filter(|w| !w.is_empty()).chain(facts).collect::<Vec<_>>().join("\n")
    }
}

/// A job's words without the time its session told last ("…; 4 min", "… (some 2 minutes)"): it is a fact of its own.
fn untimed(what: &str) -> &str {
    let Some(at) = what.rfind([';', ',', ':', '(', '.']).filter(|at| *at > 0) else { return what };
    let last = &what[at + 1..];
    let word = |w: &str| w.starts_with(|c: char| c.is_ascii_digit()) || matches!(w, "some" | "about" | "a" | "an" | "half" | "or" | "to" | "and" | "s" | "h" | "min" | "minute" | "minutes" | "second" | "seconds" | "hour" | "hours");
    let time = said(last).is_some() && last.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).all(word);
    if !time {
        return what;
    }
    // ("…; last, 5 min": it was told last, as the turns ask for it.)
    let left = what[..at].trim_end();
    ["; last", ", last", ". Last", ". last"].iter().find_map(|l| left.strip_suffix(l)).unwrap_or(left)
}

/// One in line: how long it has waited, when it should start, or what it waits for, and for how long it should run. `after`, its session's own job it needs;
/// `held`, what of the owner's keeps it there.
pub fn next(t: &Ticket, who: &str, starts: Option<i64>, long: Option<i64>, after: Option<&Ticket>, held: Option<&str>) -> Tip {
    let mut facts = vec![Fact { mark: Mark::Waits, name: "In line", says: Says::Since(t.asked), tone: Tone::Plain }];
    facts.extend(after.map(|o| fact(Mark::After, "After", Tone::Minds, format!("its session's own job: {}", untimed(&plain(o))))));
    match (held, starts) {
        (Some(why), _) => facts.push(fact(Mark::Paused, "Starts", Tone::Warns, why)),
        (None, Some(at)) => facts.push(Fact { mark: Mark::Starts, name: "Starts", says: Says::At(at), tone: Tone::Soon }),
        _ => {}
    }
    facts.extend(long.map(|ms| fact(Mark::Takes, "Should take", Tone::Plain, took(near(ms)))));
    facts.extend(weighs(t, "builds Rust, on every thread there is"));
    facts.extend(t.far.map(|f| fact(Mark::Laptop, "Laptop", Tone::Far, may(f).replacen("Can run on the laptop", "can run there", 1))));
    Tip { facts, ..Tip::of(job(t), who, &plain(t)) }
}
/// One that runs.
pub fn runs(t: &Ticket, who: &str, usual: Option<i64>, way: Option<&Way>, now: i64) -> Tip {
    let from = t.started.unwrap_or(now);
    let mut facts = vec![Fact { mark: Mark::Waits, name: "Running", says: Says::Since(from), tone: Tone::Soon }];
    if t.kept && !t.play {
        facts.push(fact(Mark::Open, "Open", Tone::Minds, "its copy of the game or the editor: it keeps the turn until it is closed"));
    } else {
        facts.extend(usual.map(|ms| Fact { mark: Mark::Takes, name: "Should take", says: Says::Usual(ms, from), tone: Tone::Plain }));
        facts.extend(way.filter(|w| !w.says.is_empty()).map(|w| fact(Mark::Now, "Now", Tone::Plain, w.says.clone())));
    }
    facts.extend(waited(from - t.asked));
    facts.extend(weighs(t, "builds Rust, on every thread there is"));
    facts.extend(t.away.then(|| fact(Mark::Laptop, "Laptop", Tone::Far, "runs there")));
    Tip { facts, ..Tip::of(job(t), who, &plain(t)) }
}
/// One done: how it ended, and after how long, beside what its session had told.
pub fn done(d: &Done, who: &str) -> Tip {
    let t = &d.ticket;
    let (from, what) = (t.started.unwrap_or(d.ended), plain(t));
    let mut facts = vec![ended(d.good, gave(d), d.ended - from, &what)];
    facts.extend(waited(from - t.asked));
    facts.extend(weighs(t, "built Rust, on every thread there is"));
    if gave(d) {
        facts.push(fact(Mark::Laptop, "Laptop", Tone::Warns, format!("gave it back, {}: what had passed there was kept, the rest is done here", t.now)));
    } else if t.away {
        facts.push(fact(Mark::Laptop, "Laptop", Tone::Far, "did it"));
    }
    Tip { facts, meanwhile: d.load.as_ref().map_or(Vec::new(), meanwhile), ..Tip::of(job(t), who, &what) }
}
/// The same of one known by its figures alone; `what`, what it was for.
pub fn past(p: &Past, job: Job, who: &str, what: &str) -> Tip {
    let mut facts = vec![ended(p.good, false, p.ended - p.started, what)];
    facts.extend(waited(p.started - p.asked));
    facts.extend(p.away.then(|| fact(Mark::Laptop, "Laptop", Tone::Far, "did it")));
    Tip { facts, meanwhile: p.load.as_ref().map_or(Vec::new(), meanwhile), ..Tip::of(job, who, what) }
}

/// The laptop itself: how it is, and what it is at, as it last said.
pub fn laptop(f: &Far, live: Option<&Dials>, now: i64) -> Tip {
    let of = |[used, all]: [f32; 2]| format!("{used:.1} of {all:.0} GB");
    let warm = |load: f32, heat: Option<f32>, watts: Option<f32>| {
        let heat = heat.map_or(String::new(), |h| format!(", {h:.0} °C"));
        format!("{:.0} %{heat}{}", 100.0 * load, watts.map_or(String::new(), |w| format!(", {w:.0} W")))
    };
    let plain = |mark, name, says: String| fact(mark, name, Tone::Plain, says);
    let mut facts = Vec::new();
    if let Some(d) = live {
        facts.push(plain(Mark::Processor, "Processor", warm(d.processor, d.heat, d.watts)));
        facts.push(plain(Mark::Memory, "Memory", of(d.memory)));
        if let Some(c) = &d.card {
            // (Asleep, it tells no heat: 0.)
            facts.push(plain(Mark::Card, "Graphics card", warm(c.load, Some(c.heat).filter(|h| *h > 0.0), Some(c.watts))));
            facts.push(plain(Mark::Memory, "Its memory", of(c.memory)));
        }
    }
    let why = if f.slots.is_empty() || !f.answers() { f.words(now) } else { String::new() };
    Tip { who: "Laptop, over the network".into(), kind: f.name(), what: why, facts, ..Tip::default() }
}

fn ended(good: bool, back: bool, ms: i64, what: &str) -> Fact {
    let told = said(what).map_or(String::new(), |ms| format!(", told {}", took(ms)));
    match good {
        true => fact(Mark::Good, "Done", Tone::Well, format!("in {}{told}", counted(ms))),
        false => fact(Mark::Bad, if back { "Given back" } else { "Failed" }, Tone::Warns, format!("after {}{told}", counted(ms))),
    }
}
fn waited(ms: i64) -> Option<Fact> {
    (ms >= 1000).then(|| fact(Mark::Waits, "Waited", Tone::Plain, counted(ms)))
}
fn weighs(t: &Ticket, says: &str) -> Option<Fact> {
    heavy(t).then(|| fact(Mark::Heavy, "Heavy", Tone::Minds, says))
}
fn meanwhile(l: &Load) -> Vec<Fact> {
    let plain = |mark, name, says: String| fact(mark, name, Tone::Plain, says);
    let mut out = vec![plain(Mark::Processor, "Processor", format!("{} %, {} at its height", l.cpu, l.high))];
    out.extend(l.card.map(|c| plain(Mark::Card, "Graphics card", format!("{c} %"))));
    out.push(plain(Mark::Memory, "Memory", format!("{} GB free at least", l.free)));
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The time a session told goes out of a job's words, and nothing else does.
    #[test]
    fn the_time_told_is_taken_out_of_the_words() {
        for (what, left) in [
            ("The editor built, in the Model Viewer; 4 min", "The editor built, in the Model Viewer"),
            ("One dark patch looked at, some 2 to 3 minutes", "One dark patch looked at"),
            ("The coasts measured (30 min)", "The coasts measured"),
            ("Built, then its airless moon; last, 15 min", "Built, then its airless moon"),
            ("The ship at last, 15 min", "The ship at last"),
            ("Eight worlds. About half a minute", "Eight worlds. About half a minute"),
            ("The sea, its two minutes of waves", "The sea, its two minutes of waves"),
            ("The caves' mouths, 1 of 4", "The caves' mouths, 1 of 4"),
            ("4 min", "4 min"),
            ("", ""),
        ] {
            assert_eq!(untimed(what), left);
        }
    }
}

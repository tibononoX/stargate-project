//! The laptop's place, over the network (the owner, 2026-12-29: "show a separate "over network" turn slot, with its status (connected or not etc)").
use super::{Read, Slot, slot};
use crate::clock::since;
use crate::read::laptop::{CARD, Laptop, Link, Takes};
use crate::read::turns::{Done, Ticket};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Far {
    pub link: Link,
    pub slots: Vec<Slot>,
    /// The job it has takes all its memory: nothing goes beside it.
    pub big: bool,
    pub paused: bool,
    /// What its free place says of those in line; none, it is only free.
    pub why: Option<Empty>,
    /// On the laptop's own overview: since when the desktop has not called (`silent`).
    pub silent: Option<Option<i64>>,
}
/// How it stands, in a word and a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    /// Ready for a job, or at one.
    Ready,
    Off,
    /// It should be there, and is not.
    Gone,
}

pub fn far(r: &Read, now: i64) -> Option<Far> {
    let l = r.turns.laptop.as_ref()?;
    Some(Far { link: l.link, slots: l.jobs.iter().map(|t| slot(r, t, now)).collect(), big: l.jobs.iter().any(|t| t.far == Some(Takes::Whole)), paused: r.turns.paused.is_some(), why: idle(l, &r.turns.next), silent: None })
}
/// Why its free place takes nothing of those in line: locked, what comes next cannot go beside its job (the owner, 2026-12-29: "Make sure slots are padlocked for
/// the laptop on both interfaces when appropriate").
fn idle(l: &Laptop, next: &[Ticket]) -> Option<Empty> {
    let beside = |t: &Ticket| match () {
        _ if t.far == Some(Takes::Whole) && !l.jobs.is_empty() => Some(Empty::Locked("the next one needs all its memory".into())),
        _ if l.jobs.iter().any(|j| matches!((t.far, j.far), (Some(a), Some(b)) if !a.beside(b))) => Some(Empty::Locked("its graphics card does not hold the next one beside the job there".into())),
        _ => None,
    };
    // (One that must wait there holds back nobody, `free` of scripts/laptop.mjs: locked, where all of them must; by the first.)
    let all: Vec<Option<Empty>> = next.iter().filter(|t| t.far.is_some()).map(beside).collect();
    match all.first() {
        None if next.is_empty() => None,
        None => Some(Empty::Free("free: nothing in line can go there")),
        Some(_) if all.contains(&None) => None,
        Some(first) => first.clone(),
    }
}
/// A place there with no job in it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Empty {
    Free(&'static str),
    Locked(String),
}
/// What stands under the mouse at the icon of a job in line that may go there (the owner, 2026-12-29: "Make it clear on the jobs card which ones can run on the laptop").
pub fn may(takes: Takes) -> &'static str {
    match takes {
        Takes::Little => "Can run on the laptop",
        Takes::Card(CARD) => "Can run on the laptop, beside a job that does not draw: it may need all its graphics card",
        Takes::Card(_) => "Can run on the laptop, beside another as far as its graphics card holds both",
        Takes::Whole => "Can run on the laptop, with nothing beside it: it needs all its memory",
    }
}
/// It takes none for the moment.
const SHORT: &str = "its memory is taken just now";
/// A job there that takes all its memory.
pub const ALONE: &str = "the job there needs all its memory";
/// Whether the laptop gave that job back, to be done here.
pub fn gave(d: &Done) -> bool {
    !d.good && d.ticket.away && !d.ticket.now.is_empty()
}

impl Far {
    /// On the laptop's own overview, whether the desktop is there, and what of it.
    pub fn joined(&self, now: i64) -> (bool, String) {
        match self.silent {
            _ if matches!(self.link, Link::Away(_)) => (false, "Windows' SSH service does not answer on this laptop, so the desktop cannot come in.".into()),
            None => (true, "The desktop reaches this laptop, and can send it jobs.".into()),
            Some(at) => {
                let last = at.map_or("The desktop has not called this laptop yet".into(), |at| format!("The desktop last called this laptop {} ago", since(at, now)));
                (false, format!("{last}: it is off or asleep, its overview is closed, or the network between them is down. It comes back by itself."))
            }
        }
    }
    /// The desktop reaches it, and its own overview is open.
    pub fn answers(&self) -> bool {
        matches!(self.link, Link::Here | Link::Full | Link::Short | Link::Refuses)
    }
    pub fn stands(&self) -> Stands {
        match self.link {
            Link::Off | Link::Refuses | Link::Shut => Stands::Off,
            Link::Away(_) => Stands::Gone,
            Link::Asked | Link::Here | Link::Full | Link::Short => Stands::Ready,
        }
    }
    pub fn name(&self) -> &'static str {
        match self.link {
            Link::Asked => "Looking for it",
            Link::Off => "Switched off",
            Link::Refuses => "Paused there",
            Link::Shut => "Closed there",
            Link::Away(_) => "Not connected",
            Link::Here | Link::Full | Link::Short => "Connected",
        }
    }
    /// What stands in a place of its own that has no job.
    pub fn empty(&self, now: i64) -> Empty {
        let busy = !self.slots.is_empty();
        match self.link {
            Link::Asked => Empty::Free(""),
            Link::Off if busy => Empty::Locked("it is switched off".into()),
            Link::Refuses if busy => Empty::Locked("you paused it on the laptop itself".into()),
            Link::Off | Link::Refuses | Link::Shut | Link::Away(_) => Empty::Locked(self.words(now)),
            _ if self.paused => Empty::Locked("the turns are paused".into()),
            _ if self.big => Empty::Locked(ALONE.into()),
            Link::Full => Empty::Locked("one at a time, it is set to Slower".into()),
            Link::Short => Empty::Locked(SHORT.into()),
            Link::Here => self.why.clone().unwrap_or(Empty::Free("free")),
        }
    }
    /// What it does, or why it does nothing.
    pub fn words(&self, now: i64) -> String {
        match (self.link, self.slots.first()) {
            (Link::Away(_) | Link::Shut, Some(_)) => "what it had goes back in line here".into(),
            (Link::Away(Some(at)), None) => format!("for {}: it is off, asleep or out of reach", since(at, now)),
            (Link::Away(None), None) => "it is off, asleep or out of reach".into(),
            (Link::Off | Link::Refuses, Some(_)) => "it ends what it has".into(),
            (Link::Refuses, None) => "you paused it on the laptop itself: it takes no job until you start it there".into(),
            (Link::Shut, None) => "its own overview is not open: it does nothing until it is".into(),
            (Link::Off, None) => "it is given no job".into(),
            (Link::Asked, None) => String::new(),
            (_, Some(s)) => s.doing.clone(),
            (Link::Short, None) => SHORT.into(),
            (Link::Here | Link::Full, None) if self.paused => "paused".into(),
            (Link::Here | Link::Full, None) => "free, for the next tests that can go there".into(),
        }
    }
}

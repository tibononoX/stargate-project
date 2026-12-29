//! The laptop's place, over the network (the owner, 2026-12-29: "show a separate "over network" turn slot, with its status (connected or not etc)").
use super::{Read, Slot, slot};
use crate::clock::since;
use crate::read::laptop::Link;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Far {
    pub link: Link,
    pub slots: Vec<Slot>,
    /// The job it has takes all its memory: nothing goes beside it.
    pub big: bool,
    pub paused: bool,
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
    Some(Far { link: l.link, slots: l.jobs.iter().map(|t| slot(r, t, now)).collect(), big: l.jobs.iter().any(|t| t.big), paused: r.turns.paused.is_some() })
}

impl Far {
    pub fn stands(&self) -> Stands {
        match self.link {
            Link::Off | Link::Refuses | Link::Shut => Stands::Off,
            Link::Away(_) => Stands::Gone,
            Link::Asked | Link::Here | Link::Full => Stands::Ready,
        }
    }
    pub fn name(&self) -> &'static str {
        match self.link {
            Link::Asked => "Looking for it",
            Link::Off => "Switched off",
            Link::Refuses => "Paused there",
            Link::Shut => "Closed there",
            Link::Away(_) => "Not connected",
            Link::Here | Link::Full => "Connected",
        }
    }
    /// What stands in the place beside its job.
    pub fn beside(&self) -> &'static str {
        match self.link {
            _ if self.big => "Nothing beside it: that job needs the memory",
            Link::Here if !self.paused => "Free",
            Link::Full if !self.paused => "One at a time: it is set to Slower",
            _ => "Takes no more",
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
            (Link::Here | Link::Full, None) if self.paused => "paused".into(),
            (Link::Here | Link::Full, None) => "free, for the next tests that can go there".into(),
        }
    }
}

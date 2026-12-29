//! The laptop's place, over the network (the owner, 2026-12-29: "show a separate "over network" turn slot, with its status (connected or not etc)").
use super::{Read, Slot, slot};
use crate::clock::since;
use crate::read::laptop::Link;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Far {
    pub link: Link,
    pub slot: Option<Slot>,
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
    Some(Far { link: l.link, slot: l.job.as_ref().map(|t| slot(r, t, now)), paused: r.turns.paused.is_some() })
}

impl Far {
    pub fn stands(&self) -> Stands {
        match self.link {
            Link::Off | Link::Refuses => Stands::Off,
            Link::Away(_) => Stands::Gone,
            Link::Asked | Link::Here => Stands::Ready,
        }
    }
    pub fn name(&self) -> &'static str {
        match self.link {
            Link::Asked => "Looking for it",
            Link::Off => "Switched off",
            Link::Refuses => "Paused there",
            Link::Away(_) => "Not connected",
            Link::Here => "Connected",
        }
    }
    /// What it does, or why it does nothing.
    pub fn words(&self, now: i64) -> String {
        match (self.link, &self.slot) {
            (Link::Away(_), Some(_)) => "the job it had goes back in line here".into(),
            (Link::Away(Some(at)), None) => format!("for {}: it is off, asleep or out of reach", since(at, now)),
            (Link::Away(None), None) => "it is off, asleep or out of reach".into(),
            (Link::Off | Link::Refuses, Some(_)) => "it ends the job it has".into(),
            (Link::Refuses, None) => "you paused it on the laptop itself: it takes no job until you start it there".into(),
            (Link::Off, None) => "it is given no job".into(),
            (Link::Asked, None) => String::new(),
            (_, Some(s)) => s.doing.clone(),
            (Link::Here, None) if self.paused => "paused".into(),
            (Link::Here, None) => "free, for the next tests that can go there".into(),
        }
    }
}

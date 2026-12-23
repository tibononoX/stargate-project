//! The game's runs, in words: whose each is, where, when, whether it goes on.
use std::sync::Arc;

use super::{Read, called};
use crate::clock::{Clock, took};
use crate::read::runs::{End, Late, OVER, Run};

#[derive(Clone, Debug, PartialEq)]
pub struct Ran {
    pub run: Arc<Run>,
    /// It goes on now.
    pub going: bool,
    /// "World 3000", "World 3000, on foot".
    pub place: String,
    pub who: String,
    pub when: String,
    pub long: String,
    /// How it ended, where that is worth a word.
    pub end: &'static str,
}

/// The frame's passes on the card (`rust/draw/src/list.rs`) as the owner would name them; a stretch of the processor's has its words already.
const PASSES: [(&str, &str); 19] = [
    ("air", "the air afar"),
    ("pack", "the land's shape"),
    ("coarse", "the land's far slopes"),
    ("sort", "the land sorted by kind"),
    ("mark", "the land marked by kind"),
    ("colour", "the land's colours"),
    ("things", "the gate, jumper, stones, grass"),
    ("early", "the near trees' shape"),
    ("trees", "the near trees' light"),
    ("afar", "the far trees"),
    ("dots", "the farthest trees"),
    ("sky", "the sky"),
    ("through", "the wormhole and the glass"),
    ("smooth", "the edges smoothed"),
    ("rays", "the sun's rays"),
    ("shafts", "the sun's rays laid over"),
    ("hud", "the jumper's display"),
    ("keep", "kept for the next frame"),
    ("show", "put on the screen"),
];
/// A part of a frame in plain words.
pub fn named(part: &str) -> &str {
    match part {
        "drawn" => "the whole of it",
        _ => PASSES.iter().find(|p| p.0 == part).map_or(part, |p| p.1),
    }
}
/// What made a frame late: the least of its stretches that took half of it, since the longer ones hold it; else the longest but the whole.
pub fn cause(l: &Late) -> &str {
    let of = || l.of.iter().filter(|p| p.0 != "drawn");
    of().rfind(|p| p.1 * 2.0 >= l.took).or_else(|| of().next()).map_or("", |p| &p.0)
}

/// Every run that tells of its frames, those that go on first, then the last begun.
pub fn all(r: &Read, clock: Clock, now: i64) -> Vec<Ran> {
    let one = |run: &Arc<Run>| {
        let going = run.end == End::None && now - run.last < OVER;
        let foot = run.points.iter().filter(|p| p.foot).count() * 2 > run.points.len();
        let place = if run.world.is_empty() { "A view of its own".to_string() } else { format!("World {}", run.world) };
        Ran {
            going,
            place: format!("{place}{}", if foot { ", on foot" } else { "" }),
            who: called(r, if run.tree.is_empty() { &run.who } else { &run.tree }),
            when: clock.when(run.at, now),
            long: took((run.time * 1000.0) as i64),
            end: match run.end {
                End::Fault => "A fault",
                End::None if !going && !run.old => "Stopped from outside",
                _ => "",
            },
            run: run.clone(),
        }
    };
    let mut all: Vec<Ran> = r.runs.iter().filter(|r| !r.points.is_empty()).map(one).collect();
    all.sort_by_key(|r| !r.going);
    all
}

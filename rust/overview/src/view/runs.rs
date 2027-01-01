//! The game's runs, in words: whose each is, where, when, whether it goes on.
use std::sync::Arc;

use super::players::{Players, players};
use super::trend::{Trend, trend};
use super::week::began;
use super::{Job, Read, called};
use crate::clock::{Clock, DAY, HOUR, took};
use crate::read::git::TRUNK;
use crate::read::runs::{End, OVER, Run};

#[derive(Clone, Debug, PartialEq)]
pub struct Ran {
    pub run: Arc<Run>,
    /// Played by the owner, or what kind of a session's work it was.
    pub job: Job,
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
const PASSES: [(&str, &str); 38] = [
    ("air", "the air afar"),
    ("pack", "the land's shape"),
    ("hollowed", "the land over a cave's mouth"),
    ("behindIt", "the land behind a cave's mouth"),
    ("coarse", "the land's far slopes"),
    ("sort", "the land sorted by kind"),
    ("mark", "the land marked by kind"),
    ("walls", "the cliffs' rock"),
    ("colour", "the land's colours"),
    ("beds", "the water near by, from above"),
    ("topped", "its waves' shape"),
    ("laid", "its waves' shape, told to the rest"),
    ("behind", "what lies under the water, copied"),
    ("water", "the water near by"),
    ("things", "the gate, jumper, stones, grass"),
    ("early", "the near trees' shape"),
    ("trees", "the near trees' light"),
    ("afar", "the far trees"),
    ("dotted", "the farthest trees' colours"),
    ("dots", "the farthest trees"),
    ("sky", "the sky"),
    ("clouds", "the clouds, from high up"),
    ("cloudCast", "the clouds' shade"),
    ("cloudMarch", "the clouds near"),
    ("cloudKept", "the clouds near, put together over the frames"),
    ("cloudsWere", "the clouds near, kept for the next frame"),
    ("through", "the wormhole and the glass"),
    ("smooth", "the edges smoothed"),
    ("rays", "the sun's rays"),
    ("shafts", "the sun's rays laid over"),
    ("smoothLight", "the edges smoothed, in light"),
    ("raysLight", "the sun's rays, in light"),
    ("glow", "the glow round what is bright"),
    ("tone", "the light given to the screen"),
    ("near", "how far off all is, at the screen's size"),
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
/// What a run was, in words.
pub fn by(job: Job) -> &'static str {
    match job {
        Job::Yours => "Played by you",
        Job::Timing => "A session's timing",
        Job::Pictures => "A session's pictures",
        Job::Tests => "A session's tests",
        _ => "A copy driven by a session",
    }
}
/// When the owner last began to play.
pub(super) fn played(r: &Read) -> Option<i64> {
    r.runs.iter().filter(|run| job(r, run) == Job::Yours).map(|run| run.at).max()
}
/// Whose hands a run was in: the owner's own is named after the game's branch by what opens it, or by nobody, from that branch's own folder, outside of
/// any session's turn; else the turn it ran in tells what for.
fn job(r: &Read, run: &Run) -> Job {
    let within = |tree: &str, started: i64, ended: i64| (started - 5000..=ended).contains(&run.at) && tree == run.tree;
    let mut past = r.turns.past.iter().filter(|t| !t.play && within(&t.tree, t.started, t.ended)).map(|t| (t.timing, t.kind.as_str()));
    let mut now = r.turns.running.iter().filter(|t| !t.play && t.started.is_some_and(|s| within(t.tree(), s, i64::MAX))).map(|t| (t.timing, t.kind.as_str()));
    let turn = past.next_back().or_else(|| now.next());
    match turn {
        _ if run.who == TRUNK => Job::Yours,
        None if run.who.is_empty() && run.tree == TRUNK => Job::Yours,
        _ if run.who.ends_with("timing") => Job::Timing,
        Some((true, _)) => Job::Timing,
        Some((_, "pictures")) => Job::Pictures,
        Some((_, "tests")) => Job::Tests,
        _ => Job::Copy,
    }
}
/// A time the runs are looked at over.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Span {
    Hour,
    Today,
    Day,
    #[default]
    Week,
    /// The plan's own week, from when it began (`week::begun`); where that is not known, the last seven days.
    Plan,
    Month,
    All,
}
pub const SPANS: [(Span, &str); 7] = [
    (Span::Hour, "The last hour"),
    (Span::Today, "Today"),
    (Span::Day, "The last 24 hours"),
    (Span::Plan, "This week"),
    (Span::Week, "The last 7 days"),
    (Span::Month, "The last 30 days"),
    (Span::All, "All that is kept"),
];
impl Span {
    /// From when on, ms.
    pub(super) fn from(self, clock: Clock, now: i64) -> i64 {
        match self {
            Span::Hour => now - HOUR,
            Span::Today => clock.midnight(now),
            Span::Day => now - DAY,
            Span::Week | Span::Plan => now - 7 * DAY,
            Span::Month => now - 30 * DAY,
            Span::All => i64::MIN,
        }
    }
}

/// Runs together: a world's, a session's.
#[derive(Clone, Debug, PartialEq)]
pub struct Group {
    pub name: String,
    /// Where they are the runs of one kind.
    pub job: Option<Job>,
    pub runs: usize,
    pub long: String,
    pub rates: [Option<f32>; 3],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Runs {
    pub span: Span,
    /// Those that go on first, then the last begun.
    pub each: Vec<Ran>,
    /// All of them as one, a point a run; how many of them tell how long each frame took.
    pub all: Run,
    pub timed: usize,
    pub since: String,
    pub long: String,
    /// The most played first.
    pub worlds: Vec<Group>,
    pub people: Vec<Group>,
    /// Those played by the owner, and the sessions', by what they were for.
    pub kinds: Vec<Group>,
    /// The owner's own, and all the sessions' together; none, where there is no such run.
    pub whose: [Option<Group>; 2],
    /// What changed from the earlier ones to the later.
    pub trend: Trend,
    /// The friends' own, while they are looked at: in none of the figures above.
    pub players: Option<Players>,
}

/// Every run of that time that tells of its frames.
pub fn all(r: &Read, span: Span, clock: Clock, now: i64) -> Runs {
    let from = began(r, span, clock, now);
    let one = |run: &Arc<Run>| {
        let job = job(r, run);
        let going = run.end == End::None && now - run.last < OVER;
        let foot = run.points.iter().filter(|p| p.foot).count() * 2 > run.points.len();
        Ran {
            going,
            place: format!("{}{}", world(run), if foot { ", on foot" } else { "" }),
            who: if job == Job::Yours { "You".into() } else { called(r, if run.tree.is_empty() { &run.who } else { &run.tree }) },
            job,
            when: clock.when(run.at, now),
            long: length(run.time),
            end: match run.end {
                End::Fault => "A fault",
                End::None if !going && !run.old => "Stopped from outside",
                _ => "",
            },
            run: run.clone(),
        }
    };
    let mut each: Vec<Ran> = r.runs.iter().filter(|r| !r.points.is_empty() && r.last >= from).map(one).collect();
    let mut by_age: Vec<Arc<Run>> = each.iter().map(|r| r.run.clone()).collect();
    by_age.sort_by_key(|r| r.at);
    let all = Run::over(&by_age);
    let (worlds, people) = (grouped(&each, |r| world(&r.run)), grouped(&each, |r| r.who.clone()));
    let mut kinds = grouped(&each, |r| by(r.job).into());
    for g in &mut kinds {
        g.job = each.iter().map(|r| r.job).find(|j| by(*j) == g.name);
    }
    let whose = [true, false].map(|yours| {
        let of: Vec<Ran> = each.iter().filter(|r| (r.job == Job::Yours) == yours).cloned().collect();
        grouped(&of, |_| String::new()).pop()
    });
    let trend = trend(&each);
    each.sort_by_key(|r| !r.going);
    Runs { span, timed: by_age.iter().filter(|r| r.times.frames() > 0).count(), since: clock.when(all.at, now), long: length(all.time), worlds, people, kinds, whose, trend, all, each, players: r.players.map(|p| players(p, from, clock, now)) }
}
pub(super) fn world(run: &Run) -> String {
    if run.world.is_empty() { "A view of its own".into() } else { format!("World {}", run.world) }
}
pub(super) fn length(seconds: f32) -> String {
    took((seconds * 1000.0) as i64)
}
fn grouped(each: &[Ran], by: impl Fn(&Ran) -> String) -> Vec<Group> {
    let mut of: Vec<(String, Vec<Arc<Run>>)> = Vec::new();
    for r in each {
        let name = by(r);
        match of.iter_mut().find(|g| g.0 == name) {
            Some(g) => g.1.push(r.run.clone()),
            None => of.push((name, vec![r.run.clone()])),
        }
    }
    let mut all: Vec<(f32, Group)> = of
        .into_iter()
        .map(|(name, runs)| {
            let one = Run::over(&runs);
            (one.time, Group { name, job: None, runs: runs.len(), long: length(one.time), rates: one.rates() })
        })
        .collect();
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().map(|g| g.1).collect()
}

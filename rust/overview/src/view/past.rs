//! The turns looked back on (the owner, 2026-12-23: "turns statistics below"): over a time, what they took of the two there are, how long the sessions
//! waited, how busy the computer was, each session's part and each kind's.
use std::collections::{BTreeMap, BTreeSet};

use super::runs::Span;
use super::{Read, Tile, many, turned};
use crate::clock::{Clock, DAY, HOUR, MINUTE, span, took};
use crate::read::turns::{AT_ONCE, WITH_ROOM, Past, SEVERAL, Turns};

/// The times they are looked at over, by the menu's line.
pub const OVER: [(Span, &str); 6] = [
    (Span::Today, "Today"),
    (Span::Hour, "The last hour"),
    (Span::Day, "The last 24 hours"),
    (Span::Week, "The last 7 days"),
    (Span::Month, "The last 30 days"),
    (Span::All, "All time"),
];
/// How long a stretch of the curves may be, and how many of them at most.
const STEPS: [i64; 9] = [5 * MINUTE, 10 * MINUTE, 15 * MINUTE, 30 * MINUTE, HOUR, 2 * HOUR, 6 * HOUR, 12 * HOUR, DAY];
const MOST: i64 = 40;

/// A stretch of that time.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stretch {
    pub from: i64,
    /// "09:30", or the day.
    pub when: String,
    /// The part of the two turns that was taken; more, with a third beside.
    pub taken: f32,
    /// How long was waited, by all together, ms.
    pub waited: i64,
    /// How busy the processor was while turns ran, of 1; none, not read.
    pub processor: Option<f32>,
    pub ended: usize,
    pub failed: usize,
    /// All of it in words.
    pub tip: String,
}
/// The part of a session, or of a kind of job.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Share {
    pub name: String,
    pub turns: usize,
    pub failed: usize,
    /// Of those, how many within a minute: a slip, more often than not; and how many were found while they waited (scripts/turnCheck.mjs).
    pub at_once: usize,
    pub caught: usize,
    pub ran: i64,
    pub waited: i64,
    /// What one takes, the middle of those that went well.
    pub usual: Option<i64>,
    pub processor: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Back {
    pub tiles: Vec<Tile>,
    pub stretches: Vec<Stretch>,
    pub sessions: Vec<Share>,
    pub kinds: Vec<Share>,
}

fn middle(mut all: Vec<i64>) -> Option<i64> {
    all.sort_unstable();
    all.get(all.len() / 2).copied()
}
fn percent(part: f32) -> String {
    format!("{:.0} %", 100.0 * part)
}
/// The processor's mean over them, percent, each by how long it ran.
fn processor<'a>(all: impl Iterator<Item = &'a Past>) -> Option<i64> {
    let (sum, long) = all.filter_map(|t| Some((t.load.as_ref()?.cpu, (t.ended - t.started).max(1)))).fold((0, 0), |s, (cpu, l)| (s.0 + cpu * l, s.1 + l));
    (long > 0).then(|| (sum as f64 / long as f64).round() as i64)
}

/// What is told of the turns ended in a time. Said by the minute, as all that moves by itself.
pub fn back(r: &Read, over: Span, clock: Clock, now: i64) -> Back {
    let now = now - now.rem_euclid(MINUTE);
    let from = over.from(clock, now);
    let all: Vec<&Past> = r.turns.past.iter().filter(|t| t.ended >= from).collect();
    // (Not from before any was kept: it would count as a time without turns.)
    let from = r.turns.past.iter().map(|t| t.asked).min().map_or(from, |first| from.max(first));
    let stretches = stretches(r.turns, &all, from, clock, now);
    if all.is_empty() {
        return Back { stretches, ..Back::default() };
    }
    let mut kinds = shares(&all, |t| kind(t).into());
    // (Each looked for once: a month holds thousands of turns, of a few sessions.)
    let who: BTreeSet<&str> = all.iter().map(|t| t.who.as_str()).collect();
    let who: BTreeMap<&str, String> = who.into_iter().map(|w| (w, turned(r, w))).collect();
    let mut sessions = shares(&all, |t| who[t.who.as_str()].clone());
    let caught: Vec<&str> = r.turns.caught.iter().filter(|c| c.0 >= from).map(|c| c.1.as_str()).collect();
    for s in &mut sessions {
        s.caught = caught.iter().filter(|w| who.get(**w) == Some(&s.name)).count();
    }
    for s in [&mut kinds, &mut sessions] {
        s.sort_by_key(|s| (std::cmp::Reverse(s.ran), s.name.clone()));
    }
    // (The owner's own game is no job: its hours would be the longest wait and the longest turn.)
    let jobs: Vec<&Past> = all.iter().copied().filter(|t| !t.play).collect();
    let mut tiles = tiles(&jobs, &stretches, from, now);
    let through = jobs.iter().filter(|t| at_once(t)).count();
    tiles.insert(1, Tile { name: "Slips caught in line", figure: caught.len().to_string(), under: format!("{through} failed within a minute"), marked: false });
    Back { tiles, stretches, sessions, kinds }
}

/// Failed within a minute, as what does not compile is.
fn at_once(t: &Past) -> bool {
    !t.good && !t.play && t.ended - t.started < MINUTE
}
fn kind(t: &Past) -> &'static str {
    match t.kind.as_str() {
        _ if t.play => "Your game",
        _ if t.timing => "Timings",
        SEVERAL => "Several in one",
        "pictures" => "Pictures",
        "tests" => "Tests and checks",
        "build" => "Builds",
        "open" => "Copies to drive",
        _ => "Others",
    }
}
fn shares(all: &[&Past], name: impl Fn(&Past) -> String) -> Vec<Share> {
    let mut by: BTreeMap<String, Vec<&Past>> = BTreeMap::new();
    for t in all {
        by.entry(name(t)).or_default().push(t);
    }
    let one = |(name, of): (String, Vec<&Past>)| Share {
        name,
        turns: of.len(),
        failed: of.iter().filter(|t| !t.good).count(),
        at_once: of.iter().filter(|t| at_once(t)).count(),
        caught: 0,
        ran: of.iter().map(|t| t.ended - t.started).sum(),
        waited: of.iter().map(|t| t.started - t.asked).sum(),
        usual: middle(of.iter().filter(|t| t.good).map(|t| t.ended - t.started).collect()),
        processor: processor(of.iter().copied()),
    };
    by.into_iter().map(one).collect()
}

fn tiles(all: &[&Past], stretches: &[Stretch], from: i64, now: i64) -> Vec<Tile> {
    let tile = |name, figure: String, under: String| Tile { name, figure, under, marked: false };
    let failed = all.iter().filter(|t| !t.good).count();
    let waits: Vec<i64> = all.iter().map(|t| t.started - t.asked).collect();
    let ran: Vec<i64> = all.iter().map(|t| t.ended - t.started).collect();
    let long: i64 = stretches.iter().map(|s| length(s, stretches, from, now)).sum();
    let taken: f64 = stretches.iter().map(|s| f64::from(s.taken) * length(s, stretches, from, now) as f64).sum();
    let read = all.iter().filter(|t| t.load.is_some()).count();
    let room = 1000 * all.iter().filter_map(|t| t.load.as_ref()).map(|l| l.room).sum::<i64>();
    let mut out = vec![
        tile("Turns ended", all.len().to_string(), if failed == 0 { "none failed".into() } else { format!("{failed} failed") }),
        tile("Usual wait in line", took(middle(waits.clone()).unwrap_or(0)), format!("{} longest, {} in all", took(waits.iter().copied().max().unwrap_or(0)), took(waits.iter().sum()))),
        tile("Usual length", took(middle(ran.clone()).unwrap_or(0)), format!("{} longest, {} in all", took(ran.iter().copied().max().unwrap_or(0)), took(ran.iter().sum()))),
        tile("Turns at once", format!("{:.1}", AT_ONCE as f64 * taken / long.max(1) as f64), format!("a timing for two, over {}", span(long))),
    ];
    match processor(all.iter().copied()) {
        Some(cpu) => {
            let of = if read == all.len() { "while they ran".into() } else { format!("read for {read} of them") };
            out.push(tile("Processor", format!("{cpu} %"), of));
            out.push(tile("To spare", took(room), "the processor under 60 %".into()));
        }
        None => out.extend(["Processor", "To spare"].map(|name| tile(name, "Not read".into(), "for none of these".into()))),
    }
    out
}

/// How much of a stretch lies in the time looked at.
fn length(s: &Stretch, all: &[Stretch], from: i64, now: i64) -> i64 {
    let step = if all.len() > 1 { all[1].from - all[0].from } else { i64::MAX / 4 };
    ((s.from + step).min(now) - s.from.max(from)).max(0)
}
/// Those done, those that run and those that wait, each laid over the stretches it lasted.
fn stretches(turns: &Turns, all: &[&Past], from: i64, clock: Clock, now: i64) -> Vec<Stretch> {
    if turns.past.is_empty() || now <= from {
        return Vec::new();
    }
    let step = STEPS.into_iter().find(|s| (now - from) / s < MOST).unwrap_or(DAY);
    // (Cut where the clock here is round.)
    let first = (from + clock.ahead).div_euclid(step) * step - clock.ahead;
    let mut out: Vec<Stretch> = (0..).map(|k| first + k * step).take_while(|s| *s < now).map(|from| Stretch { from, when: clock.when(from, now), ..Stretch::default() }).collect();
    let spread = |a: i64, b: i64| {
        let (a, b, n) = (a.max(from), b.min(now), out.len() as i64);
        let last = ((b - first).div_euclid(step)).min(n - 1);
        ((a - first).div_euclid(step).max(0)..=last).filter_map(move |k| {
            let s = first + k * step;
            let part = b.min(s + step) - a.max(s);
            (part > 0).then_some((k as usize, part))
        }).collect::<Vec<_>>()
    };
    // Of each stretch: the turns taken, what was waited, the processor by time, that time.
    let mut sums = vec![[0i64; 4]; out.len()];
    let mut lay = |asked: i64, started: Option<i64>, ended: i64, timing: bool, cpu: Option<i64>| {
        for (k, part) in spread(asked, started.unwrap_or(now)) {
            sums[k][1] += part;
        }
        for (k, part) in started.map(|s| spread(s, ended)).unwrap_or_default() {
            sums[k][0] += if timing { AT_ONCE as i64 * part } else { part };
            if let Some(cpu) = cpu {
                sums[k][2] += cpu * part;
                sums[k][3] += part;
            }
        }
    };
    for t in all {
        lay(t.asked, Some(t.started), t.ended, t.timing, t.load.as_ref().map(|l| l.cpu));
    }
    for t in turns.running.iter().chain(&turns.next) {
        lay(t.asked, t.started, now, t.timing, None);
    }
    for t in all {
        if let Some(s) = usize::try_from((t.ended - first).div_euclid(step)).ok().and_then(|k| out.get_mut(k)) {
            s.ended += 1;
            s.failed += usize::from(!t.good);
        }
    }
    let lengths: Vec<i64> = out.iter().map(|s| (s.from + step).min(now) - s.from.max(from)).collect();
    for ((s, [taken, waited, cpu, read]), long) in out.iter_mut().zip(sums).zip(lengths) {
        s.taken = (taken as f32 / (AT_ONCE as i64 * long.max(1)) as f32).min(WITH_ROOM as f32 / AT_ONCE as f32);
        s.waited = waited;
        s.processor = (read > 0).then(|| cpu as f32 / read as f32 / 100.0);
        let to = s.from + step;
        let when = if step >= DAY { clock.day(s.from) } else { format!("{}{} to {}", if step > HOUR { clock.day(s.from) + ", " } else { String::new() }, clock.hour(s.from), clock.hour(to)) };
        let ended = match (s.ended, s.failed) {
            (n, 0) => format!("{} ended", many(n, "turn")),
            (n, f) => format!("{} ended, {f} failed", many(n, "turn")),
        };
        let busy = s.processor.map_or(String::new(), |c| format!("\nThe processor at {} while they ran", percent(c)));
        s.tip = format!("{when}\n\n{:.1} turns at once\n{} waited, all sessions together\n{ended}{busy}", AT_ONCE as f32 * s.taken, took(s.waited));
    }
    out
}

//! The turns looked back on (the owner, 2026-12-23: "turns statistics below"; 2026-12-25: "needs rework (completely [...])"): over a time, how many jobs and how
//! long they ran and waited, how full the computer was, whose time and what for, what failed and what took the longest.
use std::collections::{BTreeMap, BTreeSet};

use super::runs::Span;
use super::week::began;
use super::{Read, Row, Tile, jobbed, many, turned};
use crate::clock::{Clock, DAY, HOUR, MINUTE, took};
use crate::read::turns::{AT_ONCE, WITH_ROOM, Past, SEVERAL, Turns};

/// The times they are looked at over, by the menu's line.
pub const OVER: [(Span, &str); 7] = [
    (Span::Today, "Today"),
    (Span::Hour, "The last hour"),
    (Span::Day, "The last 24 hours"),
    (Span::Plan, "This week"),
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
    /// How long those that began in it had waited, the middle one, ms; none, none began.
    pub waited: Option<i64>,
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
    /// Of that, what those that failed ran.
    pub lost: i64,
    pub waited: i64,
    /// What one takes, the middle of those that went well; and what one waits.
    pub usual: Option<i64>,
    pub waits: i64,
    /// All of it in words.
    pub tip: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Back {
    pub tiles: Vec<Tile>,
    pub stretches: Vec<Stretch>,
    pub sessions: Vec<Share>,
    pub kinds: Vec<Share>,
    /// What failed, the last first; what took the longest.
    pub failed: Vec<Row>,
    pub longest: Vec<Row>,
}
/// So many of each of those two.
const ROWS: usize = 10;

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
    let from = began(r, over, clock, now);
    let all: Vec<&Past> = r.turns.past.iter().filter(|t| t.ended >= from).collect();
    // (Not from before any was kept: it would count as a time without turns.)
    let from = r.turns.past.iter().map(|t| t.asked).min().map_or(from, |first| from.max(first));
    let stretches = stretches(r.turns, &all, from, clock, now);
    if all.is_empty() {
        return Back { stretches, ..Back::default() };
    }
    let mut kinds = shares(&all, kind);
    // (Each looked for once: a month holds thousands of turns, of a few sessions.)
    let who: BTreeSet<&str> = all.iter().map(|t| t.who.as_str()).collect();
    let who: BTreeMap<&str, String> = who.into_iter().map(|w| (w, turned(r, w))).collect();
    let mut sessions = shares(&all, |t| who[t.who.as_str()].clone());
    let caught: Vec<&str> = r.turns.caught.iter().filter(|c| c.0 >= from).map(|c| c.1.as_str()).collect();
    for s in &mut sessions {
        s.caught = caught.iter().filter(|w| who.get(**w) == Some(&s.name)).count();
    }
    for s in [&mut kinds, &mut sessions] {
        s.sort_by_key(|s| (std::cmp::Reverse(s.ran + s.waited), s.name.clone()));
    }
    for s in kinds.iter_mut().chain(&mut sessions) {
        s.tip = told(s);
    }
    // (The owner's own game is no job: its hours would be the longest wait and the longest turn.)
    let jobs: Vec<&Past> = all.iter().copied().filter(|t| !t.play).collect();
    let tiles = tiles(&jobs, &stretches, caught.len(), from, now);
    let row = |t: &&Past, good: bool| Row {
        when: clock.when(t.ended, now),
        job: Some(jobbed(&t.who, if t.kind == SEVERAL { does(t).1 } else { &t.kind }, t.timing, false)),
        who: who[t.who.as_str()].clone(),
        text: t.about.to_string(),
        end: took(t.ended - t.started),
        whole: format!("{}\n\nWaited {}, {} after {}.", t.about, took(t.started - t.asked), if t.good { "ran" } else { "failed" }, took(t.ended - t.started)).replace(", ran after", ", ran for"),
        good,
        ..Row::default()
    };
    let mut by_end = jobs.clone();
    by_end.sort_by_key(|t| std::cmp::Reverse(t.ended));
    let failed = by_end.iter().filter(|t| !t.good).take(ROWS).map(|t| row(t, false)).collect();
    by_end.sort_by_key(|t| std::cmp::Reverse(t.ended - t.started));
    let longest = by_end.iter().take(ROWS).map(|t| row(t, true)).collect();
    Back { tiles, stretches, sessions, kinds, failed, longest }
}

/// Failed within a minute, as what does not compile is.
fn at_once(t: &Past) -> bool {
    !t.good && !t.play && t.ended - t.started < MINUTE
}
/// What a job that does several things does, and what it is for in the end, as its icon says it.
fn does(t: &Past) -> (&'static str, &'static str) {
    match t.does {
        [true, true, true] => ("Built, tested, looked at", "pictures"),
        [true, false, true] => ("Built and looked at", "pictures"),
        [true, true, false] => ("Tested and looked at", "pictures"),
        _ => ("Built and tested", "tests"),
    }
}
fn kind(t: &Past) -> String {
    match t.kind.as_str() {
        _ if t.play => "Your game",
        _ if t.timing => "Timings",
        SEVERAL => does(t).0,
        "pictures" => "Pictures",
        "tests" => "Tests and checks",
        "build" => "Builds",
        "open" => "Copies to drive",
        _ => "Others",
    }
    .into()
}
fn told(s: &Share) -> String {
    let mut out = format!("{}, {} in all\n{} waited in all", many(s.turns, "job"), took(s.ran), took(s.waited));
    if s.failed > 0 {
        out += &format!("\n{} failed, {} of them within a minute", s.failed, s.at_once);
    }
    if s.caught > 0 {
        out += &format!("\n{} more did not compile, seen while in line", s.caught);
    }
    out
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
        lost: of.iter().filter(|t| !t.good).map(|t| t.ended - t.started).sum(),
        waited: of.iter().map(|t| t.started - t.asked).sum(),
        usual: middle(of.iter().filter(|t| t.good).map(|t| t.ended - t.started).collect()),
        waits: middle(of.iter().map(|t| t.started - t.asked).collect()).unwrap_or(0),
        tip: String::new(),
    };
    by.into_iter().map(one).collect()
}

/// Five: how many, how long one waits, how long one runs, how full the computer was, what the failures cost.
fn tiles(all: &[&Past], stretches: &[Stretch], caught: usize, from: i64, now: i64) -> Vec<Tile> {
    let tile = |name, figure: String, under: String| Tile { name, figure, under, marked: false };
    let failed: Vec<&&Past> = all.iter().filter(|t| !t.good).collect();
    let mut waits: Vec<i64> = all.iter().map(|t| t.started - t.asked).collect();
    waits.sort_unstable();
    let ran: Vec<i64> = all.iter().map(|t| t.ended - t.started).collect();
    let long: i64 = stretches.iter().map(|s| length(s, stretches, from, now)).sum();
    let taken: f64 = stretches.iter().map(|s| f64::from(s.taken) * length(s, stretches, from, now) as f64).sum();
    let lost: i64 = failed.iter().map(|t| t.ended - t.started).sum();
    let slips = failed.iter().filter(|t| at_once(t)).count();
    vec![
        tile("Jobs done", all.len().to_string(), if failed.is_empty() { "none failed".into() } else { format!("{} failed", failed.len()) }),
        tile("One waits, usually", took(middle(waits.clone()).unwrap_or(0)), format!("1 in 10 over {}", took(waits.get(waits.len() * 9 / 10).copied().unwrap_or(0)))),
        tile("One runs, usually", took(middle(ran.clone()).unwrap_or(0)), format!("{} in all", took(ran.iter().sum()))),
        tile("Jobs at once", format!("{:.1}", AT_ONCE as f64 * taken / long.max(1) as f64), processor(all.iter().copied()).map_or("of 3 at most".into(), |cpu| format!("of 3, the processor at {cpu} %"))),
        tile("Lost to failures", took(lost), format!("{slips} within a minute, {caught} caught in line")),
    ]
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
    // Of each stretch: the turns taken, the processor by time, that time.
    let mut sums = vec![[0i64; 3]; out.len()];
    let mut lay = |started: Option<i64>, ended: i64, timing: bool, cpu: Option<i64>| {
        for (k, part) in started.map(|s| spread(s, ended)).unwrap_or_default() {
            sums[k][0] += if timing { AT_ONCE as i64 * part } else { part };
            if let Some(cpu) = cpu {
                sums[k][1] += cpu * part;
                sums[k][2] += part;
            }
        }
    };
    // (What the laptop did took no place here.)
    for t in all.iter().filter(|t| !t.away) {
        lay(Some(t.started), t.ended, t.timing, t.load.as_ref().map(|l| l.cpu));
    }
    for t in &turns.running {
        lay(t.started, now, t.timing, None);
    }
    // (The owner's own game waits for nobody: no job's wait.)
    let mut waits: Vec<Vec<i64>> = vec![Vec::new(); out.len()];
    for t in all {
        if let Some(w) = usize::try_from((t.started - first).div_euclid(step)).ok().and_then(|k| waits.get_mut(k)).filter(|_| !t.play) {
            w.push(t.started - t.asked);
        }
        if let Some(s) = usize::try_from((t.ended - first).div_euclid(step)).ok().and_then(|k| out.get_mut(k)) {
            s.ended += 1;
            s.failed += usize::from(!t.good);
        }
    }
    let lengths: Vec<i64> = out.iter().map(|s| (s.from + step).min(now) - s.from.max(from)).collect();
    for (((s, [taken, cpu, read]), long), waits) in out.iter_mut().zip(sums).zip(lengths).zip(waits) {
        s.taken = (taken as f32 / (AT_ONCE as i64 * long.max(1)) as f32).min(WITH_ROOM as f32 / AT_ONCE as f32);
        s.waited = middle(waits);
        s.processor = (read > 0).then(|| cpu as f32 / read as f32 / 100.0);
        let to = s.from + step;
        let when = if step >= DAY { clock.day(s.from) } else { format!("{}{} to {}", if step > HOUR { clock.day(s.from) + ", " } else { String::new() }, clock.hour(s.from), clock.hour(to)) };
        let ended = match (s.ended, s.failed) {
            (n, 0) => format!("{} ended", many(n, "job")),
            (n, f) => format!("{} ended, {f} failed", many(n, "job")),
        };
        let busy = s.processor.map_or(String::new(), |c| format!("\nThe processor at {} while they ran", percent(c)));
        let waited = s.waited.map_or(String::new(), |w| format!("\nThose that began had waited {}, usually", took(w)));
        s.tip = format!("{when}\n\n{:.1} jobs at once\n{ended}{waited}{busy}", AT_ONCE as f32 * s.taken);
    }
    out
}

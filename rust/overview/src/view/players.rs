//! The friends' runs, in words (docs/rust-plan/17-in-the-browser/07-players-runs.md, "The overview"): whose each is, what went wrong in it; the same thing gone wrong in several, one
//! line; how the game runs on each computer. Kept apart from the runs made here: neither the targets nor the trends count them.
use std::sync::Arc;

use super::runs::{length, world};
use crate::clock::{Clock, span};
use crate::read::players::{Loaded, More, Told};
use crate::read::runs::{End, Run};

/// Memory that rises by so much, GB, within so long, s, is no play: one run went from 14 to 52 in half a minute, its rate steady at 60 (ticket 257).
const JUMP: (f32, f32) = (8.0, 60.0);

/// Something that went wrong in a run: what, in a few words; when, s; all there is of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Wrong {
    pub name: String,
    pub t: f32,
    pub whole: String,
}
#[derive(Clone, Debug, PartialEq)]
pub struct One {
    pub run: Arc<Run>,
    pub more: Arc<More>,
    /// The nickname, else the code; the code, where there is a nickname.
    pub who: String,
    pub code: String,
    pub day: String,
    pub hour: String,
    pub long: String,
    pub place: String,
    pub card: String,
    pub wrong: Vec<Wrong>,
}
/// The same thing gone wrong, once a run or more: "4 times, 2 players, since 0.1.0".
#[derive(Clone, Debug, PartialEq)]
pub struct Fault {
    pub name: String,
    pub whole: String,
    pub times: usize,
    pub players: usize,
    pub since: String,
    pub last: String,
    /// The last run it was seen in, by its place in `each`.
    pub run: usize,
}
/// The runs of one card and processor at one quality.
#[derive(Clone, Debug, PartialEq)]
pub struct Computer {
    pub name: String,
    pub under: String,
    pub rates: [Option<f32>; 3],
}
#[derive(Clone, Debug, PartialEq)]
pub struct Players {
    /// The newest first.
    pub each: Vec<One>,
    pub players: usize,
    pub all: Run,
    pub long: String,
    /// When the site last answered.
    pub asked: String,
    /// The most often first.
    pub faults: Vec<Fault>,
    /// The slowest first.
    pub computers: Vec<Computer>,
    /// Until the world is seen, s: a release's first start there, those after it; the middle ones.
    pub opens: [Option<f32>; 2],
    /// The most memory held, GB, and in the middle run.
    pub memory: [f32; 2],
}

/// Those of since `from`.
pub fn players(told: &Told, from: i64, clock: Clock, now: i64) -> Players {
    let mut each: Vec<One> = Vec::new();
    for p in &told.players {
        for r in p.runs.iter().filter(|r| r.run.last >= from) {
            let foot = r.run.points.iter().filter(|p| p.foot).count() * 2 > r.run.points.len();
            each.push(One {
                who: if p.name.is_empty() { p.code.clone() } else { p.name.clone() },
                code: if p.name.is_empty() { String::new() } else { p.code.clone() },
                day: if r.run.at >= clock.midnight(now) { "Today".into() } else { clock.day(r.run.at) },
                hour: clock.hour(r.run.at),
                long: length(r.more.lasted),
                place: format!("{}{}", world(&r.run), if foot { ", on foot" } else { "" }),
                card: brief(r.run.facts.iter().find(|f| f.0 == "Card").map_or("", |f| &f.1)),
                wrong: wrong(&r.run, &r.more, r.whole),
                run: r.run.clone(),
                more: r.more.clone(),
            });
        }
    }
    each.sort_by_key(|r| -r.run.at);
    let mut by_age: Vec<Arc<Run>> = each.iter().map(|r| r.run.clone()).collect();
    by_age.reverse();
    let first = |fresh: bool| middle(each.iter().filter(|r| r.more.fresh == fresh).filter_map(|r| r.more.loads.first()).map(|l: &Loaded| l.took).collect());
    let most: Vec<f32> = each.iter().map(|r| r.more.most()).filter(|m| *m > 0.0).collect();
    let mut whose: Vec<&str> = each.iter().map(code).collect();
    whose.sort_unstable();
    whose.dedup();
    Players {
        players: whose.len(),
        all: Run::over(&by_age),
        long: length(each.iter().map(|r| r.more.lasted).sum()),
        asked: if told.at > 0 { format!("the site answered {} ago", span(now - told.at)) } else { "the site has not answered yet".into() },
        faults: faults(&each, clock, now),
        computers: computers(&each),
        opens: [first(true), first(false)],
        memory: [most.iter().copied().fold(0.0, f32::max), middle(most).unwrap_or(0.0)],
        each,
    }
}
fn code(r: &One) -> &str {
    if r.code.is_empty() { &r.who } else { &r.code }
}
fn middle(mut of: Vec<f32>) -> Option<f32> {
    of.sort_by(f32::total_cmp);
    of.get(of.len() / 2).copied()
}

/// A card or a processor by the name it goes by: "RTX 4060 Ti", "Ryzen 7 5800X3D".
pub fn brief(name: &str) -> String {
    let name = name.split(", Dx").next().unwrap_or("").split(", Vulkan").next().unwrap_or("").replace("(R)", "").replace("(TM)", "");
    let name = name.split(" CPU @").next().unwrap_or("").trim_end_matches(" Processor");
    let of = |w: &&str| !matches!(*w, "NVIDIA" | "GeForce" | "AMD" | "Radeon" | "Intel" | "Core" | "CPU" | "Processor") && !w.ends_with("-Core");
    let words: Vec<&str> = name.split_whitespace().filter(of).collect();
    if words.is_empty() { name.trim().to_string() } else { words.join(" ") }
}

/// What went wrong in a run: what it told of itself, how it ended, its memory.
pub fn wrong(run: &Run, more: &More, whole: bool) -> Vec<Wrong> {
    let one = |name: &str, t: f32, whole: String| Wrong { name: name.into(), t, whole };
    let mut out: Vec<Wrong> = more.faults.iter().map(|(t, text)| one(titled(text), *t, text.clone())).collect();
    // (What a run says is where it began too, and what was shut before it was opened: neither is wrong.)
    out.extend(run.said.iter().filter(|s| s.1.starts_with("the card was lost") || s.1.contains(" could not be made: ")).map(|(t, s)| one(s.split([';', ':']).next().unwrap_or(s), *t, s.clone())));
    let stopped = run.said.iter().find_map(|s| s.1.strip_prefix("it had to stop: "));
    match (run.end, more.closed) {
        _ if !more.faults.is_empty() => {}
        (End::Fault, _) => out.push(one(stopped.unwrap_or("It stopped on a fault"), more.lasted, "It ended on a fault, and told no more of it.".into())),
        (_, Some(n)) if n != 0 => {
            let n = n as u32;
            let (name, what) = closed(n);
            out.push(one(name, more.lasted, format!("{what}\nWindows' number for it: 0x{n:08X}.")));
        }
        (End::None, Some(_)) => out.push(one("Ended without a word", more.lasted, "Windows says it closed well, but the game never said that it ended.".into())),
        (End::None, None) if whole => out.push(one("Cut short", more.lasted, "Neither the game nor its launcher says how it ended: the computer was switched off or started again, or both were stopped.".into())),
        _ => {}
    }
    if let Some((t, low, high)) = jump(&more.held) {
        out.push(one("Its memory jumped", t, format!("From {low:.1} to {high:.1} GB within a minute; it held {:.1} at the most, of {:.0}.", more.most(), more.memory)));
    }
    out.sort_by(|a, b| a.t.total_cmp(&b.t));
    out
}
/// A fault's report by its own first words: "fault: …", else its first line.
fn titled(text: &str) -> &str {
    let line = text.lines().find_map(|l| l.strip_prefix("fault: ")).or(text.lines().find(|l| !l.trim().is_empty())).unwrap_or("").trim();
    if line.is_empty() { "A fault with no words" } else { line }
}
fn closed(n: u32) -> (&'static str, &'static str) {
    match n {
        1 => ("Closed by force", "Its program was ended from outside, by the Task Manager most often: it may have hung."),
        0xC000_0005 => ("Crashed: memory not its own", "It read or wrote memory that is not its own; the graphics driver does it too."),
        0xC000_0409 | 0xC000_0374 => ("Crashed: its memory was broken", "Windows stopped it as it found its memory broken."),
        0xC000_00FD => ("Crashed: too deep a sum", "It ran out of the room its sums are laid in."),
        0xC000_0017 | 0xC000_012D => ("Crashed: no memory left", "The computer had no memory left to give it."),
        0xC000_013A | 0x4001_0004 => ("Closed by Windows", "Windows closed it, as it shut down or somebody logged out."),
        _ => ("Crashed", "Windows ended it."),
    }
}
/// The greatest rise of the memory within a minute, where it is one no play makes: when, from, to.
fn jump(held: &[(f32, f32)]) -> Option<(f32, f32, f32)> {
    let mut from = 0;
    let mut most: Option<(f32, f32, f32)> = None;
    for (k, (t, high)) in held.iter().enumerate() {
        while held[from].0 < t - JUMP.1 {
            from += 1;
        }
        let low = held[from..=k].iter().map(|h| h.1).fold(f32::MAX, f32::min);
        if high - low >= JUMP.0 && most.is_none_or(|m| high - low > m.2 - m.1) {
            most = Some((*t, low, *high));
        }
    }
    most
}
/// What the same fault has in common, wherever it is met: its words and its place in the code, no figure of what it was at.
fn alike(name: &str) -> String {
    let mut out = String::new();
    // (`water.rs:120:5` is a place; the 7 of "world 7" is not.)
    for word in name.split_whitespace() {
        let place = word.contains(".rs:");
        out.extend(word.chars().filter(|c| place || !c.is_ascii_digit()));
        out.push(' ');
    }
    out
}
fn release(v: &str) -> Vec<u32> {
    v.split(['.', '-']).map(|n| n.parse().unwrap_or(0)).collect()
}
fn faults(each: &[One], clock: Clock, now: i64) -> Vec<Fault> {
    let mut of: Vec<(String, Vec<(usize, &Wrong)>)> = Vec::new();
    for (k, r) in each.iter().enumerate() {
        for w in &r.wrong {
            let key = alike(&w.name);
            match of.iter_mut().find(|o| o.0 == key) {
                Some(o) => o.1.push((k, w)),
                None => of.push((key, vec![(k, w)])),
            }
        }
    }
    let mut out: Vec<Fault> = of
        .into_iter()
        .map(|(_, all)| {
            // (The newest run is the first.)
            let (run, w) = all[0];
            let mut whose: Vec<&str> = all.iter().map(|(k, _)| code(&each[*k])).collect();
            whose.sort_unstable();
            whose.dedup();
            let since = all.iter().map(|(k, _)| each[*k].more.version.as_str()).filter(|v| !v.is_empty()).min_by_key(|v| release(v)).unwrap_or("");
            Fault { name: w.name.clone(), whole: w.whole.clone(), times: all.len(), players: whose.len(), since: since.into(), last: clock.when(each[run].run.at, now), run }
        })
        .collect();
    out.sort_by_key(|f| (std::cmp::Reverse((f.times, f.players)), f.run));
    out
}
fn computers(each: &[One]) -> Vec<Computer> {
    let mut of: Vec<((String, String, String), Vec<&One>)> = Vec::new();
    for r in each.iter().filter(|r| r.run.time > 0.0) {
        let key = (r.card.clone(), brief(&r.more.processor), r.more.levels.join(", then "));
        match of.iter_mut().find(|o| o.0 == key) {
            Some(o) => o.1.push(r),
            None => of.push((key, vec![r])),
        }
    }
    let mut out: Vec<Computer> = of
        .into_iter()
        .map(|((card, processor, level), all)| {
            let one = Run::over(&all.iter().map(|r| r.run.clone()).collect::<Vec<_>>());
            let mut whose: Vec<&str> = all.iter().map(|r| r.who.as_str()).collect();
            whose.sort_unstable();
            whose.dedup();
            let named = |of: &str, none: &str| if of.is_empty() { none.to_string() } else { of.to_string() };
            Computer {
                name: format!("{}, {}", named(&card, "A card not told"), named(&level, "quality not told")),
                under: format!("{} \u{b7} {} \u{b7} {}", named(&processor, "A processor not told"), whose.join(", "), length(one.time)),
                rates: one.rates(),
            }
        })
        .collect();
    out.sort_by(|a, b| a.rates[1].or(a.rates[0]).unwrap_or(f32::MAX).total_cmp(&b.rates[1].or(b.rates[0]).unwrap_or(f32::MAX)));
    out
}

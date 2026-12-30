//! What the game's runs tell of themselves (docs/systems/profiler.md): the file each leaves in its worktree's `rust/logs/runs`, a line every two
//! seconds; and of those from before that, what the log in a report says each half second (docs/systems/crash-reports.md).
use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;

use super::git::TRUNK;
use super::paces::Times;
use super::{kept, mark, text, whole, yes};

/// A stretch of a run, two seconds or less: from its start, s; its means a frame, ms; what it held in memory, GB.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub t: f32,
    pub frames: f32,
    pub rate: f32,
    pub longest: f32,
    pub card: f32,
    pub work: f32,
    pub wait: f32,
    pub ram: f32,
    pub vram: f32,
    pub high: f32,
    pub foot: bool,
}
/// A frame that took too long, and what ran in it, ms.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Late {
    pub t: f32,
    pub took: f32,
    pub of: Vec<(String, f32)>,
}
impl Late {
    /// What made it late: the least of its stretches that took half of it, since the longer ones hold it; else the longest but the whole.
    pub fn cause(&self) -> &str {
        self.held().or_else(|| self.of.iter().find(|p| p.0 != "drawn")).map_or("", |p| &p.0)
    }
    /// The least of its stretches that took half of it; none, where nothing the game did takes up its time: it waited.
    fn held(&self) -> Option<&(String, f32)> {
        self.of.iter().filter(|p| p.0 != "drawn").rfind(|p| p.1 * 2.0 >= self.took)
    }
    fn waited(&self) -> bool {
        self.of.iter().all(|p| p.1 * 2.0 < self.took)
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum End {
    /// Nothing says it ended: it goes on, or was stopped from outside.
    #[default]
    None,
    Well,
    Fault,
}

#[derive(Clone, Debug, Default)]
pub struct Run {
    pub path: PathBuf,
    /// The folder of the checkout it was run in: the session's.
    pub tree: String,
    pub who: String,
    /// When it began, when it last said something, ms.
    pub at: i64,
    pub last: i64,
    pub world: String,
    /// Its card, its driver, its build, its settings: each with its name.
    pub facts: Vec<(&'static str, String)>,
    pub size: [i64; 2],
    /// Its first picture, s from its start.
    pub first: Option<f32>,
    pub points: Vec<Point>,
    /// A frame's parts, on the card and on the processor: each one's mean over the run, ms, the greatest first.
    pub card: Vec<(String, f32)>,
    pub cpu: Vec<(String, f32)>,
    /// Its late frames, the last ones; of all of them, how many each part made late.
    pub late: Vec<Late>,
    pub causes: Vec<(String, u32)>,
    pub said: Vec<(f32, String)>,
    pub end: End,
    /// It is a report's log: the frames and the land alone are told.
    pub old: bool,
    /// Its frames and their time, s; the longest, ms.
    pub frames: f32,
    pub time: f32,
    pub longest: f32,
    /// How long each of its frames took, where it tells it.
    pub times: Times,
    /// From when its world is settled, s: what came before counts nowhere.
    pub from: Option<f32>,
    /// Its late frames since the last stretch: counted with it, or not.
    pub waiting: Vec<Late>,
}
/// (A log is only ever added to: the same length is the same run.)
impl PartialEq for Run {
    fn eq(&self, o: &Run) -> bool {
        let of = |r: &Run| (r.at, r.last, r.end, r.points.len(), r.lates(), r.said.len());
        self.path == o.path && of(self) == of(o) && self.frames == o.frames
    }
}
/// How long after a world's first picture its frames begin to count, s (the owner, 2026-12-23: "only once the world has been loaded and settled a
/// little, we don't want spikes from initial load to read in our telemetry stats"): over the 87 runs of that day, 21 frames a second just after it, 42
/// by the eighth second, some 45 from the tenth on; the same after another world was gone to.
pub const SETTLE: f32 = 10.0;
/// A driven copy with no order in hand draws a frame each 100 ms (`desk/src/driven`), told as this long, ms, from and to.
const STILL: (f32, f32) = (90.0, 116.0);
/// The longest a frame's time is told as, ms (`desk/src/telemetry.rs`, `Times`).
pub const MOST: f32 = 2000.0;
/// How many late frames are kept, the last ones.
pub const LATES: usize = 60;
impl Run {
    /// Its frames a second, over all of it.
    pub fn rate(&self) -> f32 {
        self.frames / self.time.max(0.001)
    }
    /// Its frames a second: in the mean, over the slowest hundredth of its frames, over the slowest thousandth.
    pub fn rates(&self) -> [Option<f32>; 3] {
        [(self.time > 0.0).then(|| self.rate()), self.times.slowest(100), self.times.slowest(1000)]
    }
    /// How many of its frames were late.
    pub fn lates(&self) -> usize {
        self.causes.iter().map(|c| c.1 as usize).sum()
    }
    /// What a figure is in the mean frame, of those that tell it.
    pub fn mean(&self, of: fn(&Point) -> f32) -> f32 {
        let all = self.points.iter().map(|p| (of(p), p.frames.max(1.0))).filter(|p| p.0 > 0.0);
        let (sum, frames) = all.fold((0.0, 0.0), |s, p| (s.0 + p.0 * p.1, s.1 + p.1));
        sum / f32::max(frames, 1.0)
    }
    pub fn most(&self, of: fn(&Point) -> f32) -> f32 {
        self.points.iter().map(of).fold(0.0, f32::max)
    }

    /// Many runs as one, the oldest first: all their frames together, a point a run.
    pub fn over(all: &[Arc<Run>]) -> Run {
        let mut one = Run { at: all.first().map_or(0, |r| r.at), times: Times::all(all.iter().map(|r| &r.times)), ..Run::default() };
        let (mut card, mut cpu) = (0.0, 0.0);
        for r in all {
            let most = |of: fn(&Point) -> f32| r.most(of);
            one.points.push(Point {
                t: one.points.len() as f32,
                frames: r.frames,
                rate: r.rate(),
                longest: r.longest,
                // (A report's log tells what the land took, never the whole of a frame.)
                card: if r.old { 0.0 } else { r.mean(|p| p.card) },
                work: r.mean(|p| p.work),
                wait: r.mean(|p| p.wait),
                ram: most(|p| p.ram),
                vram: most(|p| p.vram),
                ..Point::default()
            });
            for (to, new, had) in [(&mut one.card, &r.card, &mut card), (&mut one.cpu, &r.cpu, &mut cpu)] {
                if !new.is_empty() {
                    blended(to, new, *had, r.frames);
                    *had += r.frames;
                }
            }
            for (name, n) in &r.causes {
                caused(&mut one.causes, name, *n);
            }
            one.frames += r.frames;
            one.time += r.time;
            one.longest = one.longest.max(r.longest);
            one.last = one.last.max(r.last);
        }
        one
    }

    /// Opened by nobody else than the owner, as far as its log tells: its name is the game's branch, or none.
    fn own(&self) -> bool {
        self.who.is_empty() || self.who == TRUNK
    }
    /// The late frames told since the last stretch, once it counts; those of a session's copy that only waited left out.
    fn lates_in(&mut self) {
        let (from, own) = (self.from.unwrap_or(f32::MAX), self.own());
        for late in std::mem::take(&mut self.waiting).into_iter().filter(|l| l.t >= from && (own || !l.waited())) {
            self.longest = self.longest.max(late.took);
            caused(&mut self.causes, late.cause(), 1);
            if self.late.len() == LATES {
                self.late.remove(0);
            }
            self.late.push(late);
        }
    }
    /// One kept from before the load was left out, its own log gone: what can be told apart since is; how long each frame took cannot.
    pub fn settled(mut self) -> Run {
        let from = self.first.or(self.points.first().map(|p| p.t)).unwrap_or(0.0) + SETTLE;
        self.from = Some(from);
        self.points.retain(|p| p.t >= from);
        self.late.retain(|l| l.t >= from);
        self.causes.clear();
        for l in &self.late {
            caused(&mut self.causes, l.cause(), 1);
        }
        self.frames = self.points.iter().map(|p| p.frames).sum();
        self.time = self.points.iter().map(|p| p.frames / p.rate.max(0.001)).sum();
        self.longest = self.points.iter().map(|p| p.longest).chain(self.late.iter().map(|l| l.took)).fold(0.0, f32::max);
        self.times = Times::default();
        self
    }

    pub(super) fn line(&mut self, v: &Value) {
        let n = |key: &str| v.get(key).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let gb = |key: &str| v.get(key).and_then(|h| h.get(0)?.as_f64()).unwrap_or(0.0) as f32 / (1u64 << 30) as f32;
        let t = n("t");
        if let Some(facts) = v.get("facts") {
            (self.at, self.who, self.world) = (whole(v, "at").unwrap_or(0) - (t * 1000.0) as i64, text(v, "who"), text(facts, "world"));
            self.facts = [("Card", "card"), ("Driver", "driver"), ("Settings", "settings"), ("Build", "build")]
                .into_iter()
                .map(|(n, k)| (n, text(facts, k)))
                .filter(|f| !f.1.is_empty())
                .collect();
            self.size = [0, 1].map(|k| v.get("size").and_then(|s| s.get(k)?.as_i64()).unwrap_or(0));
        } else if yes(v, "first") {
            (self.first, self.from) = (Some(t), Some(t + SETTLE));
        } else if v.get("late").is_some() {
            self.waiting.push(Late { t, took: n("late"), of: parts(v, "of") });
        } else if v.get("said").is_some() {
            self.said.push((t, text(v, "said")));
        } else if yes(v, "end") {
            self.end = End::Well;
            self.lates_in();
        } else if v.get("end").is_some() {
            self.end = End::Fault;
            self.lates_in();
        } else if v.get("frames").is_some() {
            let (frames, time) = (n("frames"), n("for").max(0.001));
            let world = text(v, "world");
            if !world.is_empty() && world != self.world {
                self.world = world;
                self.from = Some(t - time + SETTLE);
            }
            if t - time < *self.from.get_or_insert(t - time + SETTLE) {
                self.waiting.clear();
                return;
            }
            // (A session's copy waits: some ten frames a second between two orders, one for as long as an order or a picture takes. Not play.)
            let (mut times, mut out) = (Times::of(v.get("times")), (0, 0.0));
            let card = parts(v, "card").iter().map(|p| p.1).sum();
            if !self.own() {
                for l in self.waiting.iter().filter(|l| l.waited() && l.took > STILL.1) {
                    // (The game counts all those over 2 s together.)
                    let near = l.took.min(MOST);
                    let n = times.taken(near * 0.97 - 2.0, near * 1.03 + 2.0, 1).0;
                    out = (out.0 + n, out.1 + n as f32 * l.took);
                }
                if n("work") + card < STILL.0 / 2.0 && times.within(STILL.0, STILL.1) >= 5 {
                    let still = times.taken(STILL.0, STILL.1, u32::MAX);
                    out = (out.0 + still.0, out.1 + still.1);
                }
            }
            self.lates_in();
            let longest = if out.0 > 0 { times.longest().unwrap_or(0.0) } else { n("longest") };
            let (frames, time) = (frames - out.0 as f32, time - out.1 / 1000.0);
            if frames < 1.0 || (out.0 > 0 && time < 0.2) {
                return;
            }
            for (to, key) in [(&mut self.card, "card"), (&mut self.cpu, "cpu")] {
                blended(to, &parts(v, key), self.frames, frames);
            }
            self.times.add(&times);
            self.points.push(Point {
                t,
                frames,
                rate: frames / time,
                longest,
                card,
                work: n("work"),
                wait: n("wait"),
                ram: gb("ram"),
                vram: gb("vram"),
                high: n("high"),
                foot: yes(v, "foot"),
            });
            self.longest = self.longest.max(longest);
            self.frames += frames;
            self.time += time;
        }
    }
}
/// So many more late frames of a part's making, the part that made the most first.
fn caused(to: &mut Vec<(String, u32)>, name: &str, more: u32) {
    match to.iter_mut().find(|c| c.0 == name) {
        Some(c) => c.1 += more,
        None => to.push((name.into(), more)),
    }
    to.sort_by_key(|c| std::cmp::Reverse(c.1));
}
/// `[[name, ms], …]`.
pub fn parts(v: &Value, key: &str) -> Vec<(String, f32)> {
    let one = |p: &Value| Some((p.get(0)?.as_str()?.to_string(), p.get(1)?.as_f64()? as f32));
    v.get(key).and_then(Value::as_array).map(|a| a.iter().filter_map(one).collect()).unwrap_or_default()
}
/// Means over `had` frames made those over `more` frames too, the greatest first. What a stretch does not tell took nothing in it.
fn blended(to: &mut Vec<(String, f32)>, new: &[(String, f32)], had: f32, more: f32) {
    let all = (had + more).max(1.0);
    to.iter_mut().for_each(|p| p.1 *= had / all);
    for (name, ms) in new {
        match to.iter_mut().find(|p| p.0 == *name) {
            Some(p) => p.1 += ms * more / all,
            None => to.push((name.clone(), ms * more / all)),
        }
    }
    to.sort_by(|a, b| b.1.total_cmp(&a.1));
}

/// A report's log as a run: "12.345 s  58 frames a second, the land 14.5 ms, 1.7 m up, on foot"; none, where it tells of no frame. (It does not say
/// when its first picture was: its frames count from the first one told.)
pub fn reported(page: &str, last: i64) -> Option<Run> {
    let (head, log) = page.split_once("\nlog:\n")?;
    let said = |key: &str| head.lines().find_map(|l| l.strip_prefix(key)?.strip_prefix(": ")).unwrap_or("").trim().to_string();
    let after: f32 = said("after").trim_end_matches(" s").parse().ok()?;
    let mut run = Run { old: true, at: last - (after * 1000.0) as i64, last, world: said("world"), end: End::Fault, ..Run::default() };
    run.facts = [("Fault", "fault"), ("Card", "card"), ("Driver", "driver"), ("Settings", "settings"), ("Build", "build")]
        .into_iter()
        .map(|(n, k)| (n, said(k)))
        .filter(|f| !f.1.is_empty())
        .collect();
    if run.facts.first().is_some_and(|f| f.1 == "the run did not end") {
        run.end = End::None;
    }
    let mut before = None;
    for l in log.lines() {
        let Some((at, words)) = l.trim().split_once(" s  ") else { continue };
        let Ok(t) = at.parse::<f32>() else { continue };
        let Some((rate, rest)) = words.split_once(" frames a second, the land ") else {
            run.said.push((t, words.to_string()));
            continue;
        };
        let (Ok(rate), Some((land, rest))) = (rate.parse::<f32>(), rest.split_once(" ms, ")) else { continue };
        let high = rest.split_once(" up").and_then(|(h, _)| {
            let (n, unit) = h.rsplit_once(' ')?;
            Some(n.parse::<f32>().ok()? * if unit == "km" { 1000.0 } else { 1.0 })
        });
        let time = (t - before.unwrap_or(t - 0.5)).max(0.01);
        before = Some(t);
        if t < *run.from.get_or_insert(t + SETTLE) {
            continue;
        }
        run.points.push(Point { t, frames: rate * time, rate, card: land.parse().unwrap_or(0.0), high: high.unwrap_or(0.0), foot: rest.ends_with("on foot"), ..Point::default() });
        run.frames += rate * time;
        run.time += time;
    }
    run.from.map(|_| run)
}

/// One said nothing for so long is over, ms.
pub const OVER: i64 = 12_000;

/// Each file read, how far, and what it told: only what was added to it is read again. The runs that are over, kept beside: a checkout goes with its
/// session, and its logs with it.
#[derive(Default)]
pub struct Reading {
    files: BTreeMap<PathBuf, (u64, i64, Option<Arc<Run>>)>,
    kept: Option<BTreeMap<PathBuf, Arc<Run>>>,
    all: Vec<Arc<Run>>,
}
impl Reading {
    /// Every run known, the newest first; `again`: the folders looked through again, else only those that still ran. Those over are kept in `file`.
    pub fn read(&mut self, repo: &Path, file: &Path, again: bool, now: i64) -> &[Arc<Run>] {
        let kept = self.kept.get_or_insert_with(|| kept::read(file));
        let mut found: Vec<(PathBuf, String, (i64, u64))> = Vec::new();
        // (Those older than all that are kept were let go: they are not taken up again.)
        let from = kept.values().map(|r| r.last).min().filter(|_| kept.len() >= kept::MOST).unwrap_or(0);
        if again {
            let trees = std::fs::read_dir(repo.join(".claude/worktrees")).into_iter().flatten().flatten().map(|e| e.path());
            for tree in trees.chain([repo.to_path_buf()]) {
                let logs = tree.join("rust/logs");
                for (dir, end) in [(logs.join("runs"), "jsonl"), (logs, "txt")] {
                    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                        let path = e.path();
                        let Some(m) = path.extension().filter(|e| *e == end).and_then(|_| mark(&path)) else { continue };
                        if m.0 >= from && kept.get(&path).is_none_or(|k| k.last != m.0) {
                            found.push((path, tree.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()), m));
                        }
                    }
                }
            }
            self.files.retain(|p, _| found.iter().any(|f| f.0 == *p));
        } else {
            let going = self.files.iter().filter(|(_, f)| now - f.1 < 5 * OVER);
            found.extend(going.filter_map(|(p, f)| Some((p.clone(), f.2.as_ref()?.tree.clone(), mark(p)?))));
        }
        let mut new = again;
        for (path, tree, m) in found {
            let old = self.files.remove(&path);
            let read = match old {
                Some(f) if (f.1, f.0) == m => f,
                old => {
                    new = true;
                    taken(&path, tree, m, old)
                }
            };
            self.files.insert(path, read);
        }
        if new {
            let over: Vec<PathBuf> = self.files.iter().filter(|(_, f)| now - f.1 > OVER).map(|f| f.0.clone()).collect();
            // (One that tells of no frame yet stays among the files: it is not read again until it moves.)
            let over: Vec<Arc<Run>> = over.iter().filter_map(|p| self.files.get(p)?.2.clone()).filter(|r| !r.points.is_empty()).collect();
            for run in kept::add(file, &over) {
                self.files.remove(&run.path);
                kept.insert(run.path.clone(), run);
            }
            if kept.len() > kept::MANY {
                *kept = kept::read(file);
            }
            self.all = self.files.values().filter_map(|f| f.2.clone()).chain(kept.iter().filter(|(p, _)| !self.files.contains_key(*p)).map(|k| k.1.clone())).collect();
            // (A run that leaves its own file leaves a report too, if it fails: told once.)
            let own: Vec<(String, i64)> = self.all.iter().filter(|r| !r.old).map(|r| (r.tree.clone(), r.at)).collect();
            self.all.retain(|r| !r.old || !own.iter().any(|(tree, at)| *tree == r.tree && (at - r.at).abs() < 5000));
            // (Two reports of one run, the longer.)
            let told: Vec<Arc<Run>> = self.all.iter().filter(|r| r.old).cloned().collect();
            let longer = |a: &Run, b: &Run| (a.time, &a.path) > (b.time, &b.path);
            self.all.retain(|r| !r.old || !told.iter().any(|o| o.tree == r.tree && (o.at - r.at).abs() < 5000 && longer(o, r)));
            self.all.sort_by_key(|r| -r.at);
        }
        &self.all
    }
}
/// A file read from where it was left, up to its last whole line.
fn taken(path: &Path, tree: String, (last, long): (i64, u64), old: Option<(u64, i64, Option<Arc<Run>>)>) -> (u64, i64, Option<Arc<Run>>) {
    if path.extension().is_some_and(|e| e == "txt") {
        let run = std::fs::read_to_string(path).ok().and_then(|t| reported(&t, last)).map(|r| Arc::new(Run { path: path.into(), tree, ..r }));
        return (long, last, run);
    }
    let (from, _, run) = old.filter(|o| o.0 <= long).unwrap_or_default();
    let mut run = run.unwrap_or_else(|| Arc::new(Run { path: path.into(), tree, ..Run::default() }));
    let mut bytes = Vec::new();
    if let Ok(mut f) = std::fs::File::open(path) {
        let _ = f.seek(SeekFrom::Start(from)).and_then(|_| f.read_to_end(&mut bytes));
    }
    let whole = bytes.iter().rposition(|b| *b == b'\n').map_or(0, |k| k + 1);
    let one = Arc::make_mut(&mut run);
    for l in bytes[..whole].split(|b| *b == b'\n') {
        if let Ok(v) = serde_json::from_slice::<Value>(l) {
            one.line(&v);
        }
    }
    one.last = last;
    // (How far it was read is what tells it changed: a line cut short is read again with the next.)
    (from + whole as u64, last, Some(run))
}

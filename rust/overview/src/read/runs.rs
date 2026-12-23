//! What the game's runs tell of themselves (docs/systems/profiler.md): the file each leaves in its worktree's `rust/logs/runs`, a line every two
//! seconds; and of those from before that, what the log in a report says each half second (docs/systems/crash-reports.md).
use std::collections::BTreeMap;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;

use super::{mark, text, whole, yes};

/// A stretch of a run, two seconds or less: from its start, s; its means a frame, ms; what it held in memory, GB.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point {
    pub t: f32,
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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum End {
    /// Nothing says it ended: it goes on, or was stopped from outside.
    #[default]
    None,
    Well,
    Fault,
}

#[derive(Clone, Debug, Default, PartialEq)]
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
    pub late: Vec<Late>,
    pub said: Vec<(f32, String)>,
    pub end: End,
    /// It is a report's log: the frames and the land alone are told.
    pub old: bool,
    /// Its frames and their time, s; the longest, ms.
    pub frames: f32,
    pub time: f32,
    pub longest: f32,
}
impl Run {
    /// Its frames a second, over all of it.
    pub fn rate(&self) -> f32 {
        self.frames / self.time.max(0.001)
    }
    /// The mean of a figure over the points that tell it.
    pub fn mean(&self, of: fn(&Point) -> f32) -> f32 {
        let all: Vec<f32> = self.points.iter().map(of).filter(|v| *v > 0.0).collect();
        all.iter().sum::<f32>() / all.len().max(1) as f32
    }
    pub fn most(&self, of: fn(&Point) -> f32) -> f32 {
        self.points.iter().map(of).fold(0.0, f32::max)
    }

    fn line(&mut self, v: &Value) {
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
            self.first = Some(t);
        } else if v.get("late").is_some() {
            let of = parts(v, "of");
            self.longest = self.longest.max(n("late"));
            self.late.push(Late { t, took: n("late"), of });
        } else if v.get("said").is_some() {
            self.said.push((t, text(v, "said")));
        } else if yes(v, "end") {
            self.end = End::Well;
        } else if v.get("frames").is_some() {
            let (frames, time) = (n("frames"), n("for").max(0.001));
            for (to, key) in [(&mut self.card, "card"), (&mut self.cpu, "cpu")] {
                blended(to, &parts(v, key), self.frames, frames);
            }
            let card = parts(v, "card").iter().map(|p| p.1).sum();
            let world = text(v, "world");
            if !world.is_empty() {
                self.world = world;
            }
            self.points.push(Point {
                t,
                rate: frames / time,
                longest: n("longest"),
                card,
                work: n("work"),
                wait: n("wait"),
                ram: gb("ram"),
                vram: gb("vram"),
                high: n("high"),
                foot: yes(v, "foot"),
            });
            self.longest = self.longest.max(n("longest"));
            self.frames += frames;
            self.time += time;
        }
    }
}
/// `[[name, ms], …]`.
fn parts(v: &Value, key: &str) -> Vec<(String, f32)> {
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

/// A report's log as a run: "12.345 s  58 frames a second, the land 14.5 ms, 1.7 m up, on foot". None, where it tells of no frame.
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
        run.points.push(Point { t, rate, card: land.parse().unwrap_or(0.0), high: high.unwrap_or(0.0), foot: rest.ends_with("on foot"), ..Point::default() });
        run.frames += rate * time;
        run.time += time;
        before = Some(t);
    }
    (!run.points.is_empty()).then_some(run)
}

/// How many runs are kept, the newest; one said nothing for so long is over, ms.
const MOST: usize = 30;
pub const OVER: i64 = 12_000;

/// Each file read, how far, and what it told: only what was added to it is read again.
#[derive(Default)]
pub struct Reading {
    files: BTreeMap<PathBuf, (u64, i64, Option<Arc<Run>>)>,
    all: Vec<Arc<Run>>,
}
impl Reading {
    /// Those there; `again`: the folders looked through again, else only those that still ran.
    pub fn read(&mut self, repo: &Path, again: bool, now: i64) -> &[Arc<Run>] {
        let mut found: Vec<(PathBuf, String, (i64, u64))> = Vec::new();
        if again {
            let trees = std::fs::read_dir(repo.join(".claude/worktrees")).into_iter().flatten().flatten().map(|e| e.path());
            for tree in trees.chain([repo.to_path_buf()]) {
                let logs = tree.join("rust/logs");
                for (dir, end) in [(logs.join("runs"), "jsonl"), (logs, "txt")] {
                    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                        let path = e.path();
                        if let (true, Some(m)) = (path.extension().is_some_and(|e| e == end), mark(&path)) {
                            found.push((path, tree.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned()), m));
                        }
                    }
                }
            }
            found.sort_by_key(|(_, _, m)| -m.0);
            found.truncate(2 * MOST);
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
            self.all = self.files.values().filter_map(|f| f.2.clone()).collect();
            // (A run that leaves its own file leaves a report too, if it fails: told once.)
            let own: Vec<(String, i64)> = self.all.iter().filter(|r| !r.old).map(|r| (r.tree.clone(), r.at)).collect();
            self.all.retain(|r| !r.old || !own.iter().any(|(tree, at)| *tree == r.tree && (at - r.at).abs() < 5000));
            self.all.sort_by_key(|r| -r.at);
            self.all.truncate(MOST);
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

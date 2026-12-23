//! The runs that are over, kept in a file of the overview's own, a line each: what a checkout's logs told outlives it.
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::{Value, json};

use super::paces::Times;
use super::runs::{End, Late, Point, Run, parts};
use super::{text, whole, yes};

/// How many are kept, the newest; how many of one's points: a curve has no more marks.
pub const MOST: usize = 1000;
/// So many, and they are gone through again.
pub const MANY: usize = MOST + MOST / 4;
pub const MARKS: usize = 160;
/// What each run may have to tell of itself, in the order kept.
const FACTS: [&str; 5] = ["Fault", "Card", "Driver", "Settings", "Build"];

/// A figure to a thousandth: a line is no longer than it has to be.
fn short(v: f32) -> f64 {
    (f64::from(v) * 1000.0).round() / 1000.0
}
fn pairs(of: &[(String, f32)]) -> Value {
    of.iter().map(|(n, v)| json!([n, short(*v)])).collect()
}

/// A run in a line; its points a stretch each, no more than a curve shows.
pub fn line(r: &Run) -> Value {
    let points = r.points.chunks(r.points.len().div_ceil(MARKS).max(1)).map(|k| {
        let mean = |of: fn(&Point) -> f32| short(k.iter().map(of).sum::<f32>() / k.len() as f32);
        let most = |of: fn(&Point) -> f32| short(k.iter().map(of).fold(0.0, f32::max));
        let frames = short(k.iter().map(|p| p.frames).sum());
        let foot = u8::from(k.iter().filter(|p| p.foot).count() * 2 > k.len());
        json!([
            short(k[0].t),
            frames,
            mean(|p| p.rate),
            most(|p| p.longest),
            mean(|p| p.card),
            mean(|p| p.work),
            mean(|p| p.wait),
            most(|p| p.ram),
            most(|p| p.vram),
            mean(|p| p.high),
            foot
        ])
    });
    json!({
        "path": r.path.to_string_lossy(), "tree": r.tree, "who": r.who, "at": r.at, "last": r.last, "world": r.world, "size": r.size, "first": r.first, "from": r.from,
        "old": r.old, "end": match r.end { End::Well => "well", End::Fault => "fault", End::None => "" },
        "frames": short(r.frames), "time": short(r.time), "longest": short(r.longest), "times": r.times.told(),
        "facts": r.facts.iter().map(|(n, is)| json!([n, is])).collect::<Value>(), "card": pairs(&r.card), "cpu": pairs(&r.cpu),
        "causes": r.causes.iter().map(|(n, k)| json!([n, k])).collect::<Value>(),
        "late": r.late.iter().map(|l| json!({ "t": short(l.t), "took": short(l.took), "of": pairs(&l.of) })).collect::<Value>(),
        "said": r.said.iter().rev().take(60).rev().map(|(t, is)| json!([short(*t), is])).collect::<Value>(),
        "points": points.collect::<Value>(),
    })
}
/// The run a line tells of; none, where it tells of none.
pub fn run(v: &Value) -> Option<Run> {
    let list = |key: &str| v.get(key).and_then(Value::as_array).into_iter().flatten();
    let n = |v: &Value, key: &str| v.get(key).and_then(Value::as_f64).unwrap_or(0.0) as f32;
    let word = |p: &Value, k: usize| p.get(k).and_then(Value::as_str).unwrap_or("").to_string();
    let path = Some(text(v, "path")).filter(|p| !p.is_empty())?;
    let from = v.get("from").and_then(Value::as_f64).map(|t| t as f32);
    let run = Run {
        path: path.into(),
        tree: text(v, "tree"),
        who: text(v, "who"),
        at: whole(v, "at")?,
        last: whole(v, "last")?,
        world: text(v, "world"),
        facts: list("facts").filter_map(|f| Some((*FACTS.iter().find(|n| **n == word(f, 0))?, word(f, 1)))).collect(),
        size: [0, 1].map(|k| v.get("size").and_then(|s| s.get(k)?.as_i64()).unwrap_or(0)),
        first: v.get("first").and_then(Value::as_f64).map(|t| t as f32),
        points: list("points")
            .map(|p| {
                let at = |k: usize| p.get(k).and_then(Value::as_f64).unwrap_or(0.0) as f32;
                Point { t: at(0), frames: at(1), rate: at(2), longest: at(3), card: at(4), work: at(5), wait: at(6), ram: at(7), vram: at(8), high: at(9), foot: at(10) > 0.0 }
            })
            .collect(),
        card: parts(v, "card"),
        cpu: parts(v, "cpu"),
        causes: parts(v, "causes").into_iter().map(|(n, k)| (n, k as u32)).collect(),
        late: list("late").map(|l| Late { t: n(l, "t"), took: n(l, "took"), of: parts(l, "of") }).collect(),
        said: list("said").map(|s| (s.get(0).and_then(Value::as_f64).unwrap_or(0.0) as f32, word(s, 1))).collect(),
        end: match text(v, "end").as_str() {
            "well" => End::Well,
            "fault" => End::Fault,
            _ => End::None,
        },
        old: yes(v, "old"),
        frames: n(v, "frames"),
        time: n(v, "time"),
        longest: n(v, "longest"),
        times: Times::of(v.get("times")),
        from,
        ..Run::default()
    };
    Some(if from.is_some() { run } else { run.settled() })
}

/// Those kept, by their files; the file made again, the newest alone, once a quarter over what it holds.
pub fn read(file: &Path) -> BTreeMap<PathBuf, Arc<Run>> {
    // (A line at a time: a thousand of them, taken apart, are far more than the runs they tell.)
    let page = std::fs::read_to_string(file).unwrap_or_default();
    // (One from before the load was left out is read again from its own log, while that is there.)
    let one = |l| {
        let v: Value = serde_json::from_str(l).ok()?;
        let run = run(&v)?;
        (v.get("from").is_some_and(Value::is_number) || !run.path.exists()).then_some((run, l))
    };
    let mut all: BTreeMap<PathBuf, (Arc<Run>, &str)> = page.lines().filter_map(one).map(|(r, l)| (r.path.clone(), (Arc::new(r), l))).collect();
    if all.len() > MOST {
        let mut at: Vec<i64> = all.values().map(|r| r.0.last).collect();
        at.sort_unstable();
        let from = at[at.len() - MOST];
        all.retain(|_, r| r.0.last >= from);
    }
    if page.lines().count() > MANY {
        let page: String = all.values().map(|r| format!("{}\n", r.1)).collect();
        let new = file.with_extension("new");
        // (Failed, the old one stays, whole.)
        let _ = std::fs::write(&new, page).and_then(|()| std::fs::rename(&new, file));
    }
    all.into_iter().map(|(p, r)| (p, r.0)).collect()
}
/// These too: written, and as they will be read. None, if they couldn't be.
pub fn add(file: &Path, new: &[Arc<Run>]) -> Vec<Arc<Run>> {
    if new.is_empty() {
        return Vec::new();
    }
    let told: Vec<Value> = new.iter().map(|r| line(r)).collect();
    let page: String = told.iter().map(|v| format!("{v}\n")).collect();
    let write = || {
        std::fs::create_dir_all(file.parent().unwrap_or(file))?;
        std::fs::OpenOptions::new().create(true).append(true).open(file)?.write_all(page.as_bytes())
    };
    if write().is_err() {
        return Vec::new();
    }
    told.iter().filter_map(run).map(Arc::new).collect()
}

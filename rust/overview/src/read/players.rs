//! What the runs of the players tell who said yes to it (docs/rust-plan/17-in-the-browser/07-players-runs.md): brought here from the site by scripts/players.mjs, a folder a player,
//! read as a run of ours is, with what a run of ours says only to its folder: the computer, what was set, what was done, what failed. All of it is a stranger's text: it is cut to
//! plain words before anything reads it, and nothing of it is kept elsewhere: what is taken from the folder is gone from here.
use std::collections::BTreeMap;
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use serde_json::Value;

use super::released::named;
use super::runs::{MOST, Run};
use super::{mark, text, whole, yes};

/// How often the site is asked for them while they are shown, ms.
pub const ASK: i64 = 120_000;
/// The longest run the site takes, bytes; the longest a text may be, a fault's report more, letters; the most things of a list.
const LONGEST: u64 = 64 << 20;
const WORDS: usize = 300;
const REPORT: usize = 6000;
const MANY: usize = 5000;
/// The longest a run is believed to last, s.
const WEEK: f32 = 604_800.0;

/// A world opened: when, how long it took, s; which; gone to by the gate.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Loaded {
    pub t: f32,
    pub took: f32,
    pub world: String,
    pub gate: bool,
}
/// What a player's run tells besides its frames.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct More {
    pub version: String,
    /// The first start of that version there: every shader was to be made.
    pub fresh: bool,
    pub processor: String,
    /// How good its picture was set to be, each time it was changed.
    pub levels: Vec<String>,
    pub loads: Vec<Loaded>,
    pub did: Vec<(f32, String)>,
    /// What failed, a report's whole text.
    pub faults: Vec<(f32, String)>,
    /// How it ended by its own word; by Windows' number, which its launcher adds.
    pub how: String,
    pub closed: Option<i64>,
    /// Its last second.
    pub lasted: f32,
    /// The memory held, GB, each time it was told, its worlds' loads too; how much there is.
    pub held: Vec<(f32, f32)>,
    pub memory: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Theirs {
    pub run: Arc<Run>,
    pub more: Arc<More>,
    /// All of it has come.
    pub whole: bool,
}
/// One of them: the code their launcher shows them, the nickname they gave, if any; their runs, the newest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    pub code: String,
    pub name: String,
    pub runs: Vec<Theirs>,
}
/// All that was brought, and when the site last answered.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Told {
    pub at: i64,
    pub players: Vec<Player>,
}

/// A stranger's words fit to be shown: no sign that is none, none that turns the way others are read, no longer than `most`; its lines kept or not.
pub fn plain(what: &str, most: usize, lines: bool) -> String {
    let unseen = |c: char| c.is_control() || matches!(c, '\u{ad}' | '\u{61c}' | '\u{180e}' | '\u{200b}'..='\u{200f}' | '\u{2028}'..='\u{202e}' | '\u{2060}'..='\u{206f}' | '\u{fe00}'..='\u{fe0f}' | '\u{feff}' | '\u{fff9}'..='\u{fffb}' | '\u{e0000}'..='\u{e0fff}');
    what.chars().filter(|c| (lines && *c == '\n') || !unseen(*c)).take(most).collect::<String>().trim().to_string()
}
/// All of a line made so, its figures no greater than a game's can be.
fn cleaned(v: &mut Value, key: &str) {
    match v {
        Value::String(s) => *s = plain(s, if key == "fault" { REPORT } else { WORDS }, key == "fault"),
        Value::Array(all) => {
            all.truncate(MANY);
            if key == "times" {
                // (`[ms, frames]`: a table as long as the longest is made of them.)
                all.retain(|p| p.get(0).and_then(Value::as_f64).is_some_and(|ms| ms > 0.0 && ms <= f64::from(MOST)) && p.get(1).and_then(Value::as_u64).is_some_and(|n| n < 100_000));
            }
            all.iter_mut().for_each(|v| cleaned(v, ""));
        }
        Value::Object(all) => all.iter_mut().for_each(|(k, v)| cleaned(v, k)),
        Value::Number(n) if n.as_f64().is_none_or(|f| f.abs() > 1e15) => *v = Value::from(0),
        _ => {}
    }
}

impl More {
    fn line(&mut self, v: &Value) {
        let n = |v: &Value, key: &str| v.get(key).and_then(Value::as_f64).unwrap_or(0.0) as f32;
        let t = n(v, "t").clamp(0.0, WEEK);
        self.lasted = self.lasted.max(t);
        if let Some(c) = v.get("computer") {
            (self.version, self.fresh, self.processor) = (named(&text(v, "version")), yes(v, "fresh"), text(c, "processor"));
        }
        if let Some(level) = v.get("settings").or(v.get("set")).map(|s| text(s, "graphics.quality")).filter(|l| !l.is_empty() && self.levels.last() != Some(l) && self.levels.len() < 20) {
            self.levels.push(level);
        }
        if v.get("loaded").is_some() && self.loads.len() < MANY {
            self.loads.push(Loaded { t, took: n(v, "loaded").clamp(0.0, WEEK), world: text(v, "world"), gate: text(v, "by") == "the gate" });
        }
        if v.get("did").is_some() && self.did.len() < MANY {
            self.did.push((t, text(v, "did")));
        }
        if v.get("fault").is_some() && self.faults.len() < 100 {
            self.faults.push((t, text(v, "fault")));
        }
        if v.get("end").is_some() {
            self.how = text(v, "how");
        }
        self.closed = whole(v, "closed").or(self.closed);
        let gb = |k: usize| v.get("ram").and_then(|h| h.get(k)?.as_f64()).unwrap_or(0.0) as f32 / (1u64 << 30) as f32;
        if gb(0) > 0.0 {
            self.held.push((t, gb(0)));
            self.memory = gb(1);
        }
    }
    /// The most memory it held, GB.
    pub fn most(&self) -> f32 {
        self.held.iter().map(|h| h.1).fold(0.0, f32::max)
    }
}

/// A run's file, begun `at`: what its frames tell, as of one of ours, and the rest.
pub fn told(page: &str, path: &Path, at: i64) -> (Run, More) {
    let (mut run, mut more) = (Run { path: path.into(), ..Run::default() }, More::default());
    for l in page.lines() {
        let Ok(mut v) = serde_json::from_str::<Value>(l) else { continue };
        cleaned(&mut v, "");
        run.line(&v);
        more.line(&v);
    }
    // (By its name, which the site holds to: the clock its computer told it by may be anything.)
    (run.at, run.last) = (at, at + (more.lasted * 1000.0) as i64);
    run.who.clear();
    let level = more.levels.join(", then ");
    let memory = if more.memory > 0.0 { format!("{:.0} GB", more.memory) } else { String::new() };
    let others = [("Processor", more.processor.clone()), ("Memory", memory), ("Quality", level), ("Release", more.version.clone())];
    run.facts.extend(others.into_iter().filter(|f| !f.1.is_empty()));
    (run, more)
}

/// Each file read once, and again only as it changes; those the site has no more, forgotten.
#[derive(Default)]
pub struct Reading {
    list: Option<(i64, u64)>,
    files: BTreeMap<PathBuf, ((i64, u64), Theirs)>,
    told: Told,
}
impl Reading {
    pub fn told(&self) -> &Told {
        &self.told
    }
    /// What `dir` has now; whether it differs from before.
    pub fn read(&mut self, dir: &Path) -> bool {
        let list = dir.join("list.json");
        let new = mark(&list);
        if new == self.list {
            return false;
        }
        self.list = new;
        let page: Value = std::fs::read_to_string(&list).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
        let mut old = std::mem::take(&mut self.files);
        let mut players = Vec::new();
        for p in page.get("players").and_then(Value::as_array).into_iter().flatten() {
            let code = text(p, "code");
            if !is_code(&code) {
                continue;
            }
            let mut runs = Vec::new();
            for r in p.get("runs").and_then(Value::as_array).into_iter().flatten() {
                let name = text(r, "run");
                let Some(at) = began(&name) else { continue };
                let path = dir.join(&code).join(format!("{name}.jsonl"));
                let Some(m) = mark(&path) else { continue };
                let was = old.remove(&path).filter(|f| f.0 == m);
                let mut one = was.map_or_else(|| read(&path, at), |f| f.1);
                one.whole = yes(r, "whole");
                self.files.insert(path, (m, one.clone()));
                runs.push(one);
            }
            runs.sort_by_key(|r| -r.run.at);
            players.push(Player { code, name: plain(&text(p, "name"), 24, false), runs });
        }
        self.told = Told { at: whole(&page, "at").unwrap_or(0), players };
        true
    }
}
fn read(path: &Path, at: i64) -> Theirs {
    let mut bytes = Vec::new();
    if let Ok(f) = std::fs::File::open(path) {
        f.take(LONGEST).read_to_end(&mut bytes).ok();
    }
    let (run, more) = told(&String::from_utf8_lossy(&bytes), path, at);
    Theirs { run: Arc::new(run), more: Arc::new(more), whole: false }
}
/// `K7F-42Q`: no other name of a folder is followed.
fn is_code(code: &str) -> bool {
    let b = code.as_bytes();
    b.len() == 7 && b.iter().enumerate().all(|(k, c)| if k == 3 { *c == b'-' } else { c.is_ascii_uppercase() || c.is_ascii_digit() })
}
/// When a run began, ms, by its name: `live-<ms>`, or `dev-<ms>` of a build that is no release.
fn began(name: &str) -> Option<i64> {
    let ms = name.strip_prefix("live-").or(name.strip_prefix("dev-"))?;
    (ms.len() == 13 && ms.bytes().all(|b| b.is_ascii_digit())).then(|| ms.parse().ok()).flatten()
}

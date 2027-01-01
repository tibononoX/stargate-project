//! One line held open to the laptop's side (`joined` of scripts/laptopThere.mjs), for each overview to know at once what changed with the other (the owner, 2026-12-31: "right now it's showing
//! 2 jobs on the laptop and only one in desktop [...] I think it could be almost real-time at very little cost"): this one says which jobs it has there, that one whether it takes any. Where it
//! cannot be held, the laptop is asked every so often as before (`laptop::Asking`).
use std::collections::{BTreeMap, BTreeSet};
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{Receiver, TryRecvError, channel};

use serde_json::Value;

use super::laptop::{OFF, Said};
use super::owners::PAUSED;
use super::turns::{DEAD_MS, ticket};
use super::{mark, mark_of, whole};

/// How often the jobs here are looked at, how often they are said with nothing new, how long without a word the line is lost, how long till another is tried, ms.
const READS: i64 = 350;
const SAYS: i64 = 5000;
const SILENT: i64 = 14_000;
const AGAIN: i64 = 15_000;
/// What it says last, for the turns that wait (`heard` of scripts/laptop.mjs).
const HEARD: &str = "laptop-says.json";
/// On the laptop: what the desktop said last, and for how long that holds, ms.
const THERE: &str = "desktop-joined.json";
const HOLDS: i64 = 15_000;

#[derive(Default)]
pub struct Line {
    held: Option<Held>,
    tried: i64,
    read: i64,
    files: BTreeMap<PathBuf, ((i64, u64), Option<(String, i64)>)>,
    jobs: BTreeMap<String, i64>,
    said: Option<Said>,
}
struct Held {
    child: Child,
    to: ChildStdin,
    from: Receiver<String>,
    heard: i64,
    sent: i64,
    told: String,
}
impl Drop for Held {
    fn drop(&mut self) {
        self.child.kill().ok();
        self.child.wait().ok();
    }
}
impl Held {
    fn begin(mut c: Command, now: i64) -> Option<Held> {
        let mut child = c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn().ok()?;
        let (to, out) = (child.stdin.take()?, child.stdout.take()?);
        let (say, from) = channel();
        std::thread::spawn(move || BufReader::new(out).lines().map_while(Result::ok).try_for_each(|l| say.send(l)));
        Some(Held { child, to, from, heard: now, sent: 0, told: String::new() })
    }
}
impl Line {
    /// What it says now; none, no line is held.
    pub fn said(&self) -> Option<Said> {
        self.said
    }
    /// Hears and says what is new, and holds the line, `start` what makes one, where there is a laptop. Whether anything changed, for a look at once.
    pub fn keep(&mut self, dir: &Path, now: i64, start: impl FnOnce() -> Option<Command>) -> bool {
        let said = self.said;
        let mut new = false;
        if now - self.read >= READS {
            self.read = now;
            let jobs = self.away(dir, now);
            new = std::mem::replace(&mut self.jobs, jobs) != self.jobs;
        }
        // (Switched off by the owner here, it is let go of.)
        let off = dir.join(OFF).exists();
        if off {
            (self.held, self.said) = (None, None);
        }
        if !off && self.held.is_none() && now - self.tried >= AGAIN {
            self.tried = now;
            self.held = start().and_then(|c| Held::begin(c, now));
        }
        if self.held.as_mut().is_some_and(|h| !holds(h, &mut self.said, dir, &self.jobs, now)) {
            (self.held, self.said) = (None, None);
        }
        new || said != self.said
    }
    /// The jobs the laptop has, with how long each should take. (One being written is as it was at the last look.)
    fn away(&mut self, dir: &Path, now: i64) -> BTreeMap<String, i64> {
        let mut there = BTreeSet::new();
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let file = e.path();
            let Some(m) = e.metadata().ok().filter(|_| file.extension().is_some_and(|x| x == "ticket")).and_then(|m| mark_of(&m)) else { continue };
            if self.files.get(&file).is_none_or(|f| f.0 != m) && let Some(v) = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) {
                let t = ticket(&v);
                self.files.insert(file.clone(), (m, (t.away && t.started.is_some()).then(|| (t.id, t.lasts.unwrap_or(0)))));
            }
            there.insert(file);
        }
        self.files.retain(|f, _| there.contains(f));
        self.files.values().filter(|f| now - f.0.0 <= DEAD_MS).filter_map(|f| f.1.clone()).collect()
    }
}
/// Whether the line still holds, having heard and said what was new.
fn holds(h: &mut Held, said: &mut Option<Said>, dir: &Path, jobs: &BTreeMap<String, i64>, now: i64) -> bool {
    loop {
        match h.from.try_recv() {
            Ok(line) => {
                let v: Value = serde_json::from_str(&line).unwrap_or_default();
                let Some(opens) = v.get("opens").and_then(Value::as_str) else { continue };
                if let Some(live) = v.get("live") {
                    super::far::hear(dir, live, now);
                }
                (h.heard, *said) = (now, Some(Said::of(opens)));
                std::fs::write(dir.join(HEARD), serde_json::json!({ "at": now, "opens": opens }).to_string()).ok();
            }
            Err(TryRecvError::Empty) => break,
            Err(TryRecvError::Disconnected) => return false,
        }
    }
    let line = serde_json::json!({ "jobs": jobs, "paused": dir.join(PAUSED).exists() }).to_string();
    if line != h.told || now - h.sent >= SAYS {
        if writeln!(h.to, "{line}").and_then(|()| h.to.flush()).is_err() {
            return false;
        }
        (h.told, h.sent) = (line, now);
    }
    now - h.heard < SILENT
}

/// On the laptop: what the desktop says over its line.
#[derive(Debug, Default, PartialEq)]
pub struct There {
    pub at: i64,
    pub jobs: Vec<String>,
    pub paused: bool,
    /// It said so just now: its list is the truth.
    pub holds: bool,
}
pub fn there(dir: &Path, now: i64) -> Option<There> {
    let file = dir.join(THERE);
    let v: Value = serde_json::from_str(&std::fs::read_to_string(&file).ok()?).ok()?;
    let at = mark(&file).map(|m| m.0).or(whole(&v, "at"))?;
    Some(There { at, jobs: super::texts(&v, "jobs"), paused: super::yes(&v, "paused"), holds: (now - at).abs() < HOLDS })
}

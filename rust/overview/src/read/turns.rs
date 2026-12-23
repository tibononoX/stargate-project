//! The turns at the computer (scripts/turn.mjs, docs/WORKFLOW.md): who has one, who waits and in what order, what was done.
use std::path::Path;

use serde_json::Value;

use super::{lines, mark, text, whole, yes};

/// scripts/turn.mjs's own numbers: heavy jobs at once, how long a timing waits for others to join it.
pub const AT_ONCE: usize = 2;
/// The session that merges every branch (scripts/workflowHook.mjs), by its short name; those that did before it, whose notes still stand.
pub const MERGES: &str = "merging";
const MERGED: [&str; 2] = ["stargate-game", "optimization"];
pub const GATHER_MS: i64 = 15 * 60_000;
/// A ticket is written again every 2 s as it waits, every 30 s as it runs: one older than this is a dead one's.
const DEAD_MS: i64 = 100_000;
/// How many of the last turns are kept.
const KEPT: usize = 400;
/// How many of the last notes to the session that merges.
const NOTES: usize = 200;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ticket {
    pub id: String,
    pub who: String,
    pub timing: bool,
    pub what: String,
    pub purpose: String,
    pub root: String,
    pub asked: i64,
    pub started: Option<i64>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Done {
    pub ticket: Ticket,
    pub ended: i64,
    pub good: bool,
}
/// A note left to the session that merges: what is finished is handed over by one.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Note {
    pub at: i64,
    pub from: String,
    pub text: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Turns {
    pub running: Vec<Ticket>,
    pub next: Vec<Ticket>,
    /// Until when at most the timings wait for others to join them.
    pub gather: Option<i64>,
    /// From the oldest.
    pub done: Vec<Done>,
    /// The short names met in the turns and the notes: the sessions that work by them.
    pub names: Vec<String>,
    /// From the oldest.
    pub notes: Vec<Note>,
}

fn ticket(v: &Value) -> Ticket {
    Ticket {
        id: text(v, "id"),
        who: text(v, "who"),
        timing: yes(v, "timing"),
        what: text(v, "what"),
        purpose: text(v, "purpose"),
        root: text(v, "root"),
        asked: whole(v, "asked").unwrap_or(0),
        started: whole(v, "started"),
    }
}

/// Whether the waiting timings hold back the heavy jobs that have not started.
pub fn door_closed(tickets: &[Ticket], now: i64) -> bool {
    let timings: Vec<i64> = tickets.iter().filter(|t| t.timing && t.started.is_none()).map(|t| t.asked).collect();
    let Some(first) = timings.iter().min() else { return false };
    timings.len() >= 2 || tickets.iter().all(|t| t.started.is_none()) || now - first >= GATHER_MS
}

/// Those that wait in the order they are to start: a session with a job running lets those with none go first.
pub fn queue(tickets: &[Ticket], now: i64) -> Vec<Ticket> {
    let of = |timing: bool| {
        let mut waits: Vec<Ticket> = tickets.iter().filter(|t| t.started.is_none() && t.timing == timing).cloned().collect();
        waits.sort_by_key(|t| (tickets.iter().any(|r| r.started.is_some() && r.who == t.who), t.asked, t.id.clone()));
        waits
    };
    let (timings, heavy) = (of(true), of(false));
    if door_closed(tickets, now) { [timings, heavy].concat() } else { [heavy, timings].concat() }
}

/// How long such a turn took before: the middle one of the last seven like it by that session; none known, none.
pub fn usual(done: &[Done], t: &Ticket) -> Option<i64> {
    let same = done.iter().rev().filter(|d| d.good && d.ticket.who == t.who && plain(&d.ticket) == plain(t));
    let mut took: Vec<i64> = same.take(7).map(|d| d.ended - d.ticket.started.unwrap_or(d.ended)).collect();
    took.sort_unstable();
    took.get(took.len() / 2).copied()
}

const PARTS: [(&str, &str); 11] = [
    ("desk", "the game"),
    ("ascended", "the editor"),
    ("draw", "the drawing"),
    ("world", "the land"),
    ("forms", "the plants"),
    ("tools", "the docs tool"),
    ("sim", "the play"),
    ("rules", "the rules"),
    ("sound", "the sound"),
    ("ui", "the screens"),
    ("overview", "the overview"),
];

/// A command in plain words: what the session said it is for, else what can be read off it, else the command.
pub fn plain(t: &Ticket) -> String {
    if !t.purpose.is_empty() {
        return t.purpose.clone();
    }
    let what = t.what.as_str();
    let words: Vec<&str> = what.split([' ', '=']).filter(|w| !w.is_empty()).collect();
    let mut of: Vec<&str> = Vec::new();
    for k in words.windows(2).filter(|k| k[0] == "-p" || k[0] == "--package") {
        let name = PARTS.iter().find(|p| p.0 == k[1]).map_or(k[1], |p| p.1);
        if !of.contains(&name) && of.len() < 3 {
            of.push(name);
        }
    }
    let of = of.join(", ");
    let cargo = words.iter().position(|w| w.contains("cargo"));
    let does = |names: &[&str]| cargo.is_some_and(|c| words[c + 1..].iter().any(|w| names.contains(w)));
    if what.contains("npm run check") || what.contains("npm.cmd run check") {
        "The full check".into()
    } else if does(&["test", "nextest"]) {
        if of.is_empty() { "Tests".into() } else { format!("Tests of {of}") }
    } else if does(&["build", "run", "check", "clippy"]) {
        if of.is_empty() { "Building".into() } else { format!("Building {of}") }
    } else if what.contains("vitest") {
        "Tests of the web code".into()
    } else if words.iter().any(|w| ["--shot", "--rings", "--reference"].contains(w)) {
        "Pictures".into()
    } else if words.iter().any(|w| ["--time", "--tour", "--pops"].contains(w)) {
        "A flight, measured".into()
    } else if let Some(script) = script(&words) {
        format!("A script of its own, {script}")
    } else {
        what.into()
    }
}
/// The script a shell or node is given: its file's name.
fn script<'a>(words: &[&'a str]) -> Option<&'a str> {
    let first = words.first()?;
    if !(["bash", "sh", "node"].contains(first) || first.starts_with("powershell")) {
        return None;
    }
    let file = words[1..].iter().find(|w| !w.starts_with('-'))?.rsplit(['/', '\\']).next()?;
    [".sh", ".mjs", ".js", ".ps1"].iter().any(|e| file.ends_with(e)).then_some(file)
}

/// What was read of the turns, kept from one look to the next.
#[derive(Default)]
pub struct Reading {
    marks: [Option<(i64, u64)>; 2],
    done: Vec<Done>,
    names: Vec<String>,
    notes: Vec<Note>,
}
impl Reading {
    pub fn read(&mut self, dir: &Path, now: i64) -> Turns {
        let mut tickets = Vec::new();
        for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
            let file = e.path();
            if file.extension().is_none_or(|x| x != "ticket") || mark(&file).is_none_or(|m| now - m.0 > DEAD_MS) {
                continue;
            }
            // (One being written at that moment is read at the next look.)
            if let Some(v) = std::fs::read_to_string(&file).ok().and_then(|t| serde_json::from_str(&t).ok()) {
                tickets.push(ticket(&v));
            }
        }
        let files = [dir.join("done.jsonl"), dir.join("notes.jsonl")];
        let marks = [mark(&files[0]), mark(&files[1])];
        if marks != self.marks {
            self.marks = marks;
            let (all, notes) = (lines(&files[0]), lines(&files[1]));
            let told = notes.iter().filter(|n| (text(n, "to") == MERGES || MERGED.contains(&text(n, "to").as_str())) && text(n, "from") != MERGES);
            self.notes = told.map(|n| Note { at: whole(n, "at").unwrap_or(0), from: text(n, "from"), text: text(n, "text") }).collect();
            self.notes.drain(..self.notes.len().saturating_sub(NOTES));
            let done = all.iter().skip(all.len().saturating_sub(KEPT));
            self.done = done.map(|v| Done { ticket: ticket(v), ended: whole(v, "ended").unwrap_or(0), good: whole(v, "code") == Some(0) }).collect();
            self.names = self.done.iter().map(|d| d.ticket.who.clone()).chain(notes.iter().flat_map(|n| [text(n, "from"), text(n, "to")])).collect();
            self.names.sort();
            self.names.dedup();
        }
        let next = queue(&tickets, now);
        let timings = next.iter().filter(|t| t.timing).map(|t| t.asked).min();
        let gather = timings.filter(|_| !door_closed(&tickets, now)).map(|t| t + GATHER_MS);
        let mut running: Vec<Ticket> = tickets.into_iter().filter(|t| t.started.is_some()).collect();
        running.sort_by_key(|t| t.started);
        Turns { running, next, gather, done: self.done.clone(), names: self.names.clone(), notes: self.notes.clone() }
    }
}

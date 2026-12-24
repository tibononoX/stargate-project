//! The Claude app's sessions on the Rust game: its own list of them (read only), each with its record.
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

use serde_json::Value;

use super::place::{Place, key};
use super::record::Followed;
use super::{mark, mark_of, text, texts, whole, yes};
use crate::clock::{DAY, MINUTE};

/// A session not touched for this long is left out.
const FORGOTTEN: i64 = 10 * DAY;
/// One not touched for this long has its record looked at once a minute alone: it is a file opened each time.
const IDLE: i64 = 10 * MINUTE;

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Session {
    pub id: String,
    pub title: String,
    /// Its title as a short name.
    pub short: String,
    /// What it calls itself in the turns and the notes, as the turns keep it by its id; empty, where it took none yet.
    pub called: String,
    /// The folders it works in, as `key` has them.
    pub trees: Vec<String>,
    /// When anything last came of it.
    pub last: i64,
    pub record: Followed,
    /// Where it stands, by its last report.
    pub report: String,
}
impl Session {
    /// The short name its notes are read by.
    pub fn name(&self) -> &str {
        if self.called.is_empty() { &self.short } else { &self.called }
    }
}
/// A title as a short name: small letters, figures, dashes.
pub fn slug(title: &str) -> String {
    let words = title.to_lowercase();
    words.split(|c: char| !c.is_ascii_lowercase() && !c.is_ascii_digit()).filter(|w| !w.is_empty()).collect::<Vec<_>>().join("-")
}

/// A report's first words, without its marks: what stands between its links' brackets kept, its stars and quotes gone.
pub fn bare(report: &str) -> String {
    let first = report.split('\u{23ce}').map(str::trim).find(|s| !s.is_empty()).unwrap_or("");
    unlinked(first).replace("**", "").replace('`', "")
}
/// Words with their links' own words alone.
pub fn unlinked(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(open) = rest.find('[') {
        let Some(mid) = rest[open..].find("](").map(|n| open + n) else { break };
        let Some(end) = rest[mid..].find(')').map(|n| mid + n) else { break };
        out.push_str(&rest[..open]);
        out.push_str(&rest[open + 1..mid]);
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    out
}

struct Known {
    mark: (i64, u64),
    session: Option<Session>,
    record: Option<PathBuf>,
    /// Where the turns keep what it calls itself.
    called: PathBuf,
}

/// What was read of the sessions, kept from one look to the next.
#[derive(Default)]
pub struct Reading {
    known: BTreeMap<PathBuf, Known>,
    /// Whether a folder holds the Rust game.
    rust: BTreeMap<PathBuf, bool>,
    folders: Vec<PathBuf>,
    projects: Vec<PathBuf>,
    /// When every record was last looked at.
    all: i64,
    /// The title of each of the repository's sessions, archived ones too, by the name of its record and of those it had before.
    pub titles: BTreeMap<String, String>,
}

fn folders(dir: &Path) -> Vec<PathBuf> {
    std::fs::read_dir(dir).into_iter().flatten().flatten().filter(|e| e.file_type().is_ok_and(|t| t.is_dir())).map(|e| e.path()).collect()
}

impl Reading {
    /// The sessions that work on the Rust game: in a folder that holds it, one that has had a turn, or known by their short name (`names`) in the turns or the docs.
    pub fn read(&mut self, place: &Place, names: &[String], now: i64) -> Vec<Session> {
        let all = now - self.all >= MINUTE;
        if all {
            self.all = now;
        }
        self.folders = folders(&place.app).iter().flat_map(|d| folders(&d.join("claude-code-sessions"))).flat_map(|d| folders(&d)).collect();
        self.projects = folders(&place.records);
        let mut met = BTreeSet::new();
        for dir in std::mem::take(&mut self.folders) {
            for e in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                let file = e.path();
                let name = e.file_name().to_string_lossy().into_owned();
                if name.starts_with("local_") && name.ends_with(".json") {
                    // (Its date from the folder's own list: no file opened.)
                    let Some(m) = e.metadata().ok().and_then(|m| mark_of(&m)) else { continue };
                    self.look(&file, m, place, (now, all));
                    met.insert(file);
                }
            }
        }
        // (One deleted in the app is gone from here too; its title stays, for what it used.)
        self.known.retain(|f, _| met.contains(f) || f.is_file());
        let mut out: Vec<Session> = self.known.values().filter_map(|k| k.session.clone()).collect();
        out.retain(|s| now - s.last < FORGOTTEN && (s.trees.iter().any(|t| self.rust.get(Path::new(t)) == Some(&true)) || !s.called.is_empty() || names.contains(&s.short)));
        out.sort_by_key(|s| -s.last);
        out
    }

    fn look(&mut self, file: &Path, m: (i64, u64), place: &Place, (now, all): (i64, bool)) {
        if self.known.get(file).is_none_or(|k| k.mark != m) {
            let old = self.known.remove(file).and_then(|k| k.session);
            // (One long left is not opened at all; one being written is read at the next look.)
            let v: Option<Value> = if now - m.0 > FORGOTTEN { None } else { std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str(&t).ok()) };
            let mut known = Known { mark: m, session: None, record: None, called: PathBuf::new() };
            if let Some(v) = v {
                let id = text(&v, "cliSessionId");
                known.called = place.turns.join("names").join(&id);
                known.record = self.record(&id);
                known.session = self.session(&v, place).map(|s| Session { record: old.filter(|o| o.id == s.id).map(|o| o.record).unwrap_or_default(), ..s });
            }
            self.known.insert(file.to_path_buf(), known);
        }
        // (Its record is begun a little after the app tells of it.)
        let begun = self.known.get(file).filter(|k| all && k.record.is_none() && k.session.is_some()).and_then(|k| self.record(&k.called.file_name()?.to_string_lossy()));
        let Some(k) = self.known.get_mut(file) else { return };
        k.record = k.record.take().or(begun);
        if let Some(s) = k.session.as_mut().filter(|s| all || s.called.is_empty()) {
            s.called = std::fs::read_to_string(&k.called).map(|t| t.trim().to_string()).unwrap_or_default();
        }
        if let (Some(s), Some(r)) = (&mut k.session, &k.record)
            && (all || now - s.last < IDLE)
        {
            s.record.follow(r);
            s.last = s.last.max(mark(r).map_or(0, |m| m.0));
        }
    }

    fn record(&self, id: &str) -> Option<PathBuf> {
        self.projects.iter().map(|p| p.join(format!("{id}.jsonl"))).find(|p| p.is_file())
    }

    fn session(&mut self, v: &Value, place: &Place) -> Option<Session> {
        let of = |k: &str| Some(text(v, k)).filter(|t| !t.is_empty());
        let home = of("originCwd").or_else(|| of("cwd"))?;
        if !key(&home).starts_with(&key(&place.repo.to_string_lossy())) {
            return None;
        }
        for one in texts(v, "priorCliSessionIds").into_iter().chain(of("cliSessionId")) {
            self.titles.insert(one, text(v, "title"));
        }
        if yes(v, "isArchived") {
            return None;
        }
        let trees: Vec<String> = [of("worktreePath"), of("cwd")].into_iter().flatten().map(|t| key(&t)).collect();
        for t in &trees {
            let t = PathBuf::from(t);
            let holds = t.join("rust/desk/Cargo.toml").is_file();
            self.rust.insert(t, holds);
        }
        Some(Session {
            id: text(v, "sessionId"),
            short: slug(&text(v, "title")),
            called: String::new(),
            title: text(v, "title"),
            trees,
            last: whole(v, "lastActivityAt").unwrap_or(0),
            record: Followed::default(),
            report: bare(&text(v, "lastTurnReport")),
        })
    }
}

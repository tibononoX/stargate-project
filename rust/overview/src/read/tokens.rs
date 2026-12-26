//! The tokens the sessions use (the owner, 2026-12-23: "add a token usage tracker too to the tool, it will need to be taken into account later on"),
//! from the records Claude Code keeps on this computer: each answer says there what it read and wrote. Every record is read once, a little at each
//! look (they are some 12 GB), then only what is added to it; the sums are kept by the hour in a file of the overview's own, and outlive the records.
use std::collections::{BTreeMap, HashSet};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::acts::{Act, act};
use super::pictured::{self, Sent};
use super::place::Place;
use super::prices::LARGE;
use super::{text, whole, yes};
use crate::clock::{HOUR, MINUTE, stamp};

/// How much is read at once, and at one look at most; how often the folders are gone through, and the sums kept.
const PIECE: u64 = 4 << 20;
const LOOK: u64 = 96 << 20;
const FOLDERS: i64 = 30_000;
const KEEP: i64 = 10 * MINUTE;
/// How the sums are kept: by one of another number, they are made anew.
const MADE: i64 = 3;
/// A record not touched for this long is opened only if its folder says it has grown.
const QUIET: i64 = HOUR;

/// What answers took: what was new to the model, kept for an hour, for five minutes or not at all; what it read again of what was kept; what it wrote; how
/// many they are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Spent {
    pub hour: i64,
    pub five: i64,
    pub plain: i64,
    pub again: i64,
    pub written: i64,
    pub answers: i64,
}
impl std::ops::AddAssign for Spent {
    fn add_assign(&mut self, o: Spent) {
        (self.hour, self.five, self.plain) = (self.hour + o.hour, self.five + o.five, self.plain + o.plain);
        (self.again, self.written, self.answers) = (self.again + o.again, self.written + o.written, self.answers + o.answers);
    }
}
impl std::ops::SubAssign for Spent {
    fn sub_assign(&mut self, o: Spent) {
        (self.hour, self.five, self.plain) = (self.hour - o.hour, self.five - o.five, self.plain - o.plain);
        (self.again, self.written, self.answers) = (self.again - o.again, self.written - o.written, self.answers - o.answers);
    }
}
impl Spent {
    pub fn fresh(&self) -> i64 {
        self.hour + self.five + self.plain
    }
    pub fn all(&self) -> i64 {
        self.fresh() + self.again + self.written
    }
    /// How much a conversation held at an answer, the mean of them.
    pub fn held(&self) -> i64 {
        (self.fresh() + self.again) / self.answers.max(1)
    }
}
/// Whose, when: the start of the hour; the session, by its record's name; the model, how hard it was told to think; whether a helper of the session's asked; and
/// what its price goes by (`prices.rs`): in fast mode, sent much at once, of the sums kept before they were (`old`: their records are gone).
#[derive(Clone, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub struct Of {
    pub hour: i64,
    pub who: String,
    pub model: String,
    pub helper: bool,
    pub effort: String,
    pub fast: bool,
    pub large: bool,
    pub old: bool,
    /// What it was at.
    pub act: Act,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tokens {
    pub by: BTreeMap<Of, Spent>,
    /// Each session's title as it was last known: one deleted is still told by it.
    pub names: BTreeMap<String, String>,
    /// How much of the records is read, percent; none, all of it.
    pub part: Option<u8>,
}

/// An answer a line tells of: its name, whose and when (its hour; whose record it is in, its reader knows), what it took. None for any other line.
pub fn answer(line: &str) -> Option<(String, Of, Spent)> {
    let v: Value = serde_json::from_str(line).ok()?;
    if text(&v, "type") != "assistant" {
        return None;
    }
    let (m, at) = (v.get("message")?, stamp(&text(&v, "timestamp"))?);
    let (u, model) = (m.get("usage")?, text(m, "model"));
    if model.starts_with('<') {
        return None;
    }
    let n = |k: &str| whole(u, k).unwrap_or(0);
    // (Kept for how long is said apart; by a record that does not, five minutes, as it was then.)
    let kept = n("cache_creation_input_tokens");
    let hour = u.get("cache_creation").and_then(|c| whole(c, "ephemeral_1h_input_tokens")).unwrap_or(0).min(kept);
    let spent = Spent { hour, five: kept - hour, plain: n("input_tokens"), again: n("cache_read_input_tokens"), written: n("output_tokens"), answers: 1 };
    let of = Of {
        hour: at.div_euclid(HOUR) * HOUR,
        who: String::new(),
        model,
        helper: yes(&v, "isSidechain"),
        effort: text(&v, "effort"),
        fast: text(u, "speed") == "fast",
        large: spent.fresh() + spent.again > LARGE,
        old: false,
        act: m.get("content").map_or(Act::Talk, act),
    };
    Some((text(m, "id"), of, spent))
}
/// An answer's name as a number, the same in every build (FNV-1a): it is kept.
fn short(id: &str) -> u64 {
    id.bytes().fold(0xcbf2_9ce4_8422_2325, |h, b| (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3))
}

/// The records of the sessions of a repository, and their helpers': each with its session's.
fn records(place: &Place) -> Vec<(PathBuf, String, i64, u64)> {
    let begins: String = place.repo.to_string_lossy().chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_lowercase() } else { '-' }).collect();
    let list = |d: &Path| std::fs::read_dir(d).into_iter().flatten().flatten().collect::<Vec<_>>();
    let mut out = Vec::new();
    let projects = list(&place.records).into_iter().filter(|d| d.file_name().to_string_lossy().to_lowercase().starts_with(&begins));
    let mut next: Vec<(PathBuf, Option<String>)> = projects.map(|d| (d.path(), None)).collect();
    while let Some((dir, who)) = next.pop() {
        for e in list(&dir) {
            let Ok(m) = e.metadata() else { continue };
            let path = e.path();
            let own = path.file_stem().unwrap_or_default().to_string_lossy().into_owned();
            if m.is_dir() {
                next.push((path, Some(who.clone().unwrap_or(own))));
            } else if path.extension().is_some_and(|x| x == "jsonl")
                && let Some((at, long)) = super::mark_of(&m)
            {
                out.push((path, who.clone().unwrap_or(own), at, long));
            }
        }
    }
    // (Those being written first: today's figures are the first right.)
    out.sort_by_key(|r| -r.2);
    out
}

#[derive(Default)]
pub struct Reading {
    told: Tokens,
    /// How far each record is read; the answers counted: a conversation copied tells them again.
    read: BTreeMap<String, u64>,
    seen: HashSet<u64>,
    /// The last answer counted of each record: its next lines may say what else it was at.
    last: BTreeMap<String, (u64, Of, Spent)>,
    /// The titles the records themselves tell, of sessions the app no longer lists.
    titles: BTreeMap<String, String>,
    records: Vec<(PathBuf, String, i64, u64)>,
    begun: bool,
    listed: i64,
    kept: i64,
    changed: bool,
    /// What its session showed the owner in what was read, to be taken (`pictured`).
    pub shown: Vec<Sent>,
}
impl Reading {
    /// What is known now, `names` the sessions' titles by their records. Reads some of what is new.
    pub fn read(&mut self, place: &Place, names: &BTreeMap<String, String>, now: i64) -> &Tokens {
        let file = place.told.join("tokens.json");
        if !self.begun {
            (self.begun, self.kept) = (true, now);
            self.back(&file, place);
        }
        for (id, title) in names {
            if self.told.names.get(id) != Some(title) {
                self.told.names.insert(id.clone(), title.clone());
                self.changed = true;
            }
        }
        if now - self.listed >= FOLDERS {
            (self.listed, self.records) = (now, records(place));
        }
        let mut left = LOOK;
        let mut records = std::mem::take(&mut self.records);
        for (path, who, at, long) in &mut records {
            let read = self.read.get(&*path.to_string_lossy()).copied().unwrap_or(0);
            if left > 0 && (now - *at < QUIET || *long != read) {
                left = left.saturating_sub(self.follow(path, who, long));
            }
        }
        self.records = records;
        for (id, title) in std::mem::take(&mut self.titles) {
            if !names.contains_key(&id) && self.told.names.get(&id) != Some(&title) {
                self.told.names.insert(id, title);
                self.changed = true;
            }
        }
        let (all, read) = self.records.iter().fold((0, 0), |(all, read), r| {
            let far = self.read.get(&*r.0.to_string_lossy()).copied().unwrap_or(0);
            (all + r.3, read + far.min(r.3))
        });
        // (What is written while it reads is no more than that: all but a little of it is all.)
        self.told.part = (all - read > LOOK).then(|| (100 * read / all.max(1)).min(99) as u8);
        if self.changed && now - self.kept >= KEEP {
            (self.kept, self.changed) = (now, false);
            self.keep(&file);
        }
        &self.told
    }

    /// What a record holds since the last look, no more than a look's; how much was read.
    fn follow(&mut self, path: &Path, who: &str, long: &mut u64) -> u64 {
        let name = path.to_string_lossy().into_owned();
        let from = self.read.get(&name).copied().unwrap_or(0);
        // (Its length by the folder's list is late for one held open: those of the last minutes are asked themselves.)
        let Ok(mut f) = File::open(path) else { return 0 };
        *long = f.metadata().map_or(*long, |m| m.len());
        let mut at = if from > *long { 0 } else { from };
        while at < *long && at - from.min(at) < LOOK {
            let to = (at + PIECE).min(*long);
            let mut bytes = vec![0; (to - at) as usize];
            if f.seek(SeekFrom::Start(at)).and_then(|_| f.read_exact(&mut bytes)).is_err() {
                break;
            }
            let whole = memchr::memrchr(b'\n', &bytes).map_or(0, |n| n + 1);
            if whole == 0 && to == *long {
                break;
            }
            self.take(&bytes[..whole], who, &name);
            // (A line longer than a piece holds a picture, no answer: passed over.)
            at = if whole == 0 { to } else { at + whole as u64 };
        }
        if at != from {
            self.read.insert(name, at);
            self.changed = true;
        }
        at.saturating_sub(from)
    }
    fn take(&mut self, bytes: &[u8], who: &str, record: &str) {
        self.titled(bytes, who);
        self.shown.extend(memchr::memmem::find_iter(bytes, pictured::SHOWS).filter_map(|h| {
            let from = memchr::memrchr(b'\n', &bytes[..h]).map_or(0, |n| n + 1);
            pictured::sent(&bytes[from..memchr::memchr(b'\n', &bytes[h..]).map_or(bytes.len(), |n| h + n)], who)
        }));
        let mut past = 0;
        for h in memchr::memmem::find_iter(bytes, "\"usage\":{") {
            if h < past {
                continue;
            }
            let from = memchr::memrchr(b'\n', &bytes[..h]).map_or(0, |n| n + 1);
            past = memchr::memchr(b'\n', &bytes[h..]).map_or(bytes.len(), |n| h + n);
            let Some((id, of, spent)) = std::str::from_utf8(&bytes[from..past]).ok().and_then(answer) else { continue };
            // (An answer is a line for each thing it holds, the same figures on each: counted at the first, and put with the heaviest of what they say it was at.)
            let id = short(&id);
            if self.seen.insert(id) {
                let of = Of { who: who.into(), ..of };
                *self.told.by.entry(of.clone()).or_default() += spent;
                self.last.insert(record.into(), (id, of, spent));
            } else if let Some((_, was, spent)) = self.last.get_mut(record).filter(|l| l.0 == id && l.1.act < of.act) {
                if let Some(sum) = self.told.by.get_mut(was) {
                    *sum -= *spent;
                    if sum.answers <= 0 {
                        self.told.by.remove(was);
                    }
                }
                was.act = of.act;
                *self.told.by.entry(was.clone()).or_default() += *spent;
            }
        }
    }
    /// The title a session's own record gives it, the last of them.
    fn titled(&mut self, bytes: &[u8], who: &str) {
        let Some(h) = memchr::memmem::rfind(bytes, b"\"customTitle\":\"") else { return };
        let from = memchr::memrchr(b'\n', &bytes[..h]).map_or(0, |n| n + 1);
        let to = memchr::memchr(b'\n', &bytes[h..]).map_or(bytes.len(), |n| h + n);
        // (Such a line is short: the same words within an answer are no title.)
        let line = (to - from < 2000).then(|| serde_json::from_slice::<Value>(&bytes[from..to]).ok()).flatten();
        if let Some(v) = line.filter(|v| text(v, "type") == "custom-title" && text(v, "sessionId") == who) {
            self.titles.insert(who.into(), text(&v, "customTitle"));
        }
    }

    fn keep(&self, file: &Path) {
        let by: Vec<Value> = self.told.by.iter().map(|(o, s)| json!([o.hour, o.who, o.model, o.helper, o.effort, o.fast, o.large, o.old, s.hour, s.five, s.plain, s.again, s.written, s.answers, o.act as i64])).collect();
        let seen: String = self.seen.iter().map(|h| format!("{h:016x}")).collect();
        let page = json!({ "made": MADE, "by": by, "names": self.told.names, "read": self.read, "seen": seen }).to_string();
        let new = file.with_extension("new");
        // (Failed, the old one stays, whole: how far it was read goes with its sums.)
        let _ = std::fs::write(&new, page).and_then(|()| std::fs::rename(&new, file));
    }
    fn back(&mut self, file: &Path, place: &Place) {
        let Some(v) = std::fs::read_to_string(file).ok().and_then(|t| serde_json::from_str::<Value>(&t).ok()) else { return };
        let map = |k: &str| v.get(k).and_then(Value::as_object).into_iter().flatten();
        self.told.names = map("names").filter_map(|(k, t)| Some((k.clone(), t.as_str()?.to_string()))).collect();
        // (What an answer was at is told since the third: before it the sums are as good, the second's whole.)
        let made = whole(&v, "made").unwrap_or(0);
        let old = made != MADE;
        // (Kept by a version before: every record is read anew. Of a session that has none left, what was known stays, as it was.)
        let there: HashSet<String> = if old { records(place).into_iter().map(|r| r.1).collect() } else { HashSet::new() };
        for one in v.get("by").and_then(Value::as_array).into_iter().flatten() {
            let n = |k: usize| one.get(k).and_then(Value::as_i64).unwrap_or(0);
            let word = |k: usize| one.get(k).and_then(Value::as_str).unwrap_or("").to_string();
            let is = |k: usize| one.get(k).and_then(Value::as_bool).unwrap_or(false);
            let of = Of { hour: n(0), who: word(1), model: word(2), helper: is(3), old: true, ..Of::default() };
            if old && there.contains(&of.who) {
                continue;
            }
            if made >= 2 {
                let of = Of { effort: word(4), fast: is(5), large: is(6), old: is(7), act: Act::of(n(14)), ..of };
                self.told.by.insert(of, Spent { hour: n(8), five: n(9), plain: n(10), again: n(11), written: n(12), answers: n(13) });
            } else {
                self.told.by.insert(of, Spent { plain: n(4), again: n(5), written: n(6), answers: n(7), ..Spent::default() });
            }
        }
        if old {
            return self.changed = true;
        }
        self.read = map("read").filter_map(|(k, n)| Some((k.clone(), n.as_u64()?))).collect();
        let seen = text(&v, "seen");
        self.seen = seen.as_bytes().chunks(16).filter_map(|h| u64::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok()).collect();
    }
}

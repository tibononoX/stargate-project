//! A session's record (`~/.claude/projects/*/<id>.jsonl`): its task list as it keeps it, whether its turn has ended, and what it asked the owner as
//! it did. Read from its end once, then only what is added: a record can be a gigabyte.
use std::fs::File;
use std::io::{Read, Seek, SeekFrom};
use std::path::Path;

use memchr::memmem::Finder;
use serde_json::Value;

use super::{text, yes};
use crate::clock::stamp;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    Done,
    Now,
    Ahead,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Step {
    pub text: String,
    pub at: At,
}
/// What a session asks the owner, and the answers it offers; `blocked`: its work stops until then.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Ask {
    pub at: i64,
    pub text: String,
    pub answers: Vec<String>,
    pub blocked: bool,
}

/// What a line of a record says.
#[derive(Clone, Debug, PartialEq)]
pub enum Said {
    /// The task list anew, or steps of it passed.
    List(Value),
    /// The turn's end: what it asks, and where it stands.
    End(Option<Ask>, String),
    /// A question put in the middle of a turn, which waits for its answer.
    Asks(Ask),
    /// The owner's own message (another session's is not an answer).
    Owner(String),
    /// What it answers as its turn ends.
    Closes(String),
}

/// A task list after one more call: the whole anew, or steps passed.
pub fn stepped(list: &mut Vec<Step>, call: &Value) {
    if let Some(items) = call.get("items").and_then(Value::as_array) {
        let at = |s: &str| {
            if s == "completed" {
                At::Done
            } else if s == "in_progress" {
                At::Now
            } else {
                At::Ahead
            }
        };
        *list = items.iter().map(|i| Step { text: text(i, "content"), at: at(&text(i, "status")) }).collect();
        return;
    }
    let numbers = call.get("done").and_then(Value::as_array).into_iter().flatten().filter_map(Value::as_u64);
    for k in numbers {
        if let Some(s) = list.get_mut((k as usize).wrapping_sub(1)) {
            s.at = At::Done;
        }
    }
    if yes(call, "advance") {
        ended(list);
        if let Some(s) = list.iter_mut().find(|s| s.at == At::Ahead) {
            s.at = At::Now;
        }
    }
    if let Some(k) = call.get("start").and_then(Value::as_u64) {
        list.iter_mut().filter(|s| s.at == At::Now).for_each(|s| s.at = At::Ahead);
        if let Some(s) = list.get_mut((k as usize).wrapping_sub(1)) {
            s.at = At::Now;
        }
    }
}
/// The step in hand ticked off, as the app does at a turn's end.
pub fn ended(list: &mut [Step]) {
    list.iter_mut().filter(|s| s.at == At::Now).for_each(|s| s.at = At::Done);
}

const NOTHING: &str = "No response requested.";
/// A message's own words: what the app adds to them, between its marks, left out.
fn words(content: &Value) -> String {
    const NOTE: [&str; 2] = ["<system-reminder>", "</system-reminder>"];
    let mut all = match content {
        Value::String(t) => t.clone(),
        many => many.as_array().into_iter().flatten().filter(|c| text(c, "type") == "text").map(|c| text(c, "text")).collect::<Vec<_>>().join("\n"),
    };
    while let Some(from) = all.find(NOTE[0]) {
        let to = all[from..].find(NOTE[1]).map_or(all.len(), |n| from + n + NOTE[1].len());
        all.replace_range(from..to, "");
    }
    all.trim().to_string()
}

/// What a line says, none for nearly all.
pub fn said(line: &str) -> Option<(i64, Said)> {
    let v: Value = serde_json::from_str(line).ok()?;
    if yes(&v, "isSidechain") {
        return None;
    }
    let at = stamp(&text(&v, "timestamp"))?;
    let kind = text(&v, "type");
    let human = |v: &Value| v.get("origin").is_some_and(|o| text(o, "kind") == "human");
    if kind == "user" {
        return human(&v).then(|| (at, Said::Owner(v.get("message").and_then(|m| m.get("content")).map_or(String::new(), words))));
    }
    // (One the owner sent while it worked.)
    if let Some(a) = v.get("attachment").filter(|a| text(a, "type") == "queued_command" && human(a)) {
        return Some((at, Said::Owner(a.get("prompt").map_or(String::new(), words))));
    }
    if kind != "assistant" {
        return None;
    }
    let calls = v.get("message")?.get("content")?.as_array()?;
    if text(v.get("message")?, "stop_reason") == "end_turn" {
        let said = words(v.get("message")?.get("content")?);
        // (What it says when a notice asked nothing of it.)
        return Some((at, Said::Closes(said))).filter(|(_, s)| !matches!(s, Said::Closes(t) if t.is_empty() || t == NOTHING));
    }
    calls.iter().rev().filter(|c| text(c, "type") == "tool_use").find_map(|c| {
        let (name, input) = (text(c, "name"), c.get("input")?);
        if name.ends_with("__update_plan") {
            Some((at, Said::List(input.clone())))
        } else if name.ends_with("__wrap_up") {
            let answers = input.get("actions").and_then(Value::as_array).into_iter().flatten().map(|a| text(a, "label")).filter(|a| !a.is_empty()).collect();
            let ask = Ask { at, text: text(input, "ask"), answers, blocked: yes(input, "blocked") };
            Some((at, Said::End(Some(ask).filter(|a| !a.text.is_empty()), text(input, "recap"))))
        } else if name == "AskUserQuestion" {
            let first = input.get("questions")?.as_array()?.first()?;
            let answers = first.get("options").and_then(Value::as_array).into_iter().flatten().map(|o| text(o, "label")).collect();
            Some((at, Said::Asks(Ask { at, text: text(first, "question"), answers, blocked: true })))
        } else {
            None
        }
    })
}

const MARKS: [&str; 5] = ["\"stop_reason\":\"end_turn\"", "__update_plan\"", "__wrap_up\"", "\"name\":\"AskUserQuestion\"", "\"origin\":{\"kind\":\"human\""];
const ENDS: &str = "\"subtype\":\"stop_hook_summary\"";
const GOES_ON: [&str; 2] = ["\"type\":\"assistant\"", "\"type\":\"user\""];
/// How much is read at once, and how far back at most for a list.
const PIECE: u64 = 4 << 20;
const FAR: u64 = 192 << 20;
/// A line longer than this holds a picture or a page, never a call.
const LONG: usize = 1 << 20;

/// A record followed: how far it is read, and what it says there.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Followed {
    read: u64,
    pub list: Vec<Step>,
    pub listed: i64,
    pub ask: Option<Ask>,
    pub recap: String,
    /// What the owner last told it, what it last answered: when, and all of it.
    pub owner: Option<(i64, String)>,
    pub closing: Option<(i64, String)>,
    /// Its turn has ended: it does nothing until it is spoken to.
    pub stopped: bool,
}

impl Followed {
    fn take(&mut self, at: i64, said: Said) {
        match said {
            Said::List(call) => {
                stepped(&mut self.list, &call);
                self.listed = at;
            }
            Said::End(ask, recap) => {
                ended(&mut self.list);
                self.ask = ask;
                self.recap = recap;
            }
            Said::Asks(ask) => self.ask = Some(ask),
            Said::Owner(words) => {
                self.ask = None;
                self.owner = Some((at, words)).filter(|w| !w.1.is_empty()).or(self.owner.take());
            }
            Said::Closes(words) => self.closing = Some((at, words)),
        }
    }

    /// What `bytes` say, whole lines, the oldest first.
    fn calls(bytes: &[u8]) -> Vec<(i64, Said)> {
        let mut hits: Vec<usize> = MARKS.iter().flat_map(|m| Finder::new(m).find_iter(bytes).collect::<Vec<_>>()).collect();
        hits.sort_unstable();
        let mut out = Vec::new();
        let mut past = 0;
        for h in hits {
            if h < past {
                continue;
            }
            let from = memchr::memrchr(b'\n', &bytes[..h]).map_or(0, |n| n + 1);
            let to = memchr::memchr(b'\n', &bytes[h..]).map_or(bytes.len(), |n| h + n);
            past = to;
            if to - from < LONG {
                out.extend(std::str::from_utf8(&bytes[from..to]).ok().and_then(said));
            }
        }
        out
    }
    /// Whether the last of its lines that count is a turn's end; none, nothing said of it here.
    fn end(bytes: &[u8]) -> Option<bool> {
        let last = |m: &str| memchr::memmem::rfind(bytes, m.as_bytes());
        let on = GOES_ON.iter().filter_map(|m| last(m)).max();
        match (last(ENDS), on) {
            (None, None) => None,
            (end, on) => Some(end > on),
        }
    }

    /// What was added since the last look. True if there was anything.
    pub fn follow(&mut self, file: &Path) -> bool {
        let Ok(mut f) = File::open(file) else { return false };
        let size = f.metadata().map_or(0, |m| m.len());
        if size == self.read {
            return false;
        }
        if self.read == 0 || size < self.read {
            *self = Followed::default();
            self.first(&mut f, size);
            return true;
        }
        while self.read < size {
            let to = (self.read + PIECE).min(size);
            let Some(bytes) = piece(&mut f, self.read, to) else { return true };
            let whole = memchr::memrchr(b'\n', &bytes).map_or(0, |n| n + 1);
            if whole == 0 && to == size {
                // (A line still being written: the next look's.)
                return true;
            }
            for (at, s) in Followed::calls(&bytes[..whole]) {
                self.take(at, s);
            }
            self.stopped = Followed::end(&bytes[..whole]).unwrap_or(self.stopped);
            // (A line longer than a piece is no call: passed over.)
            self.read = if whole == 0 { to } else { self.read + whole as u64 };
            if to == size {
                return true;
            }
        }
        true
    }

    /// The whole for the first time: back from the end, until its last list is met.
    fn first(&mut self, f: &mut File, size: u64) {
        let mut said: Vec<(i64, Said)> = Vec::new();
        let (mut to, mut ended) = (size, None);
        let mut kept = Vec::new();
        while to > 0 && size - to < FAR {
            let from = to.saturating_sub(PIECE);
            let Some(mut bytes) = piece(f, from, to) else { break };
            if to == size {
                self.read = from + memchr::memrchr(b'\n', &bytes).map_or(0, |n| n as u64 + 1);
                bytes.truncate((self.read - from) as usize);
            }
            bytes.append(&mut kept);
            // (Its first line, cut by where it was read from, goes with the piece before.)
            let cut = if from == 0 { 0 } else { memchr::memchr(b'\n', &bytes).map_or(bytes.len(), |n| n + 1) };
            let mut now = Followed::calls(&bytes[cut..]);
            ended = ended.or_else(|| Followed::end(&bytes[cut..]));
            let found = now.iter().any(|(_, s)| matches!(s, Said::List(c) if c.get("items").is_some()));
            now.append(&mut said);
            said = now;
            if found {
                break;
            }
            bytes.truncate(cut);
            kept = if bytes.len() > LONG { Vec::new() } else { bytes };
            to = from;
        }
        for (at, s) in said {
            self.take(at, s);
        }
        self.stopped = ended.unwrap_or(false);
    }
}

fn piece(f: &mut File, from: u64, to: u64) -> Option<Vec<u8>> {
    let mut bytes = vec![0; (to - from) as usize];
    f.seek(SeekFrom::Start(from)).ok()?;
    f.read_exact(&mut bytes).ok()?;
    Some(bytes)
}

/// Whether a list has steps left.
pub fn left(list: &[Step]) -> bool {
    list.iter().any(|s| s.at != At::Done)
}

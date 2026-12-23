//! The tickets (scripts/issue.mjs, which writes them for the sessions): a folder each, `issues/<number>/`, holding `ticket.jsonl`, a line for each
//! thing that happened to it, and a copy of each of its files. The one thing the overview writes besides what the owner put away: lines are only
//! ever added, a file never written over.
use std::collections::BTreeMap;
use std::io::{ErrorKind, Result, Write};
use std::path::{Path, PathBuf};

use serde_json::{Value, json};

use super::docs::{Bug, Mend};
use super::{lines, mark, text, whole};

/// The owner's name in a ticket.
pub const OWNER: &str = "owner";
/// The session that looks after the tickets, by its short name (docs/WORKFLOW.md, 6): it is told of those that are nobody's.
pub const TICKETS: &str = "tickets";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum State {
    #[default]
    Open,
    Hand,
    Review,
    Fixed,
    Dropped,
}
impl State {
    const ALL: [(State, &str, &str); 5] = [
        (State::Open, "open", "Open"),
        (State::Hand, "hand", "In hand"),
        (State::Review, "review", "To review"),
        (State::Fixed, "fixed", "Fixed"),
        (State::Dropped, "dropped", "Dropped"),
    ];
    fn of(name: &str) -> State {
        State::ALL.iter().find(|s| s.1 == name).map_or(State::Open, |s| s.0)
    }
    fn name(self) -> &'static str {
        State::ALL[self as usize].1
    }
    pub fn words(self) -> &'static str {
        State::ALL[self as usize].2
    }
    pub fn closed(self) -> bool {
        self >= State::Fixed
    }
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Picture,
    Video,
    Log,
    File,
}
impl Kind {
    pub fn of(name: &str) -> Kind {
        let end = name.rsplit_once('.').map_or(String::new(), |e| e.1.to_lowercase());
        match end.as_str() {
            "png" | "jpg" | "jpeg" | "bmp" | "gif" | "webp" => Kind::Picture,
            "mp4" | "mkv" | "webm" | "mov" | "avi" => Kind::Video,
            "txt" | "log" | "jsonl" => Kind::Log,
            _ => Kind::File,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Kind::Picture => "picture",
            Kind::Video => "video",
            Kind::Log => "log",
            Kind::File => "file",
        }
    }
}
/// What was said of it, or done: its words, the state it was given.
#[derive(Clone, Debug, PartialEq)]
pub struct Said {
    pub at: i64,
    pub who: String,
    pub text: String,
    pub to: Option<State>,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Issue {
    pub n: u32,
    pub title: String,
    pub text: String,
    /// What of the game it is about ("Light and looks"), where it was said.
    pub about: String,
    pub state: State,
    /// Who opened it, who has it in hand, who moved it last.
    pub by: String,
    pub hand: String,
    pub moved: String,
    pub at: i64,
    /// When anything last happened to it.
    pub last: i64,
    /// The first words of the bug of docs/BUGS.md it was made from.
    pub bug: String,
    pub said: Vec<Said>,
    pub files: Vec<PathBuf>,
}

impl Issue {
    /// What a session said as it gave it to the owner to look at: why it could not check it itself. None, where it is not theirs to look at.
    pub fn given(&self) -> Option<&Said> {
        self.said.iter().rev().find(|s| s.to == Some(State::Review)).filter(|s| self.state == State::Review && s.who != OWNER)
    }
}

/// A ticket as its lines leave it.
pub fn issue(n: u32, dir: &Path, lines: &[Value]) -> Issue {
    let mut t = Issue { n, ..Issue::default() };
    for l in lines {
        let (who, at, does) = (text(l, "who"), whole(l, "at").unwrap_or(0), text(l, "do"));
        t.last = t.last.max(at);
        let to = (does == "state").then(|| State::of(&text(l, "to")));
        match does.as_str() {
            "open" => (t.title, t.text, t.about, t.bug, t.by, t.at) = (text(l, "title"), text(l, "text"), text(l, "about"), text(l, "bug"), who.clone(), at),
            "file" => t.files.push(dir.join(text(l, "name"))),
            _ => {}
        }
        if let Some(to) = to {
            (t.state, t.moved) = (to, who.clone());
            if to == State::Hand {
                t.hand.clone_from(&who);
            }
        }
        let said = text(l, "text");
        if does != "open" && (to.is_some() || !said.is_empty()) {
            t.said.push(Said { at, who, text: said, to });
        }
    }
    t
}

/// The tickets read, each again only once its lines have grown.
#[derive(Default)]
pub struct Reading(BTreeMap<u32, ((i64, u64), Issue)>);
impl Reading {
    /// All of them, the one something last happened to first.
    pub fn read(&mut self, dir: &Path) -> Vec<Issue> {
        let numbers = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok());
        let mut old = std::mem::take(&mut self.0);
        for n in numbers {
            let dir = dir.join(n.to_string());
            let file = dir.join("ticket.jsonl");
            let Some(m) = mark(&file) else { continue };
            let one = old.remove(&n).filter(|o| o.0 == m).unwrap_or_else(|| (m, issue(n, &dir, &lines(&file))));
            self.0.insert(n, one);
        }
        let mut all: Vec<Issue> = self.0.values().map(|x| x.1.clone()).filter(|i| !i.title.is_empty()).collect();
        all.sort_by_key(|i| (-i.last, i.n));
        all
    }
}

fn add(dir: &Path, lines: &[Value]) -> Result<()> {
    let text: String = lines.iter().map(|l| format!("{l}\n")).collect();
    std::fs::OpenOptions::new().create(true).append(true).open(dir.join("ticket.jsonl"))?.write_all(text.as_bytes())
}
/// A file copied beside its ticket, under a name none there has.
fn kept(dir: &Path, from: &Path) -> Result<String> {
    let part = |p: Option<&std::ffi::OsStr>| p.map_or(String::new(), |p| p.to_string_lossy().into_owned());
    let (name, end) = (part(from.file_stem()), from.extension().map_or(String::new(), |e| format!(".{}", e.to_string_lossy())));
    for k in 1.. {
        let name = if k == 1 { format!("{name}{end}") } else { format!("{name}-{k}{end}") };
        if name.eq_ignore_ascii_case("ticket.jsonl") {
            continue;
        }
        // (Made anew, so that two never write one name.)
        match std::fs::OpenOptions::new().write(true).create_new(true).open(dir.join(&name)) {
            Ok(mut to) => {
                if let Err(e) = std::fs::File::open(from).and_then(|mut f| std::io::copy(&mut f, &mut to)) {
                    drop(to);
                    std::fs::remove_file(dir.join(&name)).ok();
                    return Err(e);
                }
                return Ok(name);
            }
            Err(e) if e.kind() == ErrorKind::AlreadyExists => {}
            Err(e) => return Err(e),
        }
    }
    unreachable!("a free name is found or an error given")
}
fn files(dir: &Path, files: &[PathBuf], at: i64) -> Result<Vec<Value>> {
    let one = |f: &PathBuf| kept(dir, f).map(|name| json!({ "at": at, "who": OWNER, "do": "file", "kind": Kind::of(&name).name(), "name": name }));
    files.iter().map(one).collect()
}

/// What the owner writes of a ticket: a new one, or more of one that is.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Draft {
    pub title: String,
    pub text: String,
    pub files: Vec<PathBuf>,
    /// The bug of docs/BUGS.md it is made from.
    pub bug: String,
}

/// A folder for a new one: its number.
fn taken(dir: &Path) -> Result<u32> {
    std::fs::create_dir_all(dir)?;
    let last = std::fs::read_dir(dir)?.flatten().filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok()).max().unwrap_or(0);
    // (Whoever makes the folder has the number, so two never share one.)
    (last + 1..)
        .find_map(|n| match std::fs::create_dir(dir.join(n.to_string())) {
            Ok(()) => Some(Ok(n)),
            Err(e) if e.kind() == ErrorKind::AlreadyExists => None,
            Err(e) => Some(Err(e)),
        })
        .unwrap_or(Err(ErrorKind::Other.into()))
}
/// Every file handed can be read: nothing is begun that would be left half made.
fn there(d: &Draft) -> Result<()> {
    d.files.iter().try_for_each(|f| std::fs::File::open(f).map(|_| ()))
}
/// Opens one, in the state given it; its number.
pub fn open(dir: &Path, d: &Draft, state: State, at: i64) -> Result<u32> {
    there(d)?;
    let n = taken(dir)?;
    let into = dir.join(n.to_string());
    let mut told = vec![json!({ "at": at, "who": OWNER, "do": "open", "title": d.title.trim(), "text": d.text.trim() })];
    if !d.bug.is_empty() {
        told[0]["bug"] = json!(d.bug);
    }
    told.extend(files(&into, &d.files, at)?);
    if state != State::Open {
        told.push(json!({ "at": at, "who": OWNER, "do": "state", "to": state.name(), "text": "" }));
    }
    add(&into, &told)?;
    Ok(n)
}
/// Says more of one, adds files to it, moves it.
pub fn more(dir: &Path, n: u32, d: &Draft, to: Option<State>, at: i64) -> Result<()> {
    there(d)?;
    let into = dir.join(n.to_string());
    let mut told = files(&into, &d.files, at)?;
    let text = d.text.trim();
    match to {
        Some(to) => told.push(json!({ "at": at, "who": OWNER, "do": "state", "to": to.name(), "text": text })),
        None if !text.is_empty() => told.push(json!({ "at": at, "who": OWNER, "do": "say", "text": text })),
        None => {}
    }
    if told.is_empty() { Ok(()) } else { add(&into, &told) }
}

/// Those of docs/BUGS.md not yet seen right in the game, made tickets (the owner, 2026-12-23: "have current bug issues converted to tickets"): one
/// not mended open, one mended to review, each under its heading; one that is a ticket already left as it is. How many were made.
pub fn convert(dir: &Path, bugs: &[Bug], who: &str, now: i64) -> Result<usize> {
    let known: Vec<String> = Reading::default().read(dir).into_iter().map(|i| i.bug).collect();
    let mut made = 0;
    for b in bugs.iter().filter(|b| b.mend != Mend::Done && !known.contains(&b.short)) {
        let text = if b.seen.is_empty() { b.text.clone() } else { format!("{}\n\nSeen: {}", b.text, b.seen) };
        let mut told = vec![json!({ "at": now, "who": who, "do": "open", "title": b.short, "text": text, "about": b.under, "bug": b.short })];
        if b.mend == Mend::ToConfirm {
            told.push(json!({ "at": now, "who": who, "do": "state", "to": State::Review.name(), "text": "Mended, till you have seen it right in the game." }));
        }
        add(&dir.join(taken(dir)?.to_string()), &told)?;
        made += 1;
    }
    Ok(made)
}

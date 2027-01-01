//! The laptop on the home network, a place of its own for the sessions' tests (docs/workflow/16-the-laptop.md): how it is reached is told in a file beside the
//! turns, never in the repository; whether it answers, and takes jobs, is asked here, beside the rest: one that sleeps takes seconds to say so.
use std::collections::BTreeMap;
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use serde_json::Value;

use super::joined::There;
use super::turns::{Done, Mode, Ticket, ticket};
use super::yes;

/// As scripts/laptop.mjs has them.
const TOLD: &str = "laptop.json";
pub(super) const OFF: &str = "laptop-off.json";
/// Written by its own overview while that is open, and by its age alone: no job is done there without it (the owner, 2026-12-29: "it shouldn't connect or do jobs if
/// the overviewer is not running"; `SHUT_MS` of scripts/laptopThere.mjs).
const OPEN: &str = "overview-open.json";
const BEATS: i64 = 4000;
/// So many jobs at once there, `PLACES` of scripts/laptop.mjs.
pub const PLACES: usize = 2;
/// How often it is asked, how long it is waited for, ms; so many times without an answer, it is away: one is lost on a Wi-Fi now and then.
const EVERY: i64 = 15_000;
/// The same while it is not there: only its door is tried.
const GONE: i64 = 5000;
const WAITS: u64 = 1500;
const MISSED: u32 = 2;
/// The desktop has not called for so long, ms: it is not there.
const SILENT: i64 = 90_000;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Link {
    /// Asked for the first time.
    #[default]
    Asked,
    /// The owner has switched it off, here.
    Off,
    /// It answers, and its owner lets no job in, by its own overview.
    Refuses,
    /// It answers, and its own overview is closed: it does nothing.
    Shut,
    /// It answers, and takes nothing beside the job it has: its owner set it to one at a time, by its own overview.
    Full,
    /// It answers, and its memory is taken just now.
    Short,
    /// It does not answer; since when, where it did before.
    Away(Option<i64>),
    Here,
}
/// That place: how it is, and the jobs it does, the first begun first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Laptop {
    pub link: Link,
    pub jobs: Vec<Ticket>,
}

/// What it says, asked once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    Nothing,
    Yes,
    /// It is there, and takes no job.
    No,
    /// It is there, its own overview closed.
    Shut,
    /// It takes nothing beside the job it has.
    Full,
    /// Its memory is taken just now.
    Short,
}
impl Said {
    /// By its own word (`opens` of scripts/laptopThere.mjs).
    pub(super) fn of(word: &str) -> Said {
        match word {
            "no" => Said::No,
            "closed" => Said::Shut,
            "full" => Said::Full,
            "short" => Said::Short,
            _ => Said::Yes,
        }
    }
}
/// Whether it answers, kept from one look to the next.
#[derive(Default)]
pub struct Asking {
    /// What it says by the line held open to it (`joined::Line`): then it is not asked.
    pub joined: Option<Said>,
    link: Link,
    missed: u32,
    at: i64,
    said: Option<Receiver<Said>>,
}
impl Asking {
    /// How it is; none, no such place.
    pub fn look(&mut self, dir: &Path, jobs: &[Ticket], now: i64) -> Option<Link> {
        let door = Door::of(dir)?;
        if dir.join(OFF).exists() {
            *self = Asking { link: Link::Off, ..Asking::default() };
            return Some(Link::Off);
        }
        if let Some(said) = self.joined {
            (self.said, self.at) = (None, 0);
            return Some(self.answered(said, now));
        }
        match self.said.as_ref().map(Receiver::try_recv) {
            Some(Err(TryRecvError::Empty)) => {}
            Some(said) => {
                self.said = None;
                self.answered(said.unwrap_or(Said::Nothing), now);
            }
            None => {}
        }
        if self.said.is_none() && (self.at == 0 || now - self.at >= if matches!(self.link, Link::Away(_)) { GONE } else { EVERY }) {
            self.at = now;
            let (say, said) = channel();
            self.said = Some(said);
            // (Told with it, how long each of its jobs should take, as its card has it here.)
            let lasts: Vec<String> = jobs.iter().map(|t| format!("{}={}", t.id, t.lasts.unwrap_or(0))).collect();
            std::thread::spawn(move || say.send(answers(&door, &lasts.join(","))).ok());
        }
        if self.link == Link::Off {
            self.link = Link::Asked;
        }
        Some(self.link)
    }
    /// What holds a line open to it, where it answered.
    pub fn line(&self, dir: &Path) -> Option<Command> {
        let there = matches!(self.link, Link::Here | Link::Refuses | Link::Shut | Link::Full | Link::Short);
        Door::of(dir).filter(|_| there)?.command("joined")
    }
    pub fn answered(&mut self, said: Said, now: i64) -> Link {
        self.missed = if said == Said::Nothing { self.missed + 1 } else { 0 };
        self.link = match self.link {
            _ if said == Said::Yes => Link::Here,
            _ if said == Said::No => Link::Refuses,
            _ if said == Said::Shut => Link::Shut,
            _ if said == Said::Full => Link::Full,
            _ if said == Said::Short => Link::Short,
            Link::Here | Link::Refuses | Link::Shut | Link::Full | Link::Short if self.missed < MISSED => self.link,
            Link::Here | Link::Refuses | Link::Shut | Link::Full | Link::Short => Link::Away(Some(now)),
            Link::Away(since) => Link::Away(since),
            Link::Asked | Link::Off => Link::Away(None),
        };
        self.link
    }
}
/// How it is reached; and by which of ssh's names, in which folder, it is asked whether it takes jobs: not by the laptop itself, which has that before its eyes.
struct Door {
    address: String,
    port: u16,
    asked: Option<(Option<String>, String, String)>,
}
impl Door {
    fn of(dir: &Path) -> Option<Door> {
        let told: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(TOLD)).ok()?).ok()?;
        let word = |k: &str| told.get(k).and_then(Value::as_str).map(str::to_string);
        Some(Door {
            address: word("address")?,
            port: told.get("port").and_then(Value::as_u64).and_then(|p| u16::try_from(p).ok()).unwrap_or(22),
            asked: word("host").zip(word("folder")).map(|(host, folder)| (word("config"), host, folder)),
        })
    }
    /// Its side called with those words.
    fn command(&self, words: &str) -> Option<Command> {
        let (config, host, folder) = self.asked.as_ref()?;
        let mut c = Command::new("C:/Windows/System32/OpenSSH/ssh.exe");
        c.args(config.iter().flat_map(|f| ["-F", f.as_str()])).arg(host).arg(format!("{}\\node\\node.exe {folder}/there.mjs {words}", folder.replace('/', "\\")));
        #[cfg(windows)]
        std::os::windows::process::CommandExt::creation_flags(&mut c, super::git::QUIETLY);
        Some(c)
    }
}
fn answers(door: &Door, lasts: &str) -> Said {
    let open = |a: SocketAddr| TcpStream::connect_timeout(&a, Duration::from_millis(WAITS)).is_ok();
    if !(door.address.as_str(), door.port).to_socket_addrs().is_ok_and(|mut all| all.any(open)) {
        return Said::Nothing;
    }
    let Some(mut c) = door.command(&format!("open - {lasts}")) else { return Said::Yes };
    match c.stdin(Stdio::null()).stderr(Stdio::null()).output() {
        Ok(o) if o.status.success() => Said::of(String::from_utf8_lossy(&o.stdout).trim()),
        _ => Said::Nothing,
    }
}

/// The last jobs it gave back, from the oldest, each with why in place of what it is at (`gaveBack` of scripts/laptop.mjs).
pub(super) fn back(dir: &Path) -> Vec<Done> {
    let all = std::fs::read_to_string(dir.join("laptop-back.jsonl")).unwrap_or_default();
    let lines: Vec<Value> = all.lines().rev().take(40).filter_map(|l| serde_json::from_str(l).ok()).collect();
    let why = |v: &Value| v.get("why").and_then(Value::as_str).unwrap_or_default().to_string();
    let of = |v: &Value| Done { ticket: Ticket { now: why(v), ..ticket(v) }, ended: v.get("ended").and_then(Value::as_i64).unwrap_or(0), ..Done::default() };
    lines.iter().rev().map(of).collect()
}
/// Says that the laptop's own overview is open, every so often, `last` when it last did: for scripts/laptopThere.mjs, which has another user's rights and sees no program of
/// this one's. Never taken away: one renewed is closed after the new one began. The first time, the jobs may take all of it, till its owner picks another mode.
pub fn open(dir: &Path, last: &mut i64, now: i64) {
    if *last == 0 && !dir.join(OPEN).exists() {
        super::turns::pick(dir, Mode::Normal, now).ok();
    }
    if (now - *last).abs() >= BEATS && std::fs::write(dir.join(OPEN), format!(r#"{{"at":{now}}}"#)).is_ok() {
        *last = now;
    }
}
/// Since when the desktop has not called this laptop; `Some(None)`, it never did; none, it is there. It calls every 15 s while its overview is seen, every minute while it is not, and every 20 s
/// while a job runs there (`called` of scripts/laptopThere.mjs); over a line held open (`joined::there`) it speaks every few seconds, and is gone much sooner.
pub fn silent(dir: &Path, line: Option<&There>, now: i64) -> Option<Option<i64>> {
    let last = super::mark(&dir.join("desktop-called.json")).map(|m| m.0);
    if let Some(l) = line.filter(|l| l.holds || last.is_none_or(|at| at < l.at + BEATS)) {
        return (!l.holds).then_some(Some(l.at));
    }
    (last.is_none_or(|at| (now - at).abs() >= SILENT)).then_some(last)
}
/// On the laptop: the jobs the desktop has there, where it says so just now, whatever another's file still tells; and how long they should take, as it said last (`says` of scripts/laptopThere.mjs).
pub fn as_there(dir: &Path, jobs: &mut Vec<Ticket>, line: Option<&There>) {
    if let Some(l) = line.filter(|l| l.holds) {
        jobs.retain(|t| l.jobs.contains(&t.id));
    }
    let told: Value = std::fs::read_to_string(dir.join("desktop-says.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default();
    for t in jobs {
        t.lasts = told.get(&t.id).and_then(|v| v.get("lasts")).and_then(Value::as_i64).filter(|ms| *ms > 0).or(t.lasts);
    }
}
/// The sessions' titles by their short names, for the jobs that go to the laptop (`titled` of scripts/laptop.mjs).
pub fn names(dir: &Path, all: &BTreeMap<String, String>) -> std::io::Result<()> {
    std::fs::write(dir.join("names.json"), serde_json::json!(all).to_string())
}
/// Switched on or off, on this side for the desktop's overview, on its own for the laptop's (the owner, 2026-12-29: "a button to accept or reject jobs from the laptop
/// interface itself, kinda like a pause button"): what runs there goes on to its end.
pub fn switch(dir: &Path, on: bool, now: i64) -> std::io::Result<()> {
    super::turns::put_there(dir, OFF, !on, now)
}
/// What a job takes of the laptop's memory: beside any other; so many MB of its card, all of it where it was never measured; all of it (`draws` and `card`, `big` of scripts/laptop.mjs).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Takes {
    Little,
    Card(u32),
    Whole,
}
/// The laptop's card whole, MB, and what jobs there at once may take of it together (`CARD_MB` of scripts/laptopCard.mjs).
pub const CARD: u32 = 4096;
const TOGETHER: u32 = 3000;
impl Takes {
    /// Whether the card holds both (the owner, 2027-01-01: two light ones go together).
    pub fn beside(self, other: Takes) -> bool {
        !matches!((self, other), (Takes::Card(a), Takes::Card(b)) if a + b > TOGETHER)
    }
}
/// The same of a ticket; none, it cannot go there.
pub(super) fn takes(v: &Value) -> Option<Takes> {
    let card = v.get("card").and_then(Value::as_u64).map_or(CARD, |mb| mb.min(u64::from(CARD)) as u32);
    [("big", Takes::Whole), ("draws", Takes::Card(card)), ("far", Takes::Little)].into_iter().find(|(key, _)| yes(v, key)).map(|t| t.1)
}

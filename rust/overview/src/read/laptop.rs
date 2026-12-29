//! The laptop on the home network, a place of its own for the sessions' tests (docs/workflow/16-the-laptop.md): how it is reached is told in a file beside the
//! turns, never in the repository; whether it answers, and takes jobs, is asked here, beside the rest: one that sleeps takes seconds to say so.
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::Path;
use std::process::{Command, Stdio};
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use serde_json::Value;

use super::turns::Ticket;

/// As scripts/laptop.mjs has them.
const TOLD: &str = "laptop.json";
const OFF: &str = "laptop-off.json";
/// How often it is asked, how long it is waited for, ms; so many times without an answer, it is away: one is lost on a Wi-Fi now and then.
const EVERY: i64 = 15_000;
const WAITS: u64 = 1500;
const MISSED: u32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Link {
    /// Asked for the first time.
    #[default]
    Asked,
    /// The owner has switched it off, here.
    Off,
    /// It answers, and its owner lets no job in, by its own overview.
    Refuses,
    /// It does not answer; since when, where it did before.
    Away(Option<i64>),
    Here,
}
/// That place: how it is, and the job it does.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Laptop {
    pub link: Link,
    pub job: Option<Ticket>,
}

/// What it says, asked once.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Said {
    Nothing,
    Yes,
    /// It is there, and takes no job.
    No,
}
/// Whether it answers, kept from one look to the next.
#[derive(Default)]
pub struct Asking {
    link: Link,
    missed: u32,
    at: i64,
    said: Option<Receiver<Said>>,
}
impl Asking {
    /// How it is; none, no such place.
    pub fn look(&mut self, dir: &Path, now: i64) -> Option<Link> {
        let told: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(TOLD)).ok()?).ok()?;
        let word = |k: &str| told.get(k).and_then(Value::as_str).map(str::to_string);
        let door = Door {
            address: word("address")?,
            port: told.get("port").and_then(Value::as_u64).and_then(|p| u16::try_from(p).ok()).unwrap_or(22),
            asked: word("host").zip(word("folder")).map(|(host, folder)| (word("config"), host, folder)),
        };
        if dir.join(OFF).exists() {
            *self = Asking { link: Link::Off, ..Asking::default() };
            return Some(Link::Off);
        }
        match self.said.as_ref().map(Receiver::try_recv) {
            Some(Err(TryRecvError::Empty)) => {}
            Some(said) => {
                self.said = None;
                self.answered(said.unwrap_or(Said::Nothing), now);
            }
            None => {}
        }
        if self.said.is_none() && (self.at == 0 || now - self.at >= EVERY) {
            self.at = now;
            let (say, said) = channel();
            self.said = Some(said);
            std::thread::spawn(move || say.send(answers(&door)).ok());
        }
        if self.link == Link::Off {
            self.link = Link::Asked;
        }
        Some(self.link)
    }
    pub fn answered(&mut self, said: Said, now: i64) -> Link {
        self.missed = if said == Said::Nothing { self.missed + 1 } else { 0 };
        self.link = match self.link {
            _ if said == Said::Yes => Link::Here,
            _ if said == Said::No => Link::Refuses,
            Link::Here | Link::Refuses if self.missed < MISSED => self.link,
            Link::Here | Link::Refuses => Link::Away(Some(now)),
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
fn answers(door: &Door) -> Said {
    let open = |a: SocketAddr| TcpStream::connect_timeout(&a, Duration::from_millis(WAITS)).is_ok();
    if !(door.address.as_str(), door.port).to_socket_addrs().is_ok_and(|mut all| all.any(open)) {
        return Said::Nothing;
    }
    let Some((config, host, folder)) = &door.asked else { return Said::Yes };
    let mut c = Command::new("C:/Windows/System32/OpenSSH/ssh.exe");
    c.args(config.iter().flat_map(|f| ["-F", f.as_str()])).arg(host).arg(format!("if exist {}\\turns\\{OFF} (echo no) else (echo yes)", folder.replace('/', "\\")));
    c.stdin(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, super::git::QUIETLY);
    match c.output() {
        Ok(o) if o.status.success() => {
            if String::from_utf8_lossy(&o.stdout).trim() == "no" {
                Said::No
            } else {
                Said::Yes
            }
        }
        _ => Said::Nothing,
    }
}

/// Switched on or off, on this side for the desktop's overview, on its own for the laptop's (the owner, 2026-12-29: "a button to accept or reject jobs from the laptop
/// interface itself, kinda like a pause button"): what runs there goes on to its end.
pub fn switch(dir: &Path, on: bool, now: i64) -> std::io::Result<()> {
    super::turns::put_there(dir, OFF, !on, now)
}

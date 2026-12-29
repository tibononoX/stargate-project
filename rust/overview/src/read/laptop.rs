//! The laptop on the home network, a place of its own for the sessions' tests (docs/workflow/16-the-laptop.md): how it is reached is told in a file beside the
//! turns, never in the repository; whether it answers is asked here, by a connection opened and shut at once, beside the rest: one that sleeps takes seconds to say so.
use std::net::{SocketAddr, TcpStream, ToSocketAddrs};
use std::path::Path;
use std::sync::mpsc::{Receiver, TryRecvError, channel};
use std::time::Duration;

use serde_json::Value;

use super::turns::Ticket;

/// As scripts/laptop.mjs has them.
const TOLD: &str = "laptop.json";
const OFF: &str = "laptop-off.json";
/// How often it is asked, how long it is waited for, ms; so many times without an answer, it is away: one is lost on a Wi-Fi now and then.
const EVERY: i64 = 10_000;
const WAITS: u64 = 1500;
const MISSED: u32 = 2;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Link {
    /// Asked for the first time.
    #[default]
    Asked,
    /// The owner has switched it off, here.
    Off,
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

/// Whether it answers, kept from one look to the next.
#[derive(Default)]
pub struct Asking {
    link: Link,
    missed: u32,
    at: i64,
    said: Option<Receiver<bool>>,
}
impl Asking {
    /// How it is; none, no such place.
    pub fn look(&mut self, dir: &Path, now: i64) -> Option<Link> {
        let told: Value = serde_json::from_str(&std::fs::read_to_string(dir.join(TOLD)).ok()?).ok()?;
        let door = (told.get("address")?.as_str()?.to_string(), told.get("port").and_then(Value::as_u64).and_then(|p| u16::try_from(p).ok()).unwrap_or(22));
        if dir.join(OFF).exists() {
            *self = Asking { link: Link::Off, ..Asking::default() };
            return Some(Link::Off);
        }
        match self.said.as_ref().map(Receiver::try_recv) {
            Some(Err(TryRecvError::Empty)) => {}
            Some(said) => {
                self.said = None;
                self.answered(said == Ok(true), now);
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
    pub fn answered(&mut self, yes: bool, now: i64) -> Link {
        self.missed = if yes { 0 } else { self.missed + 1 };
        self.link = match self.link {
            _ if yes => Link::Here,
            Link::Here if self.missed < MISSED => Link::Here,
            Link::Here => Link::Away(Some(now)),
            Link::Away(since) => Link::Away(since),
            Link::Asked | Link::Off => Link::Away(None),
        };
        self.link
    }
}
fn answers(door: &(String, u16)) -> bool {
    let Ok(mut all) = (door.0.as_str(), door.1).to_socket_addrs() else { return false };
    all.any(|a: SocketAddr| TcpStream::connect_timeout(&a, Duration::from_millis(WAITS)).is_ok())
}

/// Switched on or off: what runs there goes on to its end.
pub fn switch(dir: &Path, on: bool, now: i64) -> std::io::Result<()> {
    super::turns::put_there(dir, OFF, !on, now)
}

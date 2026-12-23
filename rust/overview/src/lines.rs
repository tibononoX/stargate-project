//! What another program is told, a line of JSON on its standard output each time something changed: the owner's page on their phone, by its copy
//! installed on this computer (docs/systems/the-overview.md). What leaves the computer is cleaned here: no path, no address. Its times are moments, never
//! "3 min ago", so that nothing is said again while nothing happens.
use std::io::{Read, Write};
use std::sync::mpsc::{RecvTimeoutError, channel};
use std::time::Duration;

use serde_json::{Value, json};

use crate::clock::now;
use crate::read::place::Place;
use crate::read::turns::{self, Ticket, Turns, plain};

const BEAT: Duration = Duration::from_secs(2);

/// Words as they may leave the computer: one that holds a path or an address is left out.
pub fn clean(text: &str) -> String {
    let bars = |w: &str| w.contains(":/") || w.contains(":\\") || w.contains('\\') || w.contains('@') || w.starts_with('/') || w.matches('/').count() > 1;
    text.split_whitespace().map(|w| if bars(w) { "…" } else { w }).collect::<Vec<_>>().join(" ")
}

/// The turns: who has one and since when, who waits, in the order they are to start.
pub fn turns(t: &Turns) -> Value {
    let of = |all: &[Ticket]| -> Value {
        all.iter().map(|t| json!({ "who": clean(&t.who), "what": clean(&plain(t)), "timing": t.timing, "since": t.started.unwrap_or(t.asked) })).collect()
    };
    json!({ "running": of(&t.running), "next": of(&t.next) })
}

/// Tells until nobody listens: its input is closed, or its output.
pub fn run(place: &Place) {
    let (gone, closed) = channel::<()>();
    std::thread::spawn(move || {
        let _held = gone;
        let _ = std::io::stdin().read_to_end(&mut Vec::new());
    });
    let (mut reading, mut last) = (turns::Reading::default(), Value::Null);
    loop {
        let at = now();
        let new = turns(&reading.read(&place.turns, at));
        if new != last {
            let mut out = std::io::stdout().lock();
            if writeln!(out, "{}", json!({ "at": at, "turns": new })).and_then(|()| out.flush()).is_err() {
                return;
            }
            last = new;
        }
        if closed.recv_timeout(BEAT) == Err(RecvTimeoutError::Disconnected) {
            return;
        }
    }
}

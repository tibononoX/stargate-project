//! The place of a third turn: shut or open, and by what (the owner, 2026-12-24: "show if it's locked/unavailable or not including concise text for its
//! conditions to become available"). The rules are the turns' script's own (scripts/turn.mjs, `room`; scripts/turnLoad.mjs, `roomy`, `takes`).
use crate::live::Live;
use crate::read::turns::{AT_ONCE, Done, FREE, FREE_GB, LATELY_MS, REST, Ticket, Turns, UNKNOWN, WITH_ROOM, building, compiles, plays};

/// What keeps it shut, or what the computer has to have for it, which changes every second: `told`.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum Third {
    /// Three run, or a timing that takes all of them (the owner, 2026-12-24: "make the timing card take the 3 slots"): there is no such place.
    #[default]
    Taken,
    Shut(&'static str),
    /// The mode's limit for the processor (`FREE`, none), what the next job takes of it, and those begun of late, each since when: percent.
    By { limit: i64, needs: i64, young: Vec<(i64, i64)> },
}
/// As it stands now.
#[derive(Clone, Debug, PartialEq)]
pub struct Told {
    pub open: bool,
    pub words: String,
}

/// What such a turn takes of the processor, percent: the middle one of its session's last five of that kind that had the computer to themselves, where three
/// are known, else of everybody's last forty; Windows and the owner's own programs left out.
pub fn takes(done: &[Done], t: &Ticket) -> i64 {
    let like = |own: bool, most: usize| {
        let of = done.iter().rev().filter(|d| d.ticket.kind == t.kind && !d.ticket.timing && (!own || d.ticket.who == t.who));
        let mut all: Vec<i64> = of.filter_map(|d| d.load.as_ref()?.alone).take(most).collect();
        all.sort_unstable();
        all
    };
    let own = like(true, 5);
    let all = if own.len() >= 3 { own } else { like(false, 40) };
    all.get(all.len() / 2).map_or(UNKNOWN, |n| (n - REST).max(5))
}

/// Whether nothing starts before the timing that is first in line, not even where a turn is free.
pub fn timing_next(turns: &Turns) -> bool {
    turns.mode.timings() && turns.gather.is_none() && turns.next.first().is_some_and(|t| t.timing && !t.play && !t.rests() && t.copies.is_empty())
}

pub fn third(turns: &Turns) -> Third {
    let (running, next) = (&turns.running, &turns.next);
    let game = |t: &&Ticket| plays(t) && !t.play;
    let full = running.iter().filter(game).count() >= turns.mode.games();
    let building = building(running);
    let held = |t: &Ticket| [full && plays(t), building && compiles(t) && t.put.is_none() && !t.first];
    let mut waits = next.iter().filter(|t| !t.timing);
    let may = waits.clone().find(|t| held(t) == [false; 2]);
    if running.len() >= WITH_ROOM || running.iter().any(|t| t.timing) {
        Third::Taken
    } else if next.iter().any(|t| t.play) {
        Third::Shut("your own game goes alone")
    } else if turns.paused.is_some() {
        Third::Shut("paused")
    } else if turns.mode.third() == 0 {
        Third::Shut("two at most in Slower")
    } else if timing_next(turns) {
        Third::Shut("a timing is next, alone")
    } else if running.len() < AT_ONCE {
        Third::Shut("opens once two run")
    } else if may.is_none() && waits.clone().next().is_some() {
        Third::Shut(if waits.clone().all(|t| held(t)[0]) {
            "two run the game already, only games wait"
        } else if waits.all(|t| held(t)[1]) {
            "two build already, only builds wait"
        } else {
            "only builds and games wait, as many run as may"
        })
    } else {
        let young = running.iter().map(|t| (t.started.unwrap_or(0), takes(&turns.done, t))).collect();
        Third::By { limit: turns.mode.third(), needs: may.map_or(UNKNOWN, |t| takes(&turns.done, t)), young }
    }
}

impl Third {
    /// In words, with the computer as it is; none, where three run.
    pub fn told(&self, live: &Live, now: i64) -> Option<Told> {
        let shut = |words: String| Some(Told { open: false, words });
        let (limit, needs, young) = match self {
            Third::Taken => return None,
            Third::Shut(why) => return shut((*why).into()),
            Third::By { limit, needs, young } => (limit, needs, young),
        };
        let late: Vec<f32> = live.points.iter().filter(|p| now - p.at <= LATELY_MS).map(|p| p.processor).collect();
        if late.is_empty() {
            return shut("the computer is being read".into());
        }
        let busy = (100.0 * late.iter().sum::<f32>() / late.len() as f32).round() as i64;
        let under = limit - needs - young.iter().filter(|(since, _)| now - since < LATELY_MS).map(|y| y.1).sum::<i64>();
        let free = live.memory[1] - live.memory[0];
        if free < FREE_GB {
            shut(format!("{free:.0} GB of memory free, opens from {FREE_GB:.0}"))
        } else if *limit == FREE {
            Some(Told { open: true, words: format!("{free:.0} GB of memory free, shuts under {FREE_GB:.0}") })
        } else if under <= 0 {
            shut("the last job has just begun".into())
        } else if under >= 100 {
            Some(Told { open: true, words: format!("processor at {busy} %, room for one more") })
        } else if busy > under {
            shut(format!("processor at {busy} %, opens under {under} %"))
        } else {
            Some(Told { open: true, words: format!("processor at {busy} %, shuts over {under} %") })
        }
    }
}

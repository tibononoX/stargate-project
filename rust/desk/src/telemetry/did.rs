//! What the player does, for a run's log: how things stand looked at twice a second and told where they are no longer as they were. One place for all of it,
//! so that no system has to say what it does. Never what was typed, nor which key was pressed: "a place marked".
use rules::gate::{Direction, GatePhase};
use sim::craft::{Craft, ShipId};
use sim::rig::View;
use sim::seated::{flies_from, pilot_of};
use ui::settings::Through;
use world::worlds::Which;

use crate::flown::Flown;
use crate::loading::called;

/// So many a minute, the others counted.
const MOST: u32 = 60;

/// What one does.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Doing {
    #[default]
    Foot,
    Aboard(Craft),
    /// In a seat of it, by its number.
    Sat(Craft, usize),
    /// Between two gates, for so long, s.
    Wormhole,
    /// The camera let go of the body.
    Free,
}
/// The ship at hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ship {
    pub id: ShipId,
    pub on: bool,
    pub flies: bool,
    pub orbits: bool,
    pub touching: bool,
    /// All it struck hard, summed, m/s (`Stops::blows`).
    pub blows: f64,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Gate {
    pub phase: GatePhase,
    /// Dialled from here.
    pub ours: bool,
    /// Where it leads, once open.
    pub to: Option<String>,
}
/// Whether the player looks at the game.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Looks {
    #[default]
    Here,
    Elsewhere,
    /// Its window put away.
    Away,
}
/// How things stand.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Seen {
    pub world: Option<Which>,
    pub doing: Doing,
    pub ship: Option<Ship>,
    pub gate: Option<Gate>,
    pub open: Option<ui::Shown>,
    pub book: bool,
    pub view: Option<View>,
    /// Sat in a ship, seen from outside it.
    pub outside: bool,
    pub looks: Looks,
    /// The places marked (none: their file is being read), and whether one goes to one.
    pub marks: Option<usize>,
    pub goes: bool,
    /// Whether it is heard, and through what; none: a run without sound.
    pub heard: Option<(bool, Through)>,
    /// How many shaders are being made, no world being opened.
    pub shaders: usize,
    /// Which of the player's files could not be written: the settings, the places, the ships.
    pub unkept: [bool; 3],
    /// The last ride through the gate: how long it took in all, s.
    pub ride: Option<f64>,
}
impl Seen {
    /// What a world has of it; the rest is the window's to say.
    pub fn of(f: &Flown) -> Seen {
        let craft = f.craft();
        let sat = f.boarding.as_ref().and_then(|b| b.sitting.as_ref()).map(|s| s.place);
        let doing = match () {
            () if f.trip.going() => Doing::Wormhole,
            () if f.seated || sat.is_some() => Doing::Sat(craft, sat.unwrap_or_else(|| pilot_of(craft))),
            () if !f.walks => Doing::Free,
            () if f.walking.is_aboard() => Doing::Aboard(craft),
            () => Doing::Foot,
        };
        let ship = f.ship.as_ref().map(|p| {
            let b = &p.flying.ship;
            Ship { id: p.id, on: b.on, flies: b.flies, orbits: p.flying.orbits, touching: b.touching, blows: p.stops.blows }
        });
        let gate = f.gated.as_ref().and_then(|g| g.dialled.as_ref()).and_then(|d| {
            let g = d.machine.gate(d.here)?;
            Some(Gate { phase: g.phase, ours: g.direction != Some(Direction::Inbound), to: d.leads().map(|l| called(Which::gate(l.seed))) })
        });
        Seen {
            world: Some(f.over.place().mapped.facts.which),
            doing,
            ship,
            gate,
            book: f.gated.as_ref().is_some_and(|g| g.hand.book() != sim::dhd_use::Book::Shut),
            view: f.walks.then_some(f.walking.view),
            outside: f.chased.is_some(),
            marks: f.placed.many(),
            goes: f.placed.marks.to.is_some(),
            unkept: [false, f.placed.unkept, f.fleet.unkept()],
            ride: f.trip.rode.map(|r| r[0]),
            ..Seen::default()
        }
    }
}

/// `the jumper`.
fn ship(c: Craft) -> &'static str {
    c.spec().name
}
fn doing(d: Doing) -> String {
    match d {
        Doing::Foot => "on foot".into(),
        Doing::Aboard(c) => format!("aboard {}", ship(c)),
        Doing::Sat(c, k) if k == pilot_of(c) => format!("in the pilot's seat of {}", ship(c)),
        Doing::Sat(c, k) if flies_from(c, k) => format!("in the co-pilot's seat of {}", ship(c)),
        Doing::Sat(c, _) => format!("in a seat of {}", ship(c)),
        Doing::Wormhole => "into the gate".into(),
        Doing::Free => "the camera let go".into(),
    }
}
fn screen(s: ui::Shown) -> String {
    match s {
        ui::Shown::Paused => "the menu".into(),
        ui::Shown::Encyclopedia => "the encyclopedia".into(),
        ui::Shown::Options(p) => format!("the options, {}", p.name()),
        ui::Shown::Map(l) => format!("the map, {}", l.name()),
    }
}
/// What the gate did, from one state to the next; none: nothing to tell.
fn gate(was: Option<&Gate>, now: &Gate) -> Option<String> {
    let through = |p: GatePhase| matches!(p, GatePhase::Opening | GatePhase::Open);
    let (before, after) = (was.map_or(GatePhase::Idle, |g| g.phase), now.phase);
    let led = |g: &Gate| g.to.as_ref().map_or(String::new(), |to| format!(" to {to}"));
    match (before, after) {
        (b, a) if b == a => (now.to.is_some() && through(a) && was.is_some_and(|w| w.to.is_none())).then(|| format!("the gate leads{}", led(now))),
        (_, GatePhase::Failed) => Some("the dial failed".into()),
        (b, a) if through(a) => (!through(b)).then(|| if now.ours { format!("the gate opened{}", led(now)) } else { "the gate opened from elsewhere".into() }),
        (b, _) if through(b) => Some("the gate shut".into()),
        (GatePhase::Failed, GatePhase::Idle) => None,
        (GatePhase::Idle, _) => Some(if now.ours { "a dial begun" } else { "another gate dials here" }.into()),
        (_, GatePhase::Idle) => Some("the dial given up".into()),
        _ => None,
    }
}
/// What was done between the two, in the order one would tell it.
fn between(was: &Seen, now: &Seen) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let world = |w: &Seen| w.world.map_or("no world".into(), called);
    // (Under the tunnel it is another world already: told as one comes out of it.)
    if was.doing == Doing::Wormhole && now.doing != Doing::Wormhole {
        out.push(format!("out of the gate, on {}{}", world(now), now.ride.map_or(String::new(), |s| format!(", {s:.0} s later"))));
    } else if now.doing != Doing::Wormhole && was.world != now.world {
        out.push(if matches!(now.doing, Doing::Sat(..) | Doing::Aboard(_)) && was.doing == now.doing { format!("flown to {}", world(now)) } else { format!("on {}", world(now)) });
    }
    if was.doing != now.doing && was.doing != Doing::Wormhole {
        out.push(doing(now.doing));
    }
    if let (Some(a), Some(b)) = (was.ship.filter(|a| now.ship.is_some_and(|b| a.id == b.id)), now.ship) {
        let changes = [
            (a.on != b.on, if b.on { "its engine on" } else { "its engine off" }),
            (a.touching != b.touching && b.on, if b.touching { "landed" } else { "taken off" }),
            (a.flies != b.flies && b.on, if b.flies { "flight mode" } else { "hover mode" }),
            (a.orbits != b.orbits && b.on, if b.orbits { "orbit mode" } else { "out of orbit mode" }),
        ];
        out.extend(changes.iter().filter(|c| c.0).map(|c| c.1.to_string()));
        if b.blows > a.blows {
            out.push(format!("struck something, {:.0} m/s", b.blows - a.blows));
        }
    }
    if let Some(g) = now.gate.as_ref().filter(|_| was.world == now.world) {
        out.extend(gate(was.gate.as_ref(), g));
    }
    if was.open != now.open {
        out.push(now.open.map_or("back to the game".into(), |s| format!("opened {}", screen(s))));
    }
    if was.view != now.view && was.view.is_some() && let Some(v) = now.view {
        out.push(format!("the view: {}", ["near", "in the middle", "far", "through one's eyes"][v as usize]));
    }
    let marked = was.marks.zip(now.marks).map_or(core::cmp::Ordering::Equal, |(a, b)| b.cmp(&a));
    let changes = [
        (was.book != now.book, if now.book { "opened the address book" } else { "shut the address book" }),
        (was.outside != now.outside && matches!(now.doing, Doing::Sat(..)), if now.outside { "the ship seen from outside" } else { "seen from the seat" }),
        (marked.is_gt(), "a place marked"),
        (marked.is_lt(), "a mark taken away"),
        (!was.goes && now.goes, "a place set to go to"),
        (was.shaders > 0 && now.shaders == 0, "its shaders made"),
    ];
    out.extend(changes.iter().filter(|c| c.0).map(|c| c.1.to_string()));
    if was.shaders == 0 && now.shaders > 0 {
        out.push(format!("{} shaders made as one plays", now.shaders));
    }
    if was.looks != now.looks {
        out.push(match now.looks { Looks::Here => "back at the game", Looks::Elsewhere => "another window looked at", Looks::Away => "its window put away" }.into());
    }
    out.extend(wrong(was, now));
    out
}
/// What went wrong between the two, that nothing else says.
fn wrong(was: &Seen, now: &Seen) -> Vec<String> {
    let mut out = Vec::new();
    let plays = |s: &Seen| s.heard.map(|h| h.0);
    if plays(was) != plays(now) && plays(now).is_some() {
        out.push(if plays(now) == Some(true) { "its sound is back" } else { "no sound: nothing plays it" }.into());
    }
    for (k, what) in ["the settings", "the places", "the ships"].iter().enumerate() {
        if now.unkept[k] && !was.unkept[k] {
            out.push(format!("{what} could not be written"));
        }
    }
    out
}

/// What was last seen, and how many were told in this minute.
#[derive(Default)]
pub struct Did {
    was: Option<Seen>,
    minute: (u64, u32),
    more: u32,
}
impl Did {
    /// How things stand at a second of the run: what was done since it was last asked.
    pub fn looked(&mut self, now: Seen, t: f64) -> Vec<String> {
        let mut all = match &self.was {
            Some(was) if *was == now => Vec::new(),
            Some(was) => between(was, &now),
            None => {
                let heard = Seen { heard: now.heard.map(|h| (true, h.1)), ..Seen::default() };
                [vec![format!("begun on {}, {}", now.world.map_or("no world".into(), called), doing(now.doing))], wrong(&heard, &now)].concat()
            }
        };
        self.was = Some(now);
        let minute = (t / 60.0) as u64;
        if self.minute.0 != minute {
            self.minute = (minute, 0);
            if self.more > 0 {
                all.insert(0, format!("{} more things in the minute before", std::mem::take(&mut self.more)));
            }
        }
        let room = (MOST - self.minute.1.min(MOST)) as usize;
        self.more += all.len().saturating_sub(room) as u32;
        all.truncate(room);
        self.minute.1 += all.len() as u32;
        all
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn seen(f: impl FnOnce(&mut Seen)) -> Seen {
        let mut s = Seen { world: Some(Which::gate(3000)), heard: Some((true, Through::Stereo)), view: Some(View::Far), ..Seen::default() };
        f(&mut s);
        s
    }
    fn ship_as(on: bool, touching: bool, blows: f64) -> Option<Ship> {
        Some(Ship { id: ShipId { home: 3000, craft: Craft::Jumper, nth: 1 }, on, flies: false, orbits: false, touching, blows })
    }

    #[test]
    fn what_one_does_is_told_as_it_changes_and_no_more() {
        let gate = |phase, to: Option<&str>| Some(Gate { phase, ours: true, to: to.map(String::from) });
        let sat = Doing::Sat(Craft::Jumper, pilot_of(Craft::Jumper));
        let there = Which::gate(12);
        let steps = [
            seen(|_| ()),
            seen(|_| ()),
            seen(|s| s.gate = gate(GatePhase::Dialing, None)),
            seen(|s| s.gate = gate(GatePhase::Encoding, None)),
            seen(|s| s.gate = gate(GatePhase::Open, Some("there"))),
            seen(|s| (s.gate, s.doing) = (gate(GatePhase::Open, Some("there")), Doing::Wormhole)),
            seen(|s| (s.world, s.doing) = (Some(there), Doing::Wormhole)),
            seen(|s| (s.world, s.ride) = (Some(there), Some(21.4))),
            seen(|s| (s.world, s.ride, s.doing, s.ship) = (Some(there), Some(21.4), sat, ship_as(false, true, 0.0))),
            seen(|s| (s.world, s.ride, s.doing, s.ship) = (Some(there), Some(21.4), sat, ship_as(true, false, 0.0))),
            seen(|s| (s.world, s.ride, s.doing, s.ship) = (Some(there), Some(21.4), sat, ship_as(true, false, 12.0))),
            seen(|s| (s.world, s.ride, s.doing, s.ship, s.open) = (Some(there), Some(21.4), sat, ship_as(true, false, 12.0), Some(ui::Shown::Paused))),
        ];
        let mut d = Did::default();
        let told: Vec<String> = steps.into_iter().enumerate().flat_map(|(k, s)| d.looked(s, k as f64)).collect();
        let name = |w: Which| called(w);
        let the = ship(Craft::Jumper);
        assert_eq!(
            told,
            [
                format!("begun on {}, on foot", name(Which::gate(3000))),
                "a dial begun".into(),
                "the gate opened to there".into(),
                "into the gate".into(),
                format!("out of the gate, on {}, 21 s later", name(there)),
                format!("in the pilot's seat of {the}"),
                "its engine on".into(),
                "taken off".into(),
                "struck something, 12 m/s".into(),
                "opened the menu".into(),
            ]
        );
    }

    #[test]
    fn what_goes_wrong_is_told_from_the_start() {
        let mut d = Did::default();
        let first = d.looked(seen(|s| (s.heard, s.unkept) = (Some((false, Through::Auto)), [true, false, false])), 0.0);
        assert_eq!(first[1..], ["no sound: nothing plays it", "the settings could not be written"]);
        assert_eq!(d.looked(seen(|s| s.unkept = [true, false, false]), 1.0), ["its sound is back"]);
    }

    #[test]
    fn no_more_than_so_many_a_minute() {
        let mut d = Did::default();
        let mut told = 0;
        for k in 0..100 {
            told += d.looked(seen(|s| s.marks = Some(k)), f64::from(k as u32) / 2.0).len();
        }
        assert_eq!(told, MOST as usize);
        assert_eq!(d.looked(seen(|s| s.marks = Some(100)), 60.0), ["40 more things in the minute before", "a place marked"]);
    }
}

//! A moment of the game kept and put back in the same run (`keep "aboard"`, `back "aboard"`; docs/ascended-editor-plan/13-driving-better.md, DG9): ten tries of one thing need
//! the way there once. Kept: one's place and look, on foot, in a seat or flying; every ship, what is open in it, its air, what is set of it; what the gate has dialled; the
//! clock and the weather. Not kept: the menus, what the HUD shows, the tracks on the ground.
use std::task::Poll;

use base::jobs::Pool;
use sim::aboard::groups::Set;
use sim::aboard::power::Power;
use sim::craft::ShipId;
use sim::flying::Flying;
use world::moment::{At, Chart, When};
use world::worlds::Which;

use crate::berths::Berth;
use crate::boarding::{Boarding, Inside};
use crate::fleet::Left;
use crate::flown::Flown;
use crate::piloting::Piloting;

/// Put back there, its ground is waited for so many frames at the most; once it is read, its gate so many.
const LANDS: u32 = 3600;
const GATE: u32 = 600;
/// So high over the sea, m, no ground is read: a few frames, and it is there.
const NO_GROUND: (f64, u32) = (60_000.0, 90);

struct Ship {
    id: ShipId,
    way: ([f64; 3], Chart),
    flying: Flying,
    set: Set,
    inside: Option<(Box<dyn Inside>, sim::airs::Held)>,
    power: Power,
    head: bool,
}
/// A moment, by its name.
struct Kept {
    name: String,
    which: Which,
    at: At,
    high: f64,
    charts: (Chart, Chart),
    /// The one at hand first.
    ships: Vec<Ship>,
    hand: bool,
    away: Vec<(Which, Left)>,
    /// The place one sits in, and from how far outside one sees it.
    seat: Option<usize>,
    chased: Option<f64>,
    throttle: f64,
    walks: Option<crate::walking::Stands>,
    kit: sim::kit::Kit,
    gate: Option<crate::dialled::Dialled>,
    when: When,
    pace: crate::clocked::Pace,
    clouds: bool,
}
/// All those of a run; how far the one asked back has come.
#[derive(Default)]
pub struct Moments {
    all: Vec<Kept>,
    frames: u32,
    placed: bool,
}

impl Ship {
    fn of(p: &Piloting, boarding: Option<&Boarding>, power: Power, head: bool) -> Ship {
        Ship { id: p.id, way: (p.up, p.chart), flying: p.flying.clone(), set: p.switches.set, inside: boarding.map(|b| (b.inside.copied(), b.airs)), power, head }
    }
    /// It again, as it was, on the chart there is now.
    fn again(&self, f: &mut Flown) -> Berth {
        let (r, chart) = (f.over.radius(), f.over.under.chart);
        let mut p = Piloting::parked((self.id, f.fleet.by(self.id.craft)), &self.way.1, r, &mut |_, _| 0.0).set(self.set);
        (p.up, p.chart, p.flying) = (self.way.0, self.way.1, self.flying.clone());
        p.rechart(&chart, r);
        let boarding = self.inside.as_ref().map(|(inside, airs)| {
            let mut b = Boarding::with(inside.copied());
            b.airs = *airs;
            b
        });
        Berth::kept(p, boarding, self.power, self.head)
    }
}

impl Moments {
    /// Kept by that name, in place of the one that was.
    pub fn keeps(&mut self, f: &Flown, name: &str) -> Result<String, String> {
        if f.trip.going() || f.crossing.within || f.crossing.aboard {
            return Err("one is on the way through the gate: keep it before, or once out".into());
        }
        if f.loading().is_some() {
            return Err("its world is not open yet: wait settled first".into());
        }
        let hand = f.ship.as_ref().map(|p| Ship::of(p, f.boarding.as_ref(), f.power, f.torch.head));
        let kept = Kept {
            name: name.into(),
            which: f.over.place().mapped.facts.which,
            at: f.at,
            high: f.high(),
            charts: (f.over.under.chart, f.over.under.grass),
            hand: hand.is_some(),
            ships: hand.into_iter().chain(f.berths.all.iter().map(|b| b.keeps(Ship::of))).collect(),
            away: f.fleet.away().copied().collect(),
            seat: f.boarding.as_ref().and_then(|b| b.sitting.as_ref()).filter(|_| f.seated).map(|s| s.place),
            chased: f.chased.as_ref().map(|_| f.outside_far.0),
            throttle: f.controls.throttle(),
            walks: f.walks.then(|| f.walking.stands()),
            kit: f.kit,
            gate: f.gated.as_ref().and_then(|g| g.dialled.clone()),
            when: f.when,
            pace: f.pace(),
            clouds: f.clouded.on,
        };
        self.all.retain(|k| k.name != name);
        self.all.push(kept);
        Ok(String::new())
    }
    /// A frame of that one put back: its world opened if it is another, its ground waited for with the eye there, then all of it at once.
    pub fn back(&mut self, f: &mut Flown, pool: &Pool, name: &str, first: bool) -> Poll<Result<String, String>> {
        let Some(k) = self.all.iter().find(|k| k.name == name) else {
            let names: Vec<String> = self.all.iter().map(|k| format!("\"{}\"", k.name)).collect();
            let kept = if names.is_empty() { "nothing was".into() } else { names.join(", ") };
            return Poll::Ready(Err(format!("no moment \"{name}\" kept in this run: {kept}")));
        };
        if first {
            if f.trip.going() || f.crossing.within || f.crossing.aboard {
                return Poll::Ready(Err("one is on the way through the gate: wait till one is out".into()));
            }
            (self.frames, self.placed) = (0, false);
            if f.over.place().mapped.facts.which != k.which && !f.open(k.which, None, pool) {
                return Poll::Ready(Err("no room for its world now".into()));
            }
        }
        if f.loading().is_some() {
            return Poll::Pending;
        }
        self.frames += 1;
        if !self.placed {
            (self.placed, self.frames) = (true, 0);
            k.eye(f);
            return Poll::Pending;
        }
        match f.landing {
            Some(_) if k.high >= NO_GROUND.0 && self.frames > NO_GROUND.1 => {}
            Some(_) if self.frames > LANDS => return Poll::Ready(Err("its ground there was never read".into())),
            Some(_) => return Poll::Pending,
            None => {}
        }
        // (Its gate is made as it is first seen.)
        if k.gate.is_some() && f.gated.is_none() && self.frames < GATE {
            return Poll::Pending;
        }
        k.put(f);
        Poll::Ready(Ok(String::new()))
    }
}
impl Kept {
    /// The eye there, flying, no ship on its way.
    fn eye(&self, f: &mut Flown) {
        super::be::up(f);
        if f.walks {
            f.walk();
        }
        f.at = self.at;
        f.landing = Some(self.high);
        f.over.follow(&mut f.at);
    }
    /// All of it, at once.
    fn put(&self, f: &mut Flown) {
        f.landing = None;
        f.at = self.at;
        (f.over.under.chart, f.over.under.grass) = self.charts;
        // The ships: those here then, and no other; those that were elsewhere, there.
        (f.ship, f.boarding, f.seated, f.chased) = (None, None, false, None);
        for (world, left) in &self.away {
            f.fleet.leaves(*world, *left);
        }
        let mut all = Vec::with_capacity(self.ships.len());
        for s in &self.ships {
            f.fleet.is_here(s.id);
            f.fleet.sets(s.id, s.set);
            all.push(s.again(f));
        }
        let hand = (self.hand && !all.is_empty()).then(|| all.remove(0));
        f.berths.only(all, self.which);
        if let Some(b) = hand {
            f.has_at_hand(b);
        }
        // Oneself.
        f.controls.let_go();
        f.controls.throttle_set(self.throttle);
        f.kit = self.kit;
        if self.walks.is_some() != f.walks {
            f.walk();
        }
        if let Some(stands) = self.walks {
            f.walking.stood();
            f.walking.stands_so(stands);
        }
        if let Some(place) = self.seat {
            crate::resume::sat_in(f, place);
            if let Some(far) = self.chased {
                f.seen_from(far);
            }
        }
        // The gate, then the clock its machine goes by.
        if let Some(g) = &mut f.gated {
            g.anew();
            g.dialled = self.gate.as_ref().map(crate::dialled::Dialled::again);
        }
        f.crossing = Default::default();
        f.when = self.when;
        // (The real moment has gone on since: from the one it was, as life goes.)
        f.paced(if self.pace == crate::clocked::Pace::Live { crate::clocked::Pace::Times(1.0) } else { self.pace });
        f.clouded.on = self.clouds;
    }
}

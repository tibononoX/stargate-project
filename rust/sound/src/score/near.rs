//! What the land near is heard by where it has voices of its own (`own`), beside today's sounds or in their place: what the wind blows through, by its cover; the
//! waters' banks as places along them (`banks`); what hides a sound. Tried by a tool, or saved by its owner: with none, each of these goes today's way.
use base::glam::Vec3;
use rules::environment::Season;

use super::{Hearing, How, LEAVES, RIVER, SEA, SURF, Ticket, named};
use crate::banks::{self, PLACES, SWELL, heavy};
use crate::beds::{self, Ring, Spread, Water};
use crate::blown::{self, Blown};
use crate::dsp::smooth;
use crate::flowing::{Flowing, Nature, Voice};
use crate::hides::{self, Thing, Veil};
use crate::made::{Drive, Gen, Leaves, River, Sea, Surf};
use crate::place::{Around, Way};
use crate::wind::Spot;

/// A place of a bank that sounds: its sound, what it was made as, where along its bank it goes (in the frame).
#[derive(Clone, Copy, Debug)]
pub(super) struct Banked {
    ticket: Ticket,
    of: (Voice, Nature),
    pub(super) to: Vec3,
}
/// Every place, and how much of the river's and the surf's wide sounds is left beside them, dB.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Waters {
    pub(super) places: [Option<Banked>; PLACES],
    less: [f32; 2],
    /// What the river's wide sound was made as; none: as today.
    bed: Option<Nature>,
}
/// How high over its ground a water sounds, m; higher than so many over it all, its banks are no more told apart.
const OVER: f32 = 0.6;
const HIGH: (f32, f32) = (30.0, 80.0);
/// m: a place farther than this from where it was has jumped to another water: it is begun there, not slid. How long a place takes to follow, s.
const LEAPS: f32 = 30.0;
const FOLLOWS: f32 = 0.5;

/// The plain things that stand near, where they were when last asked (in the frame).
pub(super) type Stands = [Option<Thing>; 12];

impl Hearing {
    /// What stands near, asked anew with the ring: the nearest dozen. None where nothing hides by its own numbers.
    pub(super) fn look_round(&mut self, around: &dyn Around) {
        self.stands = Stands::default();
        if self.own.veils(Veil::Things).is_none() {
            return;
        }
        let (all, here) = (&mut self.stands, self.here);
        around.things(&mut |t| {
            let far = |t: &Thing| t.middle().distance_squared(here);
            let t = t.moved(here);
            let last = all.iter_mut().max_by(|a, b| a.as_ref().map_or(f32::INFINITY, far).total_cmp(&b.as_ref().map_or(f32::INFINITY, far)));
            if let Some(last) = last.filter(|l| l.as_ref().is_none_or(|l| far(l) > far(&t))) {
                *last = Some(t);
            }
        });
    }
    /// A way with what hides it: the woods between, the things near, each where it has its numbers.
    pub(super) fn veiled(&self, at: Vec3, mut w: Way) -> Way {
        if let Some((r, n)) = self.ring.as_ref().zip(self.own.veils(Veil::Woods)) {
            hides::through(&mut w, hides::woods(r, at), &n);
        }
        let Some(things) = self.own.veils(Veil::Things) else { return w };
        let here = self.here;
        let (mut near, mut n) = ([Thing::Ball(Vec3::ZERO, 0.0); 12], 0);
        for t in self.stands.iter().flatten() {
            (near[n], n) = (t.moved(-here), n + 1);
        }
        hides::past(&mut w, at, &near[..n], &things, &self.air);
        w
    }
    /// What the wind blows through: today's one hiss, or, where it has them, its cover's own voice (one for all the land near, not yet each side's).
    pub(super) fn leaves(&mut self, r: &Ring, base: f32, season: Option<Season>) {
        let through = blown::most(r).map(|t| t.in_season(season)).filter(|t| self.own.voice(*t).is_some());
        if through != self.through {
            self.let_go(LEAVES);
        }
        self.through = through;
        let v = if through.is_some() { self.crowns } else { self.wind.speed };
        let much = |p: &beds::Patch| blown::at(p).filter(|_| through.is_some()).map_or(p.trees + 0.3 * p.grass, |t| t.1);
        let voice = through.and_then(|t| self.own.voice(t));
        let make = |seed| voice.map_or_else(|| Gen::Leaves(Leaves::new(seed, v, crate::RATE)), |n| Gen::Blown(Blown::new(n, seed, v, crate::RATE)));
        let db = base + self.spl("leaves") + 20.0 + 30.0 * v.max(0.5).log10();
        self.bed(LEAVES, beds::over_area(r, much, 60.0, 1.0), db, 0.0, make, Drive { a: v, ..Drive::default() });
    }
    /// The waters' wide sounds, `base` dB over their rows' levels in a wind of `v` m/s: the surf, the sea, the rivers; less where their banks have voices of their own.
    pub(super) fn waters(&mut self, r: &Ring, base: f32, v: f32) {
        let less = self.banks.less;
        let rough = heavy(v);
        // (A still water that laps by its own voice is no part of the surf's.)
        let surf = beds::heard(r, Spread::Line(if self.own.flows(Voice::Lap).is_some() { beds::shore } else { beds::breaks }));
        let db = base + less[1] + self.spl("surf") + 6.0 * (rough - 0.5);
        self.bed(SURF, surf, db, 0.0, |seed| Gen::Surf(Surf::new(seed, SWELL, rough)), Drive { a: rough, ..Drive::default() });
        let sea = beds::heard(r, Spread::Area(beds::shore, 300.0, 1.0));
        self.bed(SEA, sea, base + self.spl("sea"), 0.0, |seed| Gen::Sea(Sea::new(seed, SWELL, crate::RATE)), Drive::default());
        let flow = r.flow().unwrap_or(0.6);
        let far = self.own.flows(Voice::Brook);
        if far != self.banks.bed {
            self.let_go(RIVER);
        }
        self.banks.bed = far;
        let river = base + self.spl("river");
        match far {
            None => {
                let from = beds::heard(r, Spread::Line(beds::river));
                self.bed(RIVER, from, river, 0.0, |seed| Gen::River(River::new(seed, flow, crate::RATE)), Drive { a: flow, ..Drive::default() });
            }
            Some(n) => {
                let from = beds::along_line(r, |p| if matches!(p.water, Water::River(_)) { 1.0 } else { 0.0 });
                let db = river - 3.0 + banks::loud(flow) + less[0];
                let made = |seed| Gen::Flowing(Flowing::new((Voice::Brook, n), seed, flow, 0.0, crate::RATE).far());
                self.bed(RIVER, from, db, 0.0, made, Drive { a: flow, ..Drive::default() });
            }
        }
    }
    /// A wide sound let go, to be begun again as something else.
    fn let_go(&mut self, b: usize) {
        if self.beds_on[b] {
            self.beds_on[b] = false;
            self.send(crate::mixer::Order::BedStop(b));
        }
    }
    /// The waters' banks near, asked anew with the ring: each place's sound begun, moved on along its bank, let go. Only those whose water has a voice of its own.
    pub(super) fn along_banks(&mut self, around: &dyn Around, spot: &Spot) {
        let any = self.own.water.iter().any(Option::is_some) && self.air.carries() && !self.air.under_water && spot.high < HIGH.1;
        let Some(r) = self.ring.filter(|_| any) else {
            self.off_banks();
            return;
        };
        let near = banks::near(&r, spot.breeze, self.wind.from).only(|v| self.own.flows(v).is_some());
        let high = 20.0 * (1.0 - smooth(HIGH.0, HIGH.1, spot.high)).max(1e-3).log10();
        self.banks.less = near.beds;
        for (k, want) in near.wants.into_iter().enumerate() {
            let was = self.banks.places[k].take();
            let Some((w, n)) = want.and_then(|w| Some((w, self.own.flows(w.voice)?))) else {
                self.leave(was);
                continue;
            };
            let of = (w.voice, n);
            let down = around.ground(w.at.x, w.at.z).unwrap_or(-spot.high.max(0.0));
            let to = self.here + w.at + Vec3::Y * (down + OVER);
            let db = w.db + high;
            let goes_on = was.filter(|b| b.of == of && self.slots.iter().any(|s| s.ticket == b.ticket.0 && s.playing.is_some() && s.at.is_some_and(|at| at.distance(to) < LEAPS)));
            let ticket = if let Some(b) = goes_on {
                self.louder(b.ticket, db);
                self.drive(b.ticket, Drive { a: w.much, b: w.every, ..Drive::default() });
                b.ticket
            } else {
                self.leave(was);
                let (row, name) = match of.0 {
                    Voice::Brook => (0, "bank"),
                    Voice::Lap => (0, "lapping"),
                    _ => (SWELLS, "wash"),
                };
                let seed = self.nears.whole();
                let of_it = if row == 0 {
                    Flowing::new(of, seed, w.much, w.every, crate::RATE)
                } else {
                    Flowing::beach(of, (seed, row), w.much, w.every, self.now - f64::from(w.after), crate::RATE)
                };
                self.start(named(name), Some(to), db, Gen::Flowing(of_it), How::of(named(name), true))
            };
            self.banks.places[k] = Some(Banked { ticket, of, to });
        }
    }
    fn leave(&mut self, b: Option<Banked>) {
        if let Some(b) = b {
            self.stop(b.ticket);
        }
    }
    /// All of them let go.
    pub(super) fn off_banks(&mut self) {
        for k in 0..PLACES {
            let b = self.banks.places[k].take();
            self.leave(b);
        }
        self.banks.less = [0.0; 2];
    }
    /// Each place slid along its bank, as the ear walks by it.
    pub(super) fn follow_banks(&mut self, dt: f32) {
        let share = 1.0 - (-dt / FOLLOWS).exp();
        for b in self.banks.places.iter().flatten() {
            if let Some(s) = self.slots.iter_mut().find(|s| s.ticket == b.ticket.0) {
                s.at = s.at.map(|at| at + (b.to - at) * share);
            }
        }
    }
}
/// What tells one beach's waves from another's: all of one swell.
const SWELLS: u32 = 11;

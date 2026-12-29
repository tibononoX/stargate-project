//! What the land near is heard by where it has voices of its own (`own`), beside today's sounds or in their place: what the wind blows through, by its cover; the
//! waters' banks as places along them (`banks`); what hides a sound. The game has them all; without one, that thing is the plain wide sound.
use base::glam::Vec3;
use rules::environment::Season;

use super::{Hearing, How, LEAVES, RIVER, SEA, SURF, Ticket, named};
use crate::banks::{self, PLACES, SWELL, heavy};
use crate::beds::{self, Ring, Spread, Water};
use crate::blown::{self, Blown, Through};
use crate::dsp::smooth;
use crate::flowing::{Flowing, Nature, Voice};
use crate::hides::{self, Thing, Veil};
use crate::made::{Drive, Gen, Leaves, River, Sea, Surf};
use crate::mixer::STREAMS;
use crate::place::{Around, Way};
use crate::rapids::BROOK;
use crate::shore::{Open, Shore};
use crate::wind::{Spot, gust_at};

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

/// Where the leaves of a side are in the mean, m, as a gust goes over them.
const LEAVES_FAR: f32 = 22.0;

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
    /// What the wind blows through: on each side its cover's own voice, or, where it has none, one hiss. A gust goes by over it, first where the wind comes from.
    pub(super) fn leaves(&mut self, r: &Ring, base: f32, season: Option<Season>) {
        let voiced = |t: Through| self.own.voice(t).is_some();
        let sums = blown::by_sides(r, season);
        let through: [Option<Through>; STREAMS] = std::array::from_fn(|s| blown::speaks(&sums[s], self.through[s]).filter(|t| voiced(*t)));
        // (One changed is let come whole before it is changed again.)
        let through: [Option<Through>; STREAMS] =
            std::array::from_fn(|s| if self.beds_on[LEAVES] && self.now - self.turned[s] < f64::from(crate::mixer::OTHER_OVER) { self.through[s] } else { through[s] });
        // (Where some of them have a voice, it is by the crowns' wind.)
        let own = through.iter().any(Option::is_some);
        let v = if own { self.crowns } else { self.wind.speed };
        let much = |p: &beds::Patch| blown::at(p).filter(|t| voiced(t.0.in_season(season))).map_or(p.trees + 0.3 * p.grass, |(t, much)| blown::heard(t, much, p));
        let voices = through.map(|t| t.and_then(|t| self.own.voice(t)));
        let make = |s: usize, seed| voices[s].map_or_else(|| Gen::Leaves(Leaves::new(seed, v, crate::RATE)), |n| Gen::Blown(Blown::new(n, seed, v, crate::RATE)));
        // (Trees are over one; grass, reeds, sand, round one's feet.)
        let lift = 1.5 * r.here.trees / (r.here.trees + 0.3 * r.here.grass + 0.02) - 0.5;
        let from = beds::from_under(r, much, (60.0, 1.0), lift);
        for s in 0..STREAMS {
            if self.beds_on[LEAVES] && through[s] != self.through[s] {
                self.turned[s] = self.now;
                let seed = ((1000.0 * self.now) as u32).wrapping_add(7919 * s as u32);
                self.send(crate::mixer::Order::BedSide(LEAVES, s, make(s, seed)));
            }
        }
        self.through = through;
        let db = base + self.grove.less + self.spl("leaves") + 20.0 + 30.0 * v.max(0.5).log10();
        let drives =
            std::array::from_fn(|s| Drive { a: v, b: if own { gust_at(self.now, &self.wind, self.fronts, from.sides[s].0 * LEAVES_FAR) } else { 0.0 }, ..Drive::default() });
        self.bed(LEAVES, from, db, make, drives);
    }
    /// The waters' wide sounds, by the air and by how `high` one is (dB each, then m), in a wind of `v` m/s: the surf, the sea, the rivers; less where their banks have voices of their own.
    pub(super) fn waters(&mut self, r: &Ring, (air, ground, high): (f32, f32, f32), v: f32) {
        let base = air + ground;
        let less = self.banks.less;
        let rough = heavy(v);
        // (A still water that laps by its own voice is no part of the surf's.)
        let surf = beds::heard(r, Spread::Line(if self.own.flows(Voice::Lap).is_some() { beds::shore } else { beds::breaks }));
        // (From high over it, as far off as that: a line's, half its power at twice as far.)
        let far = surf.far.max(1.0);
        let over = 10.0 * (far / far.hypot((high - 1.7).max(0.0))).log10();
        let db = air + ground.min(over) + less[1] + self.spl("surf") + 6.0 * (rough - 0.5);
        // (Where a beach has a voice of its own, the shore beyond it and the open water have theirs, of the same swell.)
        let own = self.own.beaches();
        let now = self.now;
        let made = |_, seed| if own { Gen::Shore(Shore::new((seed, SWELLS), rough, SWELL, now, crate::RATE)) } else { Gen::Surf(Surf::new(seed, SWELL, rough)) };
        self.bed(SURF, surf, db, made, [Drive { a: rough, b: now.floor() as f32 + 1.0, ..Drive::default() }; STREAMS]);
        let sea = beds::heard(r, Spread::Area(beds::shore, 300.0, 1.0));
        let made = |_, seed| if own { Gen::Open(Open::new(seed, v, SWELL, crate::RATE)) } else { Gen::Sea(Sea::new(seed, SWELL, crate::RATE)) };
        // (Open water is nearly silent until the wind breaks its crests: its row's level is a gale's, and on a beach it is the waves that break one hears.)
        let still = if own { 20.0 * (v / GALE).clamp(0.12, 1.0).log10() } else { 0.0 };
        self.bed(SEA, sea, base + still + self.spl("sea"), made, [Drive { a: v, ..Drive::default() }; STREAMS]);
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
                self.bed(RIVER, from, river, |_, seed| Gen::River(River::new(seed, flow, crate::RATE)), [Drive { a: flow, ..Drive::default() }; STREAMS]);
            }
            Some(n) => {
                // (Each reach as loud as it runs; what of it is heard by its bank's places, that much less.)
                let share = |p: &beds::Patch, far: f32| match p.water {
                    Water::River(carries) => 10f32.powf(0.1 * (banks::louds(p.run, carries) + if far < banks::RIVERS.0 { less[0] } else { 0.0 })),
                    _ => 0.0,
                };
                let from = beds::along_line_by(r, share);
                let whites = beds::along_line_by(r, |p, far| share(p, far) * p.run.map_or(BROOK, |w| w.white()));
                let white = 10f32.powf(0.1 * (whites.db - from.db)).clamp(0.0, 1.0);
                let made = |_, seed| Gen::Flowing(Flowing::new((Voice::Brook, n), seed, flow, 0.0, crate::RATE).white(white).far());
                self.bed(RIVER, from, river - 3.0, made, [Drive { a: flow, b: white, ..Drive::default() }; STREAMS]);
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
                self.drive(b.ticket, Drive { a: w.much, b: if w.voice == Voice::Brook { w.white } else { w.every }, ..Drive::default() });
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
                    Flowing::new(of, seed, w.much, w.every, crate::RATE).white(w.white)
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
/// m/s: the wind in which the open water is as loud as its row says.
const GALE: f32 = 20.0;
/// What tells one beach's waves from another's: all of one swell.
const SWELLS: u32 = 11;

//! What is proposed for the land near (`proposed`), played beside today's or in its place: what the wind blows through, by its cover; the waters' banks as places
//! along them (`banks`). Asked by a tool alone: in the game each of these goes today's way.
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
use crate::proposed::Set;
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
    /// What stands near, asked anew with the ring: the nearest dozen. None but as proposed.
    pub(super) fn look_round(&mut self, around: &dyn Around) {
        self.stands = Stands::default();
        if self.proposed.hides.is_none() {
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
    /// A way with what is proposed to hide it: the woods between, the things near. As it was, in the game.
    pub(super) fn veiled(&self, at: Vec3, mut w: Way) -> Way {
        let Some(set) = self.proposed.hides else { return w };
        let of = |v: Veil| set.among(v, |x| x == v).1;
        if let Some(r) = &self.ring {
            hides::through(&mut w, hides::woods(r, at), &of(Veil::Woods));
        }
        let here = self.here;
        let (mut near, mut n) = ([Thing::Ball(Vec3::ZERO, 0.0); 12], 0);
        for t in self.stands.iter().flatten() {
            (near[n], n) = (t.moved(-here), n + 1);
        }
        hides::past(&mut w, at, &near[..n], &of(Veil::Things), &self.air);
        w
    }
    /// What the wind blows through: today's one hiss; or, asked by a tool, its cover's own voice as proposed (one for all the land near, not yet each side's).
    pub(super) fn leaves(&mut self, r: &Ring, base: f32, season: Option<Season>) {
        let set = self.proposed.wind;
        let through = set.and_then(|s| s.0.or_else(|| blown::most(r).map(|t| s.of(t.in_season(season)))));
        if through != self.through {
            self.let_go(LEAVES);
        }
        self.through = through;
        let v = if through.is_some() { self.crowns } else { self.wind.speed };
        let much = |p: &beds::Patch| match (through, set.is_some_and(|s| s.0.is_some())) {
            (Some((t, _)), true) => blown::much(t, p),
            (Some(_), false) => blown::at(p).map_or(p.trees + 0.3 * p.grass, |t| t.1),
            (None, _) => p.trees + 0.3 * p.grass,
        };
        let make = |seed| through.map_or_else(|| Gen::Leaves(Leaves::new(seed, v, crate::RATE)), |(_, n)| Gen::Blown(Blown::new(n, seed, v, crate::RATE)));
        self.bed(LEAVES, beds::over_area(r, much, 60.0, 1.0), base + 20.0 + 30.0 * v.max(0.5).log10(), 0.0, make, Drive { a: v, b: 0.0 });
    }
    /// The waters' wide sounds, `base` dB over their rows' levels in a wind of `v` m/s: the surf, the sea, the rivers; as proposed, what their banks leave of them.
    pub(super) fn waters(&mut self, r: &Ring, base: f32, v: f32) {
        let set = self.proposed.water;
        let less = self.banks.less;
        let rough = heavy(v);
        let surf = beds::heard(r, Spread::Line(if set.is_some() { beds::shore } else { beds::breaks }));
        self.bed(SURF, surf, base + less[1] + named("surf").spl + 6.0 * (rough - 0.5), 0.0, |seed| Gen::Surf(Surf::new(seed, SWELL, rough)), Drive { a: rough, b: 0.0 });
        let sea = beds::heard(r, Spread::Area(beds::shore, 300.0, 1.0));
        self.bed(SEA, sea, base + named("sea").spl, 0.0, |seed| Gen::Sea(Sea::new(seed, SWELL, crate::RATE)), Drive::default());
        let flow = r.flow().unwrap_or(0.6);
        let far = set.map(|s| s.among(Voice::Brook, |v| v == Voice::Brook));
        if far.map(|f| f.1) != self.banks.bed {
            self.let_go(RIVER);
        }
        self.banks.bed = far.map(|f| f.1);
        match far {
            None => {
                let river = beds::heard(r, Spread::Line(beds::river));
                self.bed(RIVER, river, base + named("river").spl, 0.0, |seed| Gen::River(River::new(seed, flow, crate::RATE)), Drive { a: flow, b: 0.0 });
            }
            Some(of) => {
                let river = beds::along_line(r, |p| if matches!(p.water, Water::River(_)) { 1.0 } else { 0.0 });
                let db = base + named("river").spl - 3.0 + banks::loud(flow) + less[0];
                self.bed(RIVER, river, db, 0.0, |seed| Gen::Flowing(Flowing::new(of, seed, flow, 0.0, crate::RATE).far()), Drive { a: flow, b: 0.0 });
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
    /// The waters' banks near, asked anew with the ring: each place's sound begun, moved on along its bank, let go. None but as proposed.
    pub(super) fn along_banks(&mut self, around: &dyn Around, spot: &Spot) {
        let set = self.proposed.water.filter(|_| self.air.carries() && !self.air.under_water && spot.high < HIGH.1);
        let (Some(set), Some(r)) = (set, self.ring) else {
            self.off_banks();
            return;
        };
        let near = banks::near(&r, spot.breeze, self.wind.from);
        let high = 20.0 * (1.0 - smooth(HIGH.0, HIGH.1, spot.high)).max(1e-3).log10();
        self.banks.less = near.beds;
        for (k, want) in near.wants.into_iter().enumerate() {
            let was = self.banks.places[k].take();
            let Some(w) = want else {
                self.leave(was);
                continue;
            };
            let of = voice(&set, w.voice);
            let down = around.ground(w.at.x, w.at.z).unwrap_or(-spot.high.max(0.0));
            let to = self.here + w.at + Vec3::Y * (down + OVER);
            let db = w.db + high;
            let goes_on = was.filter(|b| b.of == of && self.slots.iter().any(|s| s.ticket == b.ticket.0 && s.playing.is_some() && s.at.is_some_and(|at| at.distance(to) < LEAPS)));
            let ticket = if let Some(b) = goes_on {
                self.louder(b.ticket, db);
                self.drive(b.ticket, Drive { a: w.much, b: w.every });
                b.ticket
            } else {
                self.leave(was);
                let (row, name) = match of.0 {
                    Voice::Brook => (0, "bank"),
                    Voice::Lap => (0, "lapping"),
                    _ => (SWELLS, "wash"),
                };
                let seed = self.stream.whole();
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
/// The voice a place has, or the one proposed if it is of its kind.
fn voice(set: &Set<Voice>, own: Voice) -> (Voice, Nature) {
    let kind = |v: Voice| match v {
        Voice::Brook => 0,
        Voice::Lap => 1,
        _ => 2,
    };
    set.among(own, |v| kind(v) == kind(own))
}

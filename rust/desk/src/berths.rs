//! The ships there are where one is, each by its own ID (`ShipId`): one of each craft parked by the gate of a world one comes to (`sim::craft::ALL`), as the ground there is at hand, unless
//! it was left elsewhere; and whichever were left there (`fleet.rs`), one flown through the gate beside that gate's own. The one one flies, sits in or walks to is
//! `Flown::ship`, with what is in it `Flown::boarding`; the others stand by here, each whole, till one on foot is nearer to it than to that one: then the two change places. So all that is
//! told of a ship, its doors, its seats, its HUD, is told of the one at hand, whichever that is.
use base::jobs::Pool;
use sim::craft::numbers::Numbers;
use sim::craft::{ALL, Craft, ShipId};
use sim::foot::Solid;
use sim::ship::{Body, STANDS, V3};
use world::other_world::Which;

use crate::boarding::{Boarding, Readied, Who, parked_of};
use crate::fleet::Left;
use crate::flown::Flown;
use crate::piloting::Piloting;

/// Another ship is at hand once it is so much nearer than the one that was, m.
const NEARER: f64 = 1.5;
/// One left out in space is no more the one at hand once he is so far from it, m.
const FAR: f64 = 1000.0;
/// One is met on foot from so near its hull, m; past so far from where one is it is not there at all (its chart is another's).
const BY: f64 = 8.0;
pub(crate) const AWAY: f64 = 30_000.0;

/// A ship that stands by: it, what is in it (none: not made yet), and what is kept of its switches.
pub struct Berth {
    pub pilot: Piloting,
    pub boarding: Option<Boarding>,
    power: sim::aboard::power::Power,
    head: bool,
}
impl Berth {
    fn of(pilot: Piloting, boarding: Option<Boarding>) -> Berth {
        Berth { pilot, boarding, power: Default::default(), head: false }
    }
    /// One with all of it given.
    pub(crate) fn kept(pilot: Piloting, boarding: Option<Boarding>, power: sim::aboard::power::Power, head: bool) -> Berth {
        Berth { pilot, boarding, power, head }
    }
    /// All of it told to `of`, to be kept.
    pub(crate) fn keeps<T>(&self, of: impl Fn(&Piloting, Option<&Boarding>, sim::aboard::power::Power, bool) -> T) -> T {
        of(&self.pilot, self.boarding.as_ref(), self.power, self.head)
    }
    pub fn craft(&self) -> Craft {
        self.pilot.flying.ship.craft
    }
}
pub struct Berths {
    /// What is in each craft, made ahead, by its number.
    ready: Vec<Readied>,
    pub all: Vec<Berth>,
    /// The world they are on; none: another was just come to.
    pub(crate) on: Option<Which>,
    /// What of them is near him, on the chart: filled anew each beat in the room it has.
    solids: Vec<Solid>,
    blocks: Vec<Solid>,
    /// The ground under each, for what it lays on them.
    pub(crate) wearing: crate::ships_worn::Wearing,
}
impl Berths {
    /// None of them there: each by its gate's again from the next beat on, as they are first parked.
    pub(crate) fn anew(&mut self) {
        self.all.clear();
        self.on = None;
    }
}
impl Berths {
    /// These stand by on that world, and no other.
    pub(crate) fn only(&mut self, all: Vec<Berth>, on: Which) {
        (self.all, self.on) = (all, Some(on));
    }
}
impl From<&Pool> for Berths {
    fn from(pool: &Pool) -> Berths {
        Berths { ready: ALL.map(|c| Readied::of(pool, c)).into(), all: Vec::with_capacity(ALL.len()), on: None, solids: Vec::new(), blocks: Vec::new(), wearing: Default::default() }
    }
}
/// The ships that stand by as who walks near them meets them: what he stands on and bumps into, and what stops a camera behind him.
#[derive(Clone, Copy)]
pub struct Moored<'a> {
    pub solids: &'a [Solid],
    pub blocks: &'a [Solid],
    all: &'a [Berth],
}
impl Moored<'_> {
    pub fn room(&self, from: [f64; 3], way: [f64; 3], far: f64) -> f64 {
        let by = self.all.iter().filter_map(|b| b.boarding.as_ref().filter(|_| off(&b.pilot.flying.ship, from) < far + BY).map(|i| (parked_of(&b.pilot.flying.ship), i)));
        by.fold(far, |far, (p, inside)| inside.room(&p, from, way, far))
    }
}
/// How far a place on the chart is from a ship's hull, the box round it, m.
pub fn off(b: &Body, at: V3) -> f64 {
    let s = b.shape();
    let own = sim::ship::into(&sim::ship::matrix_of(b.q), [0, 1, 2].map(|k| at[k] - b.at[k]));
    base::sums::length([0, 1, 2].map(|k| (own[k].abs() - 0.5 * s.size[k]).max(0.0)))
}
/// Every ship there is and what is in it, the one at hand first.
pub(crate) fn all_of<'a>(ship: Option<&'a Piloting>, boarding: Option<&'a Boarding>, berths: &'a Berths) -> impl Iterator<Item = (&'a Body, &'a Boarding)> {
    let others = berths.all.iter().filter_map(|b| Some((&b.pilot.flying.ship, b.boarding.as_ref()?)));
    ship.map(|p| &p.flying.ship).zip(boarding).into_iter().chain(others)
}
impl Berths {
    /// What is in one, made ahead: none of it while that is being made.
    pub(crate) fn inside(&mut self, craft: Craft) -> Option<Boarding> {
        self.ready[craft.number()].one().map(Boarding::with)
    }
    /// The same, waited for.
    pub(crate) fn now(&mut self, craft: Craft) -> Boarding {
        self.ready[craft.number()].wait();
        self.inside(craft).unwrap_or_else(|| Boarding::from(craft))
    }
    /// So many posts are they all at the most.
    pub(crate) fn many(&self) -> usize {
        self.all.iter().filter_map(|b| b.boarding.as_ref()).map(|b| b.posts().len()).sum()
    }
    /// Their hulls near a place as posts on the chart: where each stands, how high and how wide it is; whether its ship is in the air.
    pub(crate) fn posts(&self, at: V3) -> impl Iterator<Item = (V3, f64, f64, bool)> + '_ {
        self.all.iter().filter(move |b| off(&b.pilot.flying.ship, at) < 250.0).flat_map(|b| {
            let (p, hangs) = (parked_of(&b.pilot.flying.ship), !b.pilot.flying.ship.touching);
            b.boarding.iter().flat_map(|i| i.posts()).map(move |([x, z], high, wide)| (forms::jumper::told::out_of_ship(&p, [*x, STANDS, *z]), *high, *wide, hangs))
        })
    }
    /// What of them is near one whose feet are there, on the chart; none: he is nowhere near.
    pub fn met(&mut self, feet: V3) -> Option<Moored<'_>> {
        self.solids.clear();
        self.blocks.clear();
        let Berths { all, solids, blocks, .. } = self;
        let mut any = false;
        for (b, inside) in all.iter().filter_map(|b| Some((&b.pilot.flying.ship, b.boarding.as_ref()?))).filter(|(b, _)| off(b, feet) < BY) {
            inside.near(&parked_of(b), feet, None, solids, blocks);
            any = true;
        }
        any.then_some(Moored { solids, blocks, all })
    }
    /// Waited for, by whoever waits for all of a world.
    pub fn wait(&mut self) {
        self.ready.iter_mut().for_each(Readied::wait);
    }
}
impl Flown {
    /// The craft at hand: one's own.
    pub fn craft(&self) -> Craft {
        self.ship.as_ref().map_or(Craft::Jumper, |p| p.flying.ship.craft)
    }
    /// All the ships here, each with what is in it: the one at hand first.
    pub fn vessels(&self) -> impl Iterator<Item = (&Piloting, Option<&Boarding>)> {
        self.ship.iter().map(|p| (p, self.boarding.as_ref())).chain(self.berths.all.iter().map(|b| (&b.pilot, b.boarding.as_ref())))
    }
    /// The one of that craft at hand, or the nearest of those that stand by.
    pub fn vessel(&self, craft: Craft) -> Option<(&Piloting, Option<&Boarding>)> {
        let of = |v: &(&Piloting, Option<&Boarding>)| v.0.flying.ship.craft == craft;
        let own = self.ship.as_ref().map(|p| (p, self.boarding.as_ref())).filter(of);
        let eye = self.eye_there();
        let far = |v: &(&Piloting, Option<&Boarding>)| off(&v.0.flying.ship, eye);
        own.or_else(|| self.vessels().filter(of).min_by(|a, b| far(a).total_cmp(&far(b))))
    }
    /// What a craft's go by here; and those from now on, the ones here at once, in flight too (the Ascended Editor's, tried).
    pub fn goes_by(&self, craft: Craft) -> &'static Numbers {
        self.fleet.by(craft)
    }
    pub fn go_by(&mut self, craft: Craft, numbers: &'static Numbers) {
        self.fleet.go_by(craft, numbers);
        let all = self.ship.iter_mut().chain(self.berths.all.iter_mut().map(|b| &mut b.pilot));
        all.map(|p| &mut p.flying.ship).filter(|b| b.craft == craft).for_each(|b| b.numbers = numbers);
    }
    /// The ships as another world is gone to: each kept as it is left on the one it was on (`fleet.rs`), but the one that goes with one (`with`).
    pub(crate) fn ships_left(&mut self, was: Which, r: f64, with: bool) {
        for b in core::mem::take(&mut self.berths.all) {
            self.fleet.leaves(was, Left::of(&b.pilot, b.head, r));
        }
        self.berths.on = None;
        if !with && let Some(p) = self.ship.take() {
            self.fleet.leaves(was, Left::of(&p, self.torch.head, r));
            (self.boarding, self.power, self.torch.head) = (None, Default::default(), false);
        }
        self.fleet.writes();
    }
    /// Where those here stand, now and then, for the next run of the game: not while one flies.
    fn berths_kept(&mut self, s: f64) {
        let flown = self.pilots() || self.ship.as_ref().is_some_and(|p| !p.flying.ship.asleep && !p.flying.ship.touching);
        if !self.fleet.looks(flown, s) {
            return self.fleet.settles();
        }
        let (which, r) = (self.which(), self.over.radius());
        for (p, head) in self.ship.iter().map(|p| (p, self.torch.head)).chain(self.berths.all.iter().map(|b| (&b.pilot, b.head))).filter(|(p, _)| !p.lies) {
            self.fleet.stands(which, Left::of(p, head, r));
        }
        self.fleet.writes();
    }
    /// A beat of them: those not here yet parked by the gate, once the ground there is at hand; those that stand by, on; the nearest to one on foot taken for the one at hand.
    pub(crate) fn berths_beat(&mut self, still: bool, s: f64) {
        self.moored();
        self.at_hand();
        self.berths_kept(s);
        let (chart, r) = (self.over.under.chart, self.over.radius());
        for k in 0..self.berths.all.len() {
            let out = self.air_there(self.berths.all[k].pilot.flying.ship.at[1]);
            let b = &mut self.berths.all[k];
            b.pilot.rechart(&chart, r);
            b.pilot.switches.beat(s);
            b.power = b.power.beat((false, b.pilot.flying.ship.on), b.pilot.switches.set.power, s);
            b.pilot.switches.whites_to(0.0, s);
            let (ship, set) = (b.pilot.flying.ship, b.pilot.switches.set);
            if let Some(inside) = &mut b.boarding {
                inside.beats(&ship, &Who { set, out, ..Who::NOBODY }, &mut |_, _| f64::NEG_INFINITY, s);
            }
            // (One left in hover keeps itself there.)
            if let Some(squares) = self.made.squares().filter(|_| (!ship.asleep || b.pilot.lies) && b.pilot.high.is_none_or(|h| h < AWAY)) {
                b.pilot.beat(&mut self.over, (squares, self.forest.crests()), (sim::ship::Ask::default(), 0.0), still, s);
            }
        }
        self.ships_wear(s);
    }
    /// Whether that ship is on this world.
    fn is_here(&self, id: ShipId) -> bool {
        self.vessels().any(|v| v.0.id == id)
    }
    /// Whether a ship that stands here is not there yet, or what is in it.
    pub(crate) fn ships_wait(&self) -> bool {
        self.ships_to_come() || self.posed.is_none() && self.vessels().any(|v| v.1.is_none())
    }
    /// Whether a ship that stands here is not there yet.
    pub(crate) fn ships_to_come(&self) -> bool {
        let (which, alone) = (self.which(), self.posed.is_some() || self.by_gate().is_none());
        let id = |craft| if alone { ShipId::lent(which.seed, craft) } else { ShipId::own(which.seed, craft) };
        let comes = |craft: Craft| !self.is_here(id(craft)) && !self.fleet.is_away(id(craft)) && !(alone && (craft != ALL[0] || self.ship.is_some()));
        self.over.under.chart.at_gate && ALL.into_iter().any(comes)
    }
    /// Those left on this world put where they were, as one comes to it; its gate's own that are nowhere else parked by it.
    fn moored(&mut self) {
        let which = self.which();
        // (A viewer has one ship, the first, whichever is drawn in its place.)
        let (at_gate, chart, r, alone) = (self.over.under.chart.at_gate, self.over.under.chart, self.over.radius(), self.posed.is_some() || self.by_gate().is_none());
        if self.berths.on != Some(which) && self.posed.is_none() {
            while let Some(left) = self.fleet.comes(which) {
                if !self.is_here(left.id) {
                    let pilot = left.again(self.fleet.by(left.id.craft), r).set(self.fleet.set_of(left.id));
                    self.berths.all.push(Berth { head: left.head, ..Berth::of(pilot, None) });
                }
            }
            self.berths.on = Some(which);
        }
        for craft in ALL {
            // (Where there is no gate, a jumper that is no gate's.)
            let id = if alone { ShipId::lent(which.seed, craft) } else { ShipId::own(which.seed, craft) };
            if !at_gate || self.is_here(id) || self.fleet.is_away(id) || alone && (craft != ALL[0] || self.ship.is_some()) {
                continue;
            }
            let Some(squares) = self.made.squares() else { return };
            let (under, mut whole) = (&mut self.over.under, true);
            let pilot = Piloting::parked((id, self.fleet.by(craft)), &chart, r, &mut |x, z| {
                let ground = under.bed(chart.way([x, z], r), squares, f64::INFINITY);
                whole &= ground.is_some();
                ground.unwrap_or(f64::NEG_INFINITY)
            });
            if !whole {
                continue;
            }
            let pilot = pilot.set(self.fleet.set_of(id));
            if self.ship.is_none() && craft == ALL[0] {
                self.ship = Some(pilot);
            } else {
                self.berths.all.push(Berth::of(pilot, None));
            }
        }
        for k in 0..self.berths.all.len() {
            if self.berths.all[k].boarding.is_none() {
                let craft = self.berths.all[k].craft();
                self.berths.all[k].boarding = self.berths.inside(craft);
            }
        }
    }
    /// The nearest of them to who is on foot out of any, the one at hand from now on; the one that was stays where it is. None is left in flight; one is out in space
    /// only where he is far from it.
    fn at_hand(&mut self) {
        let sits = self.boarding.as_ref().is_some_and(|b| b.sitting.is_some());
        let flies = self.ship.as_ref().is_some_and(|p| p.flying.ship.on && p.flying.ship.flies);
        if !self.walks || self.seated || sits || flies || self.walking.is_aboard() || self.trip.going() || self.berths.all.is_empty() {
            return;
        }
        let feet = self.feet_by();
        let own = self.ship.as_ref().map_or(f64::INFINITY, |p| off(&p.flying.ship, feet));
        let far = |b: &Berth| off(&b.pilot.flying.ship, feet);
        if self.ship.as_ref().is_some_and(|p| p.flying.aloft.is_some()) && own < FAR {
            return;
        }
        // (Two that nearly touch, their boxes one in the other: the one he looks at something of.)
        if own < NEARER {
            if self.ship_to_use().is_some() {
                return;
            }
            let (eye, way) = self.looks();
            let used = |b: &&Berth| far(b) < NEARER && b.boarding.as_ref().is_some_and(|i| i.to_use((parked_of(&b.pilot.flying.ship), eye, way)).is_some());
            if let Some(id) = self.berths.all.iter().find(used).map(|b| b.pilot.id) {
                self.takes(id);
                return;
            }
        }
        if let Some(id) = self.berths.all.iter().filter(|b| far(b) + NEARER < own).min_by(|a, b| far(a).total_cmp(&far(b))).map(|b| b.pilot.id) {
            self.takes(id);
        }
    }
    /// That one at hand, the one that was put where it stood by. Whether it is.
    pub(crate) fn takes(&mut self, id: ShipId) -> bool {
        if self.ship.as_ref().is_some_and(|p| p.id == id) {
            return true;
        }
        let Some(k) = self.berths.all.iter().position(|b| b.pilot.id == id) else { return false };
        let to = self.berths.all.swap_remove(k);
        let was = self.ship.replace(to.pilot);
        let (boarding, power, head) =
            (core::mem::replace(&mut self.boarding, to.boarding), core::mem::replace(&mut self.power, to.power), core::mem::replace(&mut self.torch.head, to.head));
        if let Some(pilot) = was {
            self.berths.all.push(Berth { pilot, boarding, power, head });
        }
        true
    }
    /// That one at hand, none being so.
    pub(crate) fn has_at_hand(&mut self, b: Berth) {
        (self.ship, self.boarding, self.power, self.torch.head) = (Some(b.pilot), b.boarding, b.power, b.head);
    }
    /// Whether the headlight of the one of that ID is switched on, and its power.
    pub(crate) fn head_of(&self, id: ShipId) -> (bool, bool) {
        if self.ship.as_ref().is_some_and(|p| p.id == id) {
            return (self.torch.head, self.power.on);
        }
        self.berths.all.iter().find(|b| b.pilot.id == id).map_or((false, false), |b| (b.head, b.power.on))
    }
    /// What of it he meets, his eye where it is.
    pub(crate) fn feet_by(&self) -> [f64; 3] {
        let [x, y, z] = self.eye_there();
        self.walking.feet().unwrap_or([x, y - self.walking.eyes(), z])
    }
    /// The one he is in, on foot or sat; for his light.
    pub(crate) fn aboard_what(&self) -> Option<ShipId> {
        self.ship.as_ref().filter(|_| self.walking.is_aboard() || self.seated).map(|p| p.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No tree nor stone is where they are parked.
    #[test]
    fn their_places_are_kept_clear() {
        assert_eq!(world::woods::TELTAK.0, Craft::Teltak.numbers().spot.0);
    }
    #[test]
    fn how_far_a_hull_is() {
        let b = Body::parked_as(Craft::Teltak, [0.0; 3], 0.0);
        let [wide, _, long] = b.shape().size;
        assert!(off(&b, b.at) == 0.0 && (off(&b, [0.0, b.at[1], 0.5 * long + 3.0]) - 3.0).abs() < 1e-9 && (off(&b, [-0.5 * wide - 2.0, b.at[1], 1.0]) - 2.0).abs() < 1e-9);
    }
}

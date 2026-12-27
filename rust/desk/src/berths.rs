//! The ships there are where one is: one of each parked by the gate of a world one comes to (`sim::craft::ALL`), as the ground there is at hand. The one one flies, sits in or walks to is
//! `Flown::ship`, with what is in it `Flown::boarding`; the others stand by here, each whole, till one on foot is nearer to it than to that one: then the two change places. So all that is
//! told of a ship, its doors, its seats, its HUD, is told of the one at hand, whichever that is.
use base::jobs::Pool;
use sim::craft::{ALL, Craft};
use sim::foot::Solid;
use sim::ship::{Body, STANDS, V3};
use world::other_world::Which;

use crate::boarding::{Boarding, Readied, Who, parked_of};
use crate::flown::Flown;
use crate::piloting::Piloting;
use crate::walking::EYES;

/// Another ship is at hand once it is so much nearer than the one that was, m.
const NEARER: f64 = 1.5;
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
    pub fn craft(&self) -> Craft {
        self.pilot.flying.ship.craft
    }
}
pub struct Berths {
    /// What is in each of them, made ahead, by its number.
    ready: Vec<Readied>,
    pub all: Vec<Berth>,
    /// The world they stand on.
    on: Option<Which>,
    /// What of them is near him, on the chart: filled anew each beat in the room it has.
    solids: Vec<Solid>,
    blocks: Vec<Solid>,
}
impl From<&Pool> for Berths {
    fn from(pool: &Pool) -> Berths {
        Berths { ready: ALL.map(|c| Readied::of(pool, c)).into(), all: Vec::with_capacity(ALL.len()), on: None, solids: Vec::new(), blocks: Vec::new() }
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
        self.ready[craft.number()].take().map(Boarding::with)
    }
    /// The same, waited for.
    pub(crate) fn now(&mut self, craft: Craft) -> Boarding {
        self.ready[craft.number()].wait();
        self.inside(craft).unwrap_or_else(|| Boarding::from(craft))
    }
    /// Given back, for when one of them is parked anew.
    pub(crate) fn back(&mut self, boarding: Option<Boarding>) {
        if let Some(b) = boarding {
            self.ready[b.craft().number()].back(b.inside);
        }
    }
    /// So many posts are they all at the most.
    pub(crate) fn many(&self) -> usize {
        self.all.iter().filter_map(|b| b.boarding.as_ref()).map(|b| b.posts().len()).sum()
    }
    /// None of them any more: another world's.
    fn cleared(&mut self) {
        for b in core::mem::take(&mut self.all) {
            self.back(b.boarding);
        }
        self.on = None;
    }
    pub fn of(&self, craft: Craft) -> Option<&Berth> {
        self.all.iter().find(|b| b.craft() == craft)
    }
    /// Their hulls near a place as posts on the chart: where each stands, how high and how wide it is.
    pub(crate) fn posts(&self, at: V3) -> impl Iterator<Item = (V3, f64, f64)> + '_ {
        self.all.iter().filter(move |b| off(&b.pilot.flying.ship, at) < 250.0).flat_map(|b| {
            let p = parked_of(&b.pilot.flying.ship);
            b.boarding.iter().flat_map(|i| i.posts()).map(move |([x, z], high, wide)| (forms::jumper::told::out_of_ship(&p, [*x, STANDS, *z]), *high, *wide))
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
    /// One of the ships here and what is in it, at hand or not.
    pub fn vessel(&self, craft: Craft) -> Option<(&Piloting, Option<&Boarding>)> {
        let own = self.ship.as_ref().filter(|p| p.flying.ship.craft == craft).map(|p| (p, self.boarding.as_ref()));
        own.or_else(|| self.berths.of(craft).map(|b| (&b.pilot, b.boarding.as_ref())))
    }
    /// A beat of them: those not here yet parked by the gate, once the ground there is at hand; those that stand by, on; the nearest to one on foot taken for the one at hand.
    pub(crate) fn berths_beat(&mut self, still: bool, s: f64) {
        self.moored();
        self.at_hand();
        let (chart, r) = (self.over.under.chart, self.over.radius());
        for b in &mut self.berths.all {
            b.pilot.rechart(&chart, r);
            let ship = b.pilot.flying.ship;
            if let Some(inside) = &mut b.boarding {
                inside.beat(&ship, &Who::NOBODY, &mut |_, _| f64::NEG_INFINITY, s);
            }
            // (One left in hover keeps itself there.)
            if let Some(squares) = self.made.squares().filter(|_| !ship.asleep && b.pilot.high.is_none_or(|h| h < AWAY)) {
                b.pilot.beat(&mut self.over, (squares, self.forest.crests()), (sim::ship::Ask::default(), 0.0), still, s);
            }
        }
        // (Where the Tel'tak lies, for the grass under it.)
        self.over.under.landed = self.vessel(Craft::Teltak).map(|v| v.0.flying.ship).filter(|b| b.touching).map(|b| {
            let p = parked_of(&b).at;
            [[p[0], p[2]], b.round()]
        });
    }
    /// Each of them that is not on this world parked by its gate.
    fn moored(&mut self) {
        let which = self.over.place().mapped.facts.which;
        if self.berths.on.is_some_and(|on| on != which) {
            self.berths.cleared();
        }
        // (A viewer has one ship, the first, whichever is drawn in its place.)
        let (at_gate, chart, r, alone) = (self.over.under.chart.at_gate, self.over.under.chart, self.over.radius(), self.posed.is_some() || self.by_gate().is_none());
        for craft in ALL {
            if !at_gate || self.vessel(craft).is_some() || alone && craft != ALL[0] || alone && self.ship.is_some() {
                continue;
            }
            let Some(squares) = self.made.squares() else { return };
            let (under, mut whole) = (&mut self.over.under, true);
            let pilot = Piloting::parked(craft, &chart, r, &mut |x, z| {
                let ground = under.bed(chart.way([x, z], r), squares, f64::INFINITY);
                whole &= ground.is_some();
                ground.unwrap_or(f64::NEG_INFINITY)
            });
            if !whole {
                continue;
            }
            self.berths.on = Some(which);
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
    /// The nearest of them to who is on foot out of any, the one at hand from now on; the one that was stays where it is. None is left in flight.
    fn at_hand(&mut self) {
        let sits = self.boarding.as_ref().is_some_and(|b| b.sitting.is_some());
        let flies = self.ship.as_ref().is_some_and(|p| p.flying.aloft.is_some() || p.flying.ship.on && p.flying.ship.flies);
        if !self.walks || self.seated || sits || flies || self.walking.is_aboard() || self.trip.going() || self.berths.all.is_empty() {
            return;
        }
        let feet = self.feet_by();
        let own = self.ship.as_ref().map_or(f64::INFINITY, |p| off(&p.flying.ship, feet));
        let far = |b: &Berth| off(&b.pilot.flying.ship, feet);
        if let Some(craft) = self.berths.all.iter().filter(|b| far(b) + NEARER < own).min_by(|a, b| far(a).total_cmp(&far(b))).map(Berth::craft) {
            self.takes(craft);
        }
    }
    /// That one at hand, the one that was put where it stood by. Whether it is.
    pub(crate) fn takes(&mut self, craft: Craft) -> bool {
        if self.ship.as_ref().is_some_and(|p| p.flying.ship.craft == craft) {
            return true;
        }
        let Some(k) = self.berths.all.iter().position(|b| b.craft() == craft) else { return false };
        let to = self.berths.all.swap_remove(k);
        let was = self.ship.replace(to.pilot);
        let (boarding, power, head) = (core::mem::replace(&mut self.boarding, to.boarding), core::mem::replace(&mut self.power, to.power), core::mem::replace(&mut self.torch.head, to.head));
        if let Some(pilot) = was {
            self.berths.all.push(Berth { pilot, boarding, power, head });
        }
        true
    }
    /// What of it he meets, his eye where it is.
    pub(crate) fn feet_by(&self) -> [f64; 3] {
        let [x, y, z] = self.eye_there();
        self.walking.feet().unwrap_or([x, y - EYES, z])
    }
    /// The one he is in, on foot or sat; for his light.
    pub(crate) fn aboard_what(&self) -> Option<Craft> {
        (self.walking.is_aboard() || self.seated).then(|| self.craft())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No tree nor stone is where they are parked.
    #[test]
    fn their_places_are_kept_clear() {
        assert_eq!(world::woods::TELTAK.0, Craft::Teltak.spec().spot.0);
    }
    #[test]
    fn how_far_a_hull_is() {
        let b = Body::parked_as(Craft::Teltak, [0.0; 3], 0.0);
        let [wide, _, long] = b.shape().size;
        assert!(off(&b, b.at) == 0.0 && (off(&b, [0.0, b.at[1], 0.5 * long + 3.0]) - 3.0).abs() < 1e-9 && (off(&b, [-0.5 * wide - 2.0, b.at[1], 1.0]) - 2.0).abs() < 1e-9);
    }
}

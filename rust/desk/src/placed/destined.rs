//! Where the player goes, in the game being played (docs/rust-plan/31-the-maps/04-one-destination.md): one destination, kept in the store of his places; each frame the way there worked
//! out from where he is and how he travels (`sim::way`), and told to what shows its leg in hand: the DHD's lit address, the list and the glass of a ship, the compass, the screens. It
//! lets go as he comes there. No memory is asked for in a frame but as the destination changes.
use sim::foot::MOVES;
use sim::places::store::Change;
use sim::places::{Spot, System, V3, between};
use sim::way::{From, Goal, Leg, Route, To, Way, What, way};
use ui::going::{Going, Sign};
use world::worlds::{Placed, Which};

use super::{lat_lon, way_at};
use crate::flown::Flown;

mod ahead;
mod listed;
mod routed;

/// So near the gate, m, on foot and in a ship, there is nothing left to walk or fly to it; a little farther once one is there, that it does not go back and forth.
const BY_GATE: [[f64; 2]; 2] = [[25.0, 40.0], [300.0, 450.0]];
/// On foot one has come to a place so near it, m; to a sight, which is a whole lake or a mountain, so near its middle.
const COME: [f64; 2] = [10.0, 300.0];

/// The way there as it is now.
#[derive(Clone, Copy, Debug, Default)]
pub struct Destined {
    pub way: Way,
    /// Where the leg in hand goes on the world one is on: from its middle, m; what it is shown by, how far along the ground, how much higher than one's feet, m.
    pub at: Option<Aimed>,
    /// The planet of the gate's book it is in, where that is another system.
    planet: Option<u32>,
    /// The two systems the route was looked up for, it, and that planet.
    route: Option<([u32; 2], Route, Option<u32>)>,
    /// Its spot on this world, found once.
    spot: Option<OnGround>,
    by_gate: bool,
    /// One has been away from it since it was set: it is let go only then.
    away: bool,
    /// The leg in hand, and how long it has been, s.
    leg: (Option<Leg>, f64),
    /// One of one's ships here, the nearest, and how far.
    ship: Option<(sim::craft::ShipId, f64)>,
    /// How many times one has come to where one went (a tone each).
    pub came: u32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aimed {
    pub at: V3,
    pub sign: Sign,
    pub far: f64,
    pub rise: f64,
}
/// A spot of the ground of the world one is on: for which world and which state of the store; the way to it, how high it is, `over` its ground, m; whether its ground was
/// read: till then it is the whole map's, whose cells are kilometres wide, hundreds of metres off in the mountains (ticket 282).
#[derive(Clone, Copy, Debug, PartialEq)]
struct OnGround {
    key: (Which, u32),
    way: V3,
    high: f64,
    over: f64,
    read: bool,
}
/// How high the ground is there, by the world's whole map, m over the gate's.
fn high(place: &Placed, way: V3) -> f64 {
    place.high(way).max(0.0) + place.globe.land[0]
}
impl Destined {
    /// How it is told to the screens.
    pub fn told(&self, f: &Flown) -> Option<Going> {
        let to = f.placed.marks.to.as_ref()?;
        let foot = !f.seated;
        let far = self.at.map(|a| a.far);
        let walks = matches!(self.way.first(), Some(Leg::Walk(_) | Leg::Board(Some(_))));
        // (Its hour, where it is on the world one is on: as far from the gate's as it is east of it.)
        let place = f.over.place();
        let hour = self.spot.filter(|_| to.place.spot.is_some()).map(|s| {
            let [gate, there] = [[0.0, 1.0, 0.0], s.way].map(|w| lat_lon(place, w));
            (f.over.light.hour.heavens.hour + (there[1] - gate[1]) / 15.0).rem_euclid(24.0)
        });
        let soon = far.filter(|_| walks && foot).map(|far| far / MOVES.run);
        Some(Going { way: self.way, far, soon, hour, since: self.leg.1, ship: self.ship.filter(|_| foot), foot, symbols: self.symbols(f) })
    }
    /// The address to dial, by the gate, as its ring and its DHD have it lit.
    fn symbols(&self, f: &Flown) -> Option<ui::going::Symbols> {
        let d = f.gated.as_ref()?.dialled.as_ref().filter(|_| self.way.first() == Some(Leg::Dial))?;
        let (called, own) = (d.called?, d.machine.planet(d.here)?);
        let mut here = [' '; 6];
        here.iter_mut().zip(own.address.chars()).for_each(|(to, l)| *to = l);
        Some(ui::going::Symbols { letters: called.letters, done: called.done, here, world: f.over.place().mapped.facts.which.seed })
    }
    /// A frame, `s` seconds on. True: one is there, or it is nothing any more.
    fn step(&mut self, f: &Flown, s: f64) -> bool {
        let Some(to) = &f.placed.marks.to else {
            *self = Destined { came: self.came, route: self.route, ..Destined::default() };
            return false;
        };
        let place = f.over.place();
        let (which, r) = (place.mapped.facts.which, f.over.radius());
        let aboard = f.seated || f.walking.is_aboard();
        let space = aboard && f.ship.as_ref().is_some_and(|p| p.flying.aloft.is_some());
        let near = BY_GATE[usize::from(aboard)][usize::from(self.by_gate)];
        let own = stands_at(f);
        self.by_gate = f.by_gate().is_some() && between([0.0, 1.0, 0.0], own, r) < near;
        self.ship = nearest(f, own, r);
        let dialled = f.gated.as_ref().and_then(|g| g.dialled.as_ref());
        let seed = match to.place.system {
            System::Gate(seed) => Some(seed),
            System::Star(_) => None,
        };
        // (Looked up once for two systems, by the gate's own book: on a world that has none, as it was last known.)
        if let (Some(d), Some(seed)) = (dialled, seed)
            && self.route.is_none_or(|k| k.0 != [which.seed, seed])
        {
            let (route, planet) = routed::route_to(d, seed);
            self.route = Some(([which.seed, seed], route, planet));
        }
        let known = self.route.filter(|k| Some(k.0) == seed.map(|s| [which.seed, s]));
        let route = known.map_or(Route::Known, |k| k.1);
        self.planet = known.and_then(|k| k.2);
        let from = From {
            seed: which.seed,
            body: &f.placed.body,
            by: routed::by(f, aboard),
            space,
            by_gate: self.by_gate,
            open: seed.is_some() && dialled.and_then(|d| d.leads()).map(|l| l.seed) == seed,
            ship: self.ship.map(|s| s.0),
            route,
        };
        self.way = way(&from, to);
        let leg = self.way.first();
        self.leg = if self.leg.0 == leg { (leg, self.leg.1 + s) } else { (leg, 0.0) };
        self.at = self.aimed(f, to, space);
        // (On foot: come to; in a ship its own list says so, `displays::go`.)
        let cave = ui::map::sights::Kind::Cave as u8;
        let within = COME[usize::from(matches!(to.what, What::Sight(k) if k != cave))];
        let far = self.at.filter(|_| self.way.goal() == Some(Goal::There)).map(|a| a.far);
        self.away |= far.is_none_or(|far| far > 2.0 * within);
        self.way.there() || (!f.seated && self.away && far.is_some_and(|far| far < within))
    }
    /// The way to its spot, whose ground is still to be read, on that world.
    pub(super) fn unread(&self, which: Which) -> Option<V3> {
        self.spot.filter(|s| !s.read && s.key.0 == which).map(|s| s.way)
    }
    /// The ground at its spot read, so high: none, it cannot be, and stays as the map has it.
    pub(super) fn grounded(&mut self, way: V3, high: Option<f64>) {
        if let Some(s) = self.spot.as_mut().filter(|s| s.way == way) {
            (s.high, s.read) = (high.map_or(s.high, |h| h + s.over), true);
        }
    }
    /// Where the leg in hand goes, on the ground of the world one is on; none, it is nowhere on it.
    fn aimed(&mut self, f: &Flown, to: &To, space: bool) -> Option<Aimed> {
        let place = f.over.place();
        let (which, r) = (place.mapped.facts.which, f.over.radius());
        let gated = f.placed.body.is_empty();
        let key = (which, f.placed.marks.changes);
        // (Its spot, once a world.)
        if self.spot.is_none_or(|s| s.key != key) {
            let here = to.place.system == System::Gate(which.seed) && to.place.body.as_deref() == Some(&*f.placed.body);
            self.spot = match to.place.spot {
                Some(Spot::On { lat, lon, over }) if here => {
                    let way = way_at(place, [lat, lon]);
                    // (The store changed for something else: what was read of it stays.)
                    let was = self.spot.filter(|s| s.key.0 == which && s.way == way && s.over == over);
                    Some(was.map_or_else(|| OnGround { key, way, high: high(place, way) + over, over, read: false }, |s| OnGround { key, ..s }))
                }
                _ => None,
            };
        }
        let gate = || gated.then_some(([0.0, 1.0, 0.0], 0.0, Sign::Gate));
        let ship = |id| here_is(f, id, r).map(|(way, high)| (way, high, Sign::Ship(id.craft)));
        let (way, high, sign) = match (self.way.goal()?, to.what) {
            (Goal::Gate, _) | (Goal::There, What::Gate) => gate()?,
            (Goal::Ship, _) => ship(self.ship?.0)?,
            (Goal::There, What::Ship(id)) => ship(id).or_else(|| self.spot.map(|s| (s.way, s.high, Sign::Ship(id.craft))))?,
            (Goal::There, What::Mark(id)) => {
                let icon = f.placed.marks.get(id)?.icon;
                let near = f.placed.near.iter().find(|n| n.id == id).map(|n| (n.way, n.high + n.over));
                let (way, high) = near.or(self.spot.map(|s| (s.way, s.high)))?;
                (way, high, Sign::Mark(icon))
            }
            (Goal::There, What::Sight(k)) => self.spot.map(|s| (s.way, s.high, ui::map::sights::Kind::ALL.get(usize::from(k)).map_or(Sign::Spot, |k| Sign::Sight(*k))))?,
            (Goal::There, What::Spot) => self.spot.map(|s| (s.way, s.high, Sign::Spot))?,
        };
        if space {
            return None;
        }
        let feet = f.walking.feet().map_or(f.at.y, |p| p[1]);
        Some(Aimed { at: way.map(|v| v * (r + high)), sign, far: between(way, stands_at(f), r), rise: high - feet })
    }
}
/// Where one is on this world, not the eye, which goes up and about with the ground's map: one's feet, the ship one flies.
pub(super) fn stands_at(f: &Flown) -> V3 {
    let feet = f.walking.feet().filter(|_| f.walks && !f.seated);
    let ship = f.ship.as_ref().filter(|p| f.seated && p.flying.aloft.is_none()).map(|p| p.flying.ship.at);
    feet.or(ship).map_or(f.at.up, |[x, _, z]| f.over.under.chart.way([x, z], f.over.radius()))
}
/// The nearest of one's ships that stands on this world, but the one he is in; how far, m.
fn nearest(f: &Flown, from: V3, r: f64) -> Option<(sim::craft::ShipId, f64)> {
    let own = f.seated || f.walking.is_aboard();
    let ships = f.vessels().skip(usize::from(own && f.ship.is_some())).filter(|v| v.0.flying.aloft.is_none());
    let far = |p: &crate::piloting::Piloting| {
        let at = p.flying.ship.at;
        between(p.chart.way([at[0], at[2]], r), from, r)
    };
    ships.map(|v| (v.0.id, far(v.0))).min_by(|a, b| a.1.total_cmp(&b.1))
}
/// Where a ship is on this world: the way to it, how high.
fn here_is(f: &Flown, id: sim::craft::ShipId, r: f64) -> Option<(V3, f64)> {
    let p = f.vessels().map(|v| v.0).find(|p| p.id == id && p.flying.aloft.is_none())?;
    let at = p.flying.ship.at;
    Some((p.chart.way([at[0], at[2]], r), at[1]))
}

impl Flown {
    /// A frame of it, `s` seconds on; nothing in the wormhole, where one is nowhere.
    pub(crate) fn destined_beat(&mut self, s: f64) {
        if self.trip.covers() || !self.placed.whole() {
            return;
        }
        let mut d = core::mem::take(&mut self.placed.going);
        let there = d.step(self, s);
        if there {
            // (Put back first: letting go of it is told to it.)
            self.placed.going = d;
            self.come_there();
            d = core::mem::take(&mut self.placed.going);
            d.step(self, 0.0);
        }
        // (Lit wherever one is on its world, its way there none or not: as the book has it.)
        let here = System::Gate(self.over.place().mapped.facts.which.seed);
        let planet = self.placed.marks.to.as_ref().filter(|to| to.place.system != here).and(d.planet);
        self.placed.going = d;
        if let Some(d) = self.gated.as_mut().and_then(|g| g.dialled.as_mut()) {
            d.lights(planet);
        }
    }
    /// One is there: let go, and heard.
    pub(super) fn come_there(&mut self) {
        if self.placed.marks.to.is_some() {
            self.placed.going.came = self.placed.going.came.wrapping_add(1);
            self.goes(None);
        }
    }
    /// It set, or let go: the store's.
    pub fn goes(&mut self, to: Option<To>) {
        if self.placed.marks.to != to {
            let g = &mut self.placed.going;
            (g.away, g.spot, g.leg) = (false, None, (None, 0.0));
            self.placed.does(Change::To(to));
        }
    }
}

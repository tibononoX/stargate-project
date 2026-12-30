//! What whoever walks a world driven by orders meets round him, all of it that the walk itself is stopped by (`walking.rs`): the land, the rocks and
//! trunks, the gate's feet and its DHD, the jumper as its ramp and door are now. Asked where one stands at a place, for a way to be found (`way.rs`).
use std::sync::Arc;

use forms::jumper::told::out_of_ship;
use sim::foot::{BUMP, Ground, RADIUS, Solid};
use sim::met::{RockHere, gate_built, rocks_top};
use sim::ship::LONG;
use world::moment::Chart;

use super::things::Thing;
use super::way::{FINE, Lie, SQUARE};
use crate::berths::all_of;
use crate::boarding::parked_of;
use crate::flown::Flown;
use crate::piloting::Piloting;

/// What is met is gathered so far round him, m: past the squares a way is laid on. He is kept so much farther off it than he needs, in a ship's rooms less, whose ways are narrow. He drops no
/// more than this: off a ramp's foot he jumped onto, and a little more.
const ROUND: f64 = 30.0;
const CLEAR: [f64; 2] = [0.04, 0.02];
const DOWN: f64 = 1.3;

pub struct Meets {
    chart: Chart,
    rocks: Vec<Arc<RockHere>>,
    /// Each with whose it is.
    blocks: Vec<Solid>,
    names: Vec<(usize, &'static str)>,
    floors: Vec<Solid>,
    feet: [f64; 3],
    clear: f64,
}
impl Meets {
    /// Round where one is.
    pub fn of(f: &Flown) -> Meets {
        let (chart, place) = (f.over.under.chart, f.over.place());
        let here = chart.flat(f.at.up, f.over.radius());
        let mut met = crate::underfoot::Met::default();
        if !f.bare {
            met.gather(f.forest.things(), place, &chart, here, ROUND);
            f.forest.trunks(place, &chart, here, ROUND, |x, z, r, foot| met.post(x, z, r, foot));
        }
        let mut m = Meets { chart, rocks: met.rocks, names: vec![(met.blocks.len(), "a rock, a stump or a trunk")], blocks: met.blocks, floors: Vec::new(), feet: [0.0; 3], clear: CLEAR[usize::from(roomed(f).is_some())] };
        if f.by_gate().is_some() {
            let shut = f.gated.as_ref().and_then(|g| g.dialled.as_ref()).and_then(|d| d.moves).and_then(|m| m.wormhole).is_some_and(|w| !w.ready);
            gate_built(shut, &mut m.blocks);
            m.names.push((m.blocks.len(), "the gate or its DHD"));
        }
        // (Of the Tel'tak, what his body meets at his height, as he is: some thousands of boxes, all of it tens of thousands.)
        m.feet = f.feet_by();
        for (b, inside) in all_of(f.ship.as_ref(), f.boarding.as_ref(), &f.berths) {
            inside.near(&parked_of(b), m.feet, Some(ROUND), &mut m.floors, &mut m.blocks);
            m.names.push((m.blocks.len(), b.craft.spec().name));
        }
        m
    }
    /// Whose the k-th block is.
    fn whose(&self, k: usize) -> &'static str {
        self.names.iter().find(|n| k < n.0).map_or("something", |n| n.1)
    }
    /// The ground he meets, given to `with`.
    fn on<T>(&self, f: &mut Flown, with: impl FnOnce(&Ground<'_>) -> T) -> Option<T> {
        let r = f.over.radius();
        let ships: Vec<_> = all_of(f.ship.as_ref(), f.boarding.as_ref(), &f.berths).map(|(b, inside)| (parked_of(b), inside)).collect();
        let (squares, under) = (f.made.squares()?, std::cell::RefCell::new(&mut f.over.under));
        let earth = |x: f64, z: f64| {
            let land = under.borrow_mut().bottom(self.chart.way([x, z], r), squares, f64::INFINITY).unwrap_or(f64::NEG_INFINITY);
            land.max(rocks_top(&self.rocks, [x, self.feet[1], z])).max(ships.iter().map(|(p, inside)| inside.floor_at(p, [x, self.feet[1], z])).fold(f64::NEG_INFINITY, f64::max))
        };
        Some(with(&Ground { earth: &earth, solids: &self.floors, blocks: &self.blocks }))
    }
    /// A way asked of it: `with` is given where one stands at a place, coming to it from a height.
    pub fn stands<T>(&self, f: &mut Flown, with: impl FnOnce(&mut super::way::Stands<'_>) -> T) -> Option<T> {
        self.on(f, |g| {
            with(&mut |[x, z], y, air| {
                if air {
                    return g.fits(x, z, y, RADIUS + self.clear).then_some(y);
                }
                let to = g.surface_at(x, z, y + BUMP);
                (to.is_finite() && to > y - DOWN && g.fits(x, z, to, RADIUS + self.clear)).then_some(to)
            })
        })
    }
    /// How high the foot of the jumper's lowered ramp hangs over the ground, m: down its middle, the farthest behind it that one stands on.
    pub fn ramp_hangs(&self, f: &mut Flown) -> Option<f64> {
        let p = parked_of(&f.ship.as_ref()?.flying.ship);
        let behind = |k: i32| out_of_ship(&p, [0.0, 0.0, -LONG / 2.0 - 4.0 + 0.1 * f64::from(k)]);
        self.on(f, |g| {
            (0..50).find_map(|k| {
                let [x, y, z] = behind(k);
                // (Its floors reach from its foot to some way up it: over them its hull's top, under them the land.)
                let (floor, land) = (g.surface_at(x, z, y + 1.5), (g.earth)(x, z));
                (floor > land + 0.05).then_some(floor - land)
            })
        })?
    }
    /// What stands between a place and another, going straight, his feet at that height: the first of it.
    pub fn between(&self, f: &mut Flown, [x, y, z]: [f64; 3], to: [f64; 2]) -> Option<&'static str> {
        let (dx, dz) = (to[0] - x, to[1] - z);
        let n = (dx.hypot(dz) / 0.1).ceil().max(1.0) as u32;
        self.on(f, |g| (1..=n).find_map(|k| g.stops(x + dx * f64::from(k) / f64::from(n), z + dz * f64::from(k) / f64::from(n), y, RADIUS)))?.map(|k| self.whose(k))
    }
}

/// The ship in whose rooms he stands.
fn roomed(f: &Flown) -> Option<&Piloting> {
    let feet = f.walking.feet()?;
    f.vessels().find(|(p, inside)| inside.is_some_and(|i| i.which_room(&parked_of(&p.flying.ship), feet).is_some())).map(|v| v.0)
}

/// How the squares of a way lie: along the ship in whose rooms he stands, down its middle; else along the one he goes to, or the one at hand; else as the chart does, from where one stands.
pub fn lie(f: &Flown, thing: Thing) -> Lie {
    let round = roomed(f);
    let to = if let Thing::Part(craft, _) = thing { f.vessel(craft) } else { None };
    match (round.or(to.map(|v| v.0)).or(f.ship.as_ref()), f.over.under.chart.at_gate) {
        (Some(s), true) => {
            let p = parked_of(&s.flying.ship);
            let long = p.turn[6].hypot(p.turn[8]).max(1e-9);
            Lie { at: [p.at[0], p.at[2]], along: [p.turn[6] / long, p.turn[8] / long], square: if round.is_some() { FINE } else { SQUARE } }
        }
        _ => Lie { at: f.over.under.chart.flat(f.at.up, f.over.radius()), along: [0.0, 1.0], square: SQUARE },
    }
}

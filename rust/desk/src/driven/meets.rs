//! What whoever walks a world driven by orders meets round him, all of it that the walk itself is stopped by (`walking.rs`): the land, the rocks and
//! trunks, the gate's feet and its DHD, the jumper as its ramp and door are now. Asked where one stands at a place, for a way to be found (`way.rs`).
use std::sync::Arc;

use forms::jumper::told::out_of_ship;
use sim::foot::{BUMP, Ground, RADIUS, Solid};
use sim::met::{RockHere, gate_built, rocks_top};
use sim::ship::LONG;
use world::moment::Chart;

use super::way::Lie;
use sim::teltak::near_in;

use crate::boarding::parked_of;
use crate::flown::Flown;

/// What is met is gathered so far round him, m: past the squares a way is laid on. He is kept so much farther off it than he needs. He drops no
/// more than this: off a ramp's foot he jumped onto, and a little more.
const ROUND: f64 = 30.0;
const CLEAR: f64 = 0.04;
const DOWN: f64 = 1.3;

pub struct Meets {
    chart: Chart,
    rocks: Vec<Arc<RockHere>>,
    /// Each with whose it is.
    blocks: Vec<Solid>,
    names: Vec<(usize, &'static str)>,
    floors: Vec<Solid>,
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
        let mut m = Meets { chart, rocks: met.rocks, names: vec![(met.blocks.len(), "a rock, a stump or a trunk")], blocks: met.blocks, floors: Vec::new() };
        if f.by_gate().is_some() {
            let shut = f.gated.as_ref().and_then(|g| g.dialled.as_ref()).and_then(|d| d.moves).and_then(|m| m.wormhole).is_some_and(|w| !w.ready);
            gate_built(shut, &mut m.blocks);
            m.names.push((m.blocks.len(), "the gate or its DHD"));
        }
        if let (Some(boarding), Some(ship)) = (&f.boarding, &f.ship) {
            let (floors, blocks) = boarding.whole(&ship.flying.ship);
            m.floors = floors;
            m.blocks.extend(blocks);
            m.names.push((m.blocks.len(), "the jumper"));
        }
        // (Of the Tel'tak, what his body meets at his height, as he is: some thousands of boxes, all of it tens of thousands.)
        if let Some((solid, doors, stands)) = f.landed_here() {
            near_in((&mut m.floors, &mut m.blocks), solid, doors, stands, f.feet_by(), ROUND);
            m.names.push((m.blocks.len(), super::things::TELTAK));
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
        let parked = f.boarding.as_ref().zip(f.ship.as_ref()).map(|(b, s)| (b, s.flying.ship));
        let (squares, under) = (f.made.squares()?, std::cell::RefCell::new(&mut f.over.under));
        let earth = |x: f64, z: f64| {
            let land = under.borrow_mut().bottom(self.chart.way([x, z], r), squares, f64::INFINITY).unwrap_or(f64::NEG_INFINITY);
            land.max(rocks_top(&self.rocks, x, z)).max(parked.as_ref().map_or(f64::NEG_INFINITY, |(b, s)| b.floor_at(s, x, z)))
        };
        Some(with(&Ground { earth: &earth, solids: &self.floors, blocks: &self.blocks }))
    }
    /// A way asked of it: `with` is given where one stands at a place, coming to it from a height.
    pub fn stands<T>(&self, f: &mut Flown, with: impl FnOnce(&mut super::way::Stands<'_>) -> T) -> Option<T> {
        self.on(f, |g| {
            with(&mut |[x, z], y, air| {
                if air {
                    return g.fits(x, z, y, RADIUS + CLEAR).then_some(y);
                }
                let to = g.surface_at(x, z, y + BUMP);
                (to.is_finite() && to > y - DOWN && g.fits(x, z, to, RADIUS + CLEAR)).then_some(to)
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

/// How the squares of a way lie: along the jumper where there is one, down its middle; else as the chart does, from where one stands.
pub fn lie(f: &Flown) -> Lie {
    match (&f.ship, f.over.under.chart.at_gate) {
        (Some(s), true) => {
            let p = parked_of(&s.flying.ship);
            let long = p.turn[6].hypot(p.turn[8]).max(1e-9);
            Lie { at: [p.at[0], p.at[2]], along: [p.turn[6] / long, p.turn[8] / long] }
        }
        _ => Lie { at: f.over.under.chart.flat(f.at.up, f.over.radius()), along: [0.0, 1.0] },
    }
}

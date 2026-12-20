//! Who walks over a world flown over: carried on by `sim::foot` on the chart, over the land as it is drawn and the rocks and stumps near him. The
//! way asked is the eye's own, level.
use std::cell::{Cell, RefCell};
use std::sync::Arc;

use sim::foot::{Ground, Input, Mover, Solid, moved};
use sim::met::{RockHere, rocks_top};
use world::moment::{At, Under};
use world::worlds::{Placed, Squares};

/// An eye on foot is so high over its feet, m (today's `bob.ts`); crouched, so much lower.
pub const EYES: f64 = 1.68;
const CROUCHED: f64 = 0.5;
/// How far round him the rocks and stumps he may meet are gathered, m; how far over the ground his feet are kept (today's `NEAR_ROCKS`,
/// `OVER_GROUND`).
const NEAR_ROCKS: f64 = 5.0;
const OVER_GROUND: f64 = 0.008;

/// Him, and what he meets near him, gathered where he last was (on the chart): the rocks as they lie, and all he bumps into.
pub struct Walking {
    walker: Option<Mover>,
    gathered: [f64; 2],
    rocks: Vec<Arc<RockHere>>,
    blocks: Vec<Solid>,
}
impl Default for Walking {
    fn default() -> Walking {
        Walking { walker: None, gathered: [f64::NAN; 2], rocks: Vec::new(), blocks: Vec::new() }
    }
}
impl Walking {
    /// Stood where the eye is from now on: who walked elsewhere is forgotten.
    pub fn stood(&mut self) {
        self.walker = None;
    }
    /// A beat of `s` seconds: where the eye is after it. `things`: what lies among the trees, if any is drawn; `asked`: the way he is asked
    /// to go as he faces (to his right, back), how fast, a jump, a crouch.
    pub fn step(&mut self, (place, squares, under): (&Placed, &Squares, &mut Under), things: Option<&crate::lying::Lying>, at: &At, asked: &Input, s: f64) -> At {
        let (r, chart) = (place.globe.radius, under.chart);
        let [x, z] = chart.flat(at.up, r);
        let under = RefCell::new(under);
        let last = Cell::new(at.y - EYES);
        // (Where its squares are not there yet, the ground as it last was.)
        let land = |x: f64, z: f64| {
            if let Some(ground) = under.borrow_mut().floor(chart.way([x, z], r), squares) {
                last.set(ground);
            }
            last.get()
        };
        // (What he meets, gathered again once he has gone a metre, or the chart was laid anew: the rocks and stumps within reach.)
        if let Some(things) = things.filter(|_| !((self.gathered[0] - x).abs() < 1.0 && (self.gathered[1] - z).abs() < 1.0)) {
            self.gathered = [x, z];
            crate::underfoot::met(things, place, &chart, [x, z], NEAR_ROCKS + 1.5, &mut self.rocks, &mut self.blocks);
            for r in &self.rocks {
                r.solids(&mut self.blocks);
            }
        }
        let rocks = &self.rocks;
        let earth = |x: f64, z: f64| land(x, z).max(rocks_top(rocks, x, z)) + OVER_GROUND;
        let was = self.walker.take().unwrap_or_else(|| Mover::standing([x, earth(x, z), z], 0.0));
        let (sin, cos) = (at.yaw.sin(), at.yaw.cos());
        let input = Input { x: asked.x * cos + asked.z * sin, z: -asked.x * sin + asked.z * cos, ..*asked };
        // (The chart may have been laid anew since: he is where the eye is on it. Under the Earth's pull on every world, as today's game has him.)
        let m = moved(&Mover { x, z, ..was }, &input, &Ground { earth: &earth, blocks: &self.blocks }, s, 1.0);
        self.walker = Some(m);
        At { up: chart.way([m.x, m.z], r), y: m.y + if m.crouched { EYES - CROUCHED } else { EYES }, ..*at }
    }
}

//! Who walks over a world flown over: carried on by `sim::foot` on the chart, over the land as it is drawn and the rocks and stumps near him. The
//! way asked is the eye's own, level; up is a jump, down a crouch; faster, a sprint.
use std::cell::{Cell, RefCell};
use std::sync::Arc;

use sim::foot::{Ground, Input, Mover, Pace, Solid, moved};
use sim::met::{RockHere, rocks_top};
use world::moment::{At, Under};
use world::worlds::{Placed, Squares};

use crate::flown::Hands;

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
    /// A beat of `s` seconds: where the eye is after it. `things`: what lies among the trees, if any is drawn.
    pub fn step(&mut self, (place, squares, under): (&Placed, &Squares, &mut Under), things: Option<&crate::lying::Lying>, at: &At, h: &Hands, s: f64) -> At {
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
        let input = Input { x: h.go[0] * cos - h.go[2] * sin, z: -h.go[0] * sin - h.go[2] * cos, pace: if h.fast > 1.0 { Pace::Sprint } else { Pace::Run }, jump: h.go[1] > 0.0, crouch: h.go[1] < 0.0 };
        // (The chart may have been laid anew since: he is where the eye is on it. Under the Earth's pull on every world, as today's game has him.)
        let m = moved(&Mover { x, z, ..was }, &input, &Ground { earth: &earth, blocks: &self.blocks }, s, 1.0);
        self.walker = Some(m);
        At { up: chart.way([m.x, m.z], r), y: m.y + if m.crouched { EYES - CROUCHED } else { EYES }, ..*at }
    }
}

/// A beat, s.
pub const BEAT: f64 = sim::beat::BEAT;
/// The beats a world flown over goes by, and what was asked in each, while it is kept.
#[derive(Default)]
pub struct Paced {
    beats: sim::beat::Beats,
    kept: Option<Vec<sim::beat::Asked>>,
}
impl Paced {
    /// So many seconds gone by: how many beats are due.
    pub fn due(&mut self, seconds: f64) -> u32 {
        self.beats.due(seconds)
    }
    /// From now on what is asked is kept, beat by beat.
    pub fn keep(&mut self) {
        self.kept = Some(Vec::new());
    }
    /// A beat's asks noted, if they are kept: the hands', the eye's way, a free eye's speed.
    pub fn note(&mut self, h: &Hands, at: &At, (speed, walks): (f64, bool)) {
        if let Some(kept) = &mut self.kept {
            kept.push(sim::beat::Asked { go: h.go, fast: h.fast > 1.0, walks, yaw: at.yaw, pitch: at.pitch, speed });
        }
    }
    /// What was kept, as bytes for a file.
    pub fn written(&self) -> Vec<u8> {
        sim::beat::written(self.kept.as_deref().unwrap_or(&[]))
    }
}
/// Asks read from a file's bytes: each beat's hands, the eye's way (round, down), a free eye's speed and whether it was on foot.
pub fn asked(bytes: &[u8]) -> Vec<(Hands, [f64; 2], (f64, bool))> {
    sim::beat::read(bytes).iter().map(|a| (Hands { go: a.go, fast: if a.fast { 5.0 } else { 1.0 } }, [a.yaw, a.pitch], (a.speed, a.walks))).collect()
}

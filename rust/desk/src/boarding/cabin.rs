//! The jumper as one walks to it and aboard it (today's `CameraTrial.tsx` with `jumperHere.ts`): its ramp and its door going where they were last sent, its lamps as who is near or in it asks,
//! what one walks on in it, bumps into and looks at. Rules of its own: `sim::aboard`.
use std::sync::Arc;

use forms::jumper::bulkhead::{PASSAGE, THICK as WALL, aft_face};
use forms::jumper::cabin::{bulkhead_at, floor};
use forms::jumper::cockpit::seats;
use forms::jumper::hull::make_jumper;
use forms::jumper::ramp::{EASE, SECONDS, hinge, ramp_down, ramp_end, taken_up};
use forms::jumper::shape::SHAPE;
use forms::jumper::solid::plate::Now;
use forms::jumper::solid::{Floor, ShipSolid, solid_now, solid_of};
use forms::jumper::told::{Look, Parked, into_ship, out_of_ship};
use sim::aboard::groups::{Held, Lit};
use sim::aboard::in_view::Gaze;
use sim::aboard::lamps::{InCabin, LAMPS_ALL, LAMPS_DARK, LampsKept, LampsWay, cabin_for, lamps_asked, lamps_kept, lamps_on, lamps_shown, lamps_soon};
use sim::aboard::used::{ShipPart, Twice, does_to, looked_within, used_by};
use sim::aboard::{PARKED_LOOK, Spot, blocks_near_in, down, floor_at, floors_near_in, in_its_way, ship_room};
use sim::craft::Craft;
use sim::foot::Solid;
use sim::ship::{Body, STANDS, V3, Way, way_on};
use sim::used::Met;

use super::roomed::nearer;
use super::{Inside, Lined, Looks, Post, Who, parked_of};

/// So far round him what of it he may meet is gathered, m (today's).
const NEAR: f64 = 2.0;
/// Its ramp rests on ground so much higher at its end than under its hull, or so much lower, m; on lower yet, or on none, as on level ground.
const RESTS: [f64; 2] = [0.5, 0.7];
/// Its hull as posts, for what flies by.
const POSTS: [Post; 8] = [
    ([-0.75, -3.4], 2.6, 1.05),
    ([0.75, -3.4], 2.6, 1.05),
    ([-0.75, -1.1], 2.6, 1.05),
    ([0.75, -1.1], 2.6, 1.05),
    ([-0.75, 1.1], 2.6, 1.05),
    ([0.75, 1.1], 2.6, 1.05),
    ([-0.75, 3.4], 2.6, 1.05),
    ([0.75, 3.4], 2.6, 1.05),
];
/// A seat of its cockpit from its side: fore of its back's foot, over the floor, m. (Not what is behind its foot: the knees of the seat there.)
const SEAT_SIDE: [[f64; 2]; 8] = [[-0.10, 0.07], [0.50, 0.07], [0.50, 0.74], [0.20, 0.74], [0.20, 1.20], [-0.24, 1.20], [-0.24, 0.80], [-0.10, 0.62]];
/// How high over the ground its shade under it is felt from below, m (`Look::low`).
const REACH: f64 = 2.5;
const SURE_SAYS: &str = "Confirm: lower the ramp";

#[derive(Clone)]
pub struct Cabin {
    /// (One for all the jumpers there are, but for one whose ramp came to rest on ground of its own.)
    solid: Arc<ShipSolid>,
    now: Now,
    ramp: (Way, f64),
    /// Asked for off the ground, it waits to be asked again.
    twice: Twice,
    door: (Way, f64),
    kept: LampsKept,
    lamps: LampsWay,
    /// What its ramp takes up shut, a little more than it all round (`ramp::taken_up`): how it is outlined.
    outline: Arc<(Vec<[f64; 2]>, [f64; 2])>,
    /// The ramp's turn and the door's way what one walks on was made for.
    at: [f64; 2],
    /// How near the ground it is (`Look::low`).
    low: f64,
}
/// Made from its finest model: some 0.7 s, so by a thread of the jobs as the run begins.
pub fn made() -> Box<dyn Inside> {
    Box::new(Cabin::with(Arc::new(solid_of(&make_jumper(&SHAPE, 0), STANDS, down()))))
}
/// What of its floors one walks on: not its tops, the last of them.
fn walked<'a>(now: &'a Now, solid: &ShipSolid) -> &'a [Floor] {
    &now.floors[..now.floors.len() - solid.tops.len()]
}
impl Cabin {
    /// As it is parked (today's: its ramp up, its door open), what one walks on in it made already.
    fn with(solid: Arc<ShipSolid>) -> Cabin {
        let now = solid_now(&solid, 0.0, 1.0);
        Cabin {
            solid,
            now,
            ramp: (Way { at: 0.0, speed: 0.0 }, 0.0),
            twice: Twice::default(),
            door: (Way { at: 1.0, speed: 0.0 }, 1.0),
            kept: LampsKept::default(),
            lamps: LAMPS_DARK,
            outline: Arc::new(taken_up(0.01)),
            at: [0.0, 1.0],
            low: 1.0,
        }
    }
    /// Its ramp to rest on the ground there is at its end (`ground`: the land's height on the chart). It went down as far on any ground: the end hung
    /// over ground that falls away from its hull, higher than a step, and one could not walk up it (ticket 99).
    fn rests_on(&mut self, b: &Body, ground: &mut dyn FnMut(f64, f64) -> f64) {
        let parked = parked_of(b);
        // (How far its end is over the ground, where it is the least.)
        let mut over = |turn: f64| {
            let [y, z] = ramp_end(turn);
            [-0.7, 0.0, 0.7].into_iter().fold(f64::INFINITY, |least: f64, x| {
                let [x, y, z] = out_of_ship(&parked, [x, y + STANDS, z]);
                least.min(y - ground(x, z))
            })
        };
        let (mut up, mut on) = (ramp_down(STANDS - RESTS[0]), ramp_down(STANDS + RESTS[1]));
        if over(on) > 0.0 {
            return Arc::make_mut(&mut self.solid).rests(down());
        }
        for _ in 0..12 {
            let mid = 0.5 * (up + on);
            if over(mid) > 0.0 { up = mid } else { on = mid }
        }
        Arc::make_mut(&mut self.solid).rests(on);
    }
}
impl Inside for Cabin {
    fn craft(&self) -> Craft {
        Craft::Jumper
    }
    fn confirms(&self) -> [&'static str; 4] {
        ["In flight. Press again to lower the ramp", "No air outside. Press again to lower the ramp", "Thin air outside. Press again to lower the ramp", SURE_SAYS]
    }
    fn beat(&mut self, b: &Body, who: &Who, ground: &mut dyn FnMut(f64, f64) -> f64, dt: f64) {
        if self.ramp.1 > 0.0 && self.ramp.0.at == 0.0 {
            self.rests_on(b, ground);
        }
        // (Stood on it, or in flight mode, it is not asked.)
        let land = std::cell::RefCell::new(ground);
        let over = if b.touching { 0.0 } else if b.flies { REACH } else { b.height_over(&|x, z| land.borrow_mut()(x, z)) };
        self.low = nearer(self.low, over, REACH, dt);
        self.twice = self.twice.beat(!b.touching, dt);
        self.ramp.0 = way_on(self.ramp.0, self.ramp.1, dt, [SECONDS, EASE]);
        self.door.0 = way_on(self.door.0, self.door.1, dt, forms::jumper::bulkhead::DOORS);
        // (Its engine on, all lit wherever one's feet are, its dashboard too with nobody at it (the owner, 2026-12-27: "leaving the seat should leave the
        // consoles/dashboard lit up"): they went out a moment after it took off, one's feet still where one had stood, ticket 97.)
        self.kept = if b.on || who.set.power == Held::On {
            LampsKept { lamps: LAMPS_ALL, away: 0.0 }
        } else {
            lamps_kept(self.kept, lamps_asked(self.kept.lamps, &parked_of(b), who.feet, who.flies), dt)
        };
        self.lamps = lamps_on(self.lamps, self.kept.lamps, dt);
        // (Made anew only as its ramp or its door moves.)
        let at = [self.solid.down * self.ramp.0.at, self.door.0.at];
        if at != self.at {
            (self.now, self.at) = (solid_now(&self.solid, at[0], at[1]), at);
        }
    }
    fn goes(&self) -> [[f64; 2]; 2] {
        [&self.ramp, &self.door].map(|w| [w.0.at, w.1])
    }
    fn sounds(&self) -> (Way, [bool; 4]) {
        let l = self.kept.lamps;
        (self.ramp.0, [l.aft, l.cockpit, l.sides, l.dash])
    }
    fn looked(&self, (p, eye, way): Looks, reach: f64) -> Option<Met<ShipPart>> {
        looked_within(&self.solid, &self.now, &p, (eye, way, eye), reach)
    }
    /// (Its ramp by its own outline, however far down it is; its door by its doorway, which leans as its wall does; a cockpit's seat by its side, the dashboard's edge over its knees.)
    fn lined(&self, part: ShipPart, spot: Spot) -> Option<Lined<'_>> {
        Some(match part {
            ShipPart::Ramp => {
                let (line, [from, to]) = &*self.outline;
                let all = |k: usize, by: fn(f64, f64) -> f64| line.iter().map(|p| p[k]).reduce(by).unwrap_or(0.0);
                Lined::Ramp(Spot { lo: [all(0, f64::min), *from, all(1, f64::min)], hi: [all(0, f64::max), *to, all(1, f64::max)] }, line, self.at[0])
            }
            ShipPart::Door => {
                let corner = |x: f64, h: f64| [x * PASSAGE.half, floor() + h, aft_face(bulkhead_at(), h) + 0.5 * WALL];
                let [head, foot] = [PASSAGE.high, 0.0];
                Lined::Through([corner(-1.0, foot), corner(1.0, foot), corner(1.0, head), corner(-1.0, head), corner(-1.0, head), corner(-1.0, head)])
            }
            ShipPart::Place(k) if k < seats().len() => Lined::Side(spot, [spot.lo[2] + 0.12, spot.lo[1]], &SEAT_SIDE, [0.0; 2]),
            ShipPart::Place(_) => Lined::within(spot),
            ShipPart::Hood | ShipPart::Starter => return None,
        })
    }
    fn spot(&self, part: ShipPart) -> Option<Spot> {
        used_by(&self.solid).find(|u| u.0 == part).map(|u| u.1)
    }
    fn in_its_way(&self, part: ShipPart, parked: &Parked, him: V3) -> bool {
        in_its_way(part, &self.solid, parked, [him[0], him[2]])
    }
    fn ramp(&mut self, b: &Body) {
        let (twice, goes) = self.twice.asked(self.ramp.1 <= 0.0, !b.touching);
        self.twice = twice;
        if goes {
            self.ramp.1 = if self.ramp.1 > 0.0 { 0.0 } else { 1.0 };
        }
    }
    fn door(&mut self) {
        self.door.1 = if self.door.1 > 0.0 { 0.0 } else { 1.0 };
    }
    fn waits(&self) -> bool {
        self.twice.waits()
    }
    fn says(&self, part: ShipPart) -> &'static str {
        if part == ShipPart::Ramp && self.waits() { SURE_SAYS } else { does_to(part, [self.ramp.1, self.door.1]) }
    }
    fn look(&self, b: &Body) -> Look {
        Look { drive: b.drive, pods: b.pods.at, turn: self.solid.down * self.ramp.0.at, door: self.door.0.at, low: self.low, ..PARKED_LOOK }
    }
    fn lamps(&self) -> [Lit; 2] {
        [lamps_shown(self.lamps), lamps_soon(self.kept.lamps)].map(|w| [w.cockpit, w.aft, w.sides, w.dash, 0.0, 0.0])
    }
    fn seen(&self, p: &Parked, lit: &Lit, eye: &Gaze, flown: f64) -> InCabin {
        cabin_for(p, [lit[0], lit[1]], eye, Some(lit[2].max(lit[3])), flown, [self.ramp.0.at, self.door.0.at])
    }
    fn floors(&self) -> &[Floor] {
        walked(&self.now, &self.solid)
    }
    fn near(&self, p: &Parked, feet: V3, reach: Option<f64>, solids: &mut Vec<Solid>, blocks: &mut Vec<Solid>) {
        let (at, reach) = ([feet[0], feet[2]], reach.unwrap_or(NEAR));
        // (Room for all of it the first time.)
        solids.reserve(self.now.floors.len());
        blocks.reserve(self.now.boxes.len());
        floors_near_in(solids, &self.now.floors, p, ([0.0; 2], at), reach);
        blocks_near_in(blocks, &self.now.boxes, p, ([0.0; 2], at), reach);
    }
    fn floor_at(&self, p: &Parked, [x, _, z]: V3) -> f64 {
        floor_at(self.floors(), p, x, z)
    }
    fn room(&self, p: &Parked, from: V3, way: V3, far: f64) -> f64 {
        ship_room(&self.solid, &self.now.moving, p, from, way, far)
    }
    fn posts(&self) -> &[Post] {
        &POSTS
    }
    fn which_room(&self, p: &Parked, feet: V3) -> Option<&'static str> {
        if !sim::aboard::aboard_at(&self.now.floors, p, feet) {
            return None;
        }
        let z = into_ship(p, feet, false)[2];
        Some(if z > bulkhead_at() {
            "in its cockpit"
        } else if z > hinge()[1] {
            "in its cabin"
        } else {
            "on its ramp"
        })
    }
    fn copied(&self) -> Box<dyn Inside> {
        Box::new(self.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Down on ground that falls away from its hull, or climbs, its ramp's end is on it, and what one walks on with it (ticket 99); on level ground, as
    /// today's; over none, as on level.
    #[test]
    fn its_ramp_rests_on_the_ground_there_is() {
        let mut g = Cabin::with(Arc::new(solid_of(&make_jumper(&SHAPE, 0), STANDS, down())));
        let b = Body::parked([0.0, 10.0, 0.0], 0.0);
        let foot = sim::views::foot_of(&b)[1];
        let level = g.solid.deck;
        for (slope, name) in [(0.0, "level"), (0.12, "falling away"), (-0.07, "climbing")] {
            // (Level under its hull; past it, so much down a metre.)
            let ground = |_: f64, z: f64| foot + slope * (z + 0.5 * sim::ship::LONG).min(0.0);
            g.rests_on(&b, &mut |x, z| ground(x, z));
            let ([y, z], deck) = (ramp_end(g.solid.down), g.solid.deck);
            let (off, step) = (foot + STANDS + y - ground(0.0, z), foot + STANDS + deck.top0 - ground(0.0, deck.z0));
            println!("{name}: {:.1} degrees down, its end {off:.4} m over the ground, a step of {step:.3} m on it", g.solid.down.to_degrees());
            assert!(off.abs() < 2e-3 && step > 0.0 && step < sim::foot::STEP, "{name}: {off} m over it, a step of {step} m");
        }
        g.rests_on(&b, &mut |_, _| foot - 50.0);
        assert!((g.solid.down - down()).abs() < 1e-12 && (g.solid.deck.top0 - level.top0).abs() < 1e-9, "over none: {:?} against {level:?}", g.solid.deck);
    }
}

//! A ship whose rooms are told by its `craft::Rooms`, as one walks to it and aboard it: all of it read from there and from its model's solid (`sim::rooms`), nothing of any one ship here.
use std::cell::RefCell;
use std::sync::Arc;

use forms::jumper::solid::Floor;
use forms::jumper::told::{Look, Parked};
use forms::teltak::solid::HullSolid;
use sim::aboard::groups::{GROUPS, Lit};
use sim::aboard::in_view::Gaze;
use sim::aboard::lamps::{InCabin, OUT_OF_IT};
use sim::aboard::power::Power;
use sim::aboard::used::{ShipPart, Twice};
use sim::aboard::{PARKED_LOOK, Spot};
use sim::craft::{Craft, Rooms};
use sim::foot::Solid;
use sim::rooms::{Doors, Stands, floor, floors_in, gear_must, in_hatch, looked, near_in, room, room_seen, within};
use sim::seated::flies_from;
use sim::ship::{Body, V3, Way};
use sim::used::Met;

use super::{Inside, Lined, Looks, Post, Who, is_small};

/// So far round him what of it he may meet is gathered, m; room from the start for so many of its boxes (2,755 at the most, walked all round the Tel'tak and through it).
const NEAR: f64 = 1.2;
const MET: usize = 4096;
/// How long its lamps take to come up with its power, and to go out, s (S04E14, 12:47 to 12:49).
const COMES: f64 = 1.6;
const GOES: f64 = 0.8;
/// How high over the ground its shade under it is felt from below, m: from there on the ground is as light as any.
const REACH: f64 = 6.0;
/// The same for any ship, from as high as its is felt (`reach`): it comes to that within a second, whatever was asked of it.
pub(super) fn nearer(was: f64, over: f64, reach: f64, dt: f64) -> f64 {
    was + (1.0 - (over / reach).clamp(0.0, 1.0) - was).clamp(-dt, dt)
}

#[derive(Clone)]
pub struct Roomed {
    craft: Craft,
    rooms: &'static Rooms,
    solid: Arc<HullSolid>,
    doors: Doors,
    /// Its floors, its hatch's way in as far out as it was when they were laid.
    floors: Vec<Floor>,
    at: f64,
    /// What of it was asked and cannot be, and why: said a moment.
    kept: (Twice, &'static str),
    /// Its power, by the rule every ship's goes by, and how far its lamps have come up with it: without it none of them is lit (the owner, 2026-12-28).
    power: Power,
    lit: f64,
    /// How near the ground it is (`Look::low`).
    low: f64,
}
/// It made from its model, by a thread of the jobs as the run begins.
pub fn made(craft: Craft, rooms: &'static Rooms) -> Box<dyn Inside> {
    Box::new(Roomed::with(craft, rooms, Arc::new((rooms.solid)(&(craft.spec().model)(1)))))
}
impl Roomed {
    fn with(craft: Craft, rooms: &'static Rooms, solid: Arc<HullSolid>) -> Roomed {
        let (doors, mut floors) = (Doors::default(), Vec::new());
        floors_in(&mut floors, craft, &solid, &doors);
        Roomed { craft, rooms, solid, doors, floors, at: 0.0, kept: (Twice::default(), ""), power: Power::default(), lit: 0.0, low: 1.0 }
    }
    fn keeps(&mut self, why: &'static str) {
        self.kept = (Twice::default().asked(true, true).0, why);
    }
    fn stands(&self, parked: &Parked) -> Stands {
        Stands { craft: self.craft, parked: *parked }
    }
}
impl Inside for Roomed {
    fn craft(&self) -> Craft {
        self.craft
    }
    fn confirms(&self) -> [&'static str; 4] {
        ["In flight. Press again to open the hatch", "No air outside. Press again to open the hatch", "Thin air outside. Press again to open the hatch", "Confirm: open the hatch"]
    }
    fn beat(&mut self, b: &Body, who: &Who, ground: &mut dyn FnMut(f64, f64) -> f64, dt: f64) {
        let met = in_hatch(&self.doors, &Stands::of(b), who.feet);
        let ground = RefCell::new(ground);
        // (Stood on it, it is not asked; in flight mode, its landing gear in, it matters to nothing.)
        let mut over = if b.touching { 0.0 } else { REACH };
        let must = gear_must(b, || { over = b.height_over(&|x, z| ground.borrow_mut()(x, z)); over }, self.rooms.gear.0[0]);
        self.low = nearer(self.low, over, REACH, dt);
        self.doors.beat(self.rooms, dt, (met, !b.touching), must);
        self.kept.0 = self.kept.0.beat(true, dt);
        self.power = self.power.beat((who.flies, b.on), who.set.power, dt);
        self.lit = if self.power.on { (self.lit + dt / COMES).min(1.0) } else { (self.lit - dt / GOES).max(0.0) };
        let at = self.doors.open()[0];
        if at != self.at {
            floors_in(&mut self.floors, self.craft, &self.solid, &self.doors);
            self.at = at;
        }
    }
    fn goes(&self) -> [[f64; 2]; 2] {
        [ShipPart::Ramp, ShipPart::Door].map(|p| self.doors.goes(p))
    }
    fn hood_goes(&self) -> [f64; 2] {
        self.doors.goes(ShipPart::Hood)
    }
    fn sounds(&self) -> (Way, [bool; 4]) {
        (self.doors.ways()[1], [false; 4])
    }
    fn others_heard(&self) -> [Way; 2] {
        let [gear, _, door] = self.doors.ways();
        [gear, door]
    }
    fn looked(&self, (p, eye, way): Looks, reach: f64) -> Option<Met<ShipPart>> {
        looked(&self.solid, &self.doors, &self.stands(&p), (eye, way), reach)
    }
    /// (Its hatch by its face, as far out as that is; its hold's door by its way through, not the panels that work them; a pilot's seat by its side, for its cockpit's wall is as near as its cushion.)
    fn lined(&self, part: ShipPart, spot: Spot) -> Option<Lined<'_>> {
        Some(match part {
            ShipPart::Hood | ShipPart::Starter => return None,
            ShipPart::Ramp | ShipPart::Door if is_small(&spot) => return None,
            ShipPart::Ramp => Lined::Through((self.rooms.mouth)(self.doors.way_in())),
            ShipPart::Door => Lined::Through(self.craft.spec().openings[3]),
            ShipPart::Place(k) if flies_from(self.craft, k) => {
                let ([x0, y0, z0], [x1, ..]) = (spot.lo, spot.hi);
                Lined::Side(Spot { lo: [x0 - 0.015, y0, z0], hi: [x1 + 0.015, spot.hi[1], spot.hi[2]] }, [z0 + 0.72, y0], self.rooms.seat, [1.3, 0.55])
            }
            ShipPart::Place(_) => Lined::within(spot),
        })
    }
    fn spot(&self, part: ShipPart) -> Option<Spot> {
        let used = (self.rooms.used)(self.doors.way_in()).map(|[lo, hi]| Spot { lo, hi });
        match part {
            ShipPart::Ramp => Some(used[0]),
            ShipPart::Door => Some(used[1]),
            ShipPart::Place(k) => self.craft.seats().get(k).map(|p| p.spot),
            ShipPart::Hood | ShipPart::Starter => {
                let start = (self.rooms.start?.used)(self.doors.goes(ShipPart::Hood)[0]);
                start[usize::from(part == ShipPart::Starter)].map(|[lo, hi]| Spot { lo, hi })
            }
        }
    }
    fn ramp(&mut self, b: &Body) {
        let wings = b.pods.at.max(if b.flies { 1.0 } else { 0.0 });
        if self.doors.open()[0] == 0.0 && wings > 0.0 {
            self.keeps("Wings out: the hatch stays shut");
        }
        self.doors.hatch(!b.touching, wings);
    }
    fn door(&mut self) {
        self.doors.door();
    }
    fn gear(&mut self) {
        if let Some(why) = self.doors.gear() {
            self.keeps(why);
        }
    }
    fn gear_goes(&self) -> Option<[f64; 2]> {
        Some(self.doors.gear_goes())
    }
    fn hood(&mut self) {
        self.doors.hood();
    }
    fn waits(&self) -> bool {
        self.doors.waits()
    }
    fn warns(&self) -> Option<&'static str> {
        self.kept.0.waits().then_some(self.kept.1)
    }
    fn clears_pods(&self) -> bool {
        self.doors.is_shut()
    }
    fn shuts(&mut self) {
        self.doors.shuts();
    }
    fn says(&self, part: ShipPart) -> &'static str {
        self.doors.says(self.craft, part, self.power.engine)
    }
    fn look(&self, b: &Body) -> Look {
        let ([hatch, door], hood) = (self.doors.open(), self.doors.goes(ShipPart::Hood)[0]);
        Look { drive: b.drive, turn: hatch, pods: b.pods.at, door: hatch, weapons: door, gear: self.doors.way_in()[0], hood, low: self.low, ..PARKED_LOOK }
    }
    fn lamps(&self) -> [Lit; 2] {
        // (Up with its power, gently; asked for lit as soon as that is on.)
        let up = self.lit * self.lit * (3.0 - 2.0 * self.lit);
        [up, if self.power.on { 1.0 } else { 0.0 }].map(|l| [self.rooms.lamps * l; GROUPS])
    }
    fn seen(&self, p: &Parked, lit: &Lit, eye: &Gaze, _: f64) -> InCabin {
        room_seen(&self.doors, &self.stands(p), lit, eye).unwrap_or(OUT_OF_IT)
    }
    fn floors(&self) -> &[Floor] {
        &self.floors
    }
    fn near(&self, p: &Parked, feet: V3, reach: Option<f64>, solids: &mut Vec<Solid>, blocks: &mut Vec<Solid>) {
        solids.reserve(MET / 4);
        blocks.reserve(MET);
        near_in((solids, blocks), &self.solid, &self.floors, &self.doors, &self.stands(p), feet, reach.unwrap_or(NEAR));
    }
    fn floor_at(&self, p: &Parked, at: V3) -> f64 {
        floor(&self.solid, &self.floors, &self.stands(p), at)
    }
    fn room(&self, p: &Parked, from: V3, way: V3, far: f64) -> f64 {
        room(&self.solid, &self.doors, &self.stands(p), from, way, far)
    }
    fn posts(&self) -> &[Post] {
        &self.solid.posts
    }
    fn which_room(&self, p: &Parked, feet: V3) -> Option<&'static str> {
        let s = self.stands(p);
        within(&self.doors, &s, feet).then(|| if in_hatch(&self.doors, &s, feet) { "in its hatch" } else { "in its rooms" })
    }
    fn copied(&self) -> Box<dyn Inside> {
        Box::new(self.clone())
    }
}

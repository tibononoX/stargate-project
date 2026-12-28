//! A ship whose rooms are told by its `craft::Rooms`, as one walks to it and aboard it: all of it read from there and from its model's solid (`sim::rooms`), nothing of any one ship here.
use std::sync::Arc;

use forms::jumper::solid::Floor;
use forms::jumper::told::{Look, Parked};
use forms::teltak::solid::HullSolid;
use sim::aboard::lamps::InCabin;
use sim::aboard::used::{ShipPart, Twice};
use sim::aboard::{PARKED_LOOK, Spot};
use sim::craft::{Craft, Rooms};
use sim::foot::Solid;
use sim::rooms::{Doors, Stands, floor, floors_in, in_hatch, looked, near_in, room, room_seen, within};
use sim::ship::{Body, V3, Way};

use super::{Inside, Looks, Post, Who};

/// So far round him what of it he may meet is gathered, m; room from the start for so many of its boxes (2,755 at the most, walked all round the Tel'tak and through it).
const NEAR: f64 = 1.2;
const MET: usize = 4096;

#[derive(Clone)]
pub struct Roomed {
    craft: Craft,
    rooms: &'static Rooms,
    solid: Arc<HullSolid>,
    doors: Doors,
    /// Its floors, its hatch's way in as far out as it was when they were laid.
    floors: Vec<Floor>,
    at: f64,
    /// Its hatch asked for with its wings in its way: said a moment.
    wings: Twice,
}
/// It made from its model, by a thread of the jobs as the run begins.
pub fn made(craft: Craft, rooms: &'static Rooms) -> Box<dyn Inside> {
    Box::new(Roomed::with(craft, rooms, Arc::new((rooms.solid)(&(craft.spec().model)(1)))))
}
impl Roomed {
    fn with(craft: Craft, rooms: &'static Rooms, solid: Arc<HullSolid>) -> Roomed {
        let (doors, mut floors) = (Doors::default(), Vec::new());
        floors_in(&mut floors, craft, &solid, &doors);
        Roomed { craft, rooms, solid, doors, floors, at: 0.0, wings: Twice::default() }
    }
    fn stands(&self, parked: &Parked) -> Stands {
        Stands { craft: self.craft, parked: *parked }
    }
}
impl Inside for Roomed {
    fn craft(&self) -> Craft {
        self.craft
    }
    fn confirms(&self) -> [&'static str; 3] {
        ["In flight. Press again to open the hatch", "No air outside. Press again to open the hatch", "Confirm: open the hatch"]
    }
    fn beat(&mut self, b: &Body, who: &Who, _: &mut dyn FnMut(f64, f64) -> f64, dt: f64) {
        let met = in_hatch(&self.doors, &Stands::of(b), who.feet);
        self.doors.beat(self.rooms, dt, (met, !b.touching));
        self.wings = self.wings.beat(true, dt);
        let at = self.doors.open()[0];
        if at != self.at {
            floors_in(&mut self.floors, self.craft, &self.solid, &self.doors);
            self.at = at;
        }
    }
    fn goes(&self) -> [[f64; 2]; 2] {
        [ShipPart::Ramp, ShipPart::Door].map(|p| self.doors.goes(p))
    }
    fn sounds(&self) -> (Way, [bool; 4]) {
        (self.doors.ways()[1], [false; 4])
    }
    fn others_heard(&self) -> [Way; 2] {
        let [slides, _, door] = self.doors.ways();
        [slides, door]
    }
    fn looked(&self, (p, eye, way): Looks, reach: f64) -> Option<(ShipPart, f64)> {
        looked(&self.solid, &self.doors, &self.stands(&p), (eye, way), reach)
    }
    fn spot(&self, part: ShipPart) -> Option<Spot> {
        let used = (self.rooms.used)(self.doors.way_in()).map(|[lo, hi]| Spot { lo, hi });
        match part {
            ShipPart::Ramp => Some(used[0]),
            ShipPart::Door => Some(used[1]),
            ShipPart::Place(k) => self.craft.seats().get(k).map(|p| p.spot),
        }
    }
    fn ramp(&mut self, b: &Body) {
        let wings = b.pods.at.max(if b.flies { 1.0 } else { 0.0 });
        if self.doors.open()[0] == 0.0 && wings > 0.0 {
            self.wings = Twice::default().asked(true, true).0;
        }
        self.doors.hatch(!b.touching, wings);
    }
    fn door(&mut self) {
        self.doors.door();
    }
    fn waits(&self) -> bool {
        self.doors.waits()
    }
    fn warns(&self) -> Option<&'static str> {
        self.wings.waits().then_some("Wings out: the hatch stays shut")
    }
    fn clears_pods(&self) -> bool {
        self.doors.is_shut()
    }
    fn shuts(&mut self) {
        self.doors.shuts();
    }
    fn says(&self, part: ShipPart) -> &'static str {
        self.doors.says(self.craft, part)
    }
    fn look(&self, b: &Body) -> Look {
        let [hatch, door] = self.doors.open();
        Look { power: [self.rooms.lamps; 2], panels: None, drive: b.drive, turn: hatch, pods: b.pods.at, door: hatch, weapons: door, slid: self.doors.way_in()[0], ..PARKED_LOOK }
    }
    fn soon(&self) -> ([f64; 2], [f64; 2]) {
        ([self.rooms.lamps; 2], [self.rooms.lamps; 2])
    }
    fn seen(&self, p: &Parked, power: [f64; 2], eye: V3, _: f64, _: f64) -> InCabin {
        room_seen(&self.doors, &self.stands(p), power[0], eye).unwrap_or(InCabin { share: 0.0, opens: 0.0, lux: 0.0, day: 0.0 })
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

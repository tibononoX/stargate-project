//! The parked jumper as one walks to it, aboard it and sits down in it (today's `CameraTrial.tsx` with `jumperHere.ts`, `seated.ts`): its ramp
//! and its door going where the use key last sent them, its lamps as who is near or in it asks, what one walks on in it and what one looks at;
//! sat down in a pilot's seat over `SIT` seconds, then flying it; up from it, standing where one sat.
use forms::jumper::hull::make_jumper;
use forms::jumper::ramp::{EASE, SECONDS};
use forms::jumper::shape::SHAPE;
use forms::jumper::solid::plate::Now;
use forms::jumper::solid::{ShipSolid, solid_now, solid_of};
use forms::jumper::told::{Look, Parked};
use sim::aboard::lamps::{LAMPS_DARK, LampsKept, LampsWay, lamps_asked, lamps_kept, lamps_look, lamps_on, lamps_shown};
use sim::aboard::used::{ShipPart, looked_at};
use sim::aboard::{PARKED_LOOK, blocks_near, down, floor_at, floors_near};
use sim::foot::Solid;
use sim::seated::{Seat, Stood};
use sim::ship::{Body, STANDS, Way, matrix_of, way_on};

/// So far round him what of it he may meet is gathered, m (today's).
const NEAR: f64 = 2.0;

/// Sitting down: so far set into it (0 to 1), how he stood, where, which place.
pub struct Sitting {
    pub t: f64,
    pub from: Stood,
    pub seat: Seat,
    pub place: usize,
}
/// What one walks on near it now: floors and steps, what one bumps into, and the floor under a place.
pub struct ShipGround {
    pub solids: Vec<Solid>,
    pub blocks: Vec<Solid>,
    walked: Vec<forms::jumper::solid::Floor>,
    parked: Parked,
}
impl ShipGround {
    pub fn floor(&self, x: f64, z: f64) -> f64 {
        floor_at(&self.walked, &self.parked, x, z)
    }
}
pub struct Boarding {
    pub solid: ShipSolid,
    pub now: Now,
    ramp: (Way, f64),
    door: (Way, f64),
    kept: LampsKept,
    lamps: LampsWay,
    pub sitting: Option<Sitting>,
    /// The ramp's turn and the door's way what one walks on was made for.
    at: [f64; 2],
}
/// Where it stands, as what one walks on in it reckons: at its foot, turned as it is.
pub fn parked_of(b: &Body) -> Parked {
    Parked { at: sim::views::foot_of(b), turn: matrix_of(b.q) }
}
impl Default for Boarding {
    fn default() -> Boarding {
        let solid = solid_of(&make_jumper(&SHAPE, 0), STANDS, down());
        let now = solid_now(&solid, 0.0, 1.0);
        // (As today's parks it: its ramp up, its door open.)
        Boarding { solid, now, ramp: (Way { at: 0.0, speed: 0.0 }, 0.0), door: (Way { at: 1.0, speed: 0.0 }, 1.0), kept: LampsKept::default(), lamps: LAMPS_DARK, sitting: None, at: [0.0, 1.0] }
    }
}
impl Boarding {
    /// A beat of `dt` s: its ramp and door on their way, its lamps as asked (`feet`: where one's feet are; `seated` in a pilot's seat), what
    /// one walks on in it as they are.
    pub fn beat(&mut self, b: &Body, feet: [f64; 3], seated: bool, dt: f64) {
        self.ramp.0 = way_on(self.ramp.0, self.ramp.1, dt, [SECONDS, EASE]);
        self.door.0 = way_on(self.door.0, self.door.1, dt, forms::jumper::bulkhead::DOORS);
        self.kept = lamps_kept(self.kept, lamps_asked(self.kept.lamps, &parked_of(b), feet, seated), dt);
        self.lamps = lamps_on(self.lamps, self.kept.lamps, dt);
        // (Made anew only as its ramp or its door moves.)
        let at = [down() * self.ramp.0.at, self.door.0.at];
        if at != self.at {
            (self.now, self.at) = (solid_now(&self.solid, at[0], at[1]), at);
        }
    }
    /// The ramp up or down.
    pub fn ramp(&mut self) {
        self.ramp.1 = if self.ramp.1 > 0.0 { 0.0 } else { 1.0 };
    }
    /// How it is shown now (but its power, its drive and its pods, its body's).
    pub fn look(&self, b: &Body) -> Look {
        let (power, panels) = lamps_look(lamps_shown(self.lamps));
        Look { power, panels: Some(panels), drive: b.drive, pods: b.pods.at, turn: down() * self.ramp.0.at, door: self.door.0.at, ..PARKED_LOOK }
    }
    /// What one walks on near `at` (on the chart), its floors only where it stands square on the ground.
    pub fn ground(&self, b: &Body, at: [f64; 2]) -> ShipGround {
        let parked = parked_of(b);
        let walked = self.now.floors[..self.now.floors.len() - self.solid.tops.len()].to_vec();
        ShipGround { solids: floors_near(&self.now.floors, &parked, [0.0; 2], at, NEAR), blocks: blocks_near(&self.now.boxes, &parked, [0.0; 2], at, NEAR), walked, parked }
    }
    /// What the use key does to what one looks at from `eye` along `way` (`head`: one's head): a place sat in (its number), else the ramp or
    /// the door sent the other way; none: nothing there.
    pub fn used(&mut self, b: &Body, eye: [f64; 3], way: [f64; 3], head: [f64; 3]) -> Option<usize> {
        match looked_at(&self.solid, &self.now, &parked_of(b), eye, way, head)? {
            ShipPart::Place(k) => return Some(k),
            ShipPart::Ramp => self.ramp(),
            ShipPart::Door => self.door.1 = if self.door.1 > 0.0 { 0.0 } else { 1.0 },
        }
        None
    }
}

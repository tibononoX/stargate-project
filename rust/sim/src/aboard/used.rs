//! What of the jumper is used with the use key, looked at (today's `jumperHere.ts` `ShipPart`, `REACH`, `usedBy`, `through`, `lookedAt`, `doesTo`,
//! `inItsWay`): its ramp, its door between its rooms, a place to sit (`seated::places`).
use super::{V3, into};
use crate::seated::places;
use base::sums::length;
use forms::jumper::cabin::{bulkhead_at, floor};
use forms::jumper::ramp::hinge;
use forms::jumper::solid::plate::Now;
use forms::jumper::solid::{ShipSolid, clear_for, swept_by};
use forms::jumper::told::{Parked, into_ship};

/// What is used: its ramp, its door, a place to sit (its number in `seated::places`); where a ship has them (`craft::Rooms::start`), the hood over what it is started by, and that.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShipPart {
    Ramp,
    Door,
    Place(usize),
    Hood,
    Starter,
}
/// A box of its own frame: across, up, along, from its lowest corner to its highest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub lo: V3,
    pub hi: V3,
}
/// How far from his eyes what he uses may be, m.
pub const REACH: f64 = 2.0;
/// Where each is looked at, in its own frame: the ramp all it sweeps and its doorway over it; the door its doorway in the wall that leans; each
/// place to sit, its own.
pub fn used_by(solid: &ShipSolid) -> impl Iterator<Item = (ShipPart, Spot)> + use<> {
    let (s, fl, b) = (swept_by(solid), floor(), bulkhead_at());
    let all = [
        (ShipPart::Ramp, Spot { lo: [s.x0, s.low, s.z0], hi: [s.x1, s.top, hinge()[1] + 0.15] }),
        (ShipPart::Door, Spot { lo: [-0.42, fl, b - 0.42], hi: [0.42, fl + 1.95, b + 0.42] }),
    ];
    all.into_iter().chain(places().into_iter().enumerate().map(|(k, p)| (ShipPart::Place(k), p.spot)))
}
/// Where a ray (a unit way) goes into a box and out of it, along it; none if it misses it.
pub fn through(from: V3, way: V3, spot: &Spot) -> Option<[f64; 2]> {
    let (mut near, mut far) = (0.0f64, f64::INFINITY);
    for k in 0..3 {
        if way[k].abs() < 1e-12 {
            if from[k] < spot.lo[k] || from[k] > spot.hi[k] {
                return None;
            }
            continue;
        }
        let (a, b) = ((spot.lo[k] - from[k]) / way[k], (spot.hi[k] - from[k]) / way[k]);
        (near, far) = (near.max(a.min(b)), far.min(a.max(b)));
    }
    (near <= far).then_some([near, far])
}
/// What of it is in the middle of the view: an eye on the chart looking along a way (a unit long), his eyes (`head`, on the chart) within `REACH`
/// of where it is met, nothing of the ship met before it but itself (its moving parts as they are: `now`, each part's own left out of its way).
pub fn looked_at(solid: &ShipSolid, now: &Now, p: &Parked, eye: V3, way: V3, head: V3) -> Option<ShipPart> {
    looked_within(solid, now, p, (eye, way, head), REACH).map(|m| m.0)
}
/// The same, as far from his eyes as `reach`: and how far from them it is met.
pub fn looked_within(solid: &ShipSolid, now: &Now, p: &Parked, (eye, way, head): (V3, V3, V3), reach: f64) -> Option<(ShipPart, f64)> {
    let (from, to, own) = (into(p, eye), into_ship(p, way, true), into(p, head));
    let mut best: Option<(ShipPart, f64, f64)> = None;
    for (part, spot) in used_by(solid) {
        // (Not from within its box: in the doorway, on the ramp, what is looked at is elsewhere.)
        let Some([at, _]) = through(from, to, &spot).filter(|h| h[0] > 0.0) else { continue };
        let q = [from[0] + to[0] * at, from[1] + to[1] * at, from[2] + to[2] * at];
        let off = length([q[0] - own[0], q[1] - own[1], q[2] - own[2]]);
        if off > reach {
            continue;
        }
        let others = match part {
            ShipPart::Door => &now.ramp,
            ShipPart::Ramp => &now.door,
            ShipPart::Place(_) | ShipPart::Hood | ShipPart::Starter => &now.moving,
        };
        if clear_for(solid, others, from, to, at + 0.05, 0.0) < at - 0.05 {
            continue;
        }
        if best.is_none_or(|b| at < b.1) {
            best = Some((part, at, off));
        }
    }
    best.map(|b| (b.0, b.2))
}
/// What its key does to it now, as said beside the hand (`ramp`, `door`: how far each is on its way to open): its ramp down or going down
/// raised, else lowered; its door the same; a place's own name.
pub fn does_to(part: ShipPart, [ramp, door]: [f64; 2]) -> &'static str {
    match part {
        ShipPart::Place(k) => places().get(k).map_or("", |p| p.name),
        ShipPart::Hood | ShipPart::Starter => "",
        ShipPart::Ramp => {
            if ramp > 0.0 {
                "Raise the ramp"
            } else {
                "Lower the ramp"
            }
        }
        ShipPart::Door => {
            if door > 0.0 {
                "Shut the door"
            } else {
                "Open the door"
            }
        }
    }
}
/// Its ramp lowered off the ground is asked for twice (the owner, 2026-12-25: "you have to confirm to open the ramp when in flight or in space"): the
/// second time within so long, s.
pub const SURE: f64 = 4.0;
/// How long yet it waits to be asked again, s; none: it waits for nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Twice(f64);
impl Twice {
    /// `dt` s on; on the ground it waits for nothing.
    pub fn beat(self, aloft: bool, dt: f64) -> Twice {
        Twice(if aloft { (self.0 - dt).max(0.0) } else { 0.0 })
    }
    pub fn waits(self) -> bool {
        self.0 > 0.0
    }
    /// Asked to go (`lowers`: down), off the ground or not: and whether it goes. Raised, or on the ground, at once.
    pub fn asked(self, lowers: bool, aloft: bool) -> (Twice, bool) {
        if lowers && aloft && !self.waits() { (Twice(SURE), false) } else { (Twice::default(), true) }
    }
}
/// Whether he stands (`him`: x, z on the chart) where it would close on him: on the ramp or under its way; in the doorway between its rooms.
pub fn in_its_way(part: ShipPart, solid: &ShipSolid, p: &Parked, him: [f64; 2]) -> bool {
    let [x, _, z] = into_ship(p, [him[0], 0.0, him[1]], false);
    let r = 0.3;
    match part {
        ShipPart::Place(_) | ShipPart::Hood | ShipPart::Starter => false,
        ShipPart::Ramp => {
            let s = swept_by(solid);
            x > s.x0 - r && x < s.x1 + r && z > s.z0 - r && z < hinge()[1] + r
        }
        ShipPart::Door => x.abs() < 0.42 + r && (z - bulkhead_at()).abs() < 0.42 + r,
    }
}

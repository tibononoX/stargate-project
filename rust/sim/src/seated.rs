//! The puddle jumper's seats (today's `camera/seated.ts`): its cockpit's four, the pilot's the front one on his left facing the nose; three places
//! on each of the aft cabin's benches, facing across it. Sat in: his hips on the cushion, his feet ahead on the floor, his back a little back, his
//! forearms over the desks in the cockpit, on his lap on a bench; set down into it from where he stands over `SIT` seconds, his hold blended from
//! his own; up again, he stands in the aisle by it. Every bone from that (`forms::person::pose::posed`). Pure.
use crate::aboard::Spot;
use crate::craft::Craft;
use crate::person::body::Walker;
use base::sums::atan2;
use forms::jumper::V3;
use forms::jumper::cabin::{bulkhead_at, floor};
use forms::jumper::cockpit::seats;
use forms::jumper::seat::{GROWN, SEAT};
use forms::jumper::told::{Parked, out_of_ship};
use forms::jumper::trig::{cos, sin};
use forms::person::math::RAD;
use forms::person::model::Model;
use forms::person::pose::{Arm, EASY_ARM, FootAt, Hold, Spot as At, mix_hold, posed};
use forms::person::skin::skin_into;

/// His arms sat: over desks, or on his lap.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arms {
    Desk,
    Lap,
}
/// A place to sit, its own frame (m; y over its frame, its floor at `floor`): its name as its key's hint says it; his hips' joints over its
/// cushion; the way he faces (across and along, a unit long); how far ahead his feet are; his arms; where it is looked at; where he stands once up.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub name: &'static str,
    pub hips: V3,
    pub way: [f64; 2],
    pub feet: f64,
    pub arms: Arms,
    pub spot: Spot,
    pub up: V3,
    pub floor: f64,
}
/// The aft benches: their seat's top, how far out from the middle one's hips are on it, where its places are along the ship.
const BENCH_TOP: f64 = 0.49;
const BENCH_OUT: f64 = 0.74;
const BENCH_ALONG: [f64; 3] = [-1.75, -1.15, -0.33];
/// Its places (today's `PLACES`): the cockpit's seats as `cockpit::seats` has them, then the port bench's, then the starboard's.
pub fn places() -> [Place; 10] {
    let (fl, b) = (floor(), bulkhead_at());
    // (Where one stands up from the cockpit's seats: in its middle, between the seats behind, forward of the door.)
    let cockpit_up = [0.0, fl, b + 1.25];
    let s = seats();
    let seat = |k: usize| {
        let (x, d) = (s[k].x, s[k].d);
        Place {
            name: if x > 0.0 && d > 1.5 {
                "Sit in the pilot\u{2019}s seat"
            } else if d > 1.5 {
                "Sit in the co-pilot\u{2019}s seat"
            } else {
                "Sit in the seat"
            },
            hips: [x, fl + SEAT.high + 0.11, b + d + 0.13 * GROWN],
            way: [0.0, 1.0],
            feet: 0.4,
            arms: Arms::Desk,
            spot: Spot { lo: [x - 0.33, fl, b + d - 0.12], hi: [x + 0.33, fl + 1.15, b + d + 0.62] },
            up: cockpit_up,
            floor: fl,
        }
    };
    let bench = |k: usize| {
        let (side, z) = (if k < 3 { 1.0 } else { -1.0 }, BENCH_ALONG[k % 3]);
        Place {
            name: "Sit on the bench",
            hips: [side * BENCH_OUT, fl + BENCH_TOP + 0.11, z],
            way: [-side, 0.0],
            feet: 0.4,
            arms: Arms::Lap,
            spot: Spot { lo: [(side * 0.45f64).min(side * 1.0), fl, z - 0.27], hi: [(side * 0.45f64).max(side * 1.0), fl + 1.0, z + 0.27] },
            up: [0.0, fl, z],
            floor: fl,
        }
    };
    std::array::from_fn(|k| if k < 4 { seat(k) } else { bench(k - 4) })
}
/// Whether a ship is flown from a place of its: its pilot's seat and its co-pilot's; the others are only sat in.
pub fn flies_from(craft: Craft, k: usize) -> bool {
    craft.seats().get(k).is_some_and(flies)
}
pub fn flies(place: &Place) -> bool {
    place.name.contains("pilot\u{2019}s seat")
}
/// A ship's pilot's.
pub fn pilot_of(craft: Craft) -> usize {
    craft.seats().iter().position(|p| flies(p) && !p.name.contains("co-pilot")).unwrap_or(0)
}
/// A way of the pilot's seat (across, up, ahead to the nose) turned as a place faces.
pub fn turned_to(place: &Place, [x, y, z]: V3) -> V3 {
    let [wx, wz] = place.way;
    [x * wz + z * wx, y, -x * wx + z * wz]
}
/// One's eyes sat in a place, its own frame, from the pilot's (`Spec::eyes`): as far over his hips and ahead of them, turned as it faces.
pub fn eyes_of(craft: Craft, k: usize) -> V3 {
    let (all, p, pilots) = (craft.seats(), pilot_of(craft), craft.numbers().eyes);
    if k == p || k >= all.len() {
        return pilots;
    }
    let (h, o) = (all[k].hips, all[p].hips);
    // (Across the ship from the pilot, his mirror: as far in to its middle.)
    let across = (pilots[0] - o[0]) * if h[0] * o[0] < 0.0 && all[k].way == all[p].way { -1.0 } else { 1.0 };
    let [x, y, z] = turned_to(&all[k], [across, pilots[1] - o[1], pilots[2] - o[2]]);
    [h[0] + x, h[1] + y, h[2] + z]
}
/// How long he takes to be set down into it, s.
pub const SIT: f64 = 0.6;
fn deg(f: f64) -> [f64; 3] {
    [f * RAD, 0.0 * RAD, 0.0 * RAD]
}
fn arm(arms: Arms) -> Arm {
    match arms {
        Arms::Desk => Arm { flex: 28.0 * RAD, out: 12.0 * RAD, elbow: 72.0 * RAD, roll: 40.0 * RAD, fist: 30.0 * RAD, ..EASY_ARM },
        Arms::Lap => Arm { flex: 18.0 * RAD, out: 10.0 * RAD, elbow: 52.0 * RAD, roll: 30.0 * RAD, fist: 25.0 * RAD, ..EASY_ARM },
    }
}
/// Sat: hips upright, his back leaning on its back, his head level again; his arms over the desks, or on his lap (`up` 0: the seat's own is
/// `Seat::up`).
pub fn seated_hold(arms: Arms) -> Hold {
    let a = arm(arms);
    Hold { aside: 0.0, up: 0.0, ahead: 0.0, hips: deg(-4.0), spine: deg(-4.0), chest: deg(-2.0), upper: deg(0.0), neck: deg(4.0), head: deg(6.0), arms: [a, a], grips: [None, None], breath: 0.0 }
}
/// The way he faces on the chart for a way of its own frame (radians: 0 along +z, a quarter turn along +x), from its turn about the upright.
fn facing_of(p: &Parked, [wx, wz]: [f64; 2]) -> f64 {
    let (c, s) = (p.turn[0], p.turn[6]);
    atan2(c * wx + s * wz, -s * wx + c * wz)
}
/// Where he is seated, on the chart moved by `shift`: the place under his hips on its floor, the way he faces; his feet (the model's own units,
/// as `posed` takes them); how high his hips are over the floor, m; how he holds himself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    pub at: At,
    pub feet: [FootAt; 2],
    pub up: f64,
    pub hold: Hold,
}
/// Today's `seatOf`: `stands` m over its foot (`ship::STANDS`), someone `size` times the average man.
pub fn seat_of(place: &Place, p: &Parked, stands: f64, size: f64, shift: [f64; 2]) -> Seat {
    let lift = p.at[1] + stands;
    let [hx, _, hz] = out_of_ship(p, place.hips);
    let facing = facing_of(p, place.way);
    let at = At { x: hx + shift[0], y: lift + place.floor, z: hz + shift[1], facing };
    let [wx, wz] = place.way;
    let foot = |side: f64| {
        // (Either side of his middle, his left first: to his left is the way he faces turned a quarter round.)
        let (lx, lz) = (wz, -wx);
        let [x, _, z] = out_of_ship(p, [place.hips[0] + side * 0.11 * lx + place.feet * wx, 0.0, place.hips[2] + side * 0.11 * lz + place.feet * wz]);
        FootAt { x: (x + shift[0]) / size, y: (lift + place.floor + 0.095 * size) / size, z: (z + shift[1]) / size, heading: facing, slope: 0.0, bend: 0.0, grade: [0.0, 0.0], knee: Some([sin(facing), 0.35, cos(facing)]) }
    };
    Seat { at, feet: [foot(1.0), foot(-1.0)], up: place.hips[1] - place.floor, hold: seated_hold(place.arms) }
}
/// How he stood before he sat: where, how he held himself, his feet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stood {
    pub at: At,
    pub hold: Hold,
    pub feet: [FootAt; 2],
}
impl Stood {
    /// As a walker stands, at a place facing so.
    pub fn of(w: &Walker, at: At) -> Stood {
        Stood { at, hold: w.hold, feet: [w.feet[0].at, w.feet[1].at] }
    }
}
/// How much of the way into it he is, so far set down: his body, and the view with it.
pub fn eased(t: f64) -> f64 {
    let t = t.clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Him seated, so far set down into it (`t`: 0 as he stood, 1 in it): his place, his hold and his feet each the share of the way, eased; every
/// bone from that and his skin with it, refilled. What else of him is as it was. Where he is (`foot::Mover`) is the seat's `at` meanwhile.
pub fn seated(mut w: Walker, model: &Model, from: &Stood, seat: &Seat, t: f64) -> Walker {
    let k = eased(t);
    let mix = |a: f64, b: f64| a + (b - a) * k;
    let turn_to = |a: f64, b: f64| a + atan2(sin(b - a), cos(b - a)) * k;
    let size = model.size;
    let at = At { x: mix(from.at.x, seat.at.x), y: mix(from.at.y, seat.at.y), z: mix(from.at.z, seat.at.z), facing: turn_to(from.at.facing, seat.at.facing) };
    let hold = mix_hold(&from.hold, &Hold { up: seat.up / size, ..seat.hold }, k);
    let feet: [FootAt; 2] = std::array::from_fn(|i| {
        let (a, b) = (from.feet[i], seat.feet[i]);
        FootAt { x: mix(a.x, b.x), y: mix(a.y, b.y), z: mix(a.z, b.z), heading: turn_to(a.heading, b.heading), knee: if k > 0.5 { b.knee } else { a.knee }, ..b }
    });
    let pose = posed(model, at, &hold, &feet, None, None);
    skin_into(model, (&pose.turns, pose.at[0], &w.swings.turns), &mut w.skin, &mut w.room.skinning);
    Walker { hold, pose, moving: false, at_rest: k >= 1.0, ..w }
}
/// Up again: where he stands on the chart (unshifted), in the aisle by it on its first floor (`floor_top`: `ShipSolid::floors[0].top0`), facing
/// as he sat (`seat.at.facing`).
pub fn stood_up(place: &Place, p: &Parked, stands: f64, floor_top: f64) -> V3 {
    let [x, _, z] = out_of_ship(p, place.up);
    [x, p.at[1] + stands + floor_top, z]
}

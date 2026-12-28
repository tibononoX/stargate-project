//! Walking aboard the puddle jumper (today's `camera/jumperHere.ts`): where it is parked by the gate and where one starts by it; what of it one
//! stands on and bumps into, near a place, as the walker meets it (`foot::Solid`, on the chart moved by `shift`, as Play in 3D's walker has it);
//! whether one is aboard, carried along as it moves; how far a camera can go back before it meets it; what of it is looked at and what the use key
//! does to it (`used`); its lamps' rules (`lamps`). Its own frame's y is over its foot raised by `ship::STANDS`, as today's. Pure.
pub mod lamps;
pub mod power;
pub mod used;
pub mod within;

use std::sync::Arc;

use crate::foot::{STEP, Solid, TALL};
use crate::ship::{LONG, STANDS, WIDE};
use forms::jumper::V3;
use forms::jumper::cabin::{bulkhead_at, floor};
use forms::jumper::ramp::{LONG as RAMP_LONG, hinge, ramp_down};
use forms::jumper::solid::{Floor, ShipSolid, Solid as Box, clear_for};
use forms::jumper::told::{Look, Parked, into_ship, out_of_ship, turn_of};

pub use used::{REACH, ShipPart, Spot, does_to, in_its_way, looked_at, through, used_by};

/// Where it is parked on the gate's chart (m) and how it is turned (today's `land.ts` `SHIP_SPOT`): beside the gate, its nose along -z.
pub const SPOT: [f64; 2] = [11.0, 2.0];
pub const SPOT_YAW: f64 = std::f64::consts::PI;
/// Parked at `spot` turned so (radians about the upright), its foot on the highest ground under its hull (`ground`: the land's height on the
/// chart; today's `parkedOn`).
pub fn parked_on(spot: [f64; 2], yaw: f64, ground: &dyn Fn(f64, f64) -> f64) -> Parked {
    let turn = turn_of(yaw);
    let flat = Parked { at: [spot[0], 0.0, spot[1]], turn };
    let mut high = f64::NEG_INFINITY;
    for i in 0..=4 {
        for j in 0..=8 {
            let [x, _, z] = out_of_ship(&flat, [WIDE * (f64::from(i) / 4.0 - 0.5), 0.0, LONG * (f64::from(j) / 8.0 - 0.5)]);
            high = high.max(ground(x, z));
        }
    }
    Parked { at: [spot[0], high, spot[1]], turn }
}
/// Where one starts beside it, on the chart: some 3 m behind its ramp's end, down the middle, facing the way its nose is turned (today's
/// `startBy`).
pub fn start_by(parked: &Parked) -> [f64; 2] {
    let [x, _, z] = out_of_ship(parked, [0.0, 0.0, -LONG / 2.0 - RAMP_LONG - 3.0]);
    [x, z]
}
/// How far its ramp turns down to rest on level ground, parked.
pub fn down() -> f64 {
    ramp_down(STANDS)
}
/// How it is shown parked: its lamps out, its ramp shut, its door open, its pods, weapon bays and headlight in or off (today's `PARKED_LOOK`).
pub const PARKED_LOOK: Look = Look { lift: STANDS, power: [0.0, 0.0], panels: None, dials: None, drive: 0.0, turn: 0.0, pods: 0.0, door: 1.0, head: 0.0, weapons: 0.0, slid: 0.0 };

/// Whether it stands square to the chart, level, its nose along +z or -z: its boxes are the walker's boxes; else outlines (today's `isSquare`,
/// read from its turn: its yaw's cosine, its up's own up).
pub fn is_square(p: &Parked) -> bool {
    (p.turn[0].abs() - 1.0).abs() < 1e-6 && (p.turn[4] - 1.0).abs() < 1e-6
}
/// Whether it stands level, turned any way round: a height of its own frame is one height on the chart.
fn is_level(p: &Parked) -> bool {
    (p.turn[4] - 1.0).abs() < 1e-12
}
/// Its own frame's along-and-across as the chart's, square to it: nose along +z (1) or -z (-1). (Today's throws where it is not square; here
/// whatever its cosine's sign says.)
fn square_of(p: &Parked) -> f64 {
    if p.turn[0] > 0.0 { 1.0 } else { -1.0 }
}
/// How high a height of its own frame is on the chart.
fn height_of(p: &Parked, y: f64) -> f64 {
    p.at[1] + STANDS + y
}
/// A place on the chart in its frame, as the walker's feet are (`STANDS` under it).
fn into(p: &Parked, [x, y, z]: V3) -> V3 {
    into_ship(p, [x, y - STANDS, z], false)
}

/// Aboard: over its floors (its ramp's too), his feet near them, in its frame `frame` (as it is, to come aboard; as it would stand level, to stay).
pub fn aboard_at(floors: &[Floor], frame: &Parked, at: V3) -> bool {
    let [u, v, w] = into(frame, at);
    floors.iter().any(|f| {
        if u < f.x0 - 0.05 || u > f.x1 + 0.05 || w < f.z0 - 0.05 || w > f.z1 + 0.05 {
            return false;
        }
        let z1 = if f.z1 - f.z0 == 0.0 { 1.0 } else { f.z1 - f.z0 };
        let top = f.top0 + ((f.top1 - f.top0) * (f.z1.min(f.z0.max(w)) - f.z0)) / z1;
        v > top - 0.6 && v < top + 1.2
    })
}
/// A place on the chart where its moving has taken it, from its frame then to its frame now: what is aboard goes with it.
pub fn carried_aboard(q: V3, from: &Parked, to: &Parked) -> V3 {
    out_of_ship(to, into_ship(from, q, false))
}
/// A way (a speed, where one faces) turned as its moving has turned it.
pub fn turned_aboard(v: V3, from: &Parked, to: &Parked) -> V3 {
    out_of_ship(&Parked { at: [0.0; 3], ..*to }, into_ship(&Parked { at: [0.0; 3], ..*from }, v, false))
}

/// Inside it, what hangs between a step over its floor and a man's height is a wall to the floor, not something to duck under: within its walls
/// (`half` out from its middle), from `behind` its ramp's hinge to `ahead` forward of the wall between its rooms (today's `INSIDE`).
/// What clears a man's height there lets him by with `CLEARS` m to spare: the doorway between its rooms, 1.85 m high, brushed his head by a millimetre
/// at its corners, and he crouched all round it (the owner, 2026-12-25: "Prevent the character from automatically crouching in the jumper").
pub const INSIDE: [f64; 3] = [1.1, 0.5, 3.6];
const CLEARS: f64 = 0.1;
pub fn low_of(b: &Box) -> f64 {
    let [half, behind, ahead] = INSIDE;
    let (fl, h) = (floor(), hinge()[1]);
    let inside = b.z0 >= h - behind && b.z1 <= bulkhead_at() + ahead && b.x0 >= -half && b.x1 <= half;
    if !inside || b.low <= fl + STEP {
        return b.low;
    }
    if b.low < fl + TALL { fl } else { b.low.max(fl + TALL + CLEARS) }
}
/// A box of its own frame where one walks (the chart moved by `shift` for him), its underside and its top on the chart's heights; turned
/// otherwise than square, its outline on the chart.
pub fn block_of(b: &Box, p: &Parked, shift: [f64; 2]) -> Solid {
    let (mut top, mut low) = (height_of(p, b.top), Some(height_of(p, low_of(b))));
    if !is_square(p) {
        // (Tilted, its outline as it is half its height up, as high as its middle is: who is by it is stopped where its side is, not where it would
        // stand level, ticket 131.)
        let mut up = 0.0;
        if !is_level(p) {
            let at = |y: f64| out_of_ship(p, [0.5 * (b.x0 + b.x1), STANDS + y, 0.5 * (b.z0 + b.z1)])[1];
            (top, low, up) = (at(b.top), Some(at(low_of(b))), STANDS + 0.5 * (b.top + low_of(b)));
        }
        let poly: Vec<f64> = [[b.x0, b.z0], [b.x1, b.z0], [b.x1, b.z1], [b.x0, b.z1]]
            .iter()
            .flat_map(|&[x, z]| {
                let [cx, _, cz] = out_of_ship(p, [x, up, z]);
                [cx + shift[0], cz + shift[1]]
            })
            .collect();
        let pick = |k: usize, f: fn(f64, f64) -> f64, from: f64| poly.iter().skip(k).step_by(2).fold(from, |a, &v| f(a, v));
        let (x0, x1, z0, z1) = (pick(0, f64::min, f64::INFINITY), pick(0, f64::max, f64::NEG_INFINITY), pick(1, f64::min, f64::INFINITY), pick(1, f64::max, f64::NEG_INFINITY));
        return Solid { x0, x1, z0, z1, top0: top, top1: top, low, poly: Some(Arc::from(poly)), surface: None };
    }
    let k = square_of(p);
    let (xa, xb) = (p.at[0] + k * b.x0, p.at[0] + k * b.x1);
    let (za, zb) = (p.at[2] + k * b.z0, p.at[2] + k * b.z1);
    Solid { x0: xa.min(xb) + shift[0], x1: xa.max(xb) + shift[0], z0: za.min(zb) + shift[1], z1: za.max(zb) + shift[1], top0: top, top1: top, low, poly: None, surface: None }
}
/// What is stood on, the same, square to the chart: a slope along it still along the chart's z, its ends the other way round if it is turned.
pub fn floor_of(f: &Floor, p: &Parked, shift: [f64; 2]) -> Solid {
    let k = square_of(p);
    let (xa, xb) = (p.at[0] + k * f.x0, p.at[0] + k * f.x1);
    let (za, zb) = (p.at[2] + k * f.z0, p.at[2] + k * f.z1);
    let (ta, tb) = (height_of(p, f.top0), height_of(p, f.top1));
    let (top0, top1) = if k > 0.0 { (ta, tb) } else { (tb, ta) };
    Solid { x0: xa.min(xb) + shift[0], x1: xa.max(xb) + shift[0], z0: za.min(zb) + shift[1], z1: za.max(zb) + shift[1], top0, top1, low: None, poly: None, surface: None }
}
/// Whether a box or floor of its frame reaches within `reach` of a place of its frame (across, along).
fn near([x0, x1, z0, z1]: [f64; 4], [x, _, z]: V3, reach: f64) -> bool {
    x1 > x - reach && x0 < x + reach && z1 > z - reach && z0 < z + reach
}
/// Its boxes that reach within `reach` m of a place on the chart (`at`: x, z, unshifted), as the walker's (`foot::Ground::blocks`).
pub fn blocks_near(boxes: &[Box], p: &Parked, shift: [f64; 2], at: [f64; 2], reach: f64) -> Vec<Solid> {
    let mut out = Vec::new();
    blocks_near_in(&mut out, boxes, p, (shift, at), reach);
    out
}
/// The same, into `out` (what it held let go, its room kept: a beat asks for no memory).
pub fn blocks_near_in(out: &mut Vec<Solid>, boxes: &[Box], p: &Parked, (shift, at): ([f64; 2], [f64; 2]), reach: f64) {
    let here = into_ship(p, [at[0], p.at[1], at[1]], false);
    out.clear();
    out.extend(boxes.iter().filter(|b| near([b.x0, b.x1, b.z0, b.z1], here, reach)).map(|b| block_of(b, p, shift)));
}
/// What of it is stood on that reaches within `reach` m of a place on the chart, as the walker's (`foot::Ground::solids`); none turned otherwise
/// than square (`floor_at` then).
pub fn floors_near(floors: &[Floor], p: &Parked, shift: [f64; 2], at: [f64; 2], reach: f64) -> Vec<Solid> {
    let mut out = Vec::new();
    floors_near_in(&mut out, floors, p, (shift, at), reach);
    out
}
/// The same, into `out` (what it held let go, its room kept).
pub fn floors_near_in(out: &mut Vec<Solid>, floors: &[Floor], p: &Parked, (shift, at): ([f64; 2], [f64; 2]), reach: f64) {
    out.clear();
    if !is_square(p) {
        return;
    }
    let here = into_ship(p, [at[0], p.at[1], at[1]], false);
    out.extend(floors.iter().filter(|f| near([f.x0, f.x1, f.z0, f.z1], here, reach)).map(|f| floor_of(f, p, shift)));
}
/// Turned otherwise than square to the chart: how high what of it is stood on is at a place on the chart (unshifted), as ground the walker stands
/// on there (to take into `foot::Ground::earth`); none (-∞) where none of it is, or square.
pub fn floor_at(floors: &[Floor], p: &Parked, x: f64, z: f64) -> f64 {
    if is_square(p) {
        return f64::NEG_INFINITY;
    }
    let mut top = f64::NEG_INFINITY;
    let high = |f: &Floor, w: f64| f.top0 + ((f.top1 - f.top0) * (w - f.z0)) / if f.z1 - f.z0 == 0.0 { 1.0 } else { f.z1 - f.z0 };
    if !is_level(p) {
        // (Tilted, where the upright through that place goes through each: its floors slope, and lie aside of where they would level, ticket 131.)
        for f in floors {
            let (mut y, mut at) = (p.at[1] + STANDS, [f64::NAN; 3]);
            for _ in 0..4 {
                at = into_ship(p, [x, y, z], false);
                y = out_of_ship(p, [at[0], STANDS + high(f, at[2]), at[2]])[1];
            }
            if at[0] >= f.x0 && at[0] <= f.x1 && at[2] >= f.z0 && at[2] <= f.z1 {
                top = top.max(y);
            }
        }
        return top;
    }
    let [u, _, w] = into_ship(p, [x, p.at[1], z], false);
    for f in floors {
        if u >= f.x0 && u <= f.x1 && w >= f.z0 && w <= f.z1 {
            top = top.max(height_of(p, high(f, w)));
        }
    }
    top
}
/// How far a camera can go back from a place on the chart along a way (a unit long) before it meets the ship (its moving parts as they are:
/// `moving`), at most `far`: all of it if that way passes nowhere near it.
pub fn ship_room(solid: &ShipSolid, moving: &[Box], p: &Parked, from: V3, way: V3, far: f64) -> f64 {
    let at = into(p, from);
    let to = into_ship(p, way, true);
    let c = &solid.cells;
    let (x1, z1) = (c.x0 + c.nx as f64 * 0.04, c.z0 + c.nz as f64 * 0.04);
    let end = [at[0] + to[0] * far, at[2] + to[2] * far];
    if at[0].max(end[0]) < c.x0 || at[0].min(end[0]) > x1 || at[2].max(end[1]) < c.z0 || at[2].min(end[1]) > z1 {
        return far;
    }
    clear_for(solid, moving, at, to, far, 0.25)
}

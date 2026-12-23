//! Its ramp's plate on its way and the ship as it is now (today's `ships/solid.ts` `plateAt`, `plateOf`, `sweptBy`, `solidNow`).
use super::super::cabin::floor;
use super::super::ramp::hinge;
use super::super::relief::{least, most};
use super::super::trig::{cos, sin};
use super::{Floor, ShipSolid, Solid, leaf_slid};
use base::sums::{atan2, length};
use std::f64::consts::PI;

/// Its ramp's plate, how thick under its walked side, m; in how many slices along it it is met on its way.
const PLATE: f64 = 0.15;
const SLICES: usize = 24;
/// The steepest its plate is walked on, on its way, radians: steeper, nothing of it is stood on and one stays on the cabin's floor by its hinge.
pub const WALKED: f64 = (35.0 * PI) / 180.0;
/// How wide each edge of its ramp is, down, as one bumps into it from its side, m.
const EDGE: f64 = 0.1;

/// A place of its ramp as it is when down (y, z) where it is once turned so far (radians): turned about its hinge.
fn turned_to(s: &ShipSolid, [y, z]: [f64; 2], turn: f64) -> [f64; 2] {
    let a = turn - s.down;
    let (c, n, h) = (cos(a), sin(a), hinge());
    let (up, along) = (y - h[0], z - h[1]);
    [h[0] + up * c + along * n, h[1] - up * n + along * c]
}
impl ShipSolid {
    /// Its ramp down at rest turned so far (radians), not as it was made: on ground lower or higher than level at its end.
    pub fn rests(&mut self, turn: f64) {
        let ([top0, z0], [top1, z1]) = (turned_to(self, [self.deck.top0, self.deck.z0], turn), turned_to(self, [self.deck.top1, self.deck.z1], turn));
        (self.deck, self.down) = (Floor { z0, z1, top0, top1, ..self.deck }, turn);
    }
}
/// Its plate on its way, so far turned down: in slices, each from the lowest to the highest of it there; its walked side, each slice's part of
/// it a slope along it, while it is no steeper than `WALKED`; else a sill at its hinge, across its doorway, from its floor up.
pub fn plate_of(s: &ShipSolid, turn: f64) -> (Vec<Solid>, Vec<Floor>) {
    let (end, root) = (turned_to(s, [s.deck.top0, s.deck.z0], turn), turned_to(s, [s.deck.top1, s.deck.z1], turn));
    // (Under its walked side: down when it is down, turned with it.)
    let (dy, dz) = (root[0] - end[0], root[1] - end[1]);
    let l = length([dy, dz]);
    let l = if l == 0.0 { 1.0 } else { l };
    let (mut ny, mut nz) = (-dz / l, dy / l);
    let dn = turned_to(s, [s.deck.top1 - 1.0, s.deck.z1], turn)[0] - root[0];
    if ny * dn < 0.0 {
        (ny, nz) = (-ny, -nz);
    }
    let at = |u: f64, under: f64| [end[0] + dy * u + ny * PLATE * under, end[1] + dz * u + nz * PLATE * under];
    let (x0, x1, n) = (s.deck.x0 - 0.06, s.deck.x1 + 0.06, SLICES as f64);
    let mut boxes: Vec<Solid> = (0..SLICES)
        .map(|i| {
            let (a, b) = (i as f64 / n, (i + 1) as f64 / n);
            let corners = [at(a, 0.0), at(b, 0.0), at(a, 1.0), at(b, 1.0)];
            let (ys, zs) = (corners.map(|p| p[0]), corners.map(|p| p[1]));
            Solid { x0, x1, z0: least(zs), z1: most(zs), low: least(ys), top: most(ys) }
        })
        .collect();
    if atan2(dy.abs(), dz.abs()) > WALKED {
        boxes.push(Solid { x0: x0 - 0.1, x1: x1 + 0.1, z0: hinge()[1] - 0.3, z1: hinge()[1], low: floor() - 0.5, top: floor() + 2.1 });
        return (boxes, Vec::new());
    }
    let floors = (0..SLICES).map(|i| {
        let (a, b) = (at(i as f64 / n, 0.0), at((i + 1) as f64 / n, 0.0));
        let (lo, hi) = if a[1] <= b[1] { (a, b) } else { (b, a) };
        Floor { x0, x1, z0: lo[1], z1: most([hi[1], lo[1] + 1e-6]), top0: lo[0], top1: hi[0] }
    });
    (boxes, floors.collect())
}
pub fn plate_at(s: &ShipSolid, turn: f64) -> Vec<Solid> {
    plate_of(s, turn).0
}
/// What its ramp sweeps on its way, from shut to down: as wide as its deck and a little more, from its end down to its hinge, from the ground
/// to over its doorway.
pub fn swept_by(s: &ShipSolid) -> Solid {
    Solid { x0: s.deck.x0 - 0.12, x1: s.deck.x1 + 0.12, z0: s.deck.z0 - 0.05, z1: s.deck.z1 + 0.02, low: s.deck.top0 - 0.3, top: floor() + 2.3 }
}

/// As it is now: what is stood on, what is bumped into (`boxes`: what never moves, then `moving`), and of that what moves: its door's leaves
/// (`door`), then its ramp's (`ramp`).
#[derive(Clone, Debug, PartialEq)]
pub struct Now {
    pub floors: Vec<Floor>,
    pub boxes: Vec<Solid>,
    pub moving: Vec<Solid>,
    pub ramp: Vec<Solid>,
    pub door: Vec<Solid>,
}
/// Its ramp turned down so far (radians), its door so far open.
pub fn solid_now(s: &ShipSolid, turn: f64, door: f64) -> Now {
    let down = turn >= s.down - 1e-3;
    let slid = |l: &super::LeafSolid| {
        let dx = leaf_slid(l.side, door);
        l.boxes.iter().map(move |b| Solid { x0: b.x0 + dx, x1: b.x1 + dx, ..*b }).collect::<Vec<_>>()
    };
    let leaves: Vec<Solid> = s.leaves.iter().flat_map(slid).collect();
    let plate = (!down && turn > 1e-3).then(|| plate_of(s, turn));
    // (Down, its plate's two edges as it rests, its end slice whole; on its way its plate where it is; else shut.)
    let ramp: Vec<Solid> = if down {
        let edges = |(i, b): (usize, Solid)| if i == 0 { vec![b] } else { vec![Solid { x1: b.x0 + EDGE, ..b }, Solid { x0: b.x1 - EDGE, ..b }] };
        plate_at(s, s.down).into_iter().enumerate().flat_map(edges).collect()
    } else {
        plate.as_ref().map_or_else(|| s.shut.clone(), |p| p.0.clone())
    };
    let moving = [leaves.clone(), ramp.clone()].concat();
    let mut floors = s.floors.clone();
    if down {
        floors.push(s.deck);
    }
    floors.extend(plate.map(|p| p.1).unwrap_or_default());
    floors.extend(&s.tops);
    Now { floors, boxes: [s.fixed.clone(), moving.clone()].concat(), moving, ramp, door: leaves }
}

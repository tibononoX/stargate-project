//! The puddle jumper's ramp (today's `ships/ramp.ts`): the door in its rear, which turns down about a hinge along its foot until its end rests on the
//! ground. Made shut, in the hull's own frame, across (m, its port side +) and up the rear from the floor (m); the drawing turns it. How it goes on
//! its way down or up is `sim::ship::way_on` (today's `rampOn`), in `SECONDS` and `EASE`. Sums in today's order.
use super::laid::every;
use super::mesh::{Mesh, colour, mat, mul, unit, with_holes};
use super::relief::{Surface, inset};
use super::shape::{SHAPE, Shape, ends};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::{asin, atan2, length};

/// How far the rear is set back in its rim (m): the door seats on it, round the doorway.
pub const REAR_SUNK: f64 = 0.06;
/// How high up the rear the door's foot is, the hinge along its inner edge.
pub const FOOT: f64 = 0.16;
/// How long the door is, up the rear from its foot (m): the set piece's (`SET`), then a bit longer.
const SET: f64 = 2.31;
pub const LONG: f64 = 2.42;
/// The print model's drawing of the door, made for one 2.73 m long, brought down to ours: so far up the rear.
fn drawn(pts: &[P2]) -> Vec<P2> {
    pts.iter().map(|&[x, v]| [x, FOOT + ((v - FOOT) * LONG) / 2.73]).collect()
}
/// The door: a thick outer plate, its top corners cut, a step in its top edge; on it a plate like a tower, its legs splaying low down; on that its
/// middle standing out further, a notch at its head, a pointed arch cut out between its legs.
pub fn door() -> Vec<P2> {
    drawn(&[[-0.84, FOOT], [0.84, FOOT], [0.84, 2.61], [0.585, 2.89], [0.235, 2.89], [0.22, 2.83], [-0.22, 2.83], [-0.235, 2.89], [-0.585, 2.89], [-0.84, 2.61]])
}
fn tower() -> Vec<P2> {
    drawn(&[[-0.617, 0.18], [0.617, 0.18], [0.617, 0.55], [0.533, 0.7], [0.533, 2.43], [0.367, 2.65], [-0.367, 2.65], [-0.533, 2.43], [-0.533, 0.7], [-0.617, 0.55]])
}
fn tower_middle() -> Vec<P2> {
    drawn(&[
        [-0.493, 0.407],
        [-0.41, 0.407],
        [-0.41, 0.317],
        [-0.16, 0.317],
        [-0.16, 0.867],
        [0.0, 1.067],
        [0.16, 0.867],
        [0.16, 0.317],
        [0.41, 0.317],
        [0.41, 0.407],
        [0.493, 0.407],
        [0.493, 0.95],
        [0.317, 1.133],
        [0.317, 2.35],
        [0.16, 2.517],
        [0.16, 2.367],
        [-0.16, 2.367],
        [-0.16, 2.517],
        [-0.323, 2.35],
        [-0.323, 1.133],
        [-0.493, 0.95],
    ])
}
/// How far out of the set-back rear each stands, and where in the door's thickness its inner plate stands on the outer one.
struct Up {
    inner: f64,
    door: f64,
    tower: f64,
    middle: f64,
}
const UP: Up = Up { inner: 0.05, door: 0.14, tower: 0.19, middle: 0.23 };
/// The door's outline so much smaller all round, but at its foot (so high up the rear).
fn smaller(by: f64, foot: f64) -> Vec<P2> {
    inset(&door(), by).iter().enumerate().map(|(k, &[x, v])| if k < 2 { [x, foot] } else { [x, v] }).collect()
}
/// The doorway: the door's inner plate seats on its frame all round, 3.5 cm wide, 11 at its head. Its foot so high up the rear (the door's: `FOOT`).
pub fn doorway(foot: f64) -> Vec<P2> {
    smaller(0.06, foot).iter().enumerate().map(|(k, &[x, v])| [x, if k < 2 { v } else { v - 0.075 }]).collect()
}
/// Under the door the slot its root turns in, cut in the rear's rim: so far either side of the middle, its lower edge so high up.
pub const SLOT_UNDER: [f64; 2] = [0.86, 0.02];

/// On its inner side: a rail either side (so far out, so thick); a rubber mat down its middle, tiles of a foot wide.
const RAIL: [f64; 2] = [0.75, 0.03];
const ALONG: f64 = LONG / SET;
fn drawn_out(pts: &[P2]) -> Vec<P2> {
    pts.iter().map(|&[a, h]| [a * ALONG, h]).collect()
}
fn rail_line() -> Vec<P2> {
    drawn_out(&[
        [0.02, 0.0],
        [2.07, 0.0],
        [2.015, 0.025],
        [1.458, 0.025],
        [1.34, 0.12],
        [0.965, 0.12],
        [0.848, 0.025],
        [0.677, 0.025],
        [0.561, 0.12],
        [0.419, 0.12],
        [0.338, 0.175],
        [0.02, 0.175],
    ])
}
fn rail_holes() -> [Vec<P2>; 2] {
    [drawn_out(&[[0.1, 0.015], [0.1, 0.062], [0.505, 0.062], [0.59, 0.015]]), drawn_out(&[[0.947, 0.013], [1.018, 0.059], [1.312, 0.059], [1.361, 0.013]])]
}
pub const TILE: f64 = 0.305;
const RUBBER_TO: f64 = 2.16 + (LONG - SET);
/// The mat: half its width, from where to where along the ramp, how thick.
fn rubber() -> [f64; 4] {
    [1.5 * TILE, RUBBER_TO - (RUBBER_TO / TILE).floor() * TILE, RUBBER_TO, 0.012]
}

/// The rear as a surface: across, up it from the floor, out of it.
pub fn rear_surface(s: &Shape) -> Surface<'static> {
    let e = ends(s);
    let up = unit([0.0, s.tall, -s.rear_run]);
    let out = e.rear_out;
    let foot = e.rear_at(0.0);
    Surface::new(move |x, v, h| [x + out[0] * h, up[1] * v + out[1] * h, foot + up[2] * v + out[2] * h], move |_, _| out, Vec::new())
}

/// A place on the rear's middle line, so far up it: `rear_surface`'s, without making the surface, which asks for memory.
pub fn up_rear(v: f64) -> V3 {
    let (e, up) = (ends(&SHAPE), unit([0.0, SHAPE.tall, -SHAPE.rear_run]));
    [0.0, up[1] * v, e.rear_at(0.0) + up[2] * v]
}
/// A place of the hull's frame as the ramp is drawn shut: across, out of the rear, up it from the floor.
pub fn on_rear([x, y, z]: V3) -> V3 {
    let e = ends(&SHAPE);
    let (up, out, z) = (unit([0.0, SHAPE.tall, -SHAPE.rear_run]), e.rear_out, z - e.rear_at(0.0));
    [x, y * out[1] + z * out[2], y * up[1] + z * up[2]]
}
/// What the ramp takes up, shut, so much more than it all round: its outline (across, up the rear), and from how far out of the rear to how far, its rails and its mat with it.
pub fn taken_up(more: f64) -> (Vec<P2>, [f64; 2]) {
    (inset(&door(), -more), [-REAR_SUNK - 0.20 - more, UP.middle - REAR_SUNK + more])
}
/// Its hinge, a line across the hull so high and so far along it (y, z), level with the cabin's floor (today's `RAMP.hinge`).
pub fn hinge() -> [f64; 2] {
    // (`rear_surface`'s sum at its foot, without making the surface: it is asked for each beat by who walks aboard, and a surface asks for memory.)
    let (e, h) = (ends(&SHAPE), -REAR_SUNK);
    let (up, out) = (unit([0.0, SHAPE.tall, -SHAPE.rear_run]), e.rear_out);
    [up[1] * FOOT + out[1] * h, e.rear_at(0.0) + up[2] * FOOT + out[2] * h]
}
/// How thick it is under its inner side at the hinge; how long it takes to go down or up, s, and how much of that to get under way and to come to
/// rest (today's `RAMP`; its length is `LONG`).
pub const THICK: f64 = UP.door;
pub const SECONDS: f64 = 3.0;
pub const EASE: f64 = 0.75;
/// How far it is turned from shut (radians) once its end rests on level ground so far under the hull's floor (m).
pub fn ramp_down(under: f64) -> f64 {
    let lean = atan2(SHAPE.tall, SHAPE.rear_run);
    let reach = length([LONG, THICK]);
    lean + asin(((hinge()[0] + under) / reach).min(1.0)) - atan2(THICK, LONG)
}
/// Where its end's underside, what rests on the ground, is once it is turned down so far (y, z): under the hull's floor by what `ramp_down` was asked.
pub fn ramp_end(turn: f64) -> [f64; 2] {
    let (a, reach) = (turn - atan2(SHAPE.tall, SHAPE.rear_run) + atan2(THICK, LONG), length([LONG, THICK]));
    let [high, far] = hinge();
    [high - reach * sin(a), far - reach * cos(a)]
}
/// Where a place of it, shut, is once it is turned down so far (radians).
pub fn ramp_at([x, y, z]: V3, turn: f64) -> V3 {
    let (c, s) = (cos(turn), sin(turn));
    let [high, far] = hinge();
    let (up, along) = (y - high, z - far);
    [x, high + up * c + along * s, far - up * s + along * c]
}

/// The ramp, shut.
pub fn ramp(mesh: &Mesh, s: &Shape) {
    let surf = rear_surface(s);
    let hull = colour(mat::HULL);
    let off = |h: f64| h - REAR_SUNK;
    let (door, tower, middle, inner) = (door(), tower(), tower_middle(), smaller(0.025, FOOT));
    // Its outer side: the door, the tower on it, its middle on the tower, a dark line round the foot of each.
    mesh.laid(&surf, &door, off(UP.door), mul(hull, 1.02), mat::HULL, false, None);
    mesh.wall(&surf, &door, [off(UP.inner), off(UP.door)], mul(hull, 1.02 * 0.86), mat::LEAF, false, &every);
    mesh.slab(&surf, &tower, off(UP.door), off(UP.tower), mul(hull, 1.05), mat::HULL);
    mesh.slab(&surf, &middle, off(UP.tower), off(UP.middle), mul(hull, 1.08), mat::HULL);
    let closed = |of: &[P2]| [of, &of[..1]].concat();
    mesh.groove(&surf, &closed(&tower), 0.02, off(UP.door));
    mesh.groove(&surf, &closed(&middle), 0.02, off(UP.tower));
    // Its inner side: the outer plate's edge, from the port corner of its foot up and over to the other and back along the inner plate's; that plate.
    let deck = colour(mat::DECK);
    let mut edge = vec![door[1]];
    edge.extend(&door[2..]);
    edge.extend([door[0], inner[0]]);
    edge.extend(inner[2..].iter().rev());
    edge.push(inner[1]);
    mesh.laid(&surf, &edge, off(UP.inner), mul(deck, 0.94), mat::DECK, true, None);
    mesh.wall(&surf, &inner, [off(0.0), off(UP.inner)], mul(deck, 0.86), mat::DECK, false, &every);
    mesh.laid(&surf, &inner, off(0.0), deck, mat::DECK, true, None);
    // The mat on it, its tiles set out from its far corner.
    let [half, from, to, thick] = rubber();
    let mat_: Vec<P2> = [[-half, from], [half, from], [half, to], [-half, to]].iter().map(|&[x, d]| [x, FOOT + d]).collect();
    mesh.laid(&surf, &mat_, off(-thick), colour(mat::RUBBER), mat::RUBBER, true, Some(&|x, v| [x + half, FOOT + to - v]));
    mesh.wall(&surf, &mat_, [off(-thick), off(0.0)], mul(colour(mat::RUBBER), 0.5), mat::DECK, false, &every);
    // Its rails: each cut out of one plate, on edge.
    let (line, holes) = (rail_line(), rail_holes());
    for side in [1.0, -1.0] {
        let rail = Surface::new(|d, q, h| surf.at(side * (RAIL[0] + h), FOOT + d, off(-q)), move |_, _| [side, 0.0, 0.0], Vec::new());
        let whole = with_holes(&line, &holes);
        let half = RAIL[1] / 2.0;
        mesh.laid(&rail, &whole, half, mul(deck, 0.95), mat::DECK, false, None);
        mesh.laid(&rail, &whole, -half, mul(deck, 0.95), mat::DECK, true, None);
        mesh.wall(&rail, &line, [-half, half], mul(deck, 1.05), mat::DECK, false, &|i| i > 0);
        for hole in &holes {
            mesh.wall(&rail, hole, [-half, half], mul(deck, 0.9), mat::DECK, true, &every);
        }
    }
}

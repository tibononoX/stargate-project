//! What of the Tel'tak moves, and where it is once it has. To land: its wings fold in under it about their roots, then the panels before them slide aft under the
//! rear shell, one within another, each with the fore half of its wing. To let one in: to starboard, the hatch's frame comes out of the bay they leave and down to the
//! ground, its steps unfold behind it, its four leaves draw back. Inside: the hold's door, in three leaves.
use super::hatch::{HOME, LEAVES};
use super::low::KEEL_LOW;
use super::room::FLOOR;
use super::shape::{SCALE, placed};
use crate::jumper::V3;
use crate::jumper::mesh::{cross, dot, sub, unit};
use crate::jumper::pods::Place;
use crate::jumper::pods::places::{across, after, put};
use crate::jumper::trig::{cos, sin};
use std::f64::consts::PI;

/// Which part; a side of it 1 to port, -1 to starboard. A wing's aft half; its fore one; the panel the brow's foot is of; the one before that, down to the nose;
/// the hatch's frame, its steps, its leaves (top, bottom, aft, fore); the hold's door's leaves (its upper one, port's, starboard's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moves {
    Wing(f64),
    WingFore(f64),
    Panel(f64),
    Tongue(f64),
    Frame,
    Steps,
    Leaf(usize),
    Door(usize),
}
/// One of them: its triangles where they are made, all of it as it flies, but its hatch and its hold's door open.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub what: Moves,
    pub data: Vec<f32>,
}
/// The line the port wing folds about, by its root's foot, and how far, radians: in under the hull, level, beside the keel; its fore half a little further, to lie
/// over the aft one once it has slid.
const ROOT: [V3; 2] = [[3.72, -1.98, 1.5], [4.62, -1.98, -7.85]];
const FOLDS: [f64; 2] = [142.0 * PI / 180.0, 149.0 * PI / 180.0];
/// How far aft and up the panel slides, the fore half of the wing, the panel before them, in the unit.
const PANEL: V3 = [0.0, 0.3, -2.35];
const WING: V3 = [0.0, 0.12, -2.35];
const TONGUE: V3 = [0.0, 0.34, -3.5];
/// How long its wings and its panels take, s, and how much of that to get under way and to come to rest; the hatch; the hold's door.
pub const WINGS: [f64; 2] = [4.8, 0.7];
pub const HATCH: [f64; 2] = [3.4, 0.5];
pub const DOOR: [f64; 2] = [1.1, 0.25];
/// The shares of that its wings fold in, its panels slide in; the hatch's frame comes out in, its leaves draw back in (the top and the bottom, the sides).
const FOLD: [f64; 2] = [0.0, 0.66];
const SLIDE: [f64; 2] = [0.62, 1.0];
const COME: [f64; 2] = [0.0, 0.6];
const DRAWN: [[f64; 2]; 4] = [[0.6, 0.82], [0.6, 0.82], [0.68, 1.0], [0.68, 1.0]];
/// How much of its depth and of its height the hatch's frame has while it is in; how much of theirs its steps have, flat in the floor.
const IN: [f64; 2] = [0.05, 0.42];
const FLAT: [f64; 2] = [0.4, 0.008];
/// How far its hold's door's leaves go: the upper one up, the lower ones aside, in the unit.
const DOOR_WAY: [f64; 2] = [1.32, 0.52];
/// How much lower than as it flies its frame is once it stands on its keel, its wings folded, m.
pub fn stands_lower() -> f64 {
    placed([0.0, KEEL_LOW, 0.0])[1]
}

/// Turned so far, radians, about a line.
fn about([from, to]: [V3; 2], turn: f64) -> Place {
    let (from, k) = (placed(from), unit(sub(to, from)));
    let (c, s) = (cos(turn), sin(turn));
    let way = |p: V3| {
        let (x, d) = (cross(k, p), dot(k, p) * (1.0 - c));
        [0, 1, 2].map(|i| p[i] * c + x[i] * s + k[i] * d)
    };
    let still = Place { x: way([1.0, 0.0, 0.0]), y: way([0.0, 1.0, 0.0]), z: way([0.0, 0.0, 1.0]), at: [0.0; 3] };
    Place { at: sub(from, put(&still, from)), ..still }
}
/// As it was made, but drawn out or in along the ship's own three ways from a place of the unit's that stays where it is.
fn drawn(from: V3, by: V3) -> Place {
    let p = placed(from);
    Place { x: [by[0], 0.0, 0.0], y: [0.0, by[1], 0.0], z: [0.0, 0.0, by[2]], at: [0, 1, 2].map(|k| p[k] * (1.0 - by[k])) }
}
/// Moved so far, in the unit.
fn along(by: V3) -> Place {
    Place { at: by.map(|v| v * SCALE), ..drawn([0.0; 3], [1.0; 3]) }
}
/// How much of a share of a way is gone, gently at both its ends.
fn part([a, b]: [f64; 2], at: f64) -> f64 {
    let t = ((at - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Where a part is: its wings and its panels so much of the way out (0 landed, 1 as it flies), its hatch so far open, its hold's door so far.
pub fn place_of(what: Moves, wings: f64, hatch: f64, door: f64) -> Place {
    let landed = 1.0 - wings;
    let (fold, slid) = (part(FOLD, landed), part(SLIDE, landed));
    let by = |v: V3| along(v.map(|k| k * slid));
    let on = |side: f64, port: Place| if side > 0.0 { port } else { across(&port) };
    // (Its hatch waits for the panel to be gone, and is in before that comes back.)
    let hatch = hatch.min(((landed - 0.95) / 0.05).clamp(0.0, 1.0));
    let out = part(COME, hatch);
    let frame = drawn(HOME, [IN[0] + (1.0 - IN[0]) * out, IN[1] + (1.0 - IN[1]) * out, 1.0]);
    match what {
        Moves::Wing(side) => on(side, about(ROOT, FOLDS[0] * fold)),
        Moves::WingFore(side) => on(side, after(&by(WING), &about(ROOT, FOLDS[1] * fold))),
        Moves::Panel(side) => on(side, by(PANEL)),
        Moves::Tongue(side) => on(side, by(TONGUE)),
        Moves::Frame => frame,
        Moves::Steps => drawn([-super::hatch::STEPS_FROM, FLOOR, 0.0], [FLAT[0] + (1.0 - FLAT[0]) * out, FLAT[1] + (1.0 - FLAT[1]) * out, 1.0]),
        Moves::Leaf(k) => {
            // (Each draws in towards where it goes into the frame: nothing left of it there.)
            let (left, [y, z]) = (1.0 - 0.999 * part(DRAWN[k], hatch), LEAVES[k]);
            after(&frame, &drawn([HOME[0], y, z], [1.0, left, if k < 2 { 1.0 } else { left }]))
        }
        Moves::Door(k) => along([[0.0, DOOR_WAY[0], 0.0], [DOOR_WAY[1], 0.0, 0.0], [-DOOR_WAY[1], 0.0, 0.0]][k].map(|v| v * door)),
    }
}

//! What of the Tel'tak moves, and where it is once it has: its wings, folded in under it about their roots to land, and its hatch, to starboard, out of the hull
//! and then aft along it.
use super::low::KEEL_LOW;
use super::shape::{SCALE, placed};
use crate::jumper::V3;
use crate::jumper::mesh::{cross, dot, sub, unit};
use crate::jumper::pods::Place;
use crate::jumper::pods::places::{across, put};
use crate::jumper::trig::{cos, sin};
use std::f64::consts::PI;

/// Which part: a wing (1 port, -1 starboard), the hatch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moves {
    Wing(f64),
    Hatch,
}
/// One of them: its triangles where they are made, its wings out as it flies, its hatch shut.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub what: Moves,
    pub data: Vec<f32>,
}
/// The line the port wing folds about, by its root's foot, and how far, radians: in under the hull, level, beside the keel.
const ROOT: [V3; 2] = [[3.72, -1.98, 1.5], [4.62, -1.98, -7.85]];
const FOLDS: f64 = 142.0 * PI / 180.0;
/// How long a wing takes, s, and how much of that to get under way and to come to rest; the hatch.
pub const WINGS: [f64; 2] = [3.2, 0.7];
pub const HATCH: [f64; 2] = [2.4, 0.5];
/// How far out of the hull the hatch comes, clear of it, and then aft, m; the share of its way it comes out in.
const OUT: f64 = 1.3;
const AFT: f64 = 1.75;
const FIRST: f64 = 0.42;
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
/// Where a part is: its wings so much of the way out (0 folded, 1 as it flies), its hatch so far open.
pub fn place_of(what: Moves, wings: f64, hatch: f64) -> Place {
    match what {
        Moves::Wing(side) => {
            let port = about(ROOT, FOLDS * (1.0 - wings.clamp(0.0, 1.0)));
            if side > 0.0 { port } else { across(&port) }
        }
        Moves::Hatch => {
            let part = |a: f64, b: f64| {
                let t = ((hatch - a) / (b - a)).clamp(0.0, 1.0);
                t * t * (3.0 - 2.0 * t)
            };
            let at = [-OUT * part(0.0, FIRST), 0.0, -AFT * part(FIRST * 0.8, 1.0)];
            Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at }
        }
    }
}
/// The hatch's own middle and half its width and height, m (`hatch.rs`): along the ship, then up.
pub fn hatch_box() -> [[f64; 2]; 2] {
    let at = placed([0.0, -0.13, 2.05]);
    [[at[2], at[1]], [0.78 * SCALE, 0.89 * SCALE]]
}

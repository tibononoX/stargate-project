//! What of the Tel'tak moves, and where it is once it has. To land: its wings slide in, each one's fore half into its aft one while that goes up into the hull (the
//! owner, 2026-12-27: they do not fold); then its skids come down and its keel draws up, that it may stand low on them; then, to starboard
//! alone, where its door is (the owner, 2026-12-27), the panels before the wing slide aft under the rear shell, one within another. To let one in: the hatch's frame comes out of the bay they leave and down to the ground, its steps come
//! out behind it, its four leaves draw back. Inside: the hold's door, in three leaves.
use super::hatch::{HOME, LEAVES};
use super::low::{DRAWN as KEEL, GROUND};
use super::room::FLOOR;
use super::shape::{SCALE, placed};
use crate::jumper::V3;
use crate::jumper::mesh::sub;
use crate::jumper::pods::Place;
use crate::jumper::pods::places::{across, after, put};
use crate::jumper::trig::{cos, sin};

/// Which part; a side of it 1 to port, -1 to starboard. A wing's aft half; its fore one; to starboard, the panel the brow's foot is of; the one before that, down to the nose; its
/// landing skid; its keel; the hatch's frame, its steps, its leaves (top, bottom, aft, fore); the hold's door's leaves (its upper one, port's, starboard's).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moves {
    Wing(f64),
    WingFore(f64),
    Panel,
    Tongue,
    Skid(f64),
    Keel,
    Frame,
    Steps,
    Leaf(usize),
    Door(usize),
}
/// One of them: its triangles where they are made, all of it as it flies, but its skids down, its hatch and its hold's door as they shut or open it.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub what: Moves,
    pub data: Vec<f32>,
}
/// A way in: about which place it turns as it goes, how far it goes and turns about the ship's three ways (radians), the most it is off the straight way there halfway,
/// four times over. In the unit, port's. Found by a search on the measured shapes: once in, both, as thick as they are, some 3 cm within the hull or more, clear of its rooms; on its way, the fore half never over
/// the aft one's face nor past its edge where that shows.
struct Slides {
    about: V3,
    goes: V3,
    turns: V3,
    bows: V3,
    sways: V3,
}
/// The aft half, up into the hull along its own slope; the fore half, into the aft one.
const UP_IN: Slides = Slides { about: [4.9, -2.2, -5.0], goes: [-1.896, 1.768, 0.051], turns: [-0.099, 0.02, -0.058], bows: [0.0; 3], sways: [0.0; 3] };
const INTO: Slides =
    Slides { about: [5.0, -2.4, -0.8], goes: [-0.068, 0.904, -3.951], turns: [0.314, 0.127, -0.117], bows: [-0.774, -0.665, -0.316], sways: [-0.057, -0.153, 0.556] };
/// How far under the aft half's face the fore one sinks as it sets out, in the first tenth of its way.
const SINKS: V3 = [-0.03, -0.03, 0.0];
/// How far aft and up the panel slides, and the one before it, in the unit.
const PANEL: V3 = [0.0, 0.3, -2.35];
const TONGUE: V3 = [0.0, 0.34, -3.5];
/// How far its skids go up into the hull, and out, clear of the wall they slide along.
const SKID: V3 = [0.06, 0.325, 0.0];
/// How long its wings and its panels take, s, and how much of that to get under way and to come to rest; the hatch; the hold's door.
pub const WINGS: [f64; 2] = [5.6, 0.7];
pub const HATCH: [f64; 2] = [3.4, 0.5];
pub const DOOR: [f64; 2] = [1.1, 0.25];
/// The shares of that its wings slide in, its skids come down, its panels slide; the hatch's frame comes out in, its leaves draw back in (the top and the bottom, the sides).
const WING: [f64; 2] = [0.0, 0.48];
const STAND: [f64; 2] = [0.44, 0.68];
const SLIDE: [f64; 2] = [0.66, 1.0];
const COME: [f64; 2] = [0.0, 0.6];
const DRAWN: [[f64; 2]; 4] = [[0.6, 0.82], [0.6, 0.82], [0.68, 1.0], [0.68, 1.0]];
/// How much of its depth and of its height the hatch's frame has while it is in; how much of theirs its steps have, flat in the floor.
const IN: [f64; 2] = [0.05, 0.66];
const FLAT: [f64; 2] = [0.08, 0.008];
/// How far its hold's door's leaves go: the upper one up, the lower ones aside, in the unit.
const DOOR_WAY: [f64; 2] = [1.32, 0.52];
/// How much lower than as it flies its frame is once it stands on its skids, m.
pub fn stands_lower() -> f64 {
    placed([0.0, GROUND, 0.0])[1]
}

/// So much of a way in: turned about the ship's x, then its y, then its z.
fn slid(way: &Slides, t: f64) -> Place {
    let of = |straight: V3, bow: V3| [0, 1, 2].map(|k| straight[k] * t + bow[k] * t * (1.0 - t));
    let (goes, turns) = (of(way.goes, way.bows), of(way.turns, way.sways));
    let [(sx, cx), (sy, cy), (sz, cz)] = turns.map(|a| (sin(a), cos(a)));
    let turned = |[x, y, z]: V3| {
        let (y, z) = (y * cx - z * sx, y * sx + z * cx);
        let (x, z) = (x * cy + z * sy, z * cy - x * sy);
        [x * cz - y * sz, x * sz + y * cz, z]
    };
    let from = placed(way.about);
    let still = Place { x: turned([1.0, 0.0, 0.0]), y: turned([0.0, 1.0, 0.0]), z: turned([0.0, 0.0, 1.0]), at: [0.0; 3] };
    let off = sub(from, put(&still, from));
    Place { at: [0, 1, 2].map(|k| off[k] + goes[k] * SCALE), ..still }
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
/// Its keel with so much of it left, drawn up to the line along it.
fn keel(left: f64) -> Place {
    let [high, rise, _] = KEEL;
    let line = placed([0.0, high, 0.0]);
    let gone = 1.0 - left;
    Place { x: [1.0, 0.0, 0.0], y: [0.0, left, 0.0], z: [0.0, gone * rise, 1.0], at: [0.0, gone * (line[1] - rise * line[2]), 0.0] }
}
/// How much of a share of a way is gone, gently at both its ends.
fn part([a, b]: [f64; 2], at: f64) -> f64 {
    let t = ((at - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Where a part is: its wings and its panels so much of the way out (0 landed, 1 as it flies), its hatch so far open, its hold's door so far.
pub fn place_of(what: Moves, wings: f64, hatch: f64, door: f64) -> Place {
    let landed = 1.0 - wings;
    let (wing, down, aft) = (part(WING, landed), part(STAND, landed), part(SLIDE, landed));
    let by = |v: V3| along(v.map(|k| k * aft));
    let on = |side: f64, port: Place| if side > 0.0 { port } else { across(&port) };
    // (Its hatch waits for the panel to be gone, and is in before that comes back.)
    let hatch = hatch.min(((landed - 0.95) / 0.05).clamp(0.0, 1.0));
    let out = part(COME, hatch);
    let frame = drawn(HOME, [IN[0] + (1.0 - IN[0]) * out, IN[1] + (1.0 - IN[1]) * out, 1.0]);
    match what {
        Moves::Wing(side) => on(side, slid(&UP_IN, wing)),
        Moves::WingFore(side) => {
            let sunk = along(SINKS.map(|v| v * (wing * 10.0).min(1.0)));
            on(side, after(&slid(&UP_IN, wing), &after(&sunk, &slid(&INTO, wing))))
        }
        Moves::Panel => by(PANEL),
        Moves::Tongue => by(TONGUE),
        Moves::Skid(side) => on(side, along(SKID.map(|v| v * (1.0 - down)))),
        Moves::Keel => keel(1.0 - (1.0 - KEEL[2]) * down),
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

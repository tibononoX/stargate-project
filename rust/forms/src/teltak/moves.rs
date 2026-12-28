//! What of the Tel'tak moves, and where it is once it has. To land: its wings slide in, each one's fore half into its aft one while that goes up into the hull (the
//! owner, 2026-12-27: they do not fold); then its skids come down and its keel draws up, that it may stand low on them. By itself (the owner, 2026-12-28: "wings, sliding
//! part and hatch separate"), to starboard alone, where its door is: its sliding part, the panels before the wing, goes aft under the rear shell, one within another. By
//! itself too, once that is out of its way: the hatch's housing slides out of the bay they left, whole, as big out as in, then its leaves go into its walls. Inside: the
//! hold's door; the hood of the cockpit's console, on its pins (`hood`).
use super::hatch::{DRAWS, SLIDES, leaf_at};
use super::hood::hood_at;
use super::low::DRAWN as KEEL;
use super::shape::{GROUND, SCALE, placed};
use crate::jumper::V3;
use crate::jumper::mesh::{add, sub};
use crate::jumper::pods::Place;
use crate::jumper::pods::places::{across, after, put};
use crate::jumper::trig::{cos, sin};

/// Which part; a side of it 1 to port, -1 to starboard. A wing's aft half; its fore one; to starboard, the panel the brow's foot is of; the one before that, down to the nose; its
/// landing skid; its keel; the hatch's housing, the sleeve that slides out of, a part of its leaves (`hatch::leaf_at`); the hold's door's leaves (its upper one, port's, starboard's); its
/// console's hood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moves {
    Wing(f64),
    WingFore(f64),
    Panel,
    Tongue,
    Skid(f64),
    Keel,
    Frame,
    Sleeve,
    Leaf(usize),
    Door(usize),
    Hood,
}
/// One of them: its triangles where they are made, all of it as it flies, but its skids down, its hatch and its hold's door as they shut or open it.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub what: Moves,
    pub data: Vec<f32>,
}
/// A way in: about which place it turns as it goes, how far it goes and turns about the ship's three ways (radians), the most it is off the straight way there halfway,
/// four times over. In the unit, port's. Found by a search on the measured shapes: once in, both are within the hull and clear of its rooms; at every moment of their way none
/// of them comes out through the skin, nor the fore half through the aft one's face.
struct Slides {
    about: V3,
    goes: V3,
    turns: V3,
    bows: V3,
    sways: V3,
}
/// The aft half, up into the hull along its own slope; the fore half, into the aft one.
const UP_IN: Slides =
    Slides { about: [4.9, -2.2, -5.0], goes: [-1.917, 1.956, 0.869], turns: [-0.037, -0.205, 0.085], bows: [-0.167, -0.116, 0.644], sways: [0.211, 0.001, -0.291] };
const INTO: Slides = Slides { about: [5.0, -2.4, -0.8], goes: [-0.432, 1.043, -4.445], turns: [0.199, 0.08, -0.152], bows: [-0.351, -0.434, 0.587], sways: [0.104, 0.463, 0.051] };
/// How far under the aft half's face the fore one sinks as it sets out, in the first tenth of its way.
const SINKS: V3 = [-0.03, -0.03, 0.0];
/// How both stand to the lip and the hinge, as they fly: a hair further in, and up behind it, so that no gap is seen along it.
const HANGS: V3 = [-0.02, 0.012, 0.0];
/// How far aft and up the panel slides, and the one before it; how much further in that one goes on its way, behind the panel, the most a third of the way there (at its end it is
/// clear of the rooms, that are as wide as the bay); in the unit.
const PANEL: V3 = [0.0, 0.3, -2.42];
const TONGUE: V3 = [-0.02, 0.70, -5.0];
const BEHIND: f64 = 0.07;
/// How far its skids go up into the hull, and out, clear of the wall they slide along.
const SKID: V3 = [0.0524, 0.326, 0.0];
/// How long its wings and its skids take, s, and how much of that to get under way and to come to rest; its sliding part; its hatch, its housing then its leaves; the hold's
/// door; its console's hood.
pub const WINGS: [f64; 2] = [4.4, 0.6];
pub const SLIDE: [f64; 2] = [1.6, 0.4];
pub const HATCH: [f64; 2] = [3.6, 0.3];
pub const DOOR: [f64; 2] = [1.1, 0.25];
pub const HOOD: [f64; 2] = [0.9, 0.3];
/// The shares of that its wings slide in (the aft half, the fore one, that is the first to go), its skids come down; the share of its hatch's its housing comes out in; of
/// what is left of it, those its leaves go in (those of the top and the bottom, the sides).
const WING: [[f64; 2]; 2] = [[0.186, 0.743], [0.0, 0.520]];
const STAND: [f64; 2] = [0.678, 1.0];
pub const COME: f64 = 1.0 / 3.0;
const DRAWN: [[f64; 2]; 2] = [[0.0, 0.48], [0.50, 1.0]];
/// How far its hold's door's leaves go: the upper one up, the lower ones aside, in the unit.
const DOOR_WAY: [f64; 2] = [1.03, 0.365];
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
/// Moved so far, in the unit.
fn along(by: V3) -> Place {
    Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at: by.map(|v| v * SCALE) }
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
/// How far its hatch's leaves are open, its hatch so far.
pub fn parted(hatch: f64) -> f64 {
    ((hatch - COME) / (1.0 - COME)).clamp(0.0, 1.0)
}
/// Where its sliding part and its hatch are to go, asked aft and open or not, from where they are: its hatch comes out once that is all the way aft, and is in, its housing
/// too, before it slides back. (Its wings wait for neither.)
pub fn goes([aft, open]: [bool; 2], [slid, hatch]: [f64; 2]) -> [f64; 2] {
    let one = |on: bool| if on { 1.0 } else { 0.0 };
    [one(aft || hatch > 0.0), one(aft && open && slid >= 1.0)]
}
/// Where a part is: its wings so much of the way out (0 landed, 1 as it flies), its sliding part so far aft (0 it shuts the bay), its hatch so far open, its hold's door so far, its
/// console's hood so far.
pub fn place_of(what: Moves, [wings, aft, hatch, door, hood]: [f64; 5]) -> Place {
    let landed = 1.0 - wings;
    let ([wing, fore], down) = (WING.map(|w| part(w, landed)), part(STAND, landed));
    let by = |v: V3| along(v.map(|k| k * aft));
    let on = |side: f64, port: Place| if side > 0.0 { port } else { across(&port) };
    // (In, until they are out of its way.)
    let hatch = if aft < 1.0 { 0.0 } else { hatch };
    let left = SLIDES * (1.0 - part([0.0, COME], hatch));
    let frame = along([left, 0.0, 0.0]);
    match what {
        Moves::Wing(side) => on(side, after(&along(HANGS), &slid(&UP_IN, wing))),
        Moves::WingFore(side) => {
            let sunk = along(SINKS.map(|v| v * (fore * 10.0).min(1.0)));
            on(side, after(&after(&along(HANGS), &slid(&UP_IN, wing)), &after(&sunk, &slid(&INTO, fore))))
        }
        Moves::Panel => by(PANEL),
        Moves::Tongue => along(add(TONGUE.map(|k| k * aft), [BEHIND * 6.75 * aft * (1.0 - aft).powi(2), 0.0, 0.0])),
        Moves::Skid(side) => on(side, along(SKID.map(|v| v * (1.0 - down)))),
        Moves::Keel => keel(1.0 - (1.0 - KEEL[2]) * down),
        Moves::Frame => frame,
        // (Drawn out by the housing at the end of its way.)
        Moves::Sleeve => along([left.min(DRAWS), 0.0, 0.0]),
        Moves::Leaf(k) => after(&frame, &leaf_at(k, DRAWN.map(|d| part(d, parted(hatch))))),
        Moves::Door(k) => along([[0.0, DOOR_WAY[0], 0.0], [DOOR_WAY[1], 0.0, 0.0], [-DOOR_WAY[1], 0.0, 0.0]][k].map(|v| v * door)),
        Moves::Hood => hood_at(hood),
    }
}

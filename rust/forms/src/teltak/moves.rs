//! What of the Tel'tak moves, and where it is once it has. To land: its wings slide in, each one's fore half straight aft into its aft one, then both up into the hull together (the
//! owner, 2026-12-27: they do not fold; how, and how long: their recording of the show of 2026-12-28). By itself (the owner, 2026-12-28: "landing gear / Separate from wings fold"), its landing
//! gear: its skids come down and its keel draws up, that it may stand low on them; then, on both its sides ("actually, both sides do slide back"), two panels before the wing go aft, one
//! in behind the other, under the rear shell on their rails, the little wing on the upper one's outer corner with it ("actually fixed"). By itself too, to starboard, once those are out of its way: the hatch's
//! housing slides out of the bay they left, whole, as big out as in, then its leaves go into its walls. Inside: the hold's door; the hood of the cockpit's console, on its pins (`hood`).
use super::hatch::{DRAWS, SLIDES, leaf_at};
use super::hood::hood_at;
use super::low::DRAWN as KEEL;
use super::shape::{GROUND, SCALE, placed};
use crate::jumper::V3;
use crate::jumper::mesh::sub;
use crate::jumper::pods::Place;
use crate::jumper::pods::places::{across, after, put};
use crate::jumper::trig::{cos, sin};

/// Which part; a side of it 1 to port, -1 to starboard. A wing's aft half; its fore one; the panel the brow's foot is of, the little wing on it; the one under that, down to the nose; its
/// landing skid; its keel; the hatch's housing, the sleeve that slides out of, a part of its leaves (`hatch::leaf_at`); the hold's door's leaves (its upper one, port's, starboard's); its
/// console's hood.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Moves {
    Wing(f64),
    WingFore(f64),
    Panel(f64),
    Tongue(f64),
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
/// A way in: about which place it turns as it goes, how far it goes and turns about the ship's three ways (radians); the most it is off the straight way there halfway, four times over; how
/// much more to the one side in its first half than to the other in its second. In the unit, port's. Found by a search on the measured shapes (docs/teltak-plan/measured.md, "Its moves"; the owner,
/// 2026-12-28: "Some of the sliding wing/side parts still clip into the hull or each other, mend that"): a wing goes up through the dark slot along the lip, never through the belly or the skid
/// under it, its fore half never out through the aft one's face; the panels in under the rear shell's lining, within its lip.
struct Slides {
    about: V3,
    goes: V3,
    turns: V3,
    bows: V3,
    sways: V3,
    bends: [V3; 2],
}
/// The aft half, up into the hull; the fore half, into the aft one.
const UP_IN: Slides = Slides {
    about: [4.9, -2.2, -5.0],
    goes: [-1.624, 1.648, 0.375],
    turns: [-0.163, -0.146, -0.145],
    bows: [-0.659, 0.593, -0.388],
    sways: [-0.193, -0.607, -0.465],
    bends: [[-1.319, -0.062, -0.018], [-0.056, 0.164, -0.633]],
};
const INTO: Slides = Slides {
    about: [5.0, -2.4, -0.8],
    goes: [-0.271, 0.828, -4.182],
    turns: [0.295, 0.22, -0.048],
    bows: [1.041, -1.906, 0.923],
    sways: [0.639, 0.08, -0.154],
    bends: [[0.347, -0.858, 0.435], [0.1, 0.175, 0.253]],
};
/// The fore half is as round at its tip as the aft one is thin at its foot: as the last of it goes in it lies flatter, about its middle plane: where that is, the way out of it; how much at
/// the end, from where on its way.
const FLATTER: [V3; 2] = [[4.894, -2.305, -0.764], [0.5954, 0.8032, 0.0214]];
const FLAT: [f64; 2] = [0.5, 0.3];
/// How far under the aft half's face the fore one sinks as it sets out, in the first tenth of its way.
const SINKS: V3 = [-0.07, -0.065, 0.0];
/// How both stand to the lip and the hinge, as they fly: a hair further in, and up behind it, so that no gap is seen along it.
const HANGS: V3 = [-0.02, 0.012, 0.0];
/// The upper panel's way aft, and the lower one's, that goes a metre further, in behind it: before the rear shell both still show, the upper one by its inlay's corner, the lower one by its
/// round fore end (the owner's still of 2026-12-28, `teltak-port-open`). The shares of the time they have for it: the lower one, that is within, goes first.
const PANEL: Slides = Slides {
    about: [3.0, -0.6, 0.0],
    goes: [0.163, 0.3, -2.376],
    turns: [0.304, 0.054, -0.181],
    bows: [-1.392, 0.91, 0.767],
    sways: [0.102, 0.262, 0.262],
    bends: [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
};
const TONGUE: Slides = Slides {
    about: [3.0, -1.2, 2.5],
    goes: [0.027, 0.207, -3.476],
    turns: [0.173, 0.051, -0.19],
    bows: [0.363, -0.456, 0.456],
    sways: [-0.043, 0.144, -0.338],
    bends: [[0.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
};
const PANELS: [[f64; 2]; 2] = [[0.069, 1.0], [0.0, 0.623]];
/// How far its skids go up into the hull, and out, clear of the wall they slide along.
const SKID: V3 = [0.0524, 0.336, 0.0];
/// How long its wings take, s, and how much of that to get under way and to come to rest; its landing gear, its skids, then the panels of both its sides; its hatch, its housing then its leaves; the
/// hold's door; its console's hood.
pub const WINGS: [f64; 2] = [4.7, 0.6];
pub const GEAR: [f64; 2] = [2.6, 0.4];
pub const HATCH: [f64; 2] = [3.6, 0.3];
pub const DOOR: [f64; 2] = [1.1, 0.25];
pub const HOOD: [f64; 2] = [0.9, 0.3];
/// The shares of that its wings slide in (the aft half, the fore one, that is the first to go); of its gear's, those its skids come down in, and its panels go aft (these pass over them: they are
/// down by then); the share of its hatch's its housing comes out in; of what is left of it, those its leaves go in (those of the top and the bottom, the sides).
const WING: [[f64; 2]; 2] = [[0.422, 1.0], [0.0, 0.736]];
const STAND: [f64; 2] = [0.0, 0.5];
pub const ASIDE: [f64; 2] = [0.36, 1.0];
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
    let of = |straight: V3, bow: V3, bend: V3| [0, 1, 2].map(|k| straight[k] * t + (bow[k] + bend[k] * (1.0 - 2.0 * t)) * t * (1.0 - t));
    let (goes, turns) = (of(way.goes, way.bows, way.bends[0]), of(way.turns, way.sways, way.bends[1]));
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
/// The fore half so much flatter about its middle plane.
fn flatter(by: f64) -> Place {
    let [at, n] = FLATTER;
    let of = |k: usize| [0, 1, 2].map(|i| if i == k { 1.0 } else { 0.0 } - by * n[k] * n[i]);
    let still = Place { x: of(0), y: of(1), z: of(2), at: [0.0; 3] };
    let from = placed(at);
    Place { at: sub(from, put(&still, from)), ..still }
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
/// Where its landing gear and its hatch are to go, asked out and open or not, from where they are: its hatch comes out once its panels are all the way aft, and is in, its housing
/// too, before they slide back. (Its wings wait for neither.)
pub fn goes([out, open]: [bool; 2], [gear, hatch]: [f64; 2]) -> [f64; 2] {
    let one = |on: bool| if on { 1.0 } else { 0.0 };
    [one(out || hatch > 0.0), one(out && open && gear >= 1.0)]
}
/// Where a part is: its wings so much of the way out (0 landed, 1 as it flies), its landing gear so far out (0 its skids are up and its panels shut its bays), its hatch so far open, its hold's door
/// so far, its console's hood so far.
pub fn place_of(what: Moves, [wings, gear, hatch, door, hood]: [f64; 5]) -> Place {
    let landed = 1.0 - wings;
    let ([wing, fore], down) = (WING.map(|w| part(w, landed)), part(STAND, gear));
    let aft = ((gear - ASIDE[0]) / (ASIDE[1] - ASIDE[0])).clamp(0.0, 1.0);
    let on = |side: f64, port: Place| if side > 0.0 { port } else { across(&port) };
    // (In, until they are out of its way.)
    let hatch = if gear < 1.0 { 0.0 } else { hatch };
    let left = SLIDES * (1.0 - part([0.0, COME], hatch));
    let frame = along([left, 0.0, 0.0]);
    match what {
        Moves::Wing(side) => on(side, after(&along(HANGS), &slid(&UP_IN, wing))),
        Moves::WingFore(side) => {
            let sunk = along(SINKS.map(|v| v * (fore * 10.0).min(1.0)));
            on(side, after(&after(&along(HANGS), &slid(&UP_IN, wing)), &after(&sunk, &after(&slid(&INTO, fore), &flatter(FLAT[0] * part([FLAT[1], 1.0], fore))))))
        }
        Moves::Panel(side) => on(side, slid(&PANEL, part(PANELS[0], aft))),
        Moves::Tongue(side) => on(side, slid(&TONGUE, part(PANELS[1], aft))),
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

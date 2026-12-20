//! The puddle jumper's drive pods (today's `ships/pods.ts`): each a panel of its side that goes out, down and round, then an engine (`engine`)
//! that swings up onto its top edge on two bars; a broad flat piston of three lengths holds the panel to the hull. Here the panel and what it
//! carries; the bay it comes out of is in `pods/bay.rs`, where each part is on its way in `pods/places.rs`. Made shut, in the hull's own frame, its
//! port side; the starboard one the same the other way round. How they go on their way is `sim::ship::way_on` in `SECONDS` and `EASE` (today's
//! `podsOn`). Sums in today's order, to the bit.
pub mod bay;
pub mod places;

use super::engine::{self, FOLDED};
use super::laid::{Worn, every};
use super::mesh::{Level, Mesh, colour, mat, mul, with_holes};
use super::relief::{Surface, least, most};
use super::shape::{Round, Shape, ends};
use super::side::{STAND, cut_in, round_to, side_surface, slant, standing, tilted};
use super::{P2, V3};
use base::sums::length;
pub use bay::{BAY_BACK, bay, bay_steps, open_at};
pub use places::{LEDGE, POD_PARTS, Place, PodPart, SHARES, Ways, across, facing, pod_places, put};
use std::f64::consts::PI;

const DEG: f64 = PI / 180.0;

/// How deep under the hull's surface the base its plates stand on is sunk; how thick a pod's panel is: shut, it stands just off that base.
pub const SIDE_DEEP: f64 = 0.14;
const THICK: f64 = 0.13;
/// The panel's rear edge, past the hull's own end there (along it from the roof's rear end, how high: m); then the panel's outline round from its
/// lower rear corner (along, round).
const END: [P2; 5] = [[1.09, 1.3798], [1.135, 1.2], [1.225, 0.95], [1.315, 0.72], [1.35, 0.633]];
const OUTLINE: [P2; 8] = [[1.385, 2.145], [1.985, 2.145], [2.875, 1.592], [5.07, 1.592], [5.06, 2.42], [4.56, 2.73], [3.9, 2.73], [3.6, 3.0]];
/// What is under the corner cut off it stays on the hull: where that begins (along, round), a channel's width from the hull's foot.
pub const CORNER: [P2; 4] = [[-0.2, 2.125], [1.979, 2.125], [2.72, 1.665], [-0.2, 1.665]];
pub const FOOT: f64 = 1.58;
/// The faces on it, each standing out of it flat: its upper half; its foot's; between them a long recess in steps, a slot along that deeper still.
pub const UPPER: [P2; 12] = [
    [4.444, 2.402],
    [4.217, 2.606],
    [3.735, 2.606],
    [3.525, 2.795],
    [3.0, 2.795],
    [2.894, 2.657],
    [2.37, 2.657],
    [2.27, 2.527],
    [2.1, 2.527],
    [2.2, 2.657],
    [1.556, 2.657],
    [1.36, 2.402],
];
pub const LOWER: [P2; 10] =
    [[4.89, 1.612], [4.756, 1.694], [4.45, 1.694], [4.4, 1.758], [3.825, 1.758], [3.79, 1.799], [3.48, 1.799], [3.3375, 1.6555], [2.875, 1.6555], [2.9, 1.612]];
pub const RECESS: [P2; 10] =
    [[4.731, 1.951], [4.731, 2.041], [3.98, 2.041], [3.826, 2.1565], [3.1485, 2.1565], [2.9625, 2.296], [2.13, 2.296], [2.3253, 2.1495], [2.7913, 2.1495], [3.056, 1.951]];
const SLOT: [P2; 4] = [[4.723, 1.959], [4.723, 2.034], [3.2, 2.034], [3.075, 1.959]];

/// The whole outline of the panel, along and round.
fn panel_of(flank: &[Round]) -> Vec<P2> {
    OUTLINE.into_iter().chain(END.map(|[u, y]| [u, round_to(flank, y)])).collect()
}

/// The panel, shut: its skin, its edge, its inner side with the cradle that holds the engine on it.
fn panel(mesh: &Mesh, s: &Shape, flank: &[Round]) {
    let hull = colour(mat::HULL);
    let surf = side_surface(s, flank, 1.0);
    let poly = panel_of(flank);
    mesh.laid(&surf, &with_holes(&poly, &[RECESS.to_vec()]), 0.0, hull, mat::HULL, false, None);
    // (Rubbed but where it comes against the corner that stays.)
    mesh.worn(&surf, &poly, 0.0, hull, Worn { keep: Some(&|i| i > 1), ..Worn::default() });
    mesh.wall(&surf, &poly, [-THICK, 0.0], mul(hull, 0.92), mat::HULL, false, &every);
    let grooves = grooves_of(s);
    mesh.laid(&surf, &with_holes(&poly, &grooves), -THICK, mul(hull, 0.45), mat::HULL, true, None);
    // (The carriage's grooves, straight along its way, their floors so far into the panel from the way its pin goes.)
    let inner = inner_of(&surf);
    let way = carriage_way();
    let bed = tilted(&inner, |u, r| {
        let (p, n) = (inner.at(u, r, 0.0), surf.out(u, r));
        let m = [-way[1], way[0]];
        let off = (p[0] - HINGE[0]) * m[0] + (p[1] - HINGE[1]) * m[1] + CARRIAGE_DEEP;
        off / (n[0] * m[0] + n[1] * m[1])
    });
    for groove in &grooves {
        cut_in(mesh, &inner, &bed, groove, mul(hull, 0.5), 0.3, &[], false);
    }
    let (up, low) = (tilted(&surf, |_, _| STAND), tilted(&surf, |_, _| STAND));
    let floor = tilted(&surf, slant([4.731, 1.951, -0.05], [3.056, 1.951, -0.05], [2.13, 2.3, -0.03]));
    standing(mesh, &surf, &up, &UPPER, hull, &[]);
    standing(mesh, &surf, &low, &LOWER, hull, &[]);
    cut_in(mesh, &surf, &floor, &RECESS, hull, 0.3, &[SLOT.to_vec()], true);
    cut_in(mesh, &floor, &tilted(&surf, slant([4.723, 1.959, -0.092], [4.723, 2.034, -0.088], [3.075, 1.959, -0.052])), &SLOT, hull, 0.12, &[], false);
    // (What its inner side carries shows only close by, the pod out: not at the coarser levels of detail.)
    if mesh.level < 2 {
        cradle(mesh, &surf);
    }
}

/// The panel's inner face, as a surface of its own: off it is into the bay.
fn inner_of<'a>(side: &'a Surface<'_>) -> Surface<'a> {
    Surface::new(move |u, r, h| side.at(u, r, -THICK - h), move |u, r| mul(side.out(u, r), -1.0), side.bends.clone())
}
/// What its inner side carries, between it and the engine: ribs, rails, boxes; the pins its bars turn on; fore of the engine a plate like a fin.
#[allow(clippy::approx_constant)]
fn cradle(mesh: &Mesh, side: &Surface) {
    let inner = inner_of(side);
    let hull = colour(mat::HULL);
    let (dark, steel): (V3, V3) = ([0.1, 0.105, 0.1], [0.3, 0.305, 0.3]);
    let boxed = |u0: f64, u1: f64, r0: f64, r1: f64, h: f64, col: V3| mesh.slab(&inner, &[[u0, r0], [u1, r0], [u1, r1], [u0, r1]], -0.01, h, col, mat::BELLY, None);
    for (u, r) in [(2.42, 2.0), (2.78, 2.0), (3.14, 2.0), (3.5, 2.15)] {
        boxed(u, u + 0.05, r, 2.84, 0.022, mul(hull, 0.95));
    }
    boxed(2.02, 3.62, 2.72, 2.77, 0.055, steel);
    boxed(1.98, 3.95, 2.5, 2.55, 0.05, mul(steel, 0.8));
    for (u0, u1, r0, r1, h, k) in [
        (2.5, 2.74, 2.57, 2.7, 0.045, 1.0),
        (2.86, 3.1, 2.3, 2.48, 0.04, 1.4),
        (3.22, 3.46, 2.57, 2.7, 0.05, 0.9),
        (2.5, 2.72, 2.2, 2.46, 0.035, 0.8),
        (3.6, 3.82, 2.15, 2.46, 0.04, 1.2),
    ] {
        boxed(u0, u1, r0, r1, h, mul(dark, k * 1.3));
    }
    // (Forward of the bars' way, where there is room: deeper ones, two pipes over them.)
    boxed(4.12, 4.5, 2.12, 2.56, 0.085, mul(hull, 0.8));
    boxed(4.52, 4.86, 1.98, 2.3, 0.08, dark);
    boxed(4.16, 4.4, 2.22, 2.44, 0.11, steel);
    for (y, x) in [(0.66, 1.53), (0.74, 1.53)] {
        mesh.rod([x, y, -0.42], [x, y, 0.2], 0.018, mul(steel, 1.3), mat::BELLY);
    }
    for z in PIVOTS {
        mesh.rod([BAR.x - 0.016, BAR.y, z], [1.62, BAR.y, z], 0.03, PIN, mat::BELLY);
    }
    let fin = Surface::new(|x, z, h| [x, 0.325 + h, z], |_, _| [0.0, 1.0, 0.0], Vec::new());
    let shape = [[1.62, -0.4], [1.62, 0.3], [1.5, 0.3], [1.22, 0.04], [1.22, -0.04]];
    mesh.slab(&fin, &shape, -0.014, 0.014, mul(hull, 0.95), mat::HULL, None);
    mesh.laid(&fin, &shape, -0.014, mul(hull, 0.6), mat::HULL, true, None);
}

/// How its parts are held, in the hull's own frame, shut (across, up; along): the bars' pins on the panel, how long they are, how far in from the
/// panel's own lean they swing up.
pub struct Bar {
    pub x: f64,
    pub y: f64,
    pub long: f64,
    pub lean: f64,
}
pub const BAR: Bar = Bar { x: 1.56, y: 0.335 + FOLDED, long: 0.863 - FOLDED, lean: -1.65 * DEG };
pub(crate) const PIVOTS: [f64; 2] = [-1.91, -1.51];
/// The hull's pin the piston turns on, under the cabin's bench, and the panel's, low on its inner side, on the carriage; how far along the piston's
/// middle is (`SLIDE_Z`), how long each of its lengths (`slide_long`); how far its root slides down by the end.
pub const ROOT: P2 = [0.72, 0.32];
pub const HINGE: P2 = [1.4965, 0.1742];
pub const SLIDE_Z: f64 = -1.06;
pub fn slide_long() -> f64 {
    length([HINGE[0] - ROOT[0], HINGE[1] - ROOT[1]])
}
pub const SINK: f64 = 0.14;
/// The carriage the panel's pin is on: where the pin is at the top of its way; its way, how far; how deep its grooves' floors are under that way,
/// how far from its middle along the ship they are, how wide, and round the panel from where to where (`CARRIAGE_GROOVE`: at, wide, from, to).
const TOP: P2 = [1.5977, 0.4685];
pub fn carriage_long() -> f64 {
    length([TOP[0] - HINGE[0], TOP[1] - HINGE[1]])
}
pub fn carriage_way() -> P2 {
    [(TOP[0] - HINGE[0]) / carriage_long(), (TOP[1] - HINGE[1]) / carriage_long()]
}
pub const CARRIAGE_DEEP: f64 = 0.055;
pub const CARRIAGE_GROOVE: [f64; 4] = [0.275, 0.015, 1.648, 2.105];
/// The grooves' outlines on the panel's inner face (along it from the hull's rear end, round).
fn grooves_of(s: &Shape) -> Vec<Vec<P2>> {
    let [at, wide, from, to] = CARRIAGE_GROOVE;
    [-1.0, 1.0]
        .iter()
        .map(|way| {
            let middle = SLIDE_Z - ends(s).rear + way * at;
            vec![[middle - wide, from], [middle + wide, from], [middle + wide, to], [middle - wide, to]]
        })
        .collect()
}
/// Under the bench by the bay, behind a hole in its back: the dark well the piston's root slides down in, its back so far out from the hull's
/// middle, its floor, its head, its ends along the ship.
pub struct Well {
    pub back: f64,
    pub low: f64,
    pub high: f64,
    pub aft: f64,
    pub fore: f64,
}
pub const WELL: Well = Well { back: 0.665, low: 0.12, high: 0.385, aft: SLIDE_Z - 0.525, fore: SLIDE_Z + 0.525 };
pub const PIN: V3 = [0.78, 0.8, 0.82];
/// On its way out or in: how long it takes, s, and how much of that to get under way and to come to rest (today's `PODS`).
pub const SECONDS: f64 = 2.4;
pub const EASE: f64 = 0.5;

/// The carriage the panel's pin rides up on: a block either side of the piston's eye, the lugs it is pinned in, each with a shoe sunk in its
/// groove; the pin through them. Made shut, in the hull's own frame.
fn carriage(mesh: &Mesh) {
    let w = carriage_way();
    let m = [-w[1], w[0]];
    // (Along the ship, up its way, off it into the bay.)
    let on = Surface::new(move |z, a, h| [HINGE[0] + w[0] * a + m[0] * h, HINGE[1] + w[1] * a + m[1] * h, z], move |_, _| [m[0], m[1], 0.0], Vec::new());
    let block = |z0: f64, z1: f64, a: f64, h0: f64, h1: f64, col: V3, mat: f64| {
        let shape = [[least([z0, z1]), -a], [most([z0, z1]), -a], [most([z0, z1]), a], [least([z0, z1]), a]];
        mesh.slab(&on, &shape, h0, h1, col, mat, None);
        mesh.laid(&on, &shape, h0, mul(col, 0.7), mat, true, None);
    };
    let [at, wide, ..] = CARRIAGE_GROOVE;
    for way in [1.0, -1.0] {
        block(SLIDE_Z + way * 0.198, SLIDE_Z + way * (at + wide + 0.004), 0.04, -0.012, 0.018, mul(colour(mat::HULL), 0.8), mat::HULL);
        block(SLIDE_Z + way * (at - wide + 0.003), SLIDE_Z + way * (at + wide - 0.003), 0.04, 0.004 - CARRIAGE_DEEP, -0.01, [0.3, 0.305, 0.3], mat::BELLY);
    }
    mesh.rod([HINGE[0], HINGE[1], SLIDE_Z - at], [HINGE[0], HINGE[1], SLIDE_Z + at], 0.016, PIN, mat::BELLY);
}

/// The block the piston's root turns on, sliding down the well's back: its plate, its two lugs out to the pin, the pin. Made shut (up).
fn socket(mesh: &Mesh) {
    let [x, y] = ROOT;
    let hull = colour(mat::HULL);
    let w = WELL.fore - SLIDE_Z - 0.03;
    mesh.block([WELL.back + 0.004, y - 0.05, SLIDE_Z - w], [WELL.back + 0.026, y + 0.05, SLIDE_Z + w], mul(hull, 0.7), mat::HULL);
    for way in [1.0, -1.0] {
        mesh.block([WELL.back + 0.02, y - 0.035, SLIDE_Z + way * (w - 0.021)], [x + 0.032, y + 0.03, SLIDE_Z + way * (w - 0.001)], mul(hull, 0.8), mat::HULL);
    }
    mesh.rod([x, y, SLIDE_Z - w + 0.005], [x, y, SLIDE_Z + w - 0.005], 0.016, PIN, mat::BELLY);
}

/// What is made for the port side, on the starboard one.
pub fn mirrored(to: &Mesh) -> Mesh {
    to.elsewhere(|[x, y, z]| [-x, y, z], |[x, y, z]| [-x, y, z])
}
fn made(to: &Mesh, place: Place) -> Mesh {
    to.elsewhere(move |p| put(&place, p), move |n| facing(&place, n))
}
/// Where the engine lies folded, from where it is made.
const FOLD: Place = Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at: [0.0, FOLDED, -FOLDED] };

/// A moving part of one of its pods: which, on which side (1 port, -1 starboard), its triangles, shut.
#[derive(Clone, Debug, PartialEq)]
pub struct Pod {
    pub part: PodPart,
    pub side: f64,
    pub data: Vec<f32>,
}
/// Its pods' parts, shut, at a level of detail: the port one's, then the starboard one's.
pub fn pods(s: &Shape, flank: &[Round], level: Level) -> Vec<Pod> {
    let ways = Ways::new();
    let mut all = Vec::new();
    for side in [1.0, -1.0] {
        for part in POD_PARTS {
            let whole = Mesh::new(level);
            let to = if side > 0.0 { whole.clone() } else { mirrored(&whole) };
            let long = slide_long();
            match part {
                PodPart::Panel => panel(&to, s, flank),
                PodPart::Carriage => carriage(&to),
                PodPart::Socket => socket(&to),
                PodPart::Engine => engine::engine(&made(&to, FOLD), &PIVOTS.map(|z| [BAR.x, BAR.y - FOLDED, z + BAR.long + FOLDED])),
                PodPart::Half => engine::half(&made(&to, FOLD)),
                PodPart::AftBar | PodPart::ForeBar => engine::strut(&made(&to, ways.shut(part)), BAR.long),
                PodPart::Rails => engine::rails(&made(&to, ways.shut(part)), SLIDE_Z, long),
                _ => engine::stage(&made(&to, ways.shut(part)), part as usize - PodPart::Rails as usize, SLIDE_Z, long),
            }
            all.push(Pod { part, side, data: whole.data() });
        }
    }
    all
}

//! The puddle jumper's drive pods: each a panel of its side that goes out and round its arm's end, then an engine (`engine`) that swings up onto
//! its top edge on two bars. Here the panel's skin and how its parts are put together; what its inner side carries is in `pods/inside.rs`, its arm in
//! `pods/arm.rs`, the bay it comes out of in `pods/bay.rs`, what closes that at the hull's rear in `pods/closing.rs`, where each part is on its way in `pods/places.rs`. Made shut, in the hull's own frame,
//! its port side; the starboard one the same the other way round. How they go on their way is `sim::ship::way_on` in `SECONDS` and `EASE`.
pub mod arm;
pub mod bay;
pub mod closing;
pub mod inside;
pub mod places;

use super::engine::{self, FOLDED};
use super::laid::{Worn, every};
use super::mesh::{Level, Mesh, colour, mat, mul, with_holes};
use super::shape::{Round, Shape};
use super::side::{STAND, cut_in, round_to, side_surface, slant, standing, tilted};
use super::{P2, V3};
pub use bay::{BAY_BACK, MOUTH_DEEP, bay, bay_steps, mouth, open_at};
use places::BESIDE;
pub use places::{PARTS, POD_PARTS, Place, PodPart, Ways, across, facing, put};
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
    let within = mesh.folded(mat::IN_POD);
    within.wall(&surf, &poly, [-THICK, 0.0], mul(hull, 0.92), mat::HULL, false, &every);
    within.laid(&surf, &poly, -THICK, mul(hull, 0.45), mat::HULL, true, None);
    let (up, low) = (tilted(&surf, |_, _| STAND), tilted(&surf, |_, _| STAND));
    let floor = tilted(&surf, slant([4.731, 1.951, -0.05], [3.056, 1.951, -0.05], [2.13, 2.3, -0.03]));
    standing(mesh, &surf, &up, &UPPER, hull, &[]);
    standing(mesh, &surf, &low, &LOWER, hull, &[]);
    cut_in(mesh, &surf, &floor, &RECESS, hull, 0.3, &[SLOT.to_vec()], true);
    cut_in(mesh, &floor, &tilted(&surf, slant([4.723, 1.959, -0.092], [4.723, 2.034, -0.088], [3.075, 1.959, -0.052])), &SLOT, hull, 0.12, &[], false);
    inside::dressed(&within, &surf);
    closing::closing(mesh, s, flank);
}

/// How its parts are held, in the hull's own frame, shut (across, up; along): the bars' pins on the panel, how long they are, how far in from the
/// panel's own lean they swing up.
pub struct Bar {
    pub x: f64,
    pub y: f64,
    pub long: f64,
    pub lean: f64,
}
pub const BAR: Bar = Bar { x: 1.56, y: 0.335 + FOLDED, long: 1.11 - FOLDED, lean: -1.65 * DEG };
pub(crate) const PIVOTS: [f64; 2] = [-1.91, -1.51];
/// Along the ship, the arm's middle.
pub const SLIDE_Z: f64 = -1.06;
/// Under the bench by the bay, behind a hole in its back: the dark well the arm slides out of, its back so far out from the hull's
/// middle, its floor, its head, its ends along the ship; its aft end comes forward to its foot, as the bay's does, from so high (`knee`) to there
/// (`foot`). Wider since 2026-12-25 than what slides out of it was, for the arm's root.
pub struct Well {
    pub back: f64,
    pub low: f64,
    pub high: f64,
    pub aft: f64,
    pub fore: f64,
    pub knee: f64,
    pub foot: f64,
}
pub const WELL: Well = Well { back: 0.665, low: 0.12, high: 0.385, aft: SLIDE_Z - 0.83, fore: SLIDE_Z + 0.95, knee: 0.3, foot: SLIDE_Z - 0.55 };
impl Well {
    /// Its section, along the ship and up.
    pub fn section(&self) -> [P2; 5] {
        [[self.foot, self.low], [self.fore, self.low], [self.fore, self.high], [self.aft, self.high], [self.aft, self.knee]]
    }
}
pub const PIN: V3 = [0.78, 0.8, 0.82];
/// On its way out or in: how long it takes, s, and how much of that to get under way and to come to rest (today's `PODS`).
pub const SECONDS: f64 = 2.4;
pub const EASE: f64 = 0.5;

/// What is made for the port side, on the starboard one.
pub fn mirrored(to: &Mesh) -> Mesh {
    to.elsewhere(|[x, y, z]| [-x, y, z], |[x, y, z]| [-x, y, z])
}
fn made(to: &Mesh, place: Place) -> Mesh {
    to.elsewhere(move |p| put(&place, p), move |n| facing(&place, n))
}
/// Where the engine lies folded, from where it is made.
const FOLD: Place = Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at: [0.0, FOLDED, -FOLDED] };

/// Where the pins on the engine end that its bars turn on, as it is made: the aft bar runs inside the other, its pin no further than itself.
fn engine_pins() -> [V3; 2] {
    std::array::from_fn(|k| [BAR.x + BESIDE[k] + if k == 0 { 0.0095 } else { 0.018 }, BAR.y - FOLDED, PIVOTS[k] + BAR.long + FOLDED])
}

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
            // (But its panel, all of it is within: `panel` tells its own two sides apart.)
            let to = if part == PodPart::Panel { to } else { to.folded(mat::IN_POD) };
            match part {
                PodPart::Panel => panel(&to, s, flank),
                PodPart::Engine => engine::engine(&made(&to, FOLD), &engine_pins()),
                PodPart::Half => engine::half(&made(&to, FOLD)),
                PodPart::AftBar | PodPart::ForeBar => engine::strut(&made(&to, ways.shut(part)), BAR.long),
                PodPart::Casing => arm::casing(&to),
                PodPart::Flare => arm::flare(&to),
                PodPart::Knuckle => arm::knuckle(&to),
                PodPart::Arm => arm::plate(&to),
                PodPart::Pinions => arm::pinions(&to, ways.axle(), ways.faces()),
            }
            all.push(Pod { part, side, data: whole.data() });
        }
    }
    all
}

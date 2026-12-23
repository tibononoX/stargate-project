//! The puddle jumper's cockpit (today's `ships/cockpit.ts`): the room's bays (room.rs) from the bulkhead to the window; under that the dashboard
//! (dash.rs), two seats before it and two behind (seat.rs), behind those a cabinet set across either corner, a desk before it under a hood of
//! light. By the seats in front, on both walls: three lit panels in frames of their own shapes, over them a gauge's housing, slanting slots;
//! further aft a raised band, its foot a zigzag (`cockpit/fitted.rs`). Heights over its floor, m. Sums in today's order, to the bit.
mod fitted;

use super::dash::{DASH, dash};
use super::laid::every;
use super::mesh::{Half, Mesh, Tube, colour, mat, mul, unit};
use super::relief::{Surface, least, most};
use super::room::{Bay, Side, bay, ceiling, hung, outlined, tray, tubes_of, wall_of};
use super::seat::seat;
use super::{P2, V3};

pub(crate) const WHITE: V3 = [0.9, 0.86, 0.73];
pub(crate) const GREEN: V3 = [0.46, 0.84, 0.82];

/// Its length, from the bulkhead's face to inside the window's foot (m); its posts, forward of that face, its shells so long.
pub const LONG: f64 = 3.19;
const POSTS: [f64; 3] = [0.547, 1.237, 1.953];
const SHELL: f64 = 0.345;
const STRUT: P2 = [1.12, 1.33];
/// Two small lamps hung at its tray by the bulkhead: so far out, forward of the bulkhead, their glass so high.
pub struct Hung {
    pub x: f64,
    pub d: f64,
    pub high: f64,
}
// (0.318 m, no part of a circle.)
#[allow(clippy::approx_constant)]
pub const HUNG: Hung = Hung { x: 0.318, d: POSTS[0] - 0.15, high: 1.947 };
/// A seat's place: the foot of its back, across and forward of the bulkhead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub x: f64,
    pub d: f64,
}
/// Its seats (today's `SEATS`): those to starboard, then those to port; of each pair the one in front first.
pub fn seats() -> [Place; 4] {
    let pair = |side: f64| [Place { x: side * 0.56, d: 1.7 }, Place { x: side * 0.57, d: 1.0 }];
    let (a, b) = (pair(-1.0), pair(1.0));
    [a[0], a[1], b[0], b[1]]
}

/// A lit panel on the wall, forward of the first post's fore face and up: its frame, its opening, its colour (green, or white so much brighter);
/// where in that the cut sheet's tile is; how far its frame's sides slope out.
pub(crate) struct Lit {
    pub frame: &'static [P2],
    pub opening: &'static [P2],
    pub light: V3,
    pub green: bool,
    pub tile: P2,
    pub skirt: f64,
}
pub(crate) fn lit_panels() -> [Lit; 3] {
    [
        Lit {
            frame: &[[-0.676, 1.453], [-0.436, 1.449], [-0.391, 1.3755], [-0.547, 1.206], [-0.676, 1.202]],
            opening: &[[-0.648, 1.43], [-0.446, 1.43], [-0.405, 1.3755], [-0.535, 1.226], [-0.648, 1.225]],
            light: WHITE,
            green: false,
            tile: [-0.441, 1.379],
            skirt: 0.012,
        },
        Lit {
            frame: &[[-0.342, 1.373], [-0.161, 1.37], [-0.091, 1.273], [-0.103, 1.242], [-0.204, 1.187], [-0.213, 1.2235], [-0.348, 1.2255], [-0.42, 1.278]],
            opening: &[[-0.327, 1.356], [-0.168, 1.354], [-0.109, 1.274], [-0.118, 1.249], [-0.194, 1.241], [-0.342, 1.242], [-0.397, 1.279]],
            light: GREEN,
            green: true,
            tile: [-0.169, 1.303],
            skirt: 0.04,
        },
        Lit {
            frame: &[[0.158, 1.399], [0.37, 1.399], [0.41, 1.3], [0.37, 1.204], [0.042, 1.204], [0.047, 1.3175], [0.09, 1.319]],
            opening: &[[0.167, 1.381], [0.36, 1.381], [0.394, 1.3], [0.36, 1.222], [0.062, 1.222], [0.065, 1.301], [0.09, 1.306]],
            light: mul(WHITE, 1.12),
            green: false,
            tile: [0.286, 1.341],
            skirt: 0.012,
        },
    ]
}

/// An upright plane by a wall, so far out: along it from a place, up; what stands off it goes inboard.
pub(crate) fn board(s: &Side, out: f64, from: f64) -> Surface<'static> {
    let (side, floor, wider, again) = (s.side, s.floor, s.wider.clone(), s.wider.clone());
    Surface::new(
        move |a, h, o| [side * (out + wider(from + a) - o), floor + h, from + a],
        move |a, _| unit([-side, 0.0, (again(from + a + 0.01) - again(from + a)) / 0.01]),
        Vec::new(),
    )
}
/// The raised band under a lamp, from one place along a wall to another: a strip down at its aft end, up, down to a point in its middle, up, down;
/// a plate in the corner over its aft end. By the bulkhead (`last`) it comes down once and runs on low, its end leaning as that does.
pub fn zigzag(mesh: &Mesh, s: &Side, z0: f64, z1: f64, last: bool) {
    let on = |p: &[P2]| -> Vec<P2> { p.iter().map(|&[t, h]| [z0 + (z1 - z0) * t, h]).collect() };
    let mut band: Vec<P2> = vec![[0.062, 1.335], [0.07, 1.327], [0.197, 1.327], [0.328, 1.441], [0.414, 1.441]];
    if last {
        band.extend([[0.545, 1.327], [0.72, 1.327], [0.69, 1.39], [0.6, 1.39], [0.48, 1.494]]);
    } else {
        band.extend([[0.537, 1.348], [0.647, 1.441], [0.715, 1.441], [0.845, 1.328], [0.9, 1.328], [0.935, 1.374], [0.806, 1.494]]);
    }
    band.push([0.256, 1.494]);
    let plate = on(&[[0.066, 1.415], [0.165, 1.495], [0.063, 1.495]]);
    for p in [on(&band), plate] {
        mesh.slab(&wall_of(s), &p, 0.001, 0.013, mul(colour(mat::CABIN), 1.02), mat::CABIN, None);
        outlined(mesh, &wall_of(s), &p, 0.001, 0.013, &every);
    }
}

/// The cockpit: `from` where the bulkhead's face is at its doorway's head, `fore` the inside of the ship's face, `aft` the bulkhead's; gives what it
/// is made by, for the bulkhead's face.
pub fn cockpit(to: &Mesh, floor: f64, from: f64, fore: Half, aft_of: Half) -> Mesh {
    let z = |d: f64| from + d;
    let [aft, mid, first] = POSTS.map(z);
    let sides = [1.0, -1.0].map(|side| Side::new(side, floor, move |at| most([0.0, at - first]) * 0.15));
    // (The aft one as far as the bulkhead, which leans and cuts it.)
    let bays = [
        Bay { post: aft, shell: SHELL, to: from - 0.2, strut: Some(STRUT), ..Bay::default() },
        Bay { post: mid, shell: SHELL, to: aft, ..Bay::default() },
        Bay { post: first, shell: SHELL, to: mid, strut: Some(STRUT), ..Bay::default() },
        Bay { post: first + 0.716, shell: 0.33, to: first, wall: Some(z(4.4)), ..Bay::default() },
    ];
    // (Besides the lamps, what the white panels light, and the desks before the seats.)
    let lit = |s: &Side| -> Vec<Tube> {
        let mut out: Vec<Tube> = lit_panels()
            .iter()
            .filter(|l| !l.green)
            .map(|l| {
                let (a, b) = (least(l.opening.iter().map(|p| p[0])), most(l.opening.iter().map(|p| p[0])));
                Tube { a: board(s, 0.9, first).at(a + 0.04, 1.32, 0.0), b: board(s, 0.9, first).at(b - 0.06, 1.32, 0.0), power: 0.011, soft: 0.02, ..Tube::default() }
            })
            .collect();
        let (a, b) = ([s.side * 0.3, floor + 0.9, z(DASH.aft) - 0.13], [s.side * 0.95, floor + 0.9, z(DASH.aft) - 0.13]);
        out.push(Tube { a, b, power: 0.075, soft: 0.05, up: true, pale: true, roof: false });
        out
    };
    let tubes = sides.iter().flat_map(|s| bays.iter().flat_map(|b| tubes_of(s, b)).chain(lit(s)).collect::<Vec<_>>()).collect();
    let mesh = to.inside(vec![fore, aft_of], tubes);
    for s in &sides {
        for b in &bays {
            bay(&mesh, s, b);
        }
    }
    ceiling(&mesh, floor, from - 0.2, first, &bays[..2]);
    for side in [1.0, -1.0] {
        hung(&mesh, [side * HUNG.x, floor + HUNG.high, z(HUNG.d)], tray().high - HUNG.high);
    }
    for s in &sides {
        fitted::fittings(&mesh, s, first);
    }
    // (Only through the windshield from as far as the coarser levels of detail serve: the lit panels are kept, but for them what stands in it is
    // left out.)
    if mesh.level >= 2 {
        return mesh;
    }
    for s in &sides {
        for (z0, z1) in [(aft, mid - 0.048), (aft - 0.69, aft - 0.048)] {
            zigzag(&mesh, s, z0, z1, false);
        }
        fitted::desk(&mesh, s, from);
    }
    for Place { x, d } in seats() {
        seat(&mesh, floor, x, z(d));
    }
    dash(&mesh, floor, from);
    mesh
}

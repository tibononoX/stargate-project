//! The wall between the puddle jumper's cockpit and its aft cabin (today's `ships/bulkhead.ts`). It leans, its head further aft than its foot by a
//! third of how high it is. Its doorway lined with metal: a plate either side of two grooves, a fin between them, for the doors that shut it, a row
//! of sunk screws down each plate; beside it on both faces a shape sunk in the wall; the doors, two leaves that meet in the middle and slide apart
//! into it. Heights over its floor, m. Sums in today's order, to the bit.
use super::laid::every;
use super::mesh::{Half, Mesh, add, colour, mat, mul, sub, unit, with_holes};
use super::relief::Surface;
use super::room::sunken;
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::length;
use std::f64::consts::PI;

/// Its doorway: half as wide, how high.
pub struct Passage {
    pub half: f64,
    pub high: f64,
}
pub const PASSAGE: Passage = Passage { half: 0.362, high: 1.886 };
/// How much further fore it is a metre down; how thick it is along the ship.
pub const LEAN: f64 = 0.325;
pub const THICK: f64 = 0.105;
fn long() -> f64 {
    length([1.0, LEAN])
}
const RAIL: V3 = [0.46, 0.455, 0.43];
const DARK: V3 = [0.03, 0.03, 0.032];
/// The shape sunk in it beside its doorway (out from the middle, up), from its foot by that round: up the near side to its point, down the far
/// one; how deep.
const SUNK: [P2; 12] = [
    [0.432, 0.37],
    [0.432, 0.886],
    [0.507, 0.95],
    [0.512, 1.551],
    [0.615, 1.464],
    [0.617, 1.186],
    [0.677, 1.236],
    [0.677, 0.87],
    [0.553, 0.777],
    [0.553, 0.652],
    [0.677, 0.526],
    [0.677, 0.37],
];
const DEEP: f64 = 0.016;
/// How far out its faces go, into the walls either side (m from the middle).
pub const OUT: f64 = 1.12;
/// Across its doorway's lining, from its aft face to its fore one: the two grooves' edges, so much of its thickness; how deep they are; its screws,
/// so far apart.
const GROOVES: [P2; 2] = [[0.29, 0.45], [0.54, 0.7]];
const GROOVE: f64 = 0.02;
const SCREWS: f64 = 0.22;

/// Its doorway's two leaves: a centimetre past the middle so that they overlap there (`seam`); how thick; how far each slides into the wall to open;
/// how deep the shapes sunk in each are.
pub struct Leaf {
    pub seam: f64,
    pub thick: f64,
    pub slide: f64,
    pub deep: f64,
}
pub const LEAF: Leaf = Leaf { seam: 0.012, thick: 0.014, slide: 0.396, deep: 0.004 };
const LEAF_SHAPES: [[P2; 4]; 2] = [[[0.13, 0.98], [0.25, 1.19], [0.25, 1.7], [0.13, 1.7]], [[0.15, 0.18], [0.25, 0.18], [0.25, 0.64], [0.15, 0.75]]];
/// How long they take to open or shut, s; how gently.
pub const DOORS: [f64; 2] = [1.1, 0.4];

/// Where its faces are along the ship so high over the floor, its fore one `at` a place at its doorway's head.
pub fn fore_face(at: f64, h: f64) -> f64 {
    at + (PASSAGE.high - h) * LEAN
}
pub fn aft_face(at: f64, h: f64) -> f64 {
    fore_face(at, h) - THICK
}
/// What is fore of it, and aft of it: up to so far into it (m), past the floor of what is sunk in it, so that nothing shows between.
const INTO: f64 = DEEP + 0.004;
pub struct Sides {
    pub fore: Half,
    pub aft: Half,
}
pub fn sides_of(floor: f64, at: f64) -> Sides {
    let l = long();
    let d = |face: f64| (LEAN * floor + face) / l;
    Sides { fore: Half { n: [0.0, -LEAN / l, -1.0 / l], d: -d(fore_face(at, 0.0)) + INTO }, aft: Half { n: [0.0, LEAN / l, 1.0 / l], d: d(aft_face(at, 0.0)) + INTO } }
}

/// It, `at` its fore face at its doorway's head; each face and what lines its doorway made by a mesh of its own, the light of the lamps by it with
/// it.
pub fn bulkhead(fore: &Mesh, aft: &Mesh, lining: &Mesh, floor: f64, at: f64) {
    let (half, high, l, cabin) = (PASSAGE.half, PASSAGE.high, long(), colour(mat::CABIN));
    for (mesh, face, way, shade) in [(fore, fore_face as fn(f64, f64) -> f64, 1.0, 0.98), (aft, aft_face, -1.0, 0.95)] {
        let surf = Surface::new(move |x, h, o| [x, floor + h + (way * o * LEAN) / l, face(at, h) + (way * o) / l], move |_, _| [0.0, (way * LEAN) / l, way / l], Vec::new());
        for side in [1.0, -1.0] {
            let on = |p: &[P2]| -> Vec<P2> { p.iter().map(|&[x, h]| [side * x, h]).collect() };
            // (Its face in two, either side of what is sunk in it.)
            let (foot, tip) = (SUNK[0], SUNK[3]);
            let near = [&[[half, 0.0], [foot[0], 0.0]], &SUNK[..4], &[[tip[0], 2.13], [0.0, 2.13], [0.0, high], [half, high]]].concat();
            let far = [&[[foot[0], 0.0], [OUT, 0.0], [OUT, 1.72], [0.8, 2.13], [tip[0], 2.13]], &SUNK[3..], &[foot]].concat();
            for part in [near, far] {
                mesh.shaded(&surf, &on(&part), 0.0, mul(cabin, shade), mat::CABIN, &|_, _| 1.0, 0.14);
            }
            sunken(mesh, &surf, &on(&SUNK), DEEP, mul(cabin, shade));
        }
    }
    line(lining, floor, at);
}
/// Its doorway's lining, from its aft face to its fore one: what of it is sunk in a groove, how deep; the sides, the head, the sill.
fn line(lining: &Mesh, floor: f64, at: f64) {
    let (half, high, l) = (PASSAGE.half, PASSAGE.high, long());
    let strips =
        [[0.0, GROOVES[0][0], 0.0], [GROOVES[0][0], GROOVES[0][1], GROOVE], [GROOVES[0][1], GROOVES[1][0], 0.0], [GROOVES[1][0], GROOVES[1][1], GROOVE], [GROOVES[1][1], 1.0, 0.0]];
    let z = |h: f64, t: f64| aft_face(at, h) + THICK * t;
    for side in [1.0, -1.0] {
        let on = |h: f64, t: f64, o: f64| [side * (half + o), floor + h, z(h, t)];
        for [a, b, o] in strips {
            let sunk = o != 0.0;
            // (In pieces, for the lamps near by.) (A groove as far up as the one over the doorway, which it meets at the corner.)
            for k in 0..12 {
                let (h0, h1) = (((high + o) * f64::from(k)) / 12.0, ((high + o) * f64::from(k + 1)) / 12.0);
                let (col, of) = if sunk { (DARK, mat::GAP) } else { (RAIL, mat::CABIN) };
                lining.flat(&[on(h0, a, o), on(h0, b, o), on(h1, b, o), on(h1, a, o)], [-side, 0.0, 0.0], col, of);
            }
            if sunk {
                for (t, way) in [(a, 1.0), (b, -1.0)] {
                    lining.flat(&[on(0.0, t, 0.0), on(0.0, t, o), on(high + o, t, o), on(high + o, t, 0.0)], [0.0, (way * LEAN) / l, way / l], mul(RAIL, 0.3), mat::CABIN);
                }
            } else if b - a > 0.2 {
                // (Its screws, each in its hole.)
                let (up, along) = (unit(sub(on(1.0, 0.0, 0.0), on(0.0, 0.0, 0.0))), [0.0, 0.0, 1.0]);
                let mut h = high - SCREWS / l;
                while h > 0.1 {
                    for (r, off, col) in [(0.0065, 0.0005, mul(RAIL, 0.2)), (0.0045, 0.0009, mul(RAIL, 0.75))] {
                        let turn = |k: i32| (f64::from(k) * PI) / 3.0;
                        let ring: Vec<V3> = (0..6).map(|k| add(on(h, (a + b) / 2.0, -off), add(mul(up, r * sin(turn(k))), mul(along, r * cos(turn(k)))))).collect();
                        lining.flat(&ring, [-side, 0.0, 0.0], col, mat::CABIN);
                    }
                    h -= SCREWS / l;
                }
            }
        }
    }
    let over = |x: f64, t: f64, o: f64| [x, floor + high + o, z(high + o, t)];
    for [a, b, o] in strips {
        let (wide, sunk) = (half + o, o != 0.0);
        let (col, of) = if sunk { (DARK, mat::GAP) } else { (mul(RAIL, 0.7), mat::CABIN) };
        lining.flat(&[over(-wide, a, o), over(wide, a, o), over(wide, b, o), over(-wide, b, o)], [0.0, -1.0, 0.0], col, of);
        if sunk {
            for (t, way) in [(a, 1.0), (b, -1.0)] {
                lining.flat(&[over(-wide, t, 0.0), over(wide, t, 0.0), over(wide, t, o), over(-wide, t, o)], [0.0, 0.0, way], mul(RAIL, 0.25), mat::CABIN);
            }
        }
    }
    let sill = Surface::new(move |x, t, o| [x, floor + o, z(0.0, t)], |_, _| [0.0, 1.0, 0.0], Vec::new());
    lining.slab(&sill, &[[-half, 0.0], [half, 0.0], [half, 1.0], [-half, 1.0]], 0.0, 0.008, mul(RAIL, 0.8), mat::CABIN, None);
    for [a, b] in GROOVES {
        lining.laid(&sill, &[[-half, a], [half, a], [half, b], [-half, b]], 0.0092, DARK, mat::GAP, false, None);
    }
}

/// One of its doorway's leaves, shut (`side`: 1 port, -1 starboard), `at` the wall's fore face at its doorway's head: its fore face and what is
/// sunk in it made by one mesh, lit by the cockpit's lamps, its aft face by another, lit by the cabin's; its edges with the first. To open, it
/// slides `LEAF.slide` that way.
pub fn leaf(fore: &Mesh, aft: &Mesh, side: f64, floor: f64, at: f64) {
    let (l, cabin) = (long(), colour(mat::CABIN));
    let [a, b] = GROOVES[usize::from(side > 0.0)];
    let t = (a + b) / 2.0;
    // (Its middle's plane, so far off it towards the cockpit (1) or the cabin (-1); across, up, off.)
    let plane = |o: f64, way: f64| {
        Surface::new(
            move |x, h, d| [x, floor + h + ((o + way * d) * LEAN) / l, aft_face(at, h) + THICK * t + (o + way * d) / l],
            move |_, _| [0.0, (way * LEAN) / l, way / l],
            Vec::new(),
        )
    };
    let on = |p: &[P2]| -> Vec<P2> { p.iter().map(|&[x, h]| [side * x, h]).collect() };
    // (Just over the sill, up into the head's groove, from past the middle out into the side's.)
    let (wide, head) = (PASSAGE.half + GROOVE - 0.003, PASSAGE.high + GROOVE - 0.003);
    let outline = on(&[[-LEAF.seam, 0.012], [wide, 0.012], [wide, head], [-LEAF.seam, head]]);
    let shapes: Vec<Vec<P2>> = LEAF_SHAPES.iter().map(|s| on(s)).collect();
    for (mesh, way) in [(fore, 1.0), (aft, -1.0)] {
        let surf = plane((way * LEAF.thick) / 2.0, way);
        mesh.laid(&surf, &with_holes(&outline, &shapes), 0.0, mul(cabin, 0.96), mat::CABIN, false, None);
        for shape in &shapes {
            sunken(mesh, &surf, shape, LEAF.deep, mul(cabin, 0.96));
        }
        // (Where the two meet, a dark line down its edge, as the film shows the seam.)
        let seam = on(&[[-LEAF.seam, 0.012], [0.005 - LEAF.seam, 0.012], [0.005 - LEAF.seam, PASSAGE.high], [-LEAF.seam, PASSAGE.high]]);
        mesh.laid(&surf, &seam, 0.0004, DARK, mat::GAP, false, None);
    }
    fore.wall(&plane(-LEAF.thick / 2.0, 1.0), &outline, [0.0, LEAF.thick], mul(cabin, 0.75), mat::CABIN, false, &every);
}

//! The bay a pod comes out of, cut in the base behind its panel: straight in from its edge to its back, a ledge left round it that the panel covers
//! but aft, where it runs out at the hull's own rear, open there as on the show (its notch in the rear is cut by `hull/rear.rs`); a hole low in its
//! back to the well under the bench the arm slides out of; its back laid with blue-grey plates; two rows of cylinders under its head.
use super::{SIDE_DEEP, WELL};
use crate::jumper::bodies::{Paint, level, upright};
use crate::jumper::engine::{METAL, WHITE};
use crate::jumper::mesh::{Corner, How, Mesh, colour, cross, mat, mul, sub, unit, with_holes};
use crate::jumper::relief::triangles;
use crate::jumper::shape::{Round, Shape, ends};
use crate::jumper::side::{round_at, side_surface};
use crate::jumper::{P2, V3};
use base::sums::length;

/// Its aft edge and its fore one, each from its foot up (along, round); from where to where round it is open at the hull's rear, over that aft edge;
/// how far out from the hull's middle its back is.
const AFT: [P2; 2] = [[2.97, 1.615], [2.022, 2.204]];
const MOUTH: P2 = [2.204, 2.88];
const FORE: [P2; 5] = [[4.97, 1.615], [4.97, 2.365], [4.5, 2.655], [3.85, 2.655], [3.6, 2.88]];
pub const BAY_BACK: f64 = 1.115;
/// How far round its edges' corners are, each once.
pub fn bay_steps() -> Vec<f64> {
    let mut steps: Vec<f64> = Vec::new();
    for [_, r] in AFT.into_iter().chain([[0.0, MOUTH[1]]]).chain(FORE) {
        if !steps.contains(&r) {
            steps.push(r);
        }
    }
    steps
}
/// Between two corners round the base: where a bay is open there, along the hull at each of them, from its aft edge (none: from the hull's
/// rear on) to its fore one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Open {
    pub aft: Option<P2>,
    pub fore: P2,
}
pub fn open_at(lo: f64, hi: f64) -> Option<Open> {
    let middle = (lo + hi) / 2.0;
    let edge = |line: &[P2]| -> Option<P2> {
        let i = (1..line.len()).find(|&k| line[k - 1][1] < middle && middle < line[k][1])?;
        let (a, b) = (line[i - 1], line[i]);
        let at = |r: f64| a[0] + ((b[0] - a[0]) * (r - a[1])) / (b[1] - a[1]);
        Some([at(lo), at(hi)])
    };
    let aft = edge(&AFT);
    (aft.is_some() || (MOUTH[0] < middle && middle < MOUTH[1])).then_some(Open { aft, fore: edge(&FORE)? })
}
/// The corner cut off that mouth, its upper inner one, from so high to so far across: the raised engine's foot comes over what closes it (`closing`).
const CUT: P2 = [1.078, 1.4766];
/// The mouth in the hull's rear, across and up, its port side: from the base at its foot in, up and out again to the base at its head; how deep its
/// edge is, straight along the ship.
pub fn mouth(flank: &[Round]) -> Vec<P2> {
    let base = |r: f64| {
        let q = round_at(flank, r);
        [q.x - q.n[0] * SIDE_DEEP, q.y - q.n[1] * SIDE_DEEP]
    };
    let (foot, head) = (base(MOUTH[0]), base(MOUTH[1]));
    vec![foot, [1.43, foot[1]], [1.4, 0.9], [1.335, 1.02], [1.335, CUT[0]], [CUT[1], head[1]], head]
}
pub const MOUTH_DEEP: f64 = 0.17;
/// The way out of a wall straight across the hull, from one place up it to another, facing fore (1) or aft (-1).
pub(crate) fn aft_way(a: V3, b: V3, fore: f64) -> V3 {
    let n = unit(cross([1.0, 0.0, 0.0], sub(b, a)));
    if n[2] * fore > 0.0 { n } else { mul(n, -1.0) }
}
/// A strip of a bay between two corners round the base.
#[derive(Clone, Copy)]
pub(crate) struct Strip {
    pub lo: f64,
    pub hi: f64,
    pub aft: P2,
    pub fore: P2,
}
/// A bay's back's outline (along the ship, up): up its aft edge and down its fore one; corners the same as the one before left out.
pub(crate) fn back_of(strips: &[Strip], at: &dyn Fn(f64, f64, bool) -> V3) -> Vec<P2> {
    let mut edge: Vec<V3> = strips.iter().flat_map(|s| [at(s.aft[0], s.lo, true), at(s.aft[1], s.hi, true)]).collect();
    edge.extend(strips.iter().rev().flat_map(|s| [at(s.fore[1], s.hi, true), at(s.fore[0], s.lo, true)]));
    let all: Vec<P2> = edge.iter().map(|p| [p[2], p[1]]).collect();
    let n = all.len();
    (0..n).filter(|&i| length([all[i][0] - all[(i + n - 1) % n][0], all[i][1] - all[(i + n - 1) % n][1]]) > 1e-6).map(|i| all[i]).collect()
}

/// The well: its floor, its head, its ends and its back, darker the further in.
fn well(mesh: &Mesh, dark: V3) {
    let face = |corners: [V3; 4], n: V3| {
        let c = corners.map(|p| Corner { p, n, l: None, lit: Some(if p[0] > BAY_BACK - 0.01 { 0.22 } else { 0.08 }) });
        mesh.poly(&c, dark, mat::BELLY, How::facing(n));
    };
    let (x0, x1, round) = (WELL.back, BAY_BACK, WELL.section());
    for (i, &[az, ay]) in round.iter().enumerate() {
        let [bz, by] = round[(i + 1) % round.len()];
        let l = length([bz - az, by - ay]);
        face([[x0, ay, az], [x1, ay, az], [x1, by, bz], [x0, by, bz]], [0.0, (bz - az) / l, (ay - by) / l]);
    }
    mesh.flat(&round.map(|[z, y]| [x0, y, z]), [1.0, 0.0, 0.0], mul(dark, 0.08), mat::BELLY);
}

/// The bay, and what in it stays.
pub fn bay(mesh: &Mesh, s: &Shape, flank: &[Round]) {
    let surf = side_surface(s, flank, 1.0);
    let dark = mul(colour(mat::BELLY), 0.75);
    let at = |u: f64, r: f64, back: bool| -> V3 {
        let p = surf.at(u, r, -SIDE_DEEP);
        if back { [BAY_BACK, p[1], p[2]] } else { p }
    };
    // (The less of the day reaches a place the further in it is.)
    let face = |line: [(f64, f64, bool); 4], n: V3| {
        let c = line.map(|(u, r, back)| Corner { p: at(u, r, back), n, l: None, lit: Some(if back { 0.22 } else { 0.8 }) });
        mesh.poly(&c, dark, mat::BELLY, How::facing(n));
    };
    let open_aft = |r: f64| ends(s).rear_at(at(0.0, r, false)[1]) + MOUTH_DEEP - ends(s).rear;
    let strips: Vec<Strip> = flank
        .windows(2)
        .filter_map(|w| open_at(w[0].s, w[1].s).map(|o| Strip { lo: w[0].s, hi: w[1].s, aft: o.aft.unwrap_or([open_aft(w[0].s), open_aft(w[1].s)]), fore: o.fore }))
        .collect();
    for (k, &Strip { lo, hi, aft, fore }) in strips.iter().enumerate() {
        if hi < MOUTH[0] + 1e-6 {
            // (The side of the hull's own corner that stays, the arm's root: its paint.)
            let corners = [(aft[0], lo, false), (aft[1], hi, false), (aft[1], hi, true), (aft[0], lo, true)];
            let n = aft_way(at(aft[0], lo, true), at(aft[1], hi, true), 1.0);
            let c = corners.map(|(u, r, back)| Corner { p: at(u, r, back), n, l: None, lit: Some(if back { 0.35 } else { 0.9 }) });
            mesh.poly(&c, colour(mat::HULL), mat::HULL, How::facing(n));
        }
        face([(fore[0], lo, false), (fore[1], hi, false), (fore[1], hi, true), (fore[0], lo, true)], aft_way(at(fore[0], lo, true), at(fore[1], hi, true), -1.0));
        // (Its floor, its head, and where one of its edges steps, a piece of head or of floor.)
        match k.checked_sub(1).map(|u| strips[u]) {
            None => face([(aft[0], lo, false), (fore[0], lo, false), (fore[0], lo, true), (aft[0], lo, true)], [0.0, 1.0, 0.0]),
            Some(under) => {
                if under.fore[1] > fore[0] + 1e-4 {
                    face([(fore[0], lo, false), (under.fore[1], lo, false), (under.fore[1], lo, true), (fore[0], lo, true)], [0.0, -1.0, 0.0]);
                }
                if under.aft[1] > aft[0] + 1e-4 {
                    face([(aft[0], lo, false), (under.aft[1], lo, false), (under.aft[1], lo, true), (aft[0], lo, true)], [0.0, 1.0, 0.0]);
                }
            }
        }
        if k + 1 == strips.len() {
            face([(aft[1], hi, false), (fore[1], hi, false), (fore[1], hi, true), (aft[1], hi, true)], [0.0, -1.0, 0.0]);
        }
    }
    // (Its back, in one, round the hole: up its aft edge and down its fore one, along the ship and up.)
    let outline = back_of(&strips, &at);
    let back = with_holes(&outline, &[WELL.section().to_vec()]);
    for tri in triangles(&back) {
        let c = tri.map(|i| Corner { p: [BAY_BACK, back[i][1], back[i][0]], n: [1.0, 0.0, 0.0], l: None, lit: Some(0.22) });
        mesh.poly(&c, dark, mat::BELLY, How::facing([1.0, 0.0, 0.0]));
    }
    well(mesh, dark);
    let mouth = mouth(flank);
    behind_the_rear(mesh, s, &mouth, dark);
    // (What is laid in it: not at the coarser levels of detail.)
    if mesh.level < 2 {
        laid_in(mesh, s, &mouth);
    }
}
/// Behind the hull's rear beside its mouth, from the bay's back out to that: the rear's own inner side.
fn behind_the_rear(mesh: &Mesh, s: &Shape, mouth: &[P2], dark: V3) {
    let at = |[x, y]: P2| [x, y, ends(s).rear_at(y) + MOUTH_DEEP];
    for w in mouth[1..mouth.len() - 1].windows(2) {
        let (a, b) = (w[0], w[1]);
        if b[1] - a[1] > 1e-6 {
            mesh.flat(&[at([BAY_BACK, a[1]]), at(a), at(b), at([BAY_BACK, b[1]])], [0.0, 0.0, 1.0], mul(dark, 0.5), mat::BELLY);
        }
    }
}
/// The plates on its back (along the ship, up), clear of the hole to the well.
const PLATES: [&[P2]; 13] = [
    &[[-3.0, 1.2], [-2.6, 1.2], [-2.6, 0.93]],
    &[[-2.86, 0.86], [-2.64, 0.9], [-2.6, 0.87], [-2.6, 0.65], [-2.74, 0.65]],
    &[[-2.57, 1.2], [-2.16, 1.2], [-2.16, 0.88], [-2.57, 0.88]],
    &[[-2.57, 0.85], [-2.34, 0.85], [-2.34, 0.65], [-2.57, 0.65]],
    &[[-2.31, 0.85], [-2.16, 0.85], [-2.16, 0.44], [-2.2, 0.44], [-2.31, 0.5]],
    &[[-2.13, 1.2], [-1.72, 1.2], [-1.72, 0.72], [-2.13, 0.72]],
    &[[-2.13, 0.69], [-1.72, 0.69], [-1.72, 0.42], [-2.13, 0.42]],
    &[[-1.69, 1.2], [-1.28, 1.2], [-1.28, 0.8], [-1.56, 0.8], [-1.69, 0.67]],
    &[[-1.69, 0.63], [-1.54, 0.77], [-1.28, 0.77], [-1.28, 0.42], [-1.69, 0.42]],
    &[[-1.25, 1.2], [-0.99, 1.2], [-0.84, 1.08], [-0.84, 0.42], [-1.25, 0.42]],
    &[[-0.81, 1.01], [-0.4, 1.01], [-0.4, 0.42], [-0.81, 0.42]],
    &[[-0.37, 1.01], [-0.07, 1.01], [0.0, 0.96], [0.0, 0.62], [-0.37, 0.62]],
    &[[-0.37, 0.59], [0.36, 0.59], [0.36, 0.12], [-0.08, 0.12], [-0.08, 0.415], [-0.37, 0.415]],
];
const SLATE: V3 = [0.27, 0.295, 0.32];
fn laid_in(mesh: &Mesh, s: &Shape, mouth: &[P2]) {
    let back = upright(BAY_BACK);
    for (k, plate) in PLATES.iter().enumerate() {
        // (Within a few millimetres of the folded engine: flat on the back, the dark of it the seams between them.)
        let light = |_: f64, y: f64| 0.42 + 0.3 * (y - 0.4);
        mesh.shaded(&back, plate, 0.0015, mul(SLATE, if k % 3 == 1 { 1.12 } else { 1.0 }), mat::HULL, &light, 0.5);
    }
    let pale = [0.4, 0.41, 0.41];
    for x in [1.27, 1.45] {
        for (z0, z1) in [(-2.62, -2.2), (-2.12, -1.7), (-1.62, -1.2)] {
            mesh.rod([x, 1.208, z0], [x, 1.208, z1], 0.03, pale, mat::BELLY);
        }
        mesh.rod([x, 1.208, -2.7], [x, 1.208, -1.12], 0.018, mul(pale, 0.4), mat::BELLY);
    }
    // (The root's top, in the mouth: a groove across it, a pale line along it, a raised block by the back: all under 4 mm, what closes it, `closing`, comes as low on its way.)
    let (foot, z) = (mouth[0], ends(s).rear_at(mouth[0][1]));
    let on = level(foot[1]);
    let patch = |x: P2, z: P2| [[x[0], z[0]], [x[1], z[0]], [x[1], z[1]], [x[0], z[1]]];
    let hull = colour(mat::HULL);
    let fore = AFT[1][0] + ends(s).rear;
    mesh.body(&on, &patch([1.17, foot[0] - 0.02], [z + MOUTH_DEEP + 0.004, fore - 0.012]), &[], [0.0, 0.002], Paint::of(mat::HULL, hull));
    mesh.laid(&on, &patch([1.17, foot[0] - 0.02], [z + 0.255, z + 0.275]), 0.0032, colour(mat::GAP), mat::GAP, false, None);
    mesh.body(&on, &patch([1.545, 1.557], [z + 0.012, fore - 0.012]), &[], [0.0, 0.003], Paint::of(METAL, WHITE));
}

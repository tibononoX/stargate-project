//! The bay the Tel'tak's panels leave open to starboard once they have slid aft: in the very plane its hull is cut in, a rim and a wall behind it, two long dark
//! hollows in it, round at their fore end, a band of works between them; the hatch's hole. Measured on S03E07, 37:22 and 37:24 (docs/TELTAK_PLAN.md).
use super::fit::Fit;
use super::hatch;
use super::marks::Marks;
use super::shape::{self, CUT, LAPS, SIDE_SEAM, cut_at, metres, placed, told};
use super::sheet::{Laid, Sheet, Turned};
use super::{low, paint};
use crate::jumper::mesh::{Level, Mesh, mat, mul};
use crate::jumper::{P2, V3};

/// How far from the ship's middle its wall is; how far aft it goes, in under the rear shell.
pub const BACK: f64 = 2.14;
pub const AFT: f64 = -2.4;
/// A little more than it reaches, for the wall's own sheet: fore, up, down.
const FORE: f64 = 3.8;
const TOP: f64 = 0.36;
const FOOT: f64 = -1.9;
/// The two hollows: through these places, the upper one then the lower one, from their aft end over the top and back.
const HOLLOWS: [[&[P2]; 2]; 2] = [
    [
        &[[AFT, -0.05], [-0.4, -0.03], [0.1, 0.03], [1.2, 0.03], [1.72, 0.0], [2.02, -0.08], [2.12, -0.17]],
        &[[2.12, -0.17], [1.9, -0.22], [1.2, -0.23], [0.34, -0.22], [AFT, -0.22]],
    ],
    [
        &[[AFT, -0.72], [0.8, -0.73], [1.9, -0.75], [2.25, -0.79], [2.38, -0.87], [2.42, -0.94]],
        &[[2.42, -0.94], [2.36, -0.99], [2.2, -1.03], [1.9, -1.04], [1.1, -1.04], [AFT, -1.03]],
    ],
];
/// The band of works between them, anticlockwise as its sheet lies.
const WORKS: [P2; 5] = [[AFT, -0.30], [AFT, -0.64], [2.15, -0.64], [2.5, -0.52], [2.2, -0.30]];
/// Where they stop by the hatch, to either side of its middle: the upper one, the lower one.
const BY_HATCH: P2 = [0.90, 1.06];
/// How much higher than the hull's cut its rim is by its foot, and its wall: over the belly, that goes up from there.
const OVER: P2 = [0.01, 0.02];
/// How deep they are.
const DEEP: f64 = 0.05;

/// Over the hatch's shoulders it leans in, as the hatch does and its rooms' walls behind it: from how high, how much a step up; its sheet's squares from its top down, one ending there.
const BENT: P2 = [-0.51, 0.43];
const DOWN: usize = 13;
/// How far from the ship's middle it is, so high up.
pub fn back_at(y: f64) -> f64 {
    BACK - BENT[1] * (y - BENT[0]).max(0.0)
}
/// Where a sheet crosses the plane the hull is cut in, `v` along it from one number to another: along the ship and up.
fn crossing(over: impl Fn(f64) -> V3, [a, b]: [f64; 2]) -> P2 {
    let (mut lo, mut hi) = (a, b);
    for _ in 0..30 {
        let mid = (lo + hi) / 2.0;
        let p = told(over(mid));
        if p[0] < cut_at([p[2], p[1]]) { lo = mid } else { hi = mid }
    }
    let p = told(over(lo));
    [p[2], p[1]]
}
/// Its outline, along the ship and up: along the brow's cut to fore, down the nose's, back along the belly's.
fn outline() -> [Vec<P2>; 2] {
    let (brow, fore, along) = (shape::brow(), low::fore(), low::along());
    let mut top = vec![[AFT, TOP - 0.04]];
    top.extend((0..=24).map(|k| crossing(|u| brow(u, f64::from(k) / 24.0), [0.2, 0.9])));
    // (Down the nose's own end, that goes on under the side as far; but at its foot.)
    top.extend(SIDE_SEAM[1..].iter().zip([LAPS, LAPS, LAPS, 0.0]).map(|(p, by)| [p[2] - by, p[1]]));
    let mut foot: Vec<P2> = (1..=6).map(|k| crossing(|v| fore(0.1 + 0.15 * f64::from(k), v), [0.0, 1.0])).collect();
    foot.extend((0..=20).map(|k| crossing(|v| along(f64::from(k) / 20.0, v), [0.0, 1.0])).take_while(|q| q[0] > AFT));
    foot.push([AFT, foot[foot.len() - 1][1]]);
    [top, foot]
}
/// All of it, on the side its mesh is made on.
pub fn bay(to: &Mesh, level: Level) {
    let f = Fit { to, level };
    let [top, foot] = outline();
    // Its rim, from the hull's cut in to its wall.
    let all: Vec<[P2; 2]> = top.iter().map(|q| [*q; 2]).chain(foot.iter().map(|q| OVER.map(|up| [q[0], q[1] + up]))).collect();
    let heart = placed([CUT, -0.6, 0.8]);
    for w in all.windows(2) {
        let [edge, back] = [cut_at, |q: P2| back_at(q[1])];
        let c = [(edge(w[0][0]), w[0][0]), (edge(w[1][0]), w[1][0]), (back(w[1][1]), w[1][1]), (back(w[0][1]), w[0][1])].map(|(x, q)| placed([x, q[1], q[0]]));
        f.piece(&[c[0], c[1], c[2]], heart, (paint::FRAME, mat::STONE));
        f.piece(&[c[0], c[2], c[3]], heart, (paint::FRAME, mat::STONE));
    }
    let foot: Vec<P2> = all[top.len()..].iter().map(|q| q[1]).collect();
    wall(to, level, [&top, &foot]);
    if level > 1 {
        return;
    }
    // Two pipes along the works between the hollows, in under the hatch's side.
    let steel = (mul(paint::STEEL, 0.5), mat::STONE);
    for (y, wide, to) in [(-0.40, 0.12, 0.48), (-0.55, 0.07, 0.31)] {
        f.bar([AFT, to].map(|z| placed([back_at(y), y, z])), [wide, 0.05], [1.0, 0.0, 0.0], steel);
    }
}
/// What of a line is from one place along the ship to another.
fn within(line: &[P2], [a, b]: P2) -> Vec<P2> {
    let mut out = Vec::new();
    for w in line.windows(2) {
        let at = |z: f64| [z, w[0][1] + (w[1][1] - w[0][1]) * (z - w[0][0]) / (w[1][0] - w[0][0])];
        let ends = [w[0], w[1]].map(|q| at(q[0].clamp(a, b)));
        if w[0][0].max(w[1][0]) > a && w[0][0].min(w[1][0]) < b {
            out.extend(ends.into_iter().filter(|q| out.last() != Some(q)).collect::<Vec<_>>());
        }
    }
    out
}
fn wall(to: &Mesh, level: Level, [top, foot]: [&[P2]; 2]) {
    let over = metres(Box::new(|u, v| {
        let y = TOP + (FOOT - TOP) * v;
        [back_at(y), y, AFT - 0.05 + (FORE - AFT + 0.05) * u]
    }));
    let sheet = Sheet::new(&over, [1, DOWN], [1.0, 0.0, 0.0], false);
    let share = |[z, y]: P2| [(z - AFT + 0.05) / (FORE - AFT + 0.05), (TOP - y) / (TOP - FOOT)];
    let mut m = Marks::of(&sheet, level);
    m.all.push(sheet.filled(&hatch::opening().map(share), Laid::Hole));
    // (What of it would stand out of the hull: over its outline, and under it.)
    let end = top[top.len() - 1];
    let over: Vec<P2> = top.iter().copied().chain([[FORE, end[1]], [FORE, TOP], [AFT - 0.05, TOP], [AFT - 0.05, top[0][1]]]).map(share).collect();
    let under: Vec<P2> = [end].iter().chain(foot).copied().chain([[AFT - 0.05, foot[foot.len() - 1][1]], [AFT - 0.05, FOOT], [FORE, FOOT], [FORE, end[1]]]).map(share).collect();
    for off in [over, under] {
        m.all.push(sheet.filled(&off, Laid::Hole));
    }
    // (Of the upper one nothing is fore of the hatch: the brow is there.)
    for (k, (hollow, by)) in HOLLOWS.into_iter().zip(BY_HATCH).enumerate() {
        for way in &[[AFT, hatch::MIDDLE - by], [hatch::MIDDLE + by, FORE]][..=k] {
            m.hollow(&hollow.map(|line| within(line, *way).into_iter().map(share).collect::<Vec<P2>>()), DEEP);
        }
    }
    m.all.push(sheet.filled(&WORKS.map(share), Laid::Painted(mul(paint::SIGNS, 0.7), mat::SIGNS)));
    let glass = Mesh::new(level);
    sheet.put((to, &glass), (mul(paint::FRAME, 0.8), mat::STONE), &m.all, Turned::default());
}

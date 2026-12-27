//! The Tel'tak's hatch, to starboard: a frame shaped as a coffin that comes out of the bay the panels leave and down to the ground, shut by four slatted leaves that meet
//! in an X; its steps, up through it into the pod room, flat in that one's floor while it is shut; the passage from the room's wall to the bay's. As it is open.
//! Measured on S03E07, 5:01 and 37:02 (docs/TELTAK_PLAN.md). In the unit: along the ship, then up.
use super::bay::BACK;
use super::fit::{Fit, on};
use super::paint;
use super::room::{FLOOR, wall};
use crate::jumper::mesh::{Level, Mesh, mat, mul};
use crate::jumper::relief::keep_side;
use crate::jumper::{P2, V3};

/// How far along the ship its middle is; its outline's heights and half widths there: its top, its shoulders, its foot; how thick its frame is.
const MIDDLE: f64 = 1.2;
const OUTER: [P2; 3] = [[0.46, -0.06], [1.0, -0.9], [0.68, -2.64]];
const INNER: [P2; 3] = [[0.40, -0.19], [0.87, -0.92], [0.58, -2.55]];
/// How far out its frame reaches, and its leaves are.
const OUT: f64 = 3.35;
const SHUT: f64 = 3.2;
/// What of it stays where it is as it goes in: its top, by the bay's wall.
pub const HOME: V3 = [-BACK - 0.03, OUTER[0][1], MIDDLE];
/// Where the leaves meet; where each draws back to (up, along the ship): the top one, the bottom one, the aft one, the fore one.
const MEET: P2 = [MIDDLE, -1.06];
pub const LEAVES: [P2; 4] = [[INNER[0][1], MIDDLE], [INNER[2][1], MIDDLE], [INNER[1][1], MIDDLE - INNER[1][0]], [INNER[1][1], MIDDLE + INNER[1][0]]];
/// Its steps: how far from the ship's middle they begin and end, how low they go, half their width, how many.
pub const STEPS_FROM: f64 = 1.4;
const STEPS_TO: f64 = 3.2;
const STEPS_LOW: f64 = -2.55;
const STEPS_HALF: f64 = 0.56;
const STEPS: u32 = 8;
/// The doorway in the room's wall: its half widths and heights, its foot on the floor.
const DOORWAY: [P2; 3] = [[0.40, 0.75], [0.86, 0.12], [0.60, FLOOR]];
/// How low the passage goes to the bay's wall: to the belly there.
const LOW: f64 = -1.42;
/// How many ribs its frame's sides have, slats its leaves, at each level.
const RIBS: [usize; 4] = [12, 8, 3, 1];
const SLATS: [usize; 4] = [15, 9, 0, 0];

/// Six corners from three half widths and heights: anticlockwise as seen with the ship's nose to the right, from the foot's fore one.
fn six([top, mid, foot]: [P2; 3]) -> [P2; 6] {
    [[foot[0], foot[1]], [mid[0], mid[1]], [top[0], top[1]], [-top[0], top[1]], [-mid[0], mid[1]], [-foot[0], foot[1]]].map(|[z, y]| [MIDDLE + z, y])
}
/// The hole in the bay's wall, and the one in the room's.
pub fn opening() -> [P2; 6] {
    let [top, mid, foot] = INNER;
    let t = (LOW - mid[1]) / (foot[1] - mid[1]);
    six([top, mid, [mid[0] + (foot[0] - mid[0]) * t, LOW]])
}
pub fn doorway() -> [P2; 6] {
    six(DOORWAY)
}
/// The hole in the room's floor over its steps: from the ship's middle out, then along it.
pub fn well() -> [P2; 4] {
    let (a, b) = (STEPS_FROM - 0.01, 2.2);
    [[-b, MIDDLE - STEPS_HALF - 0.02], [-a, MIDDLE - STEPS_HALF - 0.02], [-a, MIDDLE + STEPS_HALF + 0.02], [-b, MIDDLE + STEPS_HALF + 0.02]]
}
fn at(x: f64, [z, y]: P2) -> V3 {
    on(-1.0, [x, y, z])
}
fn between(a: V3, b: V3, t: f64) -> V3 {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}
/// A tube of flat sides from one ring of places to another, ribbed: seen from its middle, or from outside.
fn tube(f: &Fit, [from, to]: [&[V3]; 2], ribs: usize, inward: bool, cols: [(V3, f64); 2]) {
    let n = from.len();
    let mid = |ring: &[V3]| ring.iter().fold([0.0; 3], |s, p| [0, 1, 2].map(|k| s[k] + p[k] / n as f64));
    let heart = between(mid(from), mid(to), 0.5);
    for k in 0..n {
        let j = (k + 1) % n;
        for r in 0..ribs {
            let [a, b] = [r as f64 / ribs as f64, (r + 1) as f64 / ribs as f64];
            let c = [between(from[k], to[k], a), between(from[j], to[j], a), between(from[j], to[j], b), between(from[k], to[k], b)];
            let side = between(c[0], c[2], 0.5);
            let seen = if inward { heart } else { between(heart, side, 2.0) };
            // (Not always flat: as two pieces.)
            f.piece(&[c[0], c[1], c[2]], seen, cols[r % 2]);
            f.piece(&[c[0], c[2], c[3]], seen, cols[r % 2]);
        }
    }
}
/// The passage from the room's wall to the bay's, slatted in gold; open at its foot, where the steps are.
pub fn passage(f: &Fit) {
    let inner = doorway().map(|q| at(wall(q[0], q[1]), q));
    let outer = opening().map(|q| at(BACK, q));
    let gilt = [(paint::GILT, mat::GILT), (mul(paint::GILT, 0.35), mat::GILT)];
    for w in 0..5 {
        tube(f, [&inner[w..w + 2], &outer[w..w + 2]], RIBS[f.level].min(6), true, gilt);
    }
}
/// Its frame: ribbed outside and in, its face pale over its shoulders and dark under them, a dark lip behind that.
pub fn frame(level: Level) -> Vec<f32> {
    let to = Mesh::new(level);
    let f = Fit { to: &to, level };
    let (o, i) = (six(OUTER), six(INNER));
    let ring = |of: [P2; 6], x: f64| of.map(|q| at(x, q));
    let back = BACK + 0.05;
    let ribs = 2 * RIBS[level] / 2;
    tube(&f, [&ring(o, back), &ring(o, OUT)], ribs, false, [(paint::FRAME, mat::STONE), (mul(paint::FRAME, 0.55), mat::STONE)]);
    tube(&f, [&ring(i, back), &ring(i, OUT)], ribs, true, [(mul(paint::GILT, 0.6), mat::GILT), (mul(paint::GILT, 0.25), mat::GILT)]);
    let lip = six(OUTER.map(|[w, y]| [w + 0.05, if y > -2.0 { y + 0.05 } else { y }]));
    let far = at(OUT + 5.0, [MIDDLE, -1.2]);
    for k in 0..6 {
        let j = (k + 1) % 6;
        let col = if (1..4).contains(&k) { paint::SILL } else { mul(paint::SILL, 0.42) };
        f.piece(&[at(OUT, o[k]), at(OUT, o[j]), at(OUT, i[j]), at(OUT, i[k])], far, (col, mat::STONE));
        f.piece(&[at(OUT - 0.07, lip[k]), at(OUT - 0.07, lip[j]), at(OUT - 0.07, o[j]), at(OUT - 0.07, o[k])], far, (paint::FRAME, mat::STONE));
        f.piece(&[at(back, o[k]), at(back, o[j]), at(back, i[j]), at(back, i[k])], at(0.0, [MIDDLE, -1.2]), (paint::FRAME, mat::STONE));
    }
    to.data()
}
/// Its steps, up through its frame to the room's floor: polished treads, gold risers, a cheek either side, closed under.
pub fn steps(level: Level) -> Vec<f32> {
    let to = Mesh::new(level);
    let f = Fit { to: &to, level };
    let n = if level < 3 { STEPS } else { 1 };
    let (run, rise) = ((STEPS_TO - STEPS_FROM) / f64::from(n), (FLOOR - STEPS_LOW) / f64::from(n));
    let [a, b] = [MIDDLE - STEPS_HALF, MIDDLE + STEPS_HALF];
    let up = at(2.3, [MIDDLE, 4.0]);
    for k in 0..n {
        let (x, y) = (STEPS_FROM + run * f64::from(k), FLOOR - rise * f64::from(k));
        f.piece(&[at(x, [a, y]), at(x, [b, y]), at(x + run, [b, y]), at(x + run, [a, y])], up, (paint::DECK, mat::DECKED));
        f.piece(&[at(x + run, [a, y]), at(x + run, [b, y]), at(x + run, [b, y - rise]), at(x + run, [a, y - rise])], at(9.0, [MIDDLE, y]), (mul(paint::GILT, 0.8), mat::GILT));
    }
    // (Its cheeks stand a hand over the treads; what closes it lies as far under them.)
    let slope = [[STEPS_FROM, FLOOR + 0.02], [STEPS_TO, STEPS_LOW + 0.16], [STEPS_TO, STEPS_LOW - 0.02], [STEPS_FROM + 0.24, FLOOR - 0.42], [STEPS_FROM, FLOOR - 0.3]];
    for (z, s) in [(a, -1.0), (b, 1.0)] {
        for (z, s) in [(z, s), (z + 0.03 * s, s)] {
            f.piece(&slope.map(|[x, y]| at(x, [z, y])), at(2.3, [MIDDLE + 9.0 * s, -1.5]), (paint::FRAME, mat::STONE));
        }
    }
    let [_, _, low, mid, high] = slope;
    for w in [[low, mid], [mid, high]] {
        f.piece(&[at(w[0][0], [a, w[0][1]]), at(w[0][0], [b, w[0][1]]), at(w[1][0], [b, w[1][1]]), at(w[1][0], [a, w[1][1]])], at(2.0, [MIDDLE, -9.0]), (paint::BELLY, mat::STONE));
    }
    to.data()
}
/// Its four leaves, shut: the top one, the bottom one, the aft one, the fore one. Each a dark plate with slats over it, seen from both its sides, a rail along the X.
pub fn leaves(level: Level) -> [Vec<f32>; 4] {
    let [fore_foot, fore, fore_top, aft_top, aft, aft_foot] = six(INNER);
    let all: [&[P2]; 4] = [&[MEET, fore_top, aft_top], &[aft_foot, fore_foot, MEET], &[MEET, aft_top, aft, aft_foot], &[MEET, fore_foot, fore, fore_top]];
    std::array::from_fn(|k| {
        let to = Mesh::new(level);
        let f = Fit { to: &to, level };
        for out in [1.0, -1.0] {
            let seen = at(SHUT + 5.0 * out, [MIDDLE, -1.2]);
            let gilt = if out > 0.0 { (paint::SILL, mat::STONE) } else { (paint::GILT, mat::GILT) };
            let plate = if level < 2 { (paint::DARK, mat::ROOM) } else { (mul(gilt.0, 0.4), gilt.1) };
            f.piece(&all[k].iter().map(|q| at(SHUT + 0.012 * out, *q)).collect::<Vec<_>>(), seen, plate);
            slats(&f, all[k], k == 1, out, (mul(gilt.0, if k < 2 { 0.4 } else { 0.85 }), gilt.1), seen);
            if level < 2 {
                let rails = all[k].iter().enumerate().map(|(n, p)| (*p, all[k][(n + 1) % all[k].len()])).filter(|(p, q)| *p == MEET || *q == MEET);
                for (p, q) in rails {
                    f.bar([at(SHUT, p), at(SHUT, q)], [0.09, 0.06], [-out, 0.0, 0.0], gilt);
                }
            }
        }
        to.data()
    })
}
/// The slats of a leaf, as louvres: each leans out to its foot. Upright on the bottom one.
fn slats(f: &Fit, leaf: &[P2], upright: bool, out: f64, paint: (V3, f64), seen: V3) {
    let n = SLATS[f.level];
    let over = usize::from(!upright);
    let (lo, hi) = leaf.iter().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q[over]), b.max(q[over])));
    for k in 0..n {
        let [a, b] = [0.12, 0.72].map(|t| lo + (hi - lo) * (k as f64 + t) / n as f64);
        let c = keep_side(&keep_side(leaf, |q| q[over] - a), |q| b - q[over]);
        if c.len() > 2 {
            let lean = |q: P2| SHUT + out * (0.02 + 0.03 * (b - q[over]) / (b - a));
            f.piece(&c.iter().map(|q| at(lean(*q), *q)).collect::<Vec<_>>(), seen, paint);
        }
    }
}

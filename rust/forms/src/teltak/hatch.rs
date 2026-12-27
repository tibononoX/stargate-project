//! The Tel'tak's hatch, to starboard: a frame shaped as a coffin that comes out of the bay the panels leave and down to the ground, shut by four slatted leaves that meet
//! in an X; two steps up through it to the pod room's floor, drawn in to the bay's wall while it is shut; the passage from the room's wall to the bay's. As it is open.
//! Measured on S03E07, 5:01 and 37:02 (docs/TELTAK_PLAN.md). In the unit: along the ship, then up.
use super::bay::BACK;
use super::fit::{Fit, on};
use super::paint;
use super::room::{FLOOR, section, wall};
use crate::jumper::mesh::{Level, Mesh, mat, mul};
use crate::jumper::relief::keep_side;
use crate::jumper::{P2, V3};

/// How far along the ship its middle is; its outline's heights and half widths there: its top, its shoulders, its foot; how thick its frame is.
pub const MIDDLE: f64 = 1.2;
const OUTER: [P2; 3] = [[0.33, -0.10], [0.73, -0.70], [0.50, -1.97]];
const INNER: [P2; 3] = [[0.28, -0.18], [0.64, -0.715], [0.43, -1.91]];
/// How far out its frame reaches, and its leaves are.
const OUT: f64 = 3.05;
const SHUT: f64 = 2.99;
/// What of it stays where it is as it goes in: its top, by the bay's wall.
pub const HOME: V3 = [-BACK - 0.03, OUTER[0][1], MIDDLE];
/// Where the leaves meet; where each draws back to (up, along the ship): the top one, the bottom one, the aft one, the fore one.
const MEET: P2 = [MIDDLE, -0.82];
pub const LEAVES: [P2; 4] = [[INNER[0][1], MIDDLE], [INNER[2][1], MIDDLE], [INNER[1][1], MIDDLE - INNER[1][0]], [INNER[1][1], MIDDLE + INNER[1][0]]];
/// Its two steps, from the bay's wall out: where its sill ends, then its one tread. As high each as the other, from the frame's foot to the floor.
pub const STEPS_FROM: f64 = BACK;
const TREADS: [f64; 2] = [2.42, 2.80];
const RISE: f64 = (FLOOR - INNER[2][1]) / TREADS.len() as f64;
/// The doorway in the room's wall: its half widths and heights, its shoulders where that begins to lean, its foot on the floor.
const DOORWAY: [P2; 3] = [[0.30, 0.56], [0.64, 0.0], [0.44, FLOOR]];
/// How far into the room the passage's end stands out of its wall, and how much wider it is than the hole there: over its edge. How far it goes into the frame, as
/// much narrower than that.
const PROUD: P2 = [0.015, 0.012];
const INTO: f64 = 0.055;
/// How low the passage goes to the bay's wall.
const LOW: f64 = FLOOR - 0.02;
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
    let mut ring = six(DOORWAY);
    for k in [1, 4] {
        ring[k][1] = section(ring[k][0])[1][1];
    }
    ring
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
/// Six corners, each so much further from their middle.
fn grown(ring: [P2; 6], by: f64) -> [P2; 6] {
    let heart = ring.iter().fold([0.0; 2], |s, q| [0, 1].map(|k| s[k] + q[k] / 6.0));
    ring.map(|q| {
        let far = (q[0] - heart[0]).hypot(q[1] - heart[1]);
        [0, 1].map(|k| q[k] + (q[k] - heart[k]) / far * by)
    })
}
/// The passage from the room's wall into the hatch's frame, slatted in gold, the floor going on through it.
pub fn passage(f: &Fit) {
    let hole = doorway();
    let inner = grown(hole, PROUD[1]).map(|q| at(wall(q[0], q[1]) - PROUD[0], q));
    let outer = [0.0, INTO].map(|more| grown(opening(), -PROUD[1]).map(|q| at(BACK + more, q)));
    let gilt = [(paint::GILT, mat::GILT), (mul(paint::GILT, 0.35), mat::GILT)];
    for w in 0..5 {
        tube(f, [&inner[w..w + 2], &outer[0][w..w + 2]], RIBS[f.level].min(6), true, gilt);
        tube(f, [&outer[0][w..w + 2], &outer[1][w..w + 2]], 1, true, gilt);
    }
    let near = [hole[0][0], hole[5][0]].map(|z| at(wall(z, FLOOR) - 0.03, [z, FLOOR]));
    let far = [1.0, -1.0].map(|s| at(BACK, [MIDDLE + s * wide(FLOOR), FLOOR]));
    f.piece(&[near[0], near[1], far[1], far[0]], at(BACK, [MIDDLE, 4.0]), (paint::DECK, mat::DECKED));
}
/// Half how wide its frame is within, so high under its shoulders; a hair more, for what stands in it.
fn wide(y: f64) -> f64 {
    let [_, a, b] = INNER;
    a[0] + (b[0] - a[0]) * (y - a[1]) / (b[1] - a[1]) + 0.01
}
/// Its frame: ribbed outside and in, its face pale over its shoulders and dark under them, a dark lip behind that.
pub fn frame(level: Level) -> Vec<f32> {
    let to = Mesh::new(level);
    let f = Fit { to: &to, level };
    let (o, i) = (six(OUTER), six(INNER));
    let ring = |of: [P2; 6], x: f64| of.map(|q| at(x, q));
    let back = BACK + 0.05;
    let ribs = RIBS[level];
    tube(&f, [&ring(o, back), &ring(o, OUT)], ribs, false, [(paint::FRAME, mat::STONE), (mul(paint::FRAME, 0.55), mat::STONE)]);
    tube(&f, [&ring(i, back), &ring(i, OUT)], ribs, true, [(mul(paint::GILT, 0.6), mat::GILT), (mul(paint::GILT, 0.25), mat::GILT)]);
    let lip = six(OUTER.map(|[w, y]| [w + 0.04, if y > -1.5 { y + 0.05 } else { y }]));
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
/// Its sill and its two steps down through its frame, from side to side of it: polished treads, gold risers, a gold strip along each edge.
pub fn steps(level: Level) -> Vec<f32> {
    let to = Mesh::new(level);
    let f = Fit { to: &to, level };
    let (up, away) = (at(2.3, [MIDDLE, 4.0]), at(9.0, [MIDDLE, -1.6]));
    let across = |x: f64, y: f64| [-1.0, 1.0].map(|s| at(x, [MIDDLE + s * wide(y), y]));
    let mut from = STEPS_FROM;
    for (k, to) in TREADS.into_iter().enumerate() {
        let y = FLOOR - RISE * k as f64;
        // (As wide all along as at its edge.)
        let ([a, b], [c, d]) = (across(from, y), across(to, y));
        f.piece(&[a, b, d, c], up, (paint::DECK, mat::DECKED));
        let [e, g] = across(to, y - RISE);
        f.piece(&[c, d, g, e], away, (mul(paint::GILT, 0.8), mat::GILT));
        if level < 2 {
            f.bar(across(to, y - 0.02), [0.045, 0.012], [-1.0, 0.0, 0.0], (paint::GILT, mat::GILT));
        }
        from = to;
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

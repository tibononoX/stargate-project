//! The Tel'tak's hatch, to starboard: a housing that slides straight out of the bay the panels leave, as big out as in (the owner, 2026-12-27), six-sided, narrow at its face
//! and wide by the hull, its raked sides gold-brown in steel trims; gold leaves shut it, that meet in an X at its shoulders' height and go into its walls; the passage from
//! the room's wall to the bay's, that it slides over; one floor all along, the rooms' own, with no step. It is out only as it is open (`moves.rs`); told as it is out, shut.
//! Its shape and its leaves by S05E17, 30:11 to 30:18 (docs/TELTAK_PLAN.md). In the unit: along the ship, then up.
use super::bay::BACK;
use super::fit::{Fit, on};
use super::paint;
use super::room::{BY, FLOOR, LEDGE, wall};
use super::shape::{SCALE, placed};
use crate::jumper::mesh::{Level, Mesh, add, cross, dot, mat, mul, sub, unit};
use crate::jumper::pods::Place;
use crate::jumper::pods::places::after;
use crate::jumper::relief::keep_side;
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use base::sums::atan2;

/// How far along the ship its middle is; its outlines, each its half widths there and its heights: its top, its shoulders, its foot. Its face's, and what is within the steel
/// round that; what one goes in by, 2.1 m high and 1.8 wide at its shoulders (the owner, 2026-12-27: "a bit bigger"), its sill the rooms' floor; its own by the hull.
pub const MIDDLE: f64 = 1.08;
const FACE: [P2; 3] = [[0.35, -0.15], [0.80, -0.635], [0.58, -1.825]];
const INNER: [P2; 3] = [[0.32, -0.183], [0.74, -0.645], [0.53, -1.812]];
pub(super) const WITHIN: [P2; 3] = [[0.29, -0.205], [0.69, LEDGE], [0.47, FLOOR]];
const REAR: [P2; 3] = [[0.40, -0.15], [0.95, -0.65], [0.74, -1.825]];
/// How far out its face stands, up to its shoulders; how far back that leans over them, by its top; where its back is, a hair within the bay's wall; how far in it slides,
/// its face then even with the bay's wall, its back by the rooms'.
pub(super) const OUT: f64 = 2.80;
const LEAN: f64 = 0.20;
const HIND: f64 = BACK - 0.02;
pub const SLIDES: f64 = 0.64;
/// How deep behind its face its gold post is, and the slot its leaves go into ends; the middle of its side leaves and half their thickness, then those of the others.
const POST: f64 = 0.07;
const SLOT: f64 = 0.19;
const SIDES: P2 = [0.102, 0.026];
const WEDGES: P2 = [0.158, 0.020];
/// Its raked sides: the share of them each steel trim takes, and the steel by its foot; how deep their panels lie, in the unit.
const TRIM: f64 = 0.075;
const BOOT: f64 = 0.10;
const SUNK: f64 = 0.018;
/// Where its leaves meet, along the ship and up.
const MEET: P2 = [MIDDLE, WITHIN[1][1]];
/// How much wider than its way in the passage is, that this slides over; how much lower its floor is, under the hatch's; how far into the room its end stands out of the
/// wall; how much wider than the hatch's back the hole in the bay's wall is.
const ROUND: f64 = 0.015;
const UNDER: f64 = 0.004;
const PROUD: f64 = 0.012;
const CLEAR: f64 = 0.012;
/// Where the pocket it slides back into ends, just out of the rooms' wall.
const POCKET: f64 = 1.49;
/// How many strips a half of its bottom leaf is of; how thick each is, by half.
const STRIPS: usize = 5;
const STRIP: f64 = 0.0045;
/// How many ribs its walls have within; how many slats its leaves: a side one over its shoulders and under them, a half of the top one, of the bottom one (as many a strip of it). At each level.
const RIBS: [usize; 4] = [12, 8, 3, 1];
const SLATS: [[usize; 4]; 4] = [[7, 13, 6, 10], [5, 8, 4, 5], [0; 4], [0; 4]];

/// Six corners from three half widths and heights: anticlockwise as seen with the ship's nose to the right, from the foot's fore one.
fn six([top, mid, foot]: [P2; 3]) -> [P2; 6] {
    [[foot[0], foot[1]], [mid[0], mid[1]], [top[0], top[1]], [-top[0], top[1]], [-mid[0], mid[1]], [-foot[0], foot[1]]].map(|[z, y]| [MIDDLE + z, y])
}
/// The hole in the bay's wall, and the one in the room's.
pub fn opening() -> [P2; 6] {
    grown(six(REAR), CLEAR)
}
pub fn doorway() -> [P2; 6] {
    let mut ring = grown(six(WITHIN), ROUND);
    for k in [1, 4] {
        ring[k][1] = LEDGE;
    }
    for k in [0, 5] {
        ring[k][1] = FLOOR;
    }
    ring
}
fn at(x: f64, [z, y]: P2) -> V3 {
    on(-1.0, [x, y, z])
}
fn between(a: V3, b: V3, t: f64) -> V3 {
    [0, 1, 2].map(|k| a[k] + (b[k] - a[k]) * t)
}
/// How far out its face is, so high up; an outline standing so far behind it.
fn out_at(y: f64) -> f64 {
    let [top, mid, _] = FACE;
    OUT - LEAN * ((y - mid[1]) / (top[1] - mid[1])).max(0.0)
}
fn behind(ring: [P2; 6], deep: f64) -> [V3; 6] {
    ring.map(|q| at(out_at(q[1]) - deep, q))
}
/// What a wall is painted with, one rib and the next.
type Ribbed = [(V3, f64); 2];
/// Walls from one ring of six places to another, ribbed, seen from their middle: each as `cols` says, by its first corner; none where it says so.
fn tube(f: &Fit, [from, to]: [&[V3; 6]; 2], ribs: usize, cols: impl Fn(usize) -> Option<Ribbed>) {
    let mid = |ring: &[V3; 6]| ring.iter().fold([0.0; 3], |s, p| add(s, mul(*p, 1.0 / 6.0)));
    let heart = between(mid(from), mid(to), 0.5);
    for (k, col) in (0..6).filter_map(|k| Some((k, cols(k)?))) {
        let j = (k + 1) % 6;
        for r in 0..ribs {
            let [a, b] = [r as f64 / ribs as f64, (r + 1) as f64 / ribs as f64];
            f.bent([between(from[k], to[k], a), between(from[j], to[j], a), between(from[j], to[j], b), between(from[k], to[k], b)], heart, col[r % 2]);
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
/// Slats of a wall within, one and the next: of steel, of gold.
fn steel() -> Ribbed {
    [0.40, 0.17].map(|tone| (mul(paint::STEEL, tone), mat::STEEL))
}
fn gilt() -> Ribbed {
    [1.0, 0.35].map(|tone| (mul(paint::GILT, tone), mat::GILT))
}
/// The passage from the room's wall into the hatch's housing, slatted in steel over its shoulders, in gold under them, a lamp in its top, the floor going on through it.
pub fn passage(f: &Fit) {
    let hole = doorway();
    let end = HIND + 0.05;
    let on_wall = |q: P2, out: f64| at(wall(q[0], q[1]) - out, q);
    let inner = hole.map(|q| on_wall(q, PROUD));
    let outer = hole.map(|q| at(end, q));
    let cols = |k: usize| (k < 5).then(|| if (1..4).contains(&k) { steel() } else { gilt() });
    tube(f, [&inner, &outer], RIBS[f.level].min(6), cols);
    let lamp =
        [[0.22, 0.34], [0.78, 0.34], [0.78, 0.50], [0.22, 0.50]].map(|[s, t]| add(between(between(inner[2], inner[3], s), between(outer[2], outer[3], s), t), [0.0, -0.012, 0.0]));
    f.board(&lamp, at(BACK, [MIDDLE, -1.0]), (paint::LIT, mat::LIT));
    let near = [hole[0][0], hole[5][0]].map(|z| at(wall(z, FLOOR) - 0.03, [z, FLOOR - UNDER]));
    let far = [hole[0][0], hole[5][0]].map(|z| at(end, [z, FLOOR - UNDER]));
    f.piece(&[near[0], near[1], far[1], far[0]], at(BACK, [MIDDLE, 4.0]), (paint::DECK, mat::DECKED));
    // (A steel edge round its end, on the room's wall.)
    let rim = grown(hole, 0.035);
    for k in 0..5 {
        let c = [inner[k], inner[k + 1], on_wall(rim[k + 1], 0.004), on_wall(rim[k], 0.004)];
        f.bent(c, at(0.0, [MIDDLE, -0.8]), (mul(paint::STEEL, 0.6), mat::STEEL));
    }
}
/// The dark pocket round the passage that the housing slides back into: of its outside, seen round it while that is in.
pub fn pocket(f: &Fit) {
    let (hole, round, dark) = (doorway(), opening(), (paint::DARK, mat::GAP));
    let [mouth, back] = [BACK, POCKET].map(|x| round.map(|q| at(x, q)));
    tube(f, [&back, &mouth], 1, |_| Some([dark; 2]));
    for k in 0..6 {
        let j = (k + 1) % 6;
        f.piece(&[back[k], back[j], at(POCKET, hole[j]), at(POCKET, hole[k])], at(9.0, [MIDDLE, -1.0]), dark);
    }
}
/// To port the same way in, across from it, and nothing behind it but a wall of signs a pace in: the room's two sides are each other's mirror.
pub fn alcove(f: &Fit) {
    let hole = doorway();
    let of = |ring: [P2; 6], x: f64| ring.map(|[z, y]| on(1.0, [x, y, z]));
    let [inner, outer, rim] = [of(hole, BY - PROUD), of(hole, DEEP), of(grown(hole, 0.035), BY - 0.004)];
    let cols = |k: usize| {
        Some(if k == 5 {
            [(paint::DECK, mat::DECKED); 2]
        } else if (1..4).contains(&k) {
            steel()
        } else {
            gilt()
        })
    };
    tube(f, [&inner, &outer], RIBS[f.level].min(4), cols);
    let seen = on(1.0, [0.0, -0.8, MIDDLE]);
    f.piece(&[5, 0, 1, 2, 3, 4].map(|k| outer[k]), seen, (paint::GILT, mat::SCRIPT));
    let lamp =
        [[0.22, 0.34], [0.78, 0.34], [0.78, 0.60], [0.22, 0.60]].map(|[s, t]| add(between(between(inner[2], inner[3], s), between(outer[2], outer[3], s), t), [0.0, -0.012, 0.0]));
    f.board(&lamp, seen, (paint::LIT, mat::LIT));
    for k in 0..5 {
        f.bent([inner[k], inner[k + 1], rim[k + 1], rim[k]], seen, (mul(paint::STEEL, 0.6), mat::STEEL));
    }
}
/// How far from the ship's middle its back is.
pub(super) const DEEP: f64 = 1.86;
/// Its housing: its raked sides, a steel frame round its face, a gold post within that, the dark slot its leaves go into, its walls of gold slats.
pub fn frame(level: Level) -> Vec<f32> {
    let to = Mesh::new(level);
    let f = Fit { to: &to, level };
    let back = HIND;
    raked(&f, back);
    let (face, inner, post, within) = (six(FACE), six(INNER), six(INNER), six(WITHIN));
    let [face, inner, post, edge, slot] = [behind(face, 0.0), behind(inner, 0.0), behind(post, POST), behind(within, POST), behind(within, SLOT)];
    let (far, near) = (at(OUT + 5.0, [MIDDLE, -1.0]), at(0.0, [MIDDLE, -1.0]));
    let ends = [six(REAR), six(WITHIN), grown(six(WITHIN), 2.0 * ROUND)].map(|of| of.map(|q| at(back, q)));
    for k in 0..6 {
        let j = (k + 1) % 6;
        f.piece(&[face[k], face[j], inner[j], inner[k]], far, (paint::PALE, mat::STONE));
        f.piece(&[post[k], post[j], edge[j], edge[k]], far, (paint::LEAF, mat::BRASS));
        f.piece(&[ends[0][k], ends[0][j], ends[2][j], ends[2][k]], near, (paint::FRAME, mat::STONE));
    }
    // (Under it: it stands a hand off the ground.)
    f.piece(&[face[5], face[0], ends[0][0], ends[0][5]], at(2.5, [MIDDLE, -9.0]), (mul(paint::PALE, 0.55), mat::STONE));
    tube(&f, [&inner, &post], 1, |_| Some([(mul(paint::PALE, 0.45), mat::STONE); 2]));
    tube(&f, [&edge, &slot], 1, |_| Some([(paint::DARK, mat::ROOM); 2]));
    tube(&f, [&slot, &ends[1]], RIBS[level], |k| Some(if k == 5 { [(paint::DECK, mat::DECKED); 2] } else { gilt() }));
    to.data()
}
/// Its raked sides, from its face back to the hull: a steel trim along either end of each, steel by the ground, a plain panel let in between; the plate that opens it on the
/// fore one, under its shoulder.
fn raked(f: &Fit, back: f64) {
    let rings = [0.0, SUNK].map(|by| {
        let [face, rear] = [FACE, REAR].map(|of| grown(six(of), -by));
        [behind(face, 0.0), rear.map(|q| at(back, q))]
    });
    // (A place of the side after a corner, on it or on its panel: so much of the way to the next corner, so much of the way back.)
    let place = |deep: usize, k: usize, [s, t]: P2| {
        let [face, rear] = rings[deep].map(|r| between(r[k], r[k + 1], s));
        between(face, rear, t)
    };
    let heart = at(2.5, [MIDDLE, -1.0]);
    let square = |deep: usize, k: usize, [a, b]: P2, [c, d]: P2, paint: (V3, f64)| {
        let all = [[a, c], [b, c], [b, d], [a, d]].map(|q| place(deep, k, q));
        f.plate(all, between(heart, between(all[0], all[2], 0.5), 3.0), paint);
    };
    let (steel, panel) = ((paint::PALE, mat::STONE), (paint::BRASS, mat::BRASS));
    for k in 0..5 {
        if f.level > 1 {
            square(0, k, [0.0, 1.0], [0.0, 1.0], panel);
            continue;
        }
        let mid = [TRIM, 1.0 - TRIM];
        for t in [[0.0, TRIM], [1.0 - TRIM, 1.0]] {
            square(0, k, [0.0, 1.0], t, steel);
        }
        let long = [if k == 0 { BOOT } else { 0.0 }, if k == 4 { 1.0 - BOOT } else { 1.0 }];
        square(1, k, long, mid, panel);
        // (The edges of what it is let into.)
        let over = between(heart, place(1, k, [0.5; 2]), 1.5);
        let edge = |ends: [P2; 2]| f.bent([place(0, k, ends[0]), place(0, k, ends[1]), place(1, k, ends[1]), place(1, k, ends[0])], over, (mul(paint::PALE, 0.4), mat::STONE));
        for t in mid {
            edge([[long[0], t], [long[1], t]]);
        }
        if let Some((foot, at)) = [([0.0, BOOT], BOOT), ([1.0 - BOOT, 1.0], 1.0 - BOOT)].get(k / 4).filter(|_| k % 4 == 0) {
            square(0, k, *foot, mid, (mul(paint::PALE, 0.55), mat::STONE));
            edge([[*at, mid[0]], [*at, mid[1]]]);
        }
    }
    if f.level < 2 {
        opener(f, |q| place(1, 0, q), heart);
    }
}
/// The plate that opens it: two signs side by side on it, upright, each a stem with a head.
fn opener(f: &Fit, on: impl Fn(P2) -> V3, heart: V3) {
    let n = unit(cross(sub(on([1.0, 0.0]), on([0.0; 2])), sub(on([0.0, 1.0]), on([0.0; 2]))));
    let n = if dot(n, sub(on([0.5; 2]), heart)) < 0.0 { mul(n, -1.0) } else { n };
    let laid = |[a, b]: P2, [c, d]: P2, over: f64, tone: f64| {
        let all = [[a, c], [b, c], [b, d], [a, d]].map(|q| add(on(q), mul(n, over)));
        f.plate(all, add(all[0], n), (mul(paint::LEAF, tone), mat::BRASS));
    };
    laid([0.755, 0.925], [0.24, 0.62], 0.010, 0.85);
    laid([0.770, 0.910], [0.27, 0.59], 0.014, 0.40);
    for t in [0.31, 0.46] {
        laid([0.785, 0.88], [t + 0.03, t + 0.06], 0.022, 1.05);
        laid([0.88, 0.897], [t, t + 0.09], 0.022, 1.05);
        laid([0.785, 0.80], [t, t + 0.09], 0.022, 1.05);
    }
}
/// How far from its middle the edge of its way in is, so high up.
fn edge(y: f64) -> f64 {
    let [top, mid, foot] = WITHIN;
    let end = if y > mid[1] { top } else { foot };
    mid[0] + (end[0] - mid[0]) * (y - mid[1]) / (end[1] - mid[1])
}
/// Which its leaves' parts are, the aft one of each two first: the halves of the top one, of a side one what is over its shoulders and what is under them, the strips of the bottom
/// one's halves, from its middle out.
pub const PARTS: usize = 6 + 2 * STRIPS;
/// Drawn along the ship onto the edge of the way in as that slopes, over the shoulders or under them, so much of its way: a hair past it at the end, in the housing's wall.
fn drawn_in(side: f64, over: bool, gone: f64) -> Place {
    let (y, far) = (MEET[1], if over { WITHIN[0][1] } else { WITHIN[2][1] });
    let slope = side * (edge(far) - edge(y)) / (far - y);
    let gone = 0.995 * gone;
    sloped(1.0 - gone, gone * slope, gone * (MIDDLE + side * (edge(y) + 0.02) - slope * y))
}
/// Along the ship so much as it was, so much by how high it is, so much more; in the unit.
fn sloped(kept: f64, by: f64, more: f64) -> Place {
    // (Told in metres of the ship's own frame: what a place of the unit's becomes there, taken back out.)
    let [_, y0, z0] = placed([0.0; 3]);
    Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, by], z: [0.0, 0.0, kept], at: [0.0, 0.0, more * SCALE + z0 - kept * z0 - by * y0] }
}
/// Where a part of its leaves is, once those of the top and the bottom have parted so far and the side ones are drawn in so far. A half of the top one turns about where they all
/// meet onto the side one by it, then goes with that; each strip of a bottom one goes aside until it is in the wall, where it leans as that does, the outer ones the first there.
pub fn leaf_at(k: usize, [parted, aside]: P2) -> Place {
    let side = if k.is_multiple_of(2) { -1.0 } else { 1.0 };
    let turned = |turn: f64| {
        let ([_, y, z], (s, c)) = (placed([0.0, MEET[1], MEET[0]]), (sin(turn), cos(turn)));
        // (In the plane it leans in: further in as it is higher.)
        let lean = LEAN / (FACE[0][1] - FACE[1][1]);
        Place { x: [1.0, 0.0, 0.0], y: [lean * (c - 1.0), c, s], z: [-lean * s, -s, c], at: [lean * (y - c * y + s * z), y - c * y + s * z, z - s * y - c * z] }
    };
    match k {
        0 | 1 => after(&drawn_in(side, true, aside), &turned(side * parted * atan2(WITHIN[0][0], WITHIN[0][1] - MEET[1]))),
        2 | 3 => drawn_in(side, true, aside),
        4 | 5 => drawn_in(side, false, aside),
        _ => {
            // (All go as fast as the inmost one, that has the longest way.)
            let (from, wide) = ((k - 6) / 2, WITHIN[2][0] / STRIPS as f64);
            let way = |n: usize| edge(FLOOR) + 0.006 - wide * n as f64;
            let gone = parted * way(0) / way(from);
            let gone = gone.min(1.0);
            let slope = side * (edge(FLOOR) - edge(MEET[1])) / (FLOOR - MEET[1]);
            sloped(1.0, gone * slope, gone * (side * way(from) - slope * FLOOR))
        }
    }
}
/// Its leaves, shut, as the parts they move in. Seen from both their sides: slats on a dark plate, upright on the top one and the bottom one, level on the sides, whose edges
/// along the X are plain and stand before the others.
pub fn leaves(level: Level) -> [Vec<f32>; PARTS] {
    let [fore_foot, fore, fore_top, aft_top, aft, aft_foot] = six(WITHIN);
    let [tops, sides, feet] = [[aft_top, fore_top], [aft, fore], [aft_foot, fore_foot]];
    let many = SLATS[level];
    std::array::from_fn(|k| {
        let to = Mesh::new(level);
        let f = Fit { to: &to, level };
        let s = k % 2;
        let half = [MEET, feet[s], [MIDDLE, feet[s][1]]];
        match k {
            0 | 1 => part(&f, &[MEET, tops[s], [MIDDLE, tops[s][1]]], (WEDGES, true, many[2]), 2),
            2 | 3 => part(&f, &[sides[s], tops[s], MEET], (SIDES, false, many[0]), 1),
            4 | 5 => part(&f, &[sides[s], feet[s], MEET], (SIDES, false, many[1]), 1),
            _ => {
                // (Each a little behind the one outboard of it, that it slides in behind.)
                let (n, wide) = ((k - 6) / 2, WITHIN[2][0] / STRIPS as f64);
                let out = |q: P2| (q[0] - MIDDLE).abs();
                let [a, b] = [n, n + 1].map(|n| wide * n as f64);
                let strip = keep_side(&keep_side(&half, |q| out(q) - a), |q| b - out(q));
                let deep = WEDGES[0] + 0.011 * (1.5 - n as f64);
                let edge = (0..strip.len()).find(|i| [strip[*i], strip[(i + 1) % strip.len()]].iter().all(|q| (out(*q) - a).abs() < 1e-6));
                part(&f, &strip, ([deep, STRIP], true, many[3] / STRIPS), edge.unwrap_or(0));
            }
        }
        to.data()
    })
}
/// One flat part of a leaf: how deep its middle is, half how thick it is, whether its slats stand upright, how many; which of its edges is seen as it moves, by the corner
/// that begins there.
fn part(f: &Fit, all: &[P2], ([deep, half], upright, many): (P2, bool, usize), edge: usize) {
    let put = |out: f64, q: P2| at(out_at(q[1]) - deep + out, q);
    let axis = usize::from(!upright);
    let (lo, hi) = all.iter().fold((f64::MAX, f64::MIN), |(a, b), q| (a.min(q[axis]), b.max(q[axis])));
    // (How far its plate lies behind its slats' feet.)
    let thin = 0.5 * half.min(0.024);
    for out in [1.0, -1.0] {
        let seen = at(OUT + 5.0 * out, [MIDDLE, -1.0]);
        let gold = if out > 0.0 { (paint::LEAF, mat::BRASS) } else { (paint::GILT, mat::GILT) };
        // (The bottom one is darker: under the shoulders, its slats close together.)
        let tone = if upright && all.iter().any(|q| q[1] < MEET[1] - 0.01) { 0.6 } else { 1.0 };
        let plate = mul(gold.0, tone * if many > 0 { 0.22 } else { 0.8 });
        f.piece(&all.iter().map(|q| put(out * (half - thin), *q)).collect::<Vec<_>>(), seen, (plate, gold.1));
        // Each slat leans out to its foot.
        for n in 0..many {
            let [a, b] = [0.10, 0.90].map(|t| lo + (hi - lo) * (n as f64 + t) / many as f64);
            let c = keep_side(&keep_side(all, |q| q[axis] - a), |q| b - q[axis]);
            if c.len() > 2 {
                let lean = |q: P2| out * (half - 0.7 * thin + thin * (b - q[axis]) / (b - a));
                f.board(&c.iter().map(|q| put(lean(*q), *q)).collect::<Vec<_>>(), seen, (mul(gold.0, tone), gold.1));
            }
        }
        // The plain strip along the X, on a side leaf.
        if !upright && f.level < 2 {
            f.bar([all[1], all[2]].map(|q| put(out * (half - 0.01), q)), [0.075, 0.018], [-out, 0.0, 0.0], gold);
        }
    }
    if f.level < 3 {
        let (a, b, c) = (all[edge], all[(edge + 1) % all.len()], all[(edge + 2) % all.len()]);
        let mid = between(put(0.0, a), put(0.0, b), 0.5);
        f.bent([put(half, a), put(half, b), put(-half, b), put(-half, a)], add(mid, sub(mid, put(0.0, c))), (mul(paint::LEAF, 0.16), mat::BRASS));
    }
}

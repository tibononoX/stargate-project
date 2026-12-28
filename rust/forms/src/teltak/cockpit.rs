//! The Tel'tak's cockpit: two seats before the windshield, a red ball out of the console before each, a desk between them, a dark console right under the glass, a gold one behind the seats (`console`); gold
//! counters by the walls; its dark panes
//! parted by thin beams, the ribs it begins by. Measured on S03E12, 6:58, S03E13, 39:03, S04E12, 28:22 and S04E14, 12:37 to 12:55 (docs/TELTAK_PLAN.md).
use super::console::{console, desk};
use super::fit::{Fit, on};
use super::paint;
use super::room::{BEHIND, DECK, SEATS, UP, WELL, ledge, middle, section};
use super::shape::pane_in;
use crate::jumper::mesh::{add, cross, mat, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// Where port's seat stands: across, along.
const SEAT: P2 = [0.47, 5.84];
pub fn cockpit(f: &Fit) {
    panel(f);
    for side in [1.0, -1.0] {
        seat(f, on(side, [SEAT[0], UP, SEAT[1]]));
        f.to.rounded(50.0, || ball(f, side));
        // (One by its wall, one along the deck's edge by the stair.)
        counter(f, side, [[1.10, UP, 3.5], [1.40, UP + 0.36, 4.0]]);
        counter(f, side, [[WELL + 0.06, UP, DECK + 0.05], [1.08, UP + 0.33, DECK + 0.38]]);
        ribs(f, side);
        beams(f, side);
    }
    desk(f);
    console(f);
}
/// The two plated ribs the cockpit begins by: up either wall, over to the ceiling's middle; between them, at a wall's foot, a dark panel under a gold head.
fn ribs(f: &Fit, side: f64) {
    for z in RIBS {
        let [foot, knee, top, mid] = section(z);
        let at = |[x, y]: P2| on(side, [x, y, z]);
        f.plated([at([foot[0] - 0.015, UP]), at([knee[0], knee[1] - 0.103])], [0.22, 0.1], [-side, 0.0, 0.0]);
        f.plated([at(knee), at(top)], [0.22, 0.1], [-side, -0.8, 0.0]);
        f.plated([at(top), at(mid)], [0.22, 0.1], [0.0, -1.0, 0.0]);
    }
    for w in [[DECK + 0.01, 2.70], [2.70, 3.30]] {
        ledge(f, side, w);
    }
}
const RIBS: P2 = [2.84, 3.16];
/// The beams its panes lie between: along the ceiling's middle, along either wall and over its panes' middle, from the ribs to the windshield; round that; and a
/// broader one, bordered with leaves, down along each wall's foot.
fn beams(f: &Fit, side: f64) {
    let thin = (mul(paint::GILT, 0.6), mat::GILT);
    let along = [3.30, 4.4, SEATS];
    let bar = |ends: [V3; 2]| {
        let mid = mul(add(ends[0], ends[1]), 0.5);
        f.closed(ends, [0.085, 0.028], sub(on(0.0, [0.0, -0.1, 4.6]), mid), thin);
    };
    let of = |z: f64, k: usize, t: f64| {
        let s = section(z);
        let next = s[(k + 1).min(3)];
        on(side, [s[k][0] + (next[0] - s[k][0]) * t, s[k][1] + (next[1] - s[k][1]) * t, z])
    };
    for w in along.windows(2) {
        ledge(f, side, [w[0], w[1]]);
        for (k, t) in [(1, 0.5), (2, 0.0)] {
            bar([of(w[0], k, t), of(w[1], k, t)]);
        }
        if side > 0.0 {
            bar([of(w[0], 3, 0.0), of(w[1], 3, 0.0)]);
        }
    }
    let last = along[2];
    let pane = pane_in(BEHIND).map(|p| on(side, p));
    let [head, _, low, out] = pane;
    bar([of(last, 3, 0.0), [0.0, head[1], head[2]]]);
    for [a, b] in [[of(last, 2, 0.0), out], [of(last, 1, 0.5), mul(add(out, low), 0.5)], [of(last, 1, 0.0), low]] {
        // (To a little under its panes' frame, not through it.)
        bar([a, add(b, mul(unit(sub(a, b)), 0.05))]);
    }
    // (Round each of its two panes, a hand wide, as much on the wall as on the glass, over the beams' ends; brighter: the day falls on them.)
    // (Wide enough on the wall that both panes' meet in one ridge down the middle.)
    let round = pane.map(|p| add(mul(p, 1.02), mul(add(pane[0], pane[2]), -0.01)));
    f.framed(round, ([0.055, 0.094], [0.033, 0.05], 0.138), on(0.0, [0.0, -0.1, 4.6]), (mul(paint::GILT, 0.85), mat::GILT));
}
fn thirds(k: u32, of: u32) -> f64 {
    f64::from(k) / f64::from(of)
}
fn gold() -> (V3, f64) {
    (paint::GILT, mat::GILT)
}
fn black() -> (V3, f64) {
    (paint::BLACK, mat::ROOM)
}
/// The console right under the windshield: a dark shelf from its edge in under the glass, as wide as that's foot; its face the dark works of a machine (`mat::WORKS`), a warm strip under
/// the shelf's edge to light it.
fn panel(f: &Fit) {
    let [_, sill, low, _] = pane_in(BEHIND);
    let (top, edge) = (low[1] - 0.012, 6.385);
    let steel = |k: f64| (mul(paint::STEEL, k), mat::STEEL);
    let at = |x: f64, y: f64, z: f64| on(1.0, [x, y, z]);
    let sky = at(0.0, 9.0, 6.4);
    f.piece(&[at(-0.585, top, edge), at(0.585, top, edge), at(0.565, top, low[2] - 0.01), at(0.0, top, sill[2] - 0.03), at(-0.565, top, low[2] - 0.01)], sky, steel(0.3));
    f.bar([at(-0.585, top - 0.016, edge + 0.012), at(0.585, top - 0.016, edge + 0.012)], [0.045, 0.032], [0.0, 0.0, -1.0], steel(0.34));
    // (A slit in it, pale: what shows the pilots a picture over it comes from there.)
    f.piece(&[at(-0.15, top + 0.002, edge + 0.06), at(0.15, top + 0.002, edge + 0.06), at(0.145, top + 0.002, edge + 0.07), at(-0.145, top + 0.002, edge + 0.07)], sky, steel(1.3));
    // Its body; on its face, so far across and up it, a hair out of that.
    let (foot, head) = ((at(0.0, UP, 6.46), [0.99, 0.07]), (at(0.0, top - 0.03, 6.50), [0.82, 0.06]));
    f.block(foot, head, black());
    let face = |x: f64, t: f64, out: f64| {
        let of = |(p, [w, d]): (V3, P2)| [p[0] + x * w, p[1], p[2] - d - out];
        let (a, b) = (of(foot), of(head));
        add(a, mul(sub(b, a), t))
    };
    f.upright([face(-0.94, 0.12, 0.004), face(0.94, 0.12, 0.004), face(0.94, 0.945, 0.004), face(-0.94, 0.945, 0.004)], middle(4.0), (mul(paint::STEEL, 0.55), mat::WORKS));
    // (A lip down either side of it, where that leans in over the works.)
    for s in [-0.945, 0.945] {
        f.bar([face(s, 0.11, 0.006), face(s, 0.98, 0.006)], [0.034, 0.014], [0.0, 0.0, -1.0], steel(0.34));
    }
    f.piece(&[face(-0.92, 0.958, 0.006), face(0.92, 0.958, 0.006), face(0.92, 0.974, 0.010), face(-0.92, 0.974, 0.010)], middle(4.0), (mul(paint::LIT, 0.7), mat::LIT));
}
/// A gold counter between two corners, in the unit, on one side: boards on its faces, a border of leaves over them, a dark top let into its rim.
fn counter(f: &Fit, side: f64, [lo, hi]: [V3; 2]) {
    let at = |x: f64, y: f64, z: f64| on(side, [x, y, z]);
    let heart = at((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0);
    let edge = hi[1] - 0.113;
    for [a, b] in [[[lo[0], lo[2]], [lo[0], hi[2]]], [[lo[0], lo[2]], [hi[0], lo[2]]], [[lo[0], hi[2]], [hi[0], hi[2]]]] {
        let of = |[x, z]: P2, y: f64| at(x, y, z);
        let mid = mul(add(of(a, edge), of(b, edge)), 0.5);
        let seen = add(mid, mul([mid[0] - heart[0], 0.0, mid[2] - heart[2]], 6.0));
        f.boarded([of(a, lo[1]), of(b, lo[1])], [0.0, of(a, edge)[1] - of(a, lo[1])[1], 0.0], seen, gold());
        f.leafed([of(a, edge), of(b, edge)], [0.0, of(a, hi[1])[1] - of(a, edge)[1], 0.0], seen);
    }
    let sky = add(heart, [0.0, 50.0, 0.0]);
    f.piece(&[at(lo[0], hi[1], lo[2]), at(hi[0], hi[1], lo[2]), at(hi[0], hi[1], hi[2]), at(lo[0], hi[1], hi[2])], sky, gold());
    let d = 0.037;
    let y = hi[1] + 0.003;
    f.piece(&[at(lo[0] + d, y, lo[2] + d), at(hi[0] - d, y, lo[2] + d), at(hi[0] - d, y, hi[2] - d), at(lo[0] + d, y, hi[2] - d)], sky, (mul(paint::ROOM, 0.7), mat::ROOM));
}
/// A seat on its post: dark, its back eight-sided and leaning, a ridge of studs up it behind.
fn seat(f: &Fit, at: V3) {
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    f.block((up(0.0, 0.0, 0.0), [0.2, 0.22]), (up(0.0, 0.05, 0.0), [0.17, 0.19]), black());
    f.block((up(0.0, 0.05, 0.0), [0.045, 0.045]), (up(0.0, 0.34, 0.0), [0.045, 0.045]), (mul(paint::STEEL, 0.5), mat::STEEL));
    f.block((up(0.0, 0.34, 0.02), [0.2, 0.2]), (up(0.0, 0.40, 0.02), [0.26, 0.25]), black());
    f.block((up(0.0, 0.40, 0.02), [0.26, 0.25]), (up(0.0, 0.46, 0.02), [0.23, 0.22]), black());
    // (Its back: across, up it, from its foot; how far behind the seat it is there.)
    let outline: [P2; 8] = [[-0.2, 0.40], [-0.28, 0.56], [-0.28, 0.98], [-0.16, 1.2], [0.16, 1.2], [0.28, 0.98], [0.28, 0.56], [0.2, 0.40]];
    let back = |[x, y]: P2, out: f64, less: f64| up(x * less, 0.8 + (y - 0.8) * less, -0.25 - 0.16 * (y - 0.4) + out);
    let col = (mul(paint::BLACK, 1.5), mat::ROOM);
    let heart = up(0.0, 0.8, -0.3);
    for (out, face, way) in [(0.045, 0.075, 1.0), (-0.045, -0.075, -1.0)] {
        // (Its edges cut off: a smaller face over a larger one.)
        f.piece(&outline.map(|q| back(q, face, 0.86)), add(heart, [0.0, 0.0, 9.0 * way]), col);
        for k in 0..8 {
            let (p, q) = (outline[k], outline[(k + 1) % 8]);
            let c = [back(p, out, 1.0), back(q, out, 1.0), back(q, face, 0.86), back(p, face, 0.86)];
            f.piece(&c, add(mul(add(c[0], c[2]), 0.5), [0.0, 0.0, 9.0 * way]), col);
        }
    }
    for k in 0..8 {
        let (p, q) = (outline[k], outline[(k + 1) % 8]);
        let c = [back(p, -0.045, 1.0), back(q, -0.045, 1.0), back(q, 0.045, 1.0), back(p, 0.045, 1.0)];
        f.piece(&c, add(heart, mul(sub(mul(add(c[0], c[2]), 0.5), heart), 5.0)), col);
    }
    if f.level < 2 {
        // (Behind, studs of steel in two rows; ribs down either side of it.)
        for k in 0..6 {
            let y = 0.55 + 0.52 * thirds(k, 5);
            for s in [-1.0, 1.0] {
                let x = 0.085 * s;
                f.block((back([x, y], -0.085, 1.0), [0.052, 0.022]), (back([x, y + 0.062], -0.085, 1.0), [0.04, 0.012]), (mul(paint::STEEL, 0.75), mat::STEEL));
                // (By its edge, further in where its upper corners are cut.)
                let edge = 0.285 - 0.545 * (y - 0.97).max(0.0);
                let (a, b) = (back([edge * s, y], 0.04, 1.0), back([edge * s, y + 0.02], -0.06, 1.0));
                f.bar([a, b], [0.035, 0.012], [s, 0.0, 0.0], (mul(paint::STEEL, 0.55), mat::STEEL));
            }
        }
    }
}
/// Where the red ball before port's seat is, before the console's face; where its arm comes out of that; how large it is, m. (`teltak_room.wgsl` has it too: `EMBER_`.)
const BALL: V3 = [SEAT[0], -0.10, 6.24];
const ARM: V3 = [SEAT[0], -0.19, 6.45];
const ROUND: f64 = 0.095;
/// The ball a pilot flies by, one a seat (the owner: "there's only one red ball per seat, in the middle, coming out of the dashboard"): red, lit from within, in a dark cup on a short arm, three claws
/// over it.
fn ball(f: &Fit, side: f64) {
    let at = on(side, BALL);
    let axis = unit(sub(on(side, ARM), at));
    let many = [20, 12, 8, 6][f.level.min(3)];
    // (From within its cup to its very end aft.)
    let round = |t: f64| (50.0 + 130.0 * t).to_radians();
    let steps = many as u32 / 2;
    let rings: Vec<P2> = (0..=steps).map(|k| (round(thirds(k, steps)), k == steps)).map(|(a, end)| [ROUND * cos(a), if end { 0.0 } else { ROUND * sin(a) }]).collect();
    turned(f, (at, axis), &rings, many, (paint::RED, mat::EMBER));
    turned(f, (at, axis), &[[0.37, 0.045], [0.15, 0.032], [0.105, 0.05], [0.06, 0.100], [0.0, 0.110]], many, black());
    turned(f, (at, axis), &[[0.0, 0.110], [-0.008, 0.108], [-0.008, 0.0965], [0.004, 0.0965]], many, (mul(paint::STEEL, 0.5), mat::STEEL));
    if f.level < 2 {
        for k in 0..3 {
            let way = across(axis, 2.0 * PI * thirds(k, 3) + PI / 2.0);
            let over = |a: f64| add(at, add(mul(axis, 0.097 * cos(a)), mul(way, 0.097 * sin(a))));
            for [a, b] in [[1.45, 1.85], [1.85, 2.25]] {
                f.closed([over(a), over(b)], [0.024, 0.008], add(mul(axis, cos(0.5 * (a + b))), mul(way, sin(0.5 * (a + b)))), black());
            }
        }
    }
}
/// A way across an axis, so far round it: from level, up first.
fn across(axis: V3, a: f64) -> V3 {
    let level = unit(cross([0.0, 1.0, 0.0], axis));
    let up = cross(axis, level);
    add(mul(level, cos(a)), mul(up, sin(a)))
}
/// What is turned round an axis from a place: its rings, each so far along it and so wide, told from its far end back; of so many sides.
fn turned(f: &Fit, (at, axis): (V3, V3), rings: &[P2], many: usize, paint: (V3, f64)) {
    let ways: Vec<V3> = (0..many).map(|k| across(axis, 2.0 * PI * k as f64 / many as f64)).collect();
    let place = |[along, wide]: P2, k: usize| add(at, add(mul(axis, along), mul(ways[k % many], wide)));
    for w in rings.windows(2) {
        let [a, b] = [w[0], w[1]];
        for k in 0..many {
            let out = add(mul(axis, b[1] - a[1]), mul(unit(add(ways[k], ways[(k + 1) % many])), a[0] - b[0]));
            let c = [place(a, k), place(a, k + 1), place(b, k + 1), place(b, k)];
            // (Its end, where it closes, is of three corners.)
            f.piece(if b[1] == 0.0 { &c[..3] } else { &c }, add(c[0], mul(unit(out), 9.0)), paint);
        }
    }
}

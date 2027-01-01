//! The Tel'tak's cockpit: two seats before the windshield, a red ball out of the console before each, a desk between them, a dark console right under the glass, a gold one behind the seats (`console`); gold
//! counters by the walls; its dark panes
//! parted by thin beams, the ribs it begins by. Measured on S03E12, 6:58, S03E13, 39:03, S04E12, 28:22 and S04E14, 12:37 to 12:55 (docs/TELTAK_PLAN.md).
use super::console::{self, console, desk};
use super::fit::{Fit, across, mitred, on};
use super::paint;
use super::panel;
use super::room::{BEHIND, DECK, FLOOR, SEATS, UP, glows, ledge, middle, section};
use super::shape::{LET_IN, SCALE, pane_in};
use crate::jumper::mesh::{add, cross, dot, mat, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::windshield::edge;
use crate::jumper::{P2, V3};
use base::sums::length;
use std::f64::consts::PI;

/// Where port's seat stands: across, along.
const SEAT: P2 = [0.47, 5.84];
pub fn cockpit(f: &Fit) {
    works(f);
    for side in [1.0, -1.0] {
        seat(f, on(side, [SEAT[0], UP, SEAT[1]]));
        f.to.rounded(50.0, || ball(f, side));
        console::counter(f, side);
        // (Two more before the step to its deck, the nearer one clear of the way by the console's end.)
        counter(f, side, [[1.10, FLOOR, 3.42], [1.40, FLOOR + 0.40, 3.80]]);
        counter(f, side, [[1.18, FLOOR, 2.80], [1.50, FLOOR + 0.37, 3.16]]);
        ribs(f, side);
        beams(f, side);
    }
    desk(f);
    console(f);
    panel::panel(f, panel::under_the_prow());
    super::hood::ball(f);
    lamp(f);
}
/// The lamp in its ceiling's middle that throws a golden light on the console's prow (the owner, 2026-12-28; `teltak_room.wgsl` has it too: `GOLDEN_`): where it is, what it looks at, m.
const LAMP: [V3; 2] = [[0.0, 4.92, 5.19], [0.0, 2.50, 7.45]];
fn lamp(f: &Fit) {
    let (at, way) = (LAMP[0], unit(sub(LAMP[1], LAMP[0])));
    let many = [14, 10, 6, 5][f.level.min(3)];
    f.to.rounded(40.0, || f.turned((at, way), &[[-0.13, 0.0], [-0.13, 0.035], [-0.10, 0.052], [0.012, 0.056], [0.012, 0.044], [0.0, 0.042]], many, gold()));
    f.turned((at, way), &[[0.0, 0.042], [0.0, 0.0]], many, (paint::GOLDEN, mat::LIT));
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
/// The beams its panes lie between, flat boards of a matt gold (the owner, 2026-12-28, with a still from behind: "look at the textures, detailing and how the "gold bars"/frames are"): one down the ceiling's
/// middle, from the ribs over the post between the windshield's panes; where the ceiling meets a wall two side by side, a dark groove between them, the one on the wall going on down by the pane's outer
/// edge; round each pane a frame; a border of leaves along each wall's foot. None across a wall.
fn beams(f: &Fit, side: f64) {
    let paint = (mul(paint::GILT, 0.80), mat::GILT);
    let heart = on(0.0, [0.0, -0.8, 4.6]);
    let along = [3.30, 4.4, SEATS];
    let of = |z: f64, k: usize| on(side, [section(z)[k][0], section(z)[k][1], z]);
    // (The way out of the face a stretch lies on, told by one more place of it.)
    let out_of = |a: V3, b: V3, on_it: V3| {
        let n = unit(cross(sub(b, a), sub(on_it, a)));
        if dot(n, sub(heart, a)) < 0.0 { mul(n, -1.0) } else { n }
    };
    let towards = |a: V3, b: V3, far: f64| add(a, mul(unit(sub(b, a)), far));
    const GAP: f64 = 0.047;
    let [head, sill, low, out] = pane_in(BEHIND).map(|p| on(side, p));
    let (top, over) = (of(SEATS, 2), of(SEATS, 3));
    // (The border of leaves, down to the windshield's corner; what glows behind it.)
    for w in [along[0], along[1], SEATS, pane_in(BEHIND)[2][2] - 0.06].windows(2) {
        ledge(f, side, [w[0], w[1]]);
        glows(f, side, [w[0], w[1]]);
    }
    // (The wall's: to where the pane's outer edge begins, then down by that one's frame.)
    let (back, down) = (unit(sub(top, out)), unit(sub(low, out)));
    let turn = length(cross(back, down));
    let by = (FRAME[1] + 0.012 + 0.035) / turn;
    let [a, b, c] = along.map(|z| towards(of(z, 2), of(z, 1), GAP));
    let places = [a, b, c, add(out, add(mul(back, by), mul(down, GAP / turn))), add(low, mul(back, by))];
    let beside = [of(along[0], 1), of(along[1], 1), low, top];
    let outs: Vec<V3> = (0..4).map(|k| out_of(places[k], places[k + 1], beside[k])).collect();
    f.course((&places, &outs), None, [0.07, 0.024], paint);
    // (The ceiling's: up to the frame, cut as that goes.)
    let [a, b, c] = along.map(|z| towards(of(z, 2), of(z, 3), GAP));
    let across = unit(sub(head, out));
    let turn = length(cross(back, across));
    let end = add(out, add(mul(back, (FRAME[1] + 0.006) / turn), mul(across, GAP / turn)));
    let outs = [out_of(a, b, of(along[0], 3)), out_of(b, c, of(along[1], 3)), out_of(c, end, over)];
    f.course((&[a, b, c, end], &outs), Some(across), [0.07, 0.018], paint);
    if side > 0.0 {
        // (Down the middle, on over the post between the panes.)
        let mid = |p: V3| [on(0.0, [0.0; 3])[0], p[1], p[2]];
        let places = [of(along[0], 3), of(along[1], 3), over, mid(head), mid(sill)];
        let outs: Vec<V3> = places.windows(2).map(|w| out_of(w[0], w[1], add(w[0], [1.0, 0.0, 0.0]))).collect();
        f.course((&places, &outs), None, [0.11, 0.055], paint);
    }
    // (Round each of its two panes, a hand wide, as much on the wall as on the glass, over the beams' ends. Wide enough on the wall that both panes' meet down the middle.)
    let pane = [head, sill, low, out];
    let round = pane.map(|p| add(mul(p, 1.02), mul(add(pane[0], pane[2]), -0.01)));
    f.framed(round, (FRAME, [0.033, -PROUD], 0.138), heart, (mul(paint::GILT, 0.92), mat::GILT));
    // (The pane set in it, its edge seen in the glass from there out to its outer face.)
    let (centre, at) = mitred(round, heart);
    let outer = (BEHIND - LET_IN) * SCALE;
    let [inner, face] = [PROUD, -outer].map(|high| [0, 1, 2, 3].map(|k| add(round[k], at(k, -FRAME[0], high))));
    edge(f.to, [&inner, &face], PROUD + outer, centre);
}
/// How far its panes' frames go over the glass, and over the wall, m.
const FRAME: P2 = [0.055, 0.094];
/// How far in from the wall's plane its panes' inner face is, within their frame, m: each is 5.5 cm thick.
const PROUD: f64 = 0.019;
fn thirds(k: u32, of: u32) -> f64 {
    f64::from(k) / f64::from(of)
}
fn gold() -> (V3, f64) {
    (paint::GILT, mat::GILT)
}
fn black() -> (V3, f64) {
    (paint::BLACK, mat::ROOM)
}
/// The console right under the windshield: a dark shelf from its edge in under the glass, as wide as that's foot; its face the dark works of a machine (`mat::WORKS`), a cold strip under
/// the shelf's edge to light it once there is power (the owner's recording of 2026-12-28).
fn works(f: &Fit) {
    let [_, sill, low, _] = pane_in(BEHIND);
    let (top, edge) = (low[1] - 0.012, 6.48);
    let steel = |k: f64| (mul(paint::STEEL, k), mat::STEEL);
    let at = |x: f64, y: f64, z: f64| on(1.0, [x, y, z]);
    let sky = at(0.0, 9.0, 6.5);
    f.piece(&[at(-0.585, top, edge), at(0.585, top, edge), at(0.565, top, low[2] - 0.01), at(0.0, top, sill[2] - 0.03), at(-0.565, top, low[2] - 0.01)], sky, steel(0.3));
    f.bar([at(-0.585, top - 0.016, edge + 0.012), at(0.585, top - 0.016, edge + 0.012)], [0.045, 0.032], [0.0, 0.0, -1.0], steel(0.34));
    // (A slit in it, pale: what shows the pilots a picture over it comes from there.)
    f.piece(&[at(-0.15, top + 0.002, edge + 0.06), at(0.15, top + 0.002, edge + 0.06), at(0.145, top + 0.002, edge + 0.07), at(-0.145, top + 0.002, edge + 0.07)], sky, steel(1.3));
    // Its body; on its face, so far across and up it, a hair out of that.
    let (foot, head) = ((at(0.0, UP, 6.555), [0.89, 0.07]), (at(0.0, top - 0.03, 6.595), [0.735, 0.06]));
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
    f.piece(&[face(-0.92, 0.950, 0.006), face(0.92, 0.950, 0.006), face(0.92, 0.976, 0.010), face(-0.92, 0.976, 0.010)], middle(4.0), (paint::COLD, mat::LIT));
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
/// A seat on its post: dark, finely grained. Its back a slab, narrower to its top, its upper corners cut, a pale plate on that; up it behind, sunk between two rails, a row of teeth from one side and the
/// other in turn, two thin pipes by it on the ship's middle's side; such teeth in steel up either edge of it (the owner's still from behind, 2026-12-28).
fn seat(f: &Fit, at: V3) {
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    let (dark, steel) = ((paint::SEAT, mat::GRAINED), |k: f64| (mul(paint::STEEL, k), mat::SATIN));
    f.block((up(0.0, 0.0, 0.0), [0.2, 0.22]), (up(0.0, 0.05, 0.0), [0.17, 0.19]), black());
    f.block((up(0.0, 0.05, 0.0), [0.045, 0.045]), (up(0.0, 0.34, 0.0), [0.045, 0.045]), steel(0.5));
    f.block((up(0.0, 0.34, 0.02), [0.2, 0.2]), (up(0.0, 0.40, 0.02), [0.26, 0.25]), dark);
    f.block((up(0.0, 0.40, 0.02), [0.26, 0.25]), (up(0.0, 0.46, 0.02), [0.23, 0.22]), dark);
    // (Its back's outline: across, up; how far fore of its middle a place of it is.)
    let outline: [P2; 6] = [[-0.28, 0.38], [-0.238, 1.06], [-0.15, 1.2], [0.15, 1.2], [0.238, 1.06], [0.28, 0.38]];
    let back = |[x, y]: P2, out: f64| up(x, y, -0.25 - 0.16 * (y - 0.4) + out);
    let within = |[x, y]: P2| [0.86 * x, 0.8 + 0.88 * (y - 0.8)];
    let (heart, fore) = (back([0.0, 0.8], 0.0), [0.0, 0.0, 9.0]);
    f.piece(&outline.map(|q| back(q, -THICK)), sub(heart, fore), dark);
    f.piece(&outline.map(|q| back(within(q), THICK + 0.028)), add(heart, fore), dark);
    for k in 0..6 {
        let (p, q) = (outline[k], outline[(k + 1) % 6]);
        let mid = mul(add(back(p, 0.0), back(q, 0.0)), 0.5);
        f.piece(&[back(p, THICK), back(q, THICK), back(within(q), THICK + 0.028), back(within(p), THICK + 0.028)], add(mid, fore), dark);
        f.piece(&[back(p, -THICK), back(q, -THICK), back(q, THICK), back(p, THICK)], add(heart, mul(sub(mid, heart), 9.0)), dark);
    }
    f.block((back([0.0, 1.2], 0.0), [0.156, THICK + 0.008]), (back([0.0, 1.212], 0.0), [0.152, THICK + 0.004]), steel(1.05));
    if f.level > 1 {
        return;
    }
    let s = if at[0] < 0.0 { -1.0 } else { 1.0 };
    teeth(f, &|u, v, o| back([0.02 * s + u, 0.44 + v], -THICK - o), [0.105, 0.745], 15, steel(0.60));
    for x in [0.062, 0.084] {
        f.bar([back([-x * s, 0.44], -THICK), back([-x * s, 1.18], -THICK)], [0.011, 0.012], [0.0, 0.0, -1.0], steel(0.5));
    }
    for s in [1.0, -1.0] {
        let edge = |v: f64| s * (0.28 - 0.042 * (v + 0.10) / 0.68);
        teeth(f, &|u, v, o| back([edge(v) + s * o, 0.48 + v], u), [0.088, 0.55], 11, steel(0.95));
    }
}
/// Half how thick its back is, m.
const THICK: f64 = 0.055;
/// Teeth between two rails, from one and from the other in turn, dark behind them: where a place of them is, so far across, up and out; so wide and so long; how many.
fn teeth(f: &Fit, at: &dyn Fn(f64, f64, f64) -> V3, [wide, long]: P2, many: u32, paint: (V3, f64)) {
    let raised = |[l, r]: P2, [lo, hi]: P2, out: f64, paint: (V3, f64)| {
        let ring = [[l, lo], [r, lo], [r, hi], [l, hi]];
        let seen = at(0.5 * (l + r), 0.5 * (lo + hi), 9.0);
        f.piece(&ring.map(|[u, v]| at(u, v, out)), seen, paint);
        for k in 0..if f.level == 0 { 4 } else { 0 } {
            let ([a, b], [c, d]) = (ring[k], ring[(k + 1) % 4]);
            let mid = [0.5 * (a + c), 0.5 * (b + d)];
            let beyond = at(l + r - mid[0] + 9.0 * (2.0 * mid[0] - l - r), 0.5 * (lo + hi) + 9.0 * (mid[1] - 0.5 * (lo + hi)), 0.5 * out);
            f.piece(&[at(a, b, 0.0), at(c, d, 0.0), at(c, d, out), at(a, b, out)], beyond, paint);
        }
    };
    let (half, rail) = (0.5 * wide, 0.17 * wide);
    f.piece(&[at(-half, 0.0, 0.001), at(half, 0.0, 0.001), at(half, long, 0.001), at(-half, long, 0.001)], at(0.0, 0.5 * long, 9.0), black());
    for x in [[-half, rail - half], [half - rail, half]] {
        raised(x, [0.0, long], 0.009, paint);
    }
    for k in 0..many {
        let [lo, hi] = [0.16, 0.80].map(|t| long * (f64::from(k) + t) / f64::from(many));
        let x = if k % 2 == 0 { [rail - half, 0.09 * wide] } else { [-0.09 * wide, half - rail] };
        raised(x, [lo, hi], 0.0065, paint);
    }
}
/// Where the red ball before port's seat is, before the console's face; where its arm comes out of that; how large it is, m. (`teltak_room.wgsl` has it too: `EMBER_`.)
const BALL: V3 = [SEAT[0], -1.13, 6.32];
const ARM: V3 = [SEAT[0], -1.22, 6.54];
const ROUND: f64 = 0.095;
/// The ball a pilot flies by, one a seat (the owner: "there's only one red ball per seat, in the middle, coming out of the dashboard"): red, lit from within, in a dark cup on a short arm, three claws
/// over it.
fn ball(f: &Fit, side: f64) {
    let at = on(side, BALL);
    let axis = unit(sub(on(side, ARM), at));
    let many = [20, 12, 8, 6][f.level.min(3)];
    // (From its very end aft to within its cup.)
    let round = |t: f64| (180.0 - 130.0 * t).to_radians();
    let steps = many as u32 / 2;
    let rings: Vec<P2> = (0..=steps).map(|k| (round(thirds(k, steps)), k == 0)).map(|(a, end)| [ROUND * cos(a), if end { 0.0 } else { ROUND * sin(a) }]).collect();
    f.turned((at, axis), &rings, many, (paint::RED, mat::EMBER));
    f.turned((at, axis), &[[0.0, 0.110], [0.06, 0.100], [0.105, 0.05], [0.15, 0.032], [0.37, 0.045]], many, black());
    f.turned((at, axis), &[[0.004, 0.0965], [-0.008, 0.0965], [-0.008, 0.108], [0.0, 0.110]], many, (mul(paint::STEEL, 0.5), mat::STEEL));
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

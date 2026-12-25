//! The frame's bands beside a chevron (today's `gate3d/mesh.ts` `frame`, `scales`, `comb`): its plain edge with its screws, the comb and its arches,
//! a plain band, the scales on the slope down to its lip; and what its pieces share: the frame's cut, a scale, a place laid on a slope.
use std::f64::consts::PI;

use base::sums::{atan2, cos, length, power, sin};

use super::build::Build;
use super::carving::{FRAME_CUTS_BAND, FRAME_CUTS_EDGE};
use super::layout::{
    BAND, CHEVRONS, COLLAR, CORNER_CUT_TO, CORNER_CUT_Y, CUT, DEG, RISE, SCREWS_AFTER, SCREWS_AT, SCREWS_BEFORE, STEP_ARCHES, STEP_SCALES, frame_at, polar, ring_at, slope_at,
};
use super::{LIT, V2, V3, mix, part, stone};

/// The x of a straight edge at a height.
pub(crate) fn edge_at([x0, y0]: V2, [x1, y1]: V2, y: f64) -> f64 {
    mix(x0, x1, (y - y0) / (y1 - y0))
}
/// The place on a straight edge at a height, as high as it is there.
pub(crate) fn on([a, b]: [V3; 2], y: f64) -> V3 {
    let k = (y - a[1]) / (b[1] - a[1]);
    [mix(a[0], b[0], k), y, mix(a[2], b[2], k)]
}
/// The angle at which the frame's cut crosses a circle.
pub fn cut_angle(r: f64) -> f64 {
    let mut y = r;
    for _ in 0..12 {
        y = (r * r - power(edge_at(CUT[0], CUT[1], y), 2.0)).sqrt();
    }
    atan2(edge_at(CUT[0], CUT[1], y), y)
}

pub(crate) const HALF: f64 = PI / CHEVRONS as f64;
/// Where the frame's bands end and the slope of its scales begins.
pub(crate) const STEP_AT: f64 = BAND.scales[1] + 0.0006;

pub(crate) fn scaled([x, y]: V2, side: f64) -> V2 {
    [x * side, y]
}
/// The same place on one side of the chevron or the other, so much nearer the viewer.
pub(crate) fn mirrored([x, y, z]: V3, side: f64, up: f64) -> V3 {
    [x * side, y, z + up]
}
/// A place on a slope, so high over it.
pub(crate) fn laid([x, y]: V2, slope: &dyn Fn(f64) -> f64, up: f64) -> V3 {
    [x, y, slope(length([x, y])) + up]
}
/// A place so far out, turned so far, at a height.
pub(crate) fn raised(r: f64, a: f64, z: f64) -> V3 {
    let [x, y] = polar(r, a);
    [x, y, z]
}
/// A straight cut over a slope, from place to place, in short pieces.
pub(crate) fn straight(from: V2, to: V2, slope: &dyn Fn(f64) -> f64) -> Vec<V3> {
    let steps = (length([to[0] - from[0], to[1] - from[1]]) / 0.03).ceil().max(1.0);
    (0..=steps as usize).map(|i| laid([mix(from[0], to[0], i as f64 / steps), mix(from[1], to[1], i as f64 / steps)], slope, 0.0002)).collect()
}
/// Between two angles on one side of the chevron, in order.
pub(crate) fn sided(side: f64, a0: f64, a1: f64) -> V2 {
    if side > 0.0 { [a0, a1] } else { [-a1, -a0] }
}
pub(crate) fn ring([x, y]: V2, r: f64, steps: usize) -> Vec<V2> {
    let around = |i: usize| (i as f64 * 2.0 * PI) / steps as f64;
    (0..=steps).map(|i| [x + r * sin(around(i)), y + r * cos(around(i))]).collect()
}

/// A small scale's crest, across and up: from its top left, level, down to its foot's right, level again.
const CREST: [V2; 5] = [[0.2, 0.965], [0.38, 0.79], [0.54, 0.5], [0.7, 0.2], [0.85, 0.04]];
/// One of the rim's small scales between its corners (left and right at its top, then at its foot), parted by its crest: one half looks up and right, the other
/// down and left.
pub(crate) fn scale(b: &mut Build, [tl, tr, br, bl]: [V3; 4], up: f64, stone: f64) {
    let crest: Vec<V3> = CREST
        .iter()
        .map(|&[u, v]| {
            let at = |i: usize| mix(mix(bl[i], br[i], u), mix(tl[i], tr[i], u), v);
            [at(0), at(1), at(2) + up * power(sin(PI * u), 0.6)]
        })
        .collect();
    let back: Vec<V3> = [tr, br].into_iter().chain(crest.iter().rev().copied()).chain([tl]).collect();
    let front: Vec<V3> = [bl, tl].into_iter().chain(crest.iter().copied()).chain([br]).collect();
    b.face(&back, stone);
    b.face(&front, stone);
    b.line(&front[1..], -0.0004, 1.4, 0.2);
}

/// How many pieces a scale of the frame is made of, across and up.
const PILLOW: [usize; 2] = [8, 6];
/// How far up a scale's crest is, so far across: level at its top left, level at its foot's right.
fn crest_at(u: f64) -> f64 {
    (1.0 - u * u * (3.0 - 2.0 * u)).clamp(0.02, 0.98)
}
/// How high a scale swells there, of 1: most along its crest's middle, round over it, nothing at its edges.
fn swell(u: f64, v: f64) -> f64 {
    let crest = crest_at(u);
    let off = if v > crest { (v - crest) / (1.0 - crest) } else { (crest - v) / crest };
    sin(PI * u) * (1.0 - off * off)
}
/// A scale of the frame, between its corners (left and right at its top, then at its foot): one smooth pillow, its light turning over its crest with no ridge
/// (the owner, 2026-12-25: "these rectangles split in two shouldn't be ridgy"; the replica's photographs have them so).
fn pillow(b: &mut Build, [tl, tr, br, bl]: [V3; 4], up: f64, stone: f64) {
    let place = |u: f64, v: f64| -> V3 {
        let at = |i: usize| mix(mix(bl[i], br[i], u), mix(tl[i], tr[i], u), v);
        [at(0), at(1), at(2) + up * swell(u, v)]
    };
    // Its way out there, towards the viewer.
    let out = |u: f64, v: f64| -> V3 {
        const NEAR: f64 = 0.02;
        let along = |from: V3, to: V3| [to[0] - from[0], to[1] - from[1], to[2] - from[2]];
        let a = along(place((u - NEAR).max(0.0), v), place((u + NEAR).min(1.0), v));
        let c = along(place(u, (v - NEAR).max(0.0)), place(u, (v + NEAR).min(1.0)));
        let n = [a[1] * c[2] - a[2] * c[1], a[2] * c[0] - a[0] * c[2], a[0] * c[1] - a[1] * c[0]];
        let size = length(n).max(1e-12) * if n[2] < 0.0 { -1.0 } else { 1.0 };
        n.map(|x| x / size)
    };
    let [wide, tall] = PILLOW;
    let (across, upward) = (|i: usize| i as f64 / wide as f64, |j: usize| j as f64 / tall as f64);
    for i in 0..wide {
        for j in 0..tall {
            let four = [(across(i), upward(j)), (across(i + 1), upward(j)), (across(i + 1), upward(j + 1)), (across(i), upward(j + 1))];
            b.plate_each(&four.map(|(u, v)| place(u, v)), &four.map(|(u, v)| out(u, v)), stone, part::STONE, 0.0);
        }
    }
}

/// How far round a cut of the frame's plain edge is (degrees) once over the rounding behind it, where the gate's outer side begins.
pub fn past_edge(a0: f64, a1: f64) -> f64 {
    a1 + ((a1 - a0) * 0.0035) / (BAND.outer - 0.0015 - BAND.leaves[1])
}

const TOP: f64 = BAND.outer - 0.0015;
const FROM: f64 = CORNER_CUT_TO * DEG;
fn place(r: f64, a: f64) -> V3 {
    raised(r, a, frame_at(r))
}
/// The frame's corner by the chevron, cut straight: how far out it is, so far round.
fn corner(a: f64) -> f64 {
    TOP.min(CORNER_CUT_Y / cos(a))
}

/// The frame's bands beside a chevron.
pub fn frame(b: &mut Build, side: f64) {
    let [l0, l1] = BAND.leaves;
    // Its plain edge's way out, at an angle.
    let (falls, wide) = (frame_at(TOP) - frame_at(l1), TOP - l1);
    let size = length([falls, wide]);
    let out = |a: f64| -> V3 { [(-falls * sin(a)) / size, (-falls * cos(a)) / size, wide / size] };
    // Its bands: a plain edge, the comb's, a plain one; (the cut leans: what a band leaves beside it).
    b.band_as([l1, frame_at(l1)], [TOP, frame_at(TOP)], sided(side, FROM, HALF), stone::EDGE, part::FRAME, side);
    for [r0, r1, stone] in [[l0, l1, stone::FRAME], [STEP_AT, l0, stone::EDGE]] {
        b.band_as([r0, frame_at(r0)], [r1, frame_at(r1)], sided(side, cut_angle(r1), HALF), stone, part::FRAME, side);
        b.face_as(&[place(r0, side * cut_angle(r0)), place(r0, side * cut_angle(r1)), place(r1, side * cut_angle(r1))], stone, part::FRAME, side, [0.0, 0.0, 1.0]);
    }
    // (Its corner by the chevron, cut straight.)
    let (first, last) = (cut_angle(l1), atan2(CUT[0][0], CUT[0][1]));
    b.plate(&[place(l1, side * first), place(corner(last), side * last), place(l1, side * last)], out(side * last), stone::EDGE, part::FRAME, side);
    // (Behind it, its edge leans away, as far as where the round one begins.)
    let round0 = raised(BAND.outer + 0.002, side * FROM, RISE.edge - 0.003);
    let over = |[x, y, z]: V3| -> V3 { [x, y + 0.0035, z - 0.003] };
    for i in 0..3 {
        let (a0, a1) = (side * mix(last, FROM, f64::from(i) / 3.0), side * mix(last, FROM, f64::from(i + 1) / 3.0));
        let (c0, c1) = (place(corner(a0), a0), place(corner(a1), a1));
        b.plate_each(&[place(l1, a0), c0, c1, place(l1, a1)], &[out(a0), out(a0), out(a1), out(a1)], stone::EDGE, part::FRAME, side);
        b.face_as(&[c0, c1, if i == 2 { round0 } else { over(c1) }, over(c0)], stone::EDGE, part::STONE, 0.0, [0.0, 1.0, 1.0]);
    }
    // Its outer edge, rounded in two; past it, further back, the maze that goes right round, seen on end; what is behind the cut corner, dark.
    b.band([TOP, frame_at(TOP)], [BAND.outer + 0.002, RISE.edge - 0.003], sided(side, FROM, HALF), stone::EDGE);
    b.band([BAND.outer + 0.002, RISE.edge - 0.003], [BAND.outer + 0.004, RISE.edge - 0.011], sided(side, FROM, HALF), stone::EDGE);
    b.band([BAND.outer, COLLAR.wide - 0.0002], [COLLAR.floor - 0.0002, COLLAR.wide - 0.0002], sided(side, COLLAR.from / COLLAR.floor, HALF), stone::COLLAR_FLOOR);
    b.face(&[[0.05 * side, 0.98, 0.044], [0.2 * side, 0.965, 0.044], [0.2 * side, 0.992, 0.044], [0.05 * side, 1.001, 0.044]], stone::DEEP);
    // The grooves round the comb and over the scales, each with its lit edge.
    let mut round = |r: f64, half: f64, light: f64, fine: f64| b.arc(r, sided(side, cut_angle(r), HALF), frame_at(r.max(STEP_AT)), half, light, fine);
    for r in [l0, l1, STEP_AT + 0.0004] {
        round(r, 0.0006, 0.42, 0.0);
        round(r, 0.00045, LIT + 1.3, 0.4);
    }
    comb(b, side);
    cuts(b, side);
}

/// The screws in the frame's edge, the holes in its plain band, the straight cuts.
fn cuts(b: &mut Build, side: f64) {
    let [l0, l1] = BAND.leaves;
    for a in if side > 0.0 { SCREWS_AFTER } else { SCREWS_BEFORE } {
        let c = scaled(polar(SCREWS_AT, a * DEG), side);
        for (r, steps, half, fine) in [(0.0043, 14, 0.0006, 0.3), (0.0021, 10, 0.0006, 0.5)] {
            let round: Vec<V3> = ring(c, r, steps).into_iter().map(|q| laid(q, &frame_at, 0.0003)).collect();
            b.groove(&round, -half, 0.42, fine, 1.3);
        }
    }
    for a in if side > 0.0 { [6.2, 12.6] } else { [11.2, 17.4] } {
        let round: Vec<V3> = ring(scaled(polar(0.933, a * DEG), side), 0.0007, 6).into_iter().map(|q| laid(q, &frame_at, 0.0)).collect();
        b.line(&round, 0.0007, 0.35, 0.5);
    }
    for [a0, a1] in FRAME_CUTS_BAND {
        if a0 * side > 0.0 {
            b.groove(&straight(polar(STEP_AT + 0.0004, a0 * DEG), polar(l0, a1 * DEG), &frame_at), -0.00045, 0.5, 0.2, 1.25);
        }
    }
    // (Those of its edge, on over what leans away behind it.)
    for [a0, a1] in FRAME_CUTS_EDGE {
        if a0 * side < 0.0 {
            continue;
        }
        let r = corner(a1 * DEG);
        let (p, q) = (polar(l1, a0 * DEG), polar(r, a1 * DEG));
        let (x, y) = (q[0] + (0.0035 * (q[0] - p[0])) / (q[1] - p[1]), q[1] + 0.0035);
        let mut points = straight(p, q, &frame_at);
        points.push(if r < TOP { [x, y, frame_at(r) - 0.0028] } else { raised(BAND.outer + 0.0023, past_edge(a0, a1) * DEG, RISE.edge - 0.003) });
        b.groove(&points, -0.00045, 0.5, 0.2, 1.25);
    }
}

/// The slope from the frame down to the symbols: a step, its scales, its lip, the wall under it.
pub fn scales(b: &mut Build, side: f64) {
    let [s0, s1] = BAND.scales;
    // (The cut leans: what a band leaves beside it.)
    let mut band = |at0: V2, at1: V2, stone: f64, part: f64| {
        let (a0, a1) = (side * cut_angle(at0[0]), side * cut_angle(at1[0]));
        b.band_as(at0, at1, sided(side, cut_angle(at1[0]), HALF), stone, part, 0.0);
        if at1[0] - at0[0] > 0.0002 {
            b.face_as(&[raised(at0[0], a0, at0[1]), raised(at0[0], a1, at0[1]), raised(at1[0], a1, at1[1])], stone, part, 0.0, [0.0, 0.0, 1.0]);
        }
    };
    band([s1, slope_at(s1)], [STEP_AT, frame_at(STEP_AT)], stone::RIDGE, part::STONE);
    band([s0, slope_at(s0) - 0.0012], [s1, slope_at(s1) - 0.0012], stone::DEEP, part::STONE);
    band([BAND.lip, RISE.lip], [s0, slope_at(s0)], stone::RIDGE, part::STONE);
    band([BAND.lip, ring_at(BAND.lip) - 0.002], [BAND.lip, RISE.lip], stone::WALL, part::WALL);
    // (One scale halfway to the next chevron, whole; the last, cut off beside the maze.)
    for i in if side > 0.0 { 0 } else { 1 }..8 {
        let a = side * (20.0 - f64::from(i) * STEP_SCALES);
        let at = |r: f64, way: f64| -> V3 {
            let angle = (a + way * (STEP_SCALES / 2.0 - 0.13)) * DEG;
            raised(r, side * (side * angle).max(cut_angle(r) + 0.0008), slope_at(r))
        };
        pillow(b, [at(s1 - 0.0004, -1.0), at(s1 - 0.0004, 1.0), at(s0 + 0.0004, 1.0), at(s0 + 0.0004, -1.0)], 0.0042, stone::RIDGE);
        // The rib past it, between two grooves (the middle one's is the next ninth's).
        if i == 0 {
            continue;
        }
        let rib = (a + side * (STEP_SCALES / 2.0)) * DEG;
        for (off, half, light) in [(-0.0012, 0.0004, 0.5), (0.0012, 0.0004, 0.5), (0.0, 0.0006, 1.4)] {
            b.line(&[laid(polar(s0, rib + off), &slope_at, 0.0012), laid(polar(s1, rib + off), &slope_at, 0.0012)], half, light, 0.0);
        }
    }
}

/// A place of the comb, across an arch and up it, for the arch at `a` degrees.
fn arch_at(a: f64, [across, up]: V2) -> V2 {
    let [l0, l1] = BAND.leaves;
    polar(mix(l0 + 0.0008, l1 - 0.0008, up), (a + across * STEP_ARCHES) * DEG)
}
/// A groove of the comb through places of an arch: beside the frame's cut, as much of each piece as it leaves.
fn arch_groove(b: &mut Build, a: f64, whole: bool, points: &[V2], [half, light, fine]: [f64; 3]) {
    let there = |[x, y]: V2| whole || atan2(x.abs(), y) > cut_angle(length([x, y])) + 0.0003;
    let places: Vec<V2> = points.iter().map(|q| arch_at(a, *q)).collect();
    for k in 1..places.len() {
        let mut ends = [places[k - 1], places[k]];
        let kept = ends.map(there);
        if !kept[0] && !kept[1] {
            continue;
        }
        if kept[0] != kept[1] {
            let (mut inside, mut outside) = if kept[0] { (ends[0], ends[1]) } else { (ends[1], ends[0]) };
            for _ in 0..10 {
                let between = [(inside[0] + outside[0]) / 2.0, (inside[1] + outside[1]) / 2.0];
                if there(between) {
                    inside = between;
                } else {
                    outside = between;
                }
            }
            ends[usize::from(kept[0])] = inside;
        }
        b.groove(&ends.map(|q| laid(q, &frame_at, 0.0002)), half, light, fine, 1.3);
    }
}
/// The comb: a bar between two arches, one down to each arch's top and on to the little one's inside it; each a groove with its lit edge.
fn comb(b: &mut Build, side: f64) {
    const OUTER: [V2; 7] = [[0.452, 0.0], [0.442, 0.16], [0.405, 0.34], [0.325, 0.49], [0.2, 0.6], [0.085, 0.665], [0.0, 0.69]];
    const INNER: [V2; 5] = [[0.3, 0.0], [0.288, 0.11], [0.225, 0.22], [0.11, 0.295], [0.0, 0.315]];
    for i in if side > 0.0 { 0 } else { 1 }..14 {
        let a = side * (20.0 - f64::from(i) * STEP_ARCHES);
        let whole = i < 12;
        for s in [-1.0, 1.0] {
            arch_groove(b, a, whole, &OUTER.map(|[x, y]| [s * x, y]), [-0.00058, 0.4, 0.0]);
            arch_groove(b, a, whole, &INNER.map(|[x, y]| [s * x, y]), [-0.00052, 0.44, 0.3]);
        }
        for x in [0.0, 0.5] {
            arch_groove(b, a, whole, &[[x, 1.0], [x, if x != 0.0 { 0.0 } else { 0.315 }]], [0.00055, 0.4, 0.0]);
        }
    }
}

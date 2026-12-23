//! Small plants looked at up close and shaped anew (`super::shapes`): a glasswort's jointed branches, a papyrus's bursts of threads, a cotton grass's
//! hung white tufts, a reed leafy to its top, a cattail's fans of straps and brown clubs, a rush's bare
//! stems with their flowers on one side.
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use base::sums::{cos, sin};

use super::Herb;
use super::shapes::{foot, mesh, stem, stream, tone};
use super::super::parts::{card, limb, turned};
use crate::flora::{Level, Mesh, Uv, V3, add, cross, mat, mix, mul, sub, unit};
use crate::mesh::mat::{HEAD, WHORL};

const UP: V3 = [0.0, 1.0, 0.0];

/// A round stem through places, each with its own radius.
fn beaded(m: &mut Mesh, rings: &[(V3, f64)], sides: usize, (col, its): (V3, f64)) {
    let last = rings.len() - 1;
    let ring = |i: usize| -> Vec<(V3, V3, Uv)> {
        let way = unit(sub(rings[(i + 1).min(last)].0, rings[i.saturating_sub(1)].0));
        let u = unit(cross(way, if way[0].abs() > 0.9 { UP } else { [1.0, 0.0, 0.0] }));
        let v = cross(u, way);
        (0..=sides)
            .map(|s| {
                let t = s as f64 / sides as f64;
                let out = add(mul(u, cos(t * TAU)), mul(v, sin(t * TAU)));
                (add(rings[i].0, mul(out, rings[i].1)), out, [t, i as f64 / last as f64])
            })
            .collect()
    };
    let mut from = ring(0);
    for i in 1..=last {
        let to = ring(i);
        for s in 0..sides {
            let (a, b, c, d) = (from[s], from[s + 1], to[s + 1], to[s]);
            if i == last {
                m.tri([a.0, d.0, b.0], [a.2, d.2, b.2], col, its, Some([a.1, d.1, b.1]), None);
            } else {
                m.quad([a.0, d.0, c.0, b.0], [a.2, d.2, c.2, b.2], col, its, Some([a.1, d.1, c.1, b.1]));
            }
        }
        from = to;
    }
}
/// A jointed stem's rings: each joint widest at its top, the next standing in it, the last ending blunt.
fn joints(at: impl Fn(f64) -> V3, r: f64, n: u32) -> Vec<(V3, f64)> {
    let mut rings = Vec::with_capacity(2 * n as usize + 1);
    for j in 0..n {
        let (t, long) = (f64::from(j) / f64::from(n), 1.0 / f64::from(n));
        let thin = 1.0 - 0.3 * t;
        rings.push((at(t), 0.62 * r * thin));
        rings.push((at(t + 0.86 * long), r * thin));
    }
    rings.push((at(1.0), 0.0));
    rings
}
/// Glassworts: a jointed stem, its branches in pairs from its joints, each pair across the last, rising beside it.
pub(super) fn glassworts(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    for i in 0..k.many {
        let at = foot(k, &mut r, i);
        let d: [f64; 5] = core::array::from_fn(|_| r.share());
        if mid && i % 2 == 1 {
            continue;
        }
        let high = k.high * (0.66 + 0.34 * d[0]);
        let thick = k.slim * k.high * (0.85 + 0.3 * d[1]);
        let top = add(at, [0.14 * (d[2] - 0.5) * high, high, 0.14 * (d[3] - 0.5) * high]);
        let look = (tone(k, d[4]), l.own(mat::BEAD));
        beaded(&mut m, &joints(|t| mix(at, top, t), thick, k.leaves), if mid { 3 } else { 4 }, look);
        for pair in 0..3u32 {
            let from = mix(at, top, (f64::from(pair) + 0.86) / f64::from(k.leaves));
            for s in 0..2u32 {
                let a = d[1] * TAU + f64::from(pair) * FRAC_PI_2 + f64::from(s) * PI;
                let (out, long) = ([cos(a), 0.0, sin(a)], high * (0.46 - 0.09 * f64::from(pair)) * (0.85 + 0.3 * d[(pair + s) as usize]));
                // (Out from its joint, then up beside its stem.)
                let along = |t: f64| add(from, mul(add(mul(out, 0.62 * t * (1.0 - 0.42 * t)), mul(UP, t * (0.55 + 0.35 * t))), long));
                beaded(&mut m, &joints(along, 0.78 * thick, if mid { 1 } else { 2 }), 3, look);
            }
        }
    }
    m
}
/// Papyrus: bare stems, a round burst of threads on each: whorls stood on edge through its top, one more laid over them.
pub(super) fn papyrus(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    for i in 0..k.many {
        let at = foot(k, &mut r, i);
        let d: [f64; 5] = core::array::from_fn(|_| r.share());
        if mid && i % 3 == 2 {
            continue;
        }
        let burst = (0.05 * k.high + 0.08) * (0.8 + 0.4 * d[0]);
        let high = (k.high - burst) * (0.7 + 0.3 * d[1]);
        let (az, lean) = (d[2] * TAU, 0.14 * d[3] * high);
        let top = add(at, [cos(az) * lean, high, sin(az) * lean]);
        stem(&mut m, l, &[at, add(mix(at, top, 0.5), [0.0, 0.02 * high, 0.0]), top], (0.004 + 0.0022 * k.high, 0.003 + 0.0008 * k.high));
        let (own, col) = (l.own(WHORL), tone(k, d[4]));
        let edges = if mid { 2 } else { 4 };
        for j in 0..edges {
            let a = az + PI * f64::from(j) / f64::from(edges);
            let face = [cos(a), 0.0, sin(a)];
            let lit = |p: V3| unit(add(mul(sub(p, top), 1.0 / burst), UP));
            card(&mut m, &[add(top, [0.0, -0.8 * burst, 0.0]), add(top, [0.0, burst, 0.0])], |_| burst, face, col, own, lit);
        }
        let side = [cos(az + 0.4), 0.0, sin(az + 0.4)];
        let rim = |s: f64| add(top, add(mul(side, s * burst), [0.0, 0.3 * burst, 0.0]));
        card(&mut m, &[rim(-1.0), top, rim(1.0)], |_| burst, UP, col, own, |_| UP);
    }
    m
}
/// A cotton grass's tufts on a culm's end: three soft white drops hung round it, one bigger at its middle level.
pub(super) fn cotton(k: &Herb, (m, l): (&mut Mesh, &mut Level), top: V3, (az, of): (f64, f64)) {
    let own = l.own(HEAD);
    let (n, size) = if l.mid { (1, 1.35 * k.head[0]) } else { (3, k.head[0] * (0.8 + 0.4 * of)) };
    for j in 0..n {
        let a = az + TAU * f64::from(j) / f64::from(n);
        let (out, across) = ([cos(a), 0.0, sin(a)], [-sin(a), 0.0, cos(a)]);
        let hung = [add(top, [0.0, 0.12 * size, 0.0]), add(top, add(mul(out, 0.5 * size), [0.0, -0.88 * size, 0.0]))];
        for face in [out, across] {
            card(m, &hung, |_| 0.38 * size, face, [1.0; 3], own, |_| unit(add(out, UP)));
        }
    }
}
/// A cattail's club, ripe; its skin a mushroom's, the one that keeps its corners' colour and is cut by no shape.
const CLUB: V3 = [0.3, 0.17, 0.09];
/// Reeds: straight stems, a long leaf from each joint nearly to the top, on two sides of it in turn, all blown round to one side of the clump; a plume
/// nodding the same way.
pub(super) fn reeds(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    let blown = r.share() * TAU;
    let lee = [cos(blown), 0.0, sin(blown)];
    for i in 0..k.many {
        let at = foot(k, &mut r, i);
        let d: [f64; 5] = core::array::from_fn(|_| r.share());
        if mid && i % 2 == 1 {
            continue;
        }
        let high = (k.high - 0.8 * k.head[0]) * (0.7 + 0.3 * d[0]);
        let top = add(at, add(mul(lee, high * (0.02 + 0.07 * d[1])), [0.05 * (d[2] - 0.5) * high, high, 0.05 * (d[3] - 0.5) * high]));
        // (Half its canes at the middle level, which a bed is drawn by: those left, stouter and their leaves broader, cover as much.)
        let fuller = if mid { 1.8 } else { 1.0 };
        let thick = fuller * (0.003 + 0.0011 * k.high);
        let way: &[V3] = if mid { &[at, top] } else { &[at, add(mix(at, top, 0.5), mul(lee, -0.012 * high)), top] };
        stem(&mut m, l, way, (thick, 0.45 * thick));
        for j in 0..k.leaves {
            let t = 0.2 + 0.74 * (f64::from(j) + 0.4 * d[(j % 5) as usize]) / f64::from(k.leaves);
            let a = d[4] * TAU + PI * f64::from(j);
            let out = unit(add(mul([cos(a), 0.0, sin(a)], 0.7), lee));
            // (Longest halfway up; out of its joint steeply, then over.)
            let long = k.leaf * k.high * (0.62 + 0.5 * sin(PI * t));
            let from = mix(at, top, t);
            let bend = add(from, add(mul(out, 0.36 * long), [0.0, 0.32 * long, 0.0]));
            let tip = add(bend, add(mul(out, 0.5 * long), [0.0, -0.08 * long, 0.0]));
            // (Banked to one side or the other, as a blade twists: laid flat, all those at the eye's height would be seen by their edges alone.)
            let bank = (0.55 + 0.5 * d[((j + 1) % 5) as usize]) * if j / 2 % 2 == 0 { 1.0 } else { -1.0 };
            let (own, face) = (l.own(mat::BLADE), unit(add(add(mul(UP, 0.55), mul(out, -0.35)), mul([-out[2], 0.0, out[0]], bank))));
            card(&mut m, &[from, bend, tip], |u| fuller * (0.007 + 0.0035 * k.high) * (1.0 - 0.8 * u * u), face, tone(k, d[((j + 2) % 5) as usize]), own, |_| unit(add(out, UP)));
        }
        plume(&mut m, l, (top, lee), k.head[0] * (0.8 + 0.3 * d[2]), 0.2);
    }
    m
}
/// A plume on a stem's end, two cards across each other, nodding to the lee: seen while the year has it.
fn plume(m: &mut Mesh, l: &mut Level, (top, lee): (V3, V3), long: f64, wide: f64) {
    let own = l.own(mat::SPIKE);
    let along = [top, add(top, add(mul(lee, 0.12 * long), [0.0, 0.52 * long, 0.0])), add(top, add(mul(lee, 0.42 * long), [0.0, 0.94 * long, 0.0]))];
    let across = [-lee[2], 0.0, lee[0]];
    for (n, face) in [across, lee].into_iter().enumerate() {
        if l.mid && n == 1 {
            break;
        }
        card(m, &along, |_| long * wide, face, [1.0; 3], own, |_| unit(add(lee, UP)));
    }
}
/// Cattails: shoots, each a flat fan of straps standing from one foot, their tips bent over; from two in three a stalk, its brown club, the bare spike
/// its flowers of the other sort leave over it.
pub(super) fn cattails(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    for i in 0..k.many.div_ceil(2) {
        let at = foot(k, &mut r, i);
        let d: [f64; 6] = core::array::from_fn(|_| r.share());
        let (high, az) = (k.high * (0.76 + 0.24 * d[0]), d[1] * TAU);
        let (fan, flat) = ([cos(az), 0.0, sin(az)], [-sin(az), 0.0, cos(az)]);
        let many = if mid { 5 } else { 7 };
        for j in 0..many {
            // (Its outer straps the shorter, the more bent.)
            let side = 2.0 * f64::from(j) / f64::from(many - 1) - 1.0;
            let own = d[(j % 6) as usize];
            let long = high * (0.98 - 0.26 * side.abs()) * (0.88 + 0.12 * own);
            let turn = 0.05 * (own - 0.5) * long;
            let from = add(at, mul(fan, 0.02 * side));
            let up = |t: f64, bent: f64| add(from, add(mul(fan, side * long * (0.1 * t + 0.16 * bent)), add(mul(flat, turn * t), [0.0, long * (t - 0.3 * bent), 0.0])));
            let bent = (0.25 + 0.75 * own) * (0.35 + 0.65 * side.abs());
            let pts = if mid { vec![from, up(0.7, 0.0), up(1.0, bent)] } else { vec![from, up(0.45, 0.0), up(0.78, 0.2 * bent), up(1.0, bent)] };
            let leaf = l.own(mat::BLADE);
            card(&mut m, &pts, |u| (0.006 + 0.0035 * k.high) * (1.0 - 0.75 * u * u * u), flat, tone(k, d[((j + 3) % 6) as usize]), leaf, |_| unit(add(add(mul(fan, side), mul(flat, 0.6)), UP)));
        }
        if i % 3 == 2 {
            continue;
        }
        let (size, wide) = (k.head[0] * (0.8 + 0.2 * d[2]), 0.0105 + 0.002 * k.high);
        let top = add(at, [0.06 * (d[3] - 0.5) * high, k.high * (0.8 + 0.2 * d[4]) - 1.5 * size, 0.06 * (d[5] - 0.5) * high]);
        stem(&mut m, l, &[at, top], (0.0055, 0.004));
        let club = [[0.004, 0.0], [wide, 0.07 * size], [1.06 * wide, 0.5 * size], [wide, 0.92 * size], [0.004, size]];
        turned(&mut m, top, &club, if mid { 5 } else { 8 }, CLUB, mat::FUNGUS, (0.0, 1.0));
        limb(&mut m, &[add(top, [0.0, size, 0.0]), add(top, [0.0, 1.5 * size, 0.0])], (0.0035, 0.0012), 3, mat::SMOOTH_BARK);
    }
    m
}
/// Rushes: bare round stems, pointed; on every other its flowers in a bunch, out of its side a little under its tip.
pub(super) fn rushes(k: &Herb, l: &mut Level) -> Mesh {
    let mid = l.mid;
    let (mut m, mut r) = (mesh(k), stream(k));
    for i in 0..k.many {
        let at = foot(k, &mut r, i);
        let d: [f64; 5] = core::array::from_fn(|_| r.share());
        if mid && i % 3 == 2 {
            continue;
        }
        let (high, az) = (k.high * (0.7 + 0.3 * d[0]), d[1] * TAU);
        let out = [cos(az), 0.0, sin(az)];
        let along = |t: f64| add(at, add(mul(out, 0.11 * d[2] * high * t * t), [0.0, high * t, 0.0]));
        let way: Vec<V3> = if mid { vec![at, along(1.0)] } else { vec![at, along(0.55), along(1.0)] };
        stem(&mut m, l, &way, (0.0035 + 0.0013 * k.high, 0.0014));
        if i % 2 == 1 {
            continue;
        }
        let (from, own, size) = (along(0.88), l.own(mat::SPIKE), k.head[0] * (0.75 + 0.35 * d[3]));
        for j in 0..if mid { 2 } else { 3 } {
            let a = az + TAU * f64::from(j) / if mid { 2.0 } else { 3.0 };
            let bunch = unit([0.75 * cos(a) + 0.4 * out[0], 0.7, 0.75 * sin(a) + 0.4 * out[2]]);
            let face = unit(cross(bunch, [-sin(a), 0.0, cos(a)]));
            card(&mut m, &[from, add(from, mul(bunch, size))], |_| 0.4 * size, face, [1.0; 3], own, |_| bunch);
        }
    }
    m
}

//! Small plants looked at up close and shaped anew (`super::shapes`): a glasswort's jointed branches, a papyrus's bursts of threads, a cotton grass's
//! hung white tufts.
use std::f64::consts::{FRAC_PI_2, PI, TAU};

use base::sums::{cos, sin};

use super::Herb;
use super::shapes::{foot, mesh, stem, stream, tone};
use super::super::parts::card;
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

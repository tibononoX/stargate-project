//! Where a cave comes out of the land (docs/rust-plan/27-caves.md, C4 and C12): its walls end on the land (`ended`), and what of the land lies within that line is the
//! hole's lid (`lid`): whoever looks in by it meets rock, wherever from. By its floor earth is spilt from there over the grass (`spilt`).
use base::sums::length;
use forms::caves::mesh::{Corner, Mesh};
use forms::caves::nets::Net;
use base::quick::QuickMap;

use crate::map::ways::V3;

/// The lid follows the land each so far, m.
const APART: f64 = 0.7;
/// Its floor is what looks up as much, there.
const LEVEL: f64 = 0.6;
/// By its floor that is earth, trodden out over the grass so far, m, and told from its walls by these (`Corner`'s land over it): at the lid's edge, at its end.
const SPILT: f64 = 0.6;
const SPILLS: [f32; 2] = [-100.0, -101.0];
/// So much of the way out it has come down to the land.
const DOWN: f32 = 0.2;
/// How much of the sky that by its floor sees at least: it stands on the land.
const IN_THE_OPEN: f64 = 0.9;

/// The walls of a cave under the land: its corners, each with how much land lies over it, m; its triangles; and the line where they come out of it.
#[derive(Default)]
pub(super) struct Ended {
    pub corners: Vec<Corner>,
    pub over: Vec<f32>,
    pub faces: Vec<[u32; 3]>,
    pub rim: Vec<Side>,
}
/// A stretch of that line: its ends, the hole on its left; whether it is its floor's.
pub(super) struct Side {
    pub ends: [V3; 2],
    pub floor: bool,
}
/// Of a net's walls, by how much land lies over each of its corners, what is under the land.
pub(super) fn ended(net: &Net, over: &[f32]) -> Ended {
    let mut all = Ended::default();
    let mut kept: QuickMap<[u32; 2], u32> = QuickMap::default();
    for f in &net.faces {
        // (Each of its corners under the land, and where its sides cross it.)
        let mut left = Vec::with_capacity(4);
        let mut on = Vec::with_capacity(2);
        for k in 0..3 {
            let (a, b) = (f[k], f[(k + 1) % 3]);
            let mut put = |a: u32, b: u32| *kept.entry([a.min(b), a.max(b)]).or_insert_with(|| {
                let (c, land) = between(net, over, [a, b]);
                all.corners.push(c);
                all.over.push(land);
                all.corners.len() as u32 - 1
            });
            if over[a as usize] > 0.0 {
                left.push(put(a, a));
            }
            if (over[a as usize] > 0.0) != (over[b as usize] > 0.0) {
                on.push(put(a, b));
                left.extend(on.last());
            }
        }
        all.faces.extend((2..left.len()).map(|k| [left[0], left[k - 1], left[k]]));
        if let [a, b] = on[..] {
            let at = |k: u32| all.corners[k as usize].at.map(f64::from);
            let [p, q, r] = f.map(|k| net.corners[k as usize].at.map(f64::from));
            let (u, v): (V3, V3) = (core::array::from_fn(|k| q[k] - p[k]), core::array::from_fn(|k| r[k] - p[k]));
            let out = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let (a, b) = (at(a), at(b));
            let (dx, dz) = (b[0] - a[0], b[2] - a[2]);
            let within = left.iter().map(|c| at(*c)).map(|c| (c[2] - a[2]) * dx - (c[0] - a[0]) * dz).sum::<f64>();
            all.rim.push(Side { ends: if within < 0.0 { [a, b] } else { [b, a] }, floor: out[1] > LEVEL * length(out) });
        }
    }
    all
}
/// A corner of its (both the same), or where the land lies between two: the same whichever comes first, and for any two that stand where they do.
fn between(net: &Net, over: &[f32], ends: [u32; 2]) -> (Corner, f32) {
    let [mut a, mut b] = ends.map(|k| (net.corners[k as usize], over[k as usize]));
    if ends[0] == ends[1] {
        return a;
    }
    if a.0.at.map(f32::to_bits) > b.0.at.map(f32::to_bits) {
        core::mem::swap(&mut a, &mut b);
    }
    let t = f64::from(a.1) / (f64::from(a.1) - f64::from(b.1));
    let of = |a: [f32; 3], b: [f32; 3]| core::array::from_fn(|k| (f64::from(a[k]) + (f64::from(b[k]) - f64::from(a[k])) * t) as f32);
    (Corner { at: of(a.0.at, b.0.at), out: of(a.0.out, b.0.out) }, 0.0)
}

/// The land within that line (`land`: how high it lies at places): its corners, its triangles. Cut in strips at each end of a stretch, so that none has a corner by
/// another's side: each line between two strips has its corners once for both.
pub(super) fn lid(rim: &[Side], land: impl Fn(&[[f64; 2]]) -> Vec<f64>) -> (Vec<[f32; 3]>, Vec<[u32; 3]>) {
    let mut lines: Vec<f64> = rim.iter().map(|s| s.ends[0][2]).chain(rim.iter().map(|s| s.ends[1][2])).collect();
    let Some((low, high)) = lines.iter().copied().map(|z| (z, z)).reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))) else { return Default::default() };
    lines.extend(((low / APART).ceil() as i64..=(high / APART).floor() as i64).map(|k| k as f64 * APART));
    lines.sort_by(f64::total_cmp);
    lines.dedup();
    // Each strip's stretches by turns from its one side to its other: where each comes to its two lines.
    let strips: Vec<Vec<[[V3; 2]; 2]>> = lines.windows(2).map(|z| {
        let mut all: Vec<[V3; 2]> = rim.iter().filter_map(|s| crossing(&s.ends, [z[0], z[1]])).collect();
        all.sort_by(|a, b| (a[0][0] + a[1][0]).total_cmp(&(b[0][0] + b[1][0])));
        all.chunks_exact(2).map(|c| [c[0], c[1]]).collect()
    }).collect();
    // Each line's corners: its stretches', and the land between.
    let mut on: Vec<Vec<V3>> = vec![Vec::new(); lines.len()];
    for (n, strip) in strips.iter().enumerate() {
        for ([a, b], k) in strip.iter().flat_map(|s| [(s, 0), (s, 1)]) {
            let (a, b) = (a[k], b[k]);
            on[n + k].extend([a, b]);
            let between = ((a[0] / APART).floor() as i64 + 1..).map(|k| k as f64 * APART).take_while(|x| *x < b[0]);
            on[n + k].extend(between.map(|x| [x, f64::NAN, a[2]]));
        }
    }
    let (mut corners, mut firsts) = (Vec::new(), Vec::new());
    for line in &mut on {
        line.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].is_nan().cmp(&b[1].is_nan())));
        line.dedup_by(|b, a| a[0] == b[0]);
        firsts.push(corners.len());
        corners.append(&mut line.clone());
    }
    let asked: Vec<usize> = (0..corners.len()).filter(|k| corners[*k][1].is_nan()).collect();
    for (k, high) in asked.iter().zip(land(&asked.iter().map(|k| [corners[*k][0], corners[*k][2]]).collect::<Vec<_>>())) {
        corners[*k][1] = high;
    }
    let mut faces = Vec::new();
    for (n, strip) in strips.iter().enumerate() {
        for [a, b] in strip {
            // (Along its two lines side by side, from one stretch to the other.)
            let [near, far] = [0, 1].map(|k| {
                let line = &on[n + k];
                (firsts[n + k] + line.partition_point(|c| c[0] < a[k][0]), firsts[n + k] + line.partition_point(|c| c[0] <= b[k][0]) - 1)
            });
            let (mut p, mut q) = (near.0, far.0);
            while p < near.1 || q < far.1 {
                let along = q >= far.1 || (p < near.1 && corners[p + 1][0] <= corners[q + 1][0]);
                let next = if along { p + 1 } else { q + 1 };
                faces.push([p, q, next].map(|k| k as u32));
                if along { p += 1 } else { q += 1 }
            }
        }
    }
    (corners.iter().map(|c| c.map(|c| c as f32)).collect(), faces)
}
/// Where a stretch comes to two lines, if it goes from one to the other.
fn crossing([a, b]: &[V3; 2], [from, to]: [f64; 2]) -> Option<[V3; 2]> {
    let (a, b) = if a[2] <= b[2] { (a, b) } else { (b, a) };
    (a[2] <= from && b[2] >= to).then(|| [from, to].map(|z| {
        if z == a[2] {
            return *a;
        }
        if z == b[2] {
            return *b;
        }
        let t = (z - a[2]) / (b[2] - a[2]);
        [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, z]
    }))
}

/// The earth along the edge of the lid, from its floor out over the land and down to it: added to its walls. As one with its floor, or it was a kerb in the grass, or planks.
pub(super) fn spilt(rim: &[Side], land: impl Fn([f64; 2]) -> f64, (mesh, sky, over): (&mut Mesh, &mut Vec<f32>, &mut Vec<f32>)) {
    // (Each of its corners once, going out the way between its two stretches.)
    let mut all: Vec<(V3, [f64; 2])> = Vec::new();
    let mut of = |at: V3, out: [f64; 2]| {
        let k = all.iter().position(|c| length([c.0[0] - at[0], c.0[2] - at[2]]) < 1e-3).unwrap_or_else(|| {
            all.push((at, [0.0; 2]));
            all.len() - 1
        });
        all[k].1 = [all[k].1[0] + out[0], all[k].1[1] + out[1]];
        k
    };
    let mut runs = Vec::new();
    for Side { ends: [a, b], .. } in rim.iter().filter(|s| s.floor) {
        let out = [a[2] - b[2], b[0] - a[0]];
        runs.push([of(*a, out), of(*b, out)]);
    }
    let first = mesh.corners.len() as u32;
    for (at, out) in all {
        let l = length(out).max(1e-9);
        // (Down on the land before it may end: under one that ended higher the sky showed.)
        let off = |far: f64, up: f64| {
            let end = [at[0] + out[0] / l * SPILT * far, at[2] + out[1] / l * SPILT * far];
            [end[0], land(end) + up, end[1]]
        };
        let down = SPILLS[0] + (SPILLS[1] - SPILLS[0]) * DOWN;
        for (at, told) in [(at, SPILLS[0]), (off(f64::from(DOWN), 0.01), down), (off(1.0, -0.03), SPILLS[1])] {
            mesh.corners.push(Corner { at: at.map(|c| c as f32), out: [0.0, 1.0, 0.0] });
            sky.push(IN_THE_OPEN as f32);
            over.push(told);
        }
    }
    for [a, b] in runs {
        let [a, b] = [a, b].map(|k| first + 3 * k as u32);
        mesh.faces.extend([[a, a + 1, b], [b, a + 1, b + 1], [a + 1, a + 2, b + 1], [b + 1, a + 2, b + 2]]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;

    /// A ring of places joined in turn.
    fn ring(many: usize, wide: f64, at: [f64; 2]) -> Vec<Side> {
        let place = |k: usize| {
            let turned = core::f64::consts::TAU * (k % many) as f64 / many as f64;
            [at[0] + wide * turned.cos(), 0.0, at[1] + wide * turned.sin()].map(|c| f64::from(c as f32))
        };
        (0..many).map(|k| Side { ends: [place(k), place(k + 1)], floor: false }).collect()
    }
    /// All within the line and no more, though land stands in its middle; each side of its triangles another's, or the line's.
    #[test]
    fn a_lid_fills_its_line() {
        let mut rim = ring(40, 5.0, [2.0, 9.0]);
        rim.extend(ring(9, 1.3, [3.0, 8.0]));
        rim.extend(ring(24, 2.0, [12.0, 7.5]));
        let area = |many: f64, wide: f64| many / 2.0 * wide * wide * (core::f64::consts::TAU / many).sin();
        let (corners, faces) = lid(&rim, |at| vec![0.0; at.len()]);
        let mut sides: HashMap<[[u32; 3]; 2], i32> = HashMap::new();
        let mut whole = 0.0;
        for f in &faces {
            let [a, b, c] = f.map(|k| corners[k as usize]);
            whole += (f64::from(b[0] - a[0]) * f64::from(c[2] - a[2]) - f64::from(b[2] - a[2]) * f64::from(c[0] - a[0])).abs() / 2.0;
            for (p, q) in [(a, b), (b, c), (c, a)] {
                let (p, q) = (p.map(f32::to_bits), q.map(f32::to_bits));
                *sides.entry([p.min(q), p.max(q)]).or_default() += 1;
            }
        }
        assert!((whole - area(40.0, 5.0) + area(9.0, 1.3) - area(24.0, 2.0)).abs() < 1e-3, "{whole} m²");
        let alone: f64 = sides.iter().filter(|s| *s.1 == 1).map(|([a, b], _)| length(core::array::from_fn::<f64, 3, _>(|k| f64::from(f32::from_bits(a[k]) - f32::from_bits(b[k]))))).sum();
        let round: f64 = rim.iter().map(|s| length(core::array::from_fn::<f64, 3, _>(|k| s.ends[0][k] - s.ends[1][k]))).sum();
        assert!(sides.values().all(|n| *n <= 2) && (alone - round).abs() < 1e-3, "{alone} m of sides alone, its line {round}");
    }
}

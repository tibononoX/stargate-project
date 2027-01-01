//! A cave's walls as a mesh (docs/rust-plan/27-caves.md, C3): rings across it, one after another along its middle, each its floor from wall to wall, up the wall,
//! its roof back, down the other. One sees it from inside.
use base::sums::{length, mix, sin};
use core::f64::consts::FRAC_PI_2;

use super::sheets::{Hollowed, Sheets};
use crate::grow::cross;

/// How far apart its points are, m; near its mouth and at its inner end, along it. A wide one's lie farther apart across, so that there are no more than so many.
const APART: f64 = 0.4;
const FINE: f64 = 0.2;
const COLUMNS: usize = 48;
/// One whose mouth is wider than all of it has more: what its face is broken in is seen close by.
const AT_MOUTH: usize = 64;
/// So far past its mouth's opening they lie as near as at it, m.
const PAST: f64 = 6.0;
/// How many points a wall has between its floor and its roof, where they do not meet.
const WALL: usize = 3;
/// Where a wall is looked for: so far out at a time, in half widths; then in halves, so many times.
const OUT: f64 = 0.02;
const HALVES: usize = 14;
/// Under so much room, m, its roof and its floor are one there.
const MEET: f64 = 0.01;
const TURNS: f64 = 4.0;

/// A corner: where it is in the cave's own places (x to the right, y up from its mouth's floor, z in), and which way its wall looks, into the cave.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Corner {
    pub at: [f32; 3],
    pub out: [f32; 3],
}
/// Three corners a triangle, turned the way one goes round it against the clock, seen from inside. Its corners lie `ring` a ring, its mouth's first: `columns` and one across
/// its floor from its left wall, up its right wall, as many back across its roof, down its left; last of all, one in the middle of its inner end.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mesh {
    pub corners: Vec<Corner>,
    pub faces: Vec<[u32; 3]>,
    pub ring: usize,
    pub columns: usize,
    /// How far along each ring lies, m.
    pub rings: Vec<f64>,
}

/// The first of some walls one meets straight up from a height over a place.
pub fn met_over((corners, faces): (&[Corner], &[[u32; 3]]), [x, z]: [f64; 2], from: f64) -> Option<f64> {
    let met = |f: &[u32; 3]| {
        let [a, b, c] = f.map(|k| corners[k as usize].at.map(f64::from));
        if [a, b, c].iter().all(|p| p[0] < x) || [a, b, c].iter().all(|p| p[0] > x) || [a, b, c].iter().all(|p| p[2] < z) || [a, b, c].iter().all(|p| p[2] > z) {
            return None;
        }
        let by = |p: [f64; 3], q: [f64; 3]| (p[0] - x) * (q[2] - z) - (q[0] - x) * (p[2] - z);
        let [u, v, w] = [by(b, c), by(c, a), by(a, b)];
        let all = u + v + w;
        let within = all.abs() > 1e-9 && [u, v, w].iter().all(|k| k / all >= -1e-9);
        within.then(|| (u * a[1] + v * b[1] + w * c[1]) / all).filter(|y| *y > from)
    };
    faces.iter().filter_map(met).min_by(f64::total_cmp)
}
/// How far to one side (−1, 1) its room goes there, m: to where its floor and its roof meet, or its wall stands.
fn wall(t: &dyn Hollowed, s: f64, side: f64) -> f64 {
    let half = t.wide_at(s);
    let there = |out: f64| t.here([s, side * out * half]).is_some();
    let mut within = 0.0;
    while within < 1.0 && there(within + OUT) {
        within += OUT;
    }
    let mut past = within + OUT;
    for _ in 0..HALVES {
        let mid = (within + past) / 2.0;
        *if there(mid) { &mut within } else { &mut past } = mid;
    }
    side * within * half
}
/// The same at each of its rings, no wall leaving the last ring's by more than `TURNS` times how far off that one is: where its roof all but meets its floor by a wall, what
/// little room there is past that is shut off.
fn walls(t: &dyn Hollowed, rings: &[f64]) -> Vec<[f64; 2]> {
    let mut all: Vec<[f64; 2]> = rings.iter().map(|s| [-1.0, 1.0].map(|side| wall(t, *s, side))).collect();
    let held = |to: [f64; 2], by: [f64; 2], off: f64| [to[0].max(by[0] - TURNS * off), to[1].min(by[1] + TURNS * off)];
    for k in 1..all.len() {
        all[k] = held(all[k], all[k - 1], rings[k] - rings[k - 1]);
    }
    for k in (1..all.len()).rev() {
        all[k - 1] = held(all[k - 1], all[k], rings[k] - rings[k - 1]);
    }
    all
}
/// How far along its rings lie, m, from its mouth to where its roof meets its floor.
fn rings(t: &dyn Hollowed, open: f64) -> Vec<f64> {
    let (first, room) = (-0.95 * t.half_at(0.0), |s: f64| t.here([s, 0.0]).is_some());
    let mut last = t.line().long();
    while last > 0.0 && !room(last) {
        last -= FINE;
    }
    // (As near by a hole in its roof.)
    let holed = |s: f64| t.hole().is_some_and(|h| (s - h.on[0]).abs() < 1.6 * h.wide);
    let mut all = vec![first];
    let mut s = first;
    while s < last {
        s = (s + if s < open + PAST || s > last - PAST || holed(s) { FINE } else { APART }).min(last);
        all.push(s);
    }
    all
}
impl Mesh {
    /// A tube's, its mouth lying open for so many m (its ramp, or till the hill has risen over it).
    pub fn of(t: &dyn Hollowed, open: f64) -> Mesh {
        let columns = ((2.0 * t.widest() / APART) as usize).clamp(12, if t.widest() > 1.5 * t.half() { AT_MOUTH } else { COLUMNS });
        let ring = 2 * (columns + 1) + 2 * WALL;
        let mut mesh = Mesh { ring, columns, ..Mesh::default() };
        let mut round: Vec<[f64; 3]> = Vec::with_capacity(ring);
        let mut places: Vec<[f64; 3]> = Vec::new();
        let rings = rings(t, open);
        for (s, walls) in rings.iter().copied().zip(walls(t, &rings)) {
            round.clear();
            // (Its columns lie nearer to one another by its walls, where its arch comes down steeply.)
            let across = |k: usize| {
                let v = sin(FRAC_PI_2 * (2.0 * k as f64 / columns as f64 - 1.0));
                if v < 0.0 { -v * walls[0] } else { v * walls[1] }
            };
            let told = |k: usize| {
                let right = across(k);
                let h = t.here([s, right]).unwrap_or(Sheets { floor: 0.0, roof: 0.0 });
                let mid = (h.floor + h.roof) / 2.0;
                (right, if h.roof - h.floor < MEET { Sheets { floor: mid, roof: mid } } else { h })
            };
            let up = |from: &mut Vec<[f64; 3]>, right: f64, [a, b]: [f64; 2]| from.extend((1..=WALL).map(|k| [s, right, mix(a, b, k as f64 / (WALL + 1) as f64)]));
            round.extend((0..=columns).map(told).map(|(r, h)| [s, r, h.floor]));
            let (r, h) = told(columns);
            up(&mut round, r, [h.floor, h.roof]);
            round.extend((0..=columns).rev().map(told).map(|(r, h)| [s, r, h.roof]));
            let (r, h) = told(0);
            up(&mut round, r, [h.roof, h.floor]);
            places.extend(round.iter().map(|[s, r, y]| {
                let [x, z] = t.line().place([*s, *r]);
                [x, *y, z]
            }));
        }
        mesh.join(&places);
        mesh.rings = rings;
        mesh
    }
    /// The corner of a ring over the one so many columns across its floor.
    pub fn roof(&self, ring: usize, column: usize) -> usize {
        ring * self.ring + 2 * self.columns + 1 + WALL - column
    }
    /// The rings joined, each corner looking the way its triangles do, the larger the more; its inner end closed by a point in its last ring's middle.
    fn join(&mut self, places: &[[f64; 3]]) {
        let (n, many) = (self.ring, places.len() / self.ring);
        let mut places = places.to_vec();
        let end = &places[(many - 1) * n..];
        let middle: [f64; 3] = core::array::from_fn(|k| end.iter().map(|p| p[k]).sum::<f64>() / n as f64);
        places.push(middle);
        let at = |r: usize, k: usize| r * n + k % n;
        // (Its roof's are cut the way its floor's are, seen from over them: the land over it is, and where it is steep two ways left gaps between them.)
        let roof = self.columns + 1 + WALL..2 * self.columns + 1 + WALL;
        let sides = (0..many - 1).flat_map(|r| {
            let roof = roof.clone();
            (0..n).flat_map(move |k| {
                let [a, b, c, d] = [at(r, k), at(r + 1, k), at(r + 1, k + 1), at(r, k + 1)];
                if roof.contains(&k) { [[a, b, d], [b, c, d]] } else { [[a, b, c], [a, c, d]] }
            })
        });
        let cap = (0..n).map(|k| [at(many - 1, k), places.len() - 1, at(many - 1, k + 1)]);
        let mut out = vec![[0.0f64; 3]; places.len()];
        for f in sides.chain(cap) {
            let [a, b, c] = f.map(|i| places[i]);
            let less = |p: [f64; 3], q: [f64; 3]| -> [f64; 3] { core::array::from_fn(|k| p[k] - q[k]) };
            // (Where its roof comes down to its floor a wall has no height.)
            if a == b || b == c || c == a {
                continue;
            }
            let v = cross(less(b, a), less(c, a));
            for i in f {
                (0..3).for_each(|k| out[i][k] += v[k]);
            }
            self.faces.push(f.map(|i| i as u32));
        }
        self.corners = places.iter().zip(out).map(|(p, v)| {
            let l = length(v);
            let v = if l > 1e-9 { v.map(|c| c / l) } else { [0.0, 1.0, 0.0] };
            Corner { at: p.map(|c| c as f32), out: v.map(|c| c as f32) }
        }).collect();
    }
}

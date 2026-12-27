//! Triangles sampled into columns, and the columns laid as boxes and as tops to stand on (today's `ships/solid.ts` `cellsOf`, `runsAt`,
//! `boxesOf`, `topsOf`).
use super::super::cabin::floor;
use super::super::mesh::STRIDE;
use super::super::relief::{least, most};
use super::{Floor, Solid};
use base::sums::length;
use std::collections::{HashMap, HashSet};

/// How wide a column is, m; how far apart the samples of a triangle are, of it; how wide a gap parts two runs in one column, m.
pub const CELL: f64 = 0.04;
const SPACING: f64 = 0.6;
pub const GAP: f64 = 0.2;
/// A run's ends, rounded out to so much, m: boxes that differ by less are merged.
const ROUND: f64 = 0.02;
/// How much room over the top of something lets one land on it, m; what lies within so much over its floor is the floor's.
const ROOM_OVER: f64 = 1.0;
const ON_FLOOR: f64 = 0.05;

/// Columns over its plan: their corner, how many across and along; each one's runs (`at[k]` to `at[k + 1]`, by twos in `runs`: from, to).
#[derive(Clone, Debug, PartialEq)]
pub struct Cells {
    pub x0: f64,
    pub z0: f64,
    pub nx: usize,
    pub nz: usize,
    pub at: Vec<u32>,
    pub runs: Vec<f32>,
}
/// The heights of a triangle's samples, each put in its column: along its first two edges each by its own length, then its third.
fn sampled(t: &[f32], band: [f64; 2], put: &mut dyn FnMut(f64, f64, f64)) {
    let p = |k: usize| [f64::from(t[k * STRIDE]), f64::from(t[k * STRIDE + 1]), f64::from(t[k * STRIDE + 2])];
    let (a, b, c) = (p(0), p(1), p(2));
    if most([a[1], b[1], c[1]]) < band[0] || least([a[1], b[1], c[1]]) > band[1] {
        return;
    }
    let step = CELL * SPACING;
    let steps = |from: [f64; 3], to: [f64; 3]| most([1.0, (length([to[0] - from[0], to[1] - from[1], to[2] - from[2]]) / step).ceil()]);
    let (nu, nv) = (steps(a, b), steps(a, c));
    for u in 0..=nu as usize {
        for v in 0..=nv as usize {
            let (s, t) = (u as f64 / nu, v as f64 / nv);
            if s + t > 1.0 + 1e-9 {
                break;
            }
            let at = |k: usize| a[k] + (b[k] - a[k]) * s + (c[k] - a[k]) * t;
            put(at(0), at(1), at(2));
        }
    }
    let nw = steps(b, c);
    for w in 1..nw as usize {
        let at = |k: usize| b[k] + ((c[k] - b[k]) * w as f64) / nw;
        put(at(0), at(1), at(2));
    }
}
/// The columns of some triangles (`STRIDE` floats a corner), only what lies within `band` (y, m).
pub fn cells_of(data: &[f32], band: [f64; 2]) -> Cells {
    let (mut x0, mut x1, mut z0, mut z1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for c in data.chunks_exact(STRIDE) {
        let (x, z) = (f64::from(c[0]), f64::from(c[2]));
        (x0, x1, z0, z1) = (least([x0, x]), most([x1, x]), least([z0, z]), most([z1, z]));
    }
    if !(x1 >= x0) {
        return Cells { x0: 0.0, z0: 0.0, nx: 0, nz: 0, at: vec![0], runs: Vec::new() };
    }
    let (nx, nz) = (((x1 - x0) / CELL).floor() as usize + 1, ((z1 - z0) / CELL).floor() as usize + 1);
    let mut heights: Vec<Vec<f64>> = vec![Vec::new(); nx * nz];
    let column = |v: f64, from: f64, n: usize| least([(n - 1) as f64, most([0.0, ((v - from) / CELL).floor()])]) as usize;
    let mut put = |x: f64, y: f64, z: f64| {
        if !(y < band[0] || y > band[1]) {
            heights[column(z, z0, nz) * nx + column(x, x0, nx)].push(y);
        }
    };
    for t in data.chunks_exact(STRIDE * 3) {
        sampled(t, band, &mut put);
    }
    let (mut at, mut runs) = (Vec::with_capacity(nx * nz + 1), Vec::new());
    for h in &mut heights {
        at.push((runs.len() / 2) as u32);
        if h.is_empty() {
            continue;
        }
        h.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let mut from = h[0];
        for i in 1..=h.len() {
            if i == h.len() || h[i] - h[i - 1] > GAP {
                runs.extend([from as f32, h[i - 1] as f32]);
                if i < h.len() {
                    from = h[i];
                }
            }
        }
    }
    at.push((runs.len() / 2) as u32);
    Cells { x0, z0, nx, nz, at, runs }
}
impl Cells {
    /// The runs of the column a place is in (from, to by twos; none outside them).
    pub fn runs_at(&self, x: f64, z: f64) -> &[f32] {
        let (i, j) = (((x - self.x0) / CELL).floor(), ((z - self.z0) / CELL).floor());
        if i < 0.0 || j < 0.0 || i >= self.nx as f64 || j >= self.nz as f64 {
            return &[];
        }
        let k = j as usize * self.nx + i as usize;
        &self.runs[self.at[k] as usize * 2..self.at[k + 1] as usize * 2]
    }
    /// The middle of a column, x and z.
    fn middle(&self, k: usize) -> [f64; 2] {
        [self.x0 + ((k % self.nx) as f64 + 0.5) * CELL, self.z0 + ((k / self.nx) as f64 + 0.5) * CELL]
    }
    fn runs(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        (0..self.nx * self.nz).flat_map(move |k| (self.at[k] as usize..self.at[k + 1] as usize).map(move |r| (k, r)))
    }
}
/// Columns by what they share, in the order each was first met (today's `Map` of `Set`s).
struct Keyed<K> {
    at: HashMap<K, usize>,
    all: Vec<(K, Vec<usize>)>,
}
impl<K: Copy + Eq + std::hash::Hash> Keyed<K> {
    fn new() -> Keyed<K> {
        Keyed { at: HashMap::new(), all: Vec::new() }
    }
    /// (A column comes once for a key: twice only by two runs of its own, one after the other.)
    fn add(&mut self, key: K, k: usize) {
        let n = self.all.len();
        let i = *self.at.entry(key).or_insert(n);
        if i == n {
            self.all.push((key, Vec::new()));
        }
        if self.all[i].1.last() != Some(&k) {
            self.all[i].1.push(k);
        }
    }
}
/// The like columns side by side merged into rectangles, row by row: each its first column across and along, how many across and along.
fn merged(c: &Cells, columns: &[usize]) -> Vec<[usize; 4]> {
    let mut set: HashSet<usize> = columns.iter().copied().collect();
    let mut sorted = columns.to_vec();
    sorted.sort_unstable();
    sorted.dedup();
    let mut out = Vec::new();
    for k in sorted {
        if !set.contains(&k) {
            continue;
        }
        let (i, j) = (k % c.nx, k / c.nx);
        let mut w = 1;
        while i + w < c.nx && set.contains(&(k + w)) {
            w += 1;
        }
        let mut h = 1;
        while j + h < c.nz && (0..w).all(|d| set.contains(&(k + h * c.nx + d))) {
            h += 1;
        }
        for b in 0..h {
            for a in 0..w {
                set.remove(&(k + b * c.nx + a));
            }
        }
        out.push([i, j, w, h]);
    }
    out
}
/// The columns as boxes, what of each run is within `band`: its ends rounded out, the same ones side by side merged.
pub fn boxes_of(c: &Cells, band: [f64; 2]) -> Vec<Solid> {
    boxes_told(c, ROUND, |_, [from, to]| Some([most([band[0], from]), least([band[1], to])]).filter(|r| r[0] <= r[1]))
}
/// The same, each run as `told` has it (the middle of its column, x and z; from, to; none: left out), its ends rounded out to so much, m.
pub fn boxes_told(c: &Cells, round: f64, mut told: impl FnMut([f64; 2], [f64; 2]) -> Option<[f64; 2]>) -> Vec<Solid> {
    let mut keyed = Keyed::new();
    for (k, r) in c.runs() {
        let Some([from, to]) = told(c.middle(k), [f64::from(c.runs[r * 2]), f64::from(c.runs[r * 2 + 1])]) else { continue };
        keyed.add(((from / round).floor() as i64, (to / round).ceil() as i64), k);
    }
    let mut out = Vec::new();
    for ((lo, hi), set) in &keyed.all {
        for [i, j, w, h] in merged(c, set) {
            let (x, z) = (|n: usize| c.x0 + n as f64 * CELL, |n: usize| c.z0 + n as f64 * CELL);
            out.push(Solid { x0: x(i), x1: x(i + w), z0: z(j), z1: z(j + h), low: *lo as f64 * round, top: *hi as f64 * round });
        }
    }
    out
}
/// The tops of its columns' runs with room over them, over its floor, as what is stood on: the like ones side by side merged.
pub fn tops_of(c: &Cells) -> Vec<Floor> {
    tops_told(c, ROUND, |_, top| top >= floor() + ON_FLOOR)
}
/// The same, of those `kept` (the middle of its column, x and z; how high), rounded out to so much, m.
pub fn tops_told(c: &Cells, round: f64, mut kept: impl FnMut([f64; 2], f64) -> bool) -> Vec<Floor> {
    let mut keyed = Keyed::new();
    for (k, r) in c.runs() {
        let top = f64::from(c.runs[r * 2 + 1]);
        let over = if r + 1 < c.at[k + 1] as usize { f64::from(c.runs[(r + 1) * 2]) } else { f64::INFINITY };
        if over - top < ROOM_OVER || !kept(c.middle(k), top) {
            continue;
        }
        keyed.add((top / round).ceil() as i64, k);
    }
    let mut out = Vec::new();
    for (key, set) in &keyed.all {
        for [i, j, w, h] in merged(c, set) {
            let (x, z, top) = (|n: usize| c.x0 + n as f64 * CELL, |n: usize| c.z0 + n as f64 * CELL, *key as f64 * round);
            out.push(Floor { x0: x(i), x1: x(i + w), z0: z(j), z1: z(j + h), top0: top, top1: top });
        }
    }
    out
}

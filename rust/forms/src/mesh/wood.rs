// A grown tree's thick wood as one smooth surface: its limbs tapered capsules blended into one another, meshed by surface nets and simplified; worked out
// near the wood alone (a tall crown is nearly all air), and once for all its levels. Each corner's colour the way the wood runs. Its field is kept in 32
// bits, as today's: what is read back from it is what today's reads.
use std::collections::HashMap;

use base::sums::{cbrt, exp, length};

use super::fold::Folder;
use super::lay::Seg;
use super::{Mesh, mat};
use crate::grow::V3;
use crate::grow::breaks::Cut;

/// The most cells its grid may have: a coarser one over that.
const MOST: f64 = 7e6;
/// Nothing meshed deeper than this under the ground, m: the open end of its foot, out of sight.
const UNDER: f64 = -0.45;
/// How far its surface may stray from the wood's own, m, in full, at its middle level and at its far one; how many times that high up (no one stands near).
const STRAYS: [f64; 3] = [0.015, 0.045, 0.12];
fn high_up(y: f64) -> f64 {
    3.2f64.min(1.0 + 0f64.max(y - 4.0) / 4.0)
}

/// Its grid: where it begins, its cell, how many each way; the field on it, under 0 inside the wood.
struct Grid {
    lo: V3,
    cell: f64,
    n: [usize; 3],
    f: Vec<f32>,
}
impl Grid {
    fn row(&self) -> usize {
        self.n[0]
    }
    fn sheet(&self) -> usize {
        self.n[0] * self.n[1]
    }
    /// The cells a box touches: the first and the last each way; none where it lies outside.
    fn span(&self, lo: V3, hi: V3) -> Option<([usize; 3], [usize; 3])> {
        let first: [f64; 3] = std::array::from_fn(|k| 0f64.max(((lo[k] - self.lo[k]) / self.cell).floor()));
        let last: [f64; 3] = std::array::from_fn(|k| ((self.n[k] - 1) as f64).min(((hi[k] - self.lo[k]) / self.cell).ceil()));
        (0..3).all(|k| first[k] <= last[k]).then(|| (first.map(|v| v as usize), last.map(|v| v as usize)))
    }
    fn place(&self, x: usize, y: usize, z: usize) -> V3 {
        [self.lo[0] + x as f64 * self.cell, self.lo[1] + y as f64 * self.cell, self.lo[2] + z as f64 * self.cell]
    }
    /// Each limb's distance, near it alone, then blended into what is there: each joint filleted.
    fn blend(&mut self, segs: &[Seg], least: f64) {
        let (cell, row, sheet) = (self.cell, self.row(), self.sheet());
        let mut d32 = vec![f32::INFINITY; self.f.len()];
        let mut k32 = vec![0f32; self.f.len()];
        let mut touched: Vec<usize> = Vec::new();
        for chain in chains(segs) {
            touched.clear();
            for s in chain.iter().map(|i| &segs[*i]) {
                let band = s.ra.max(s.rb) * 1.55 + 0.03 + 3.0 * cell;
                let Some((first, last)) = self.span(std::array::from_fn(|k| s.a[k].min(s.b[k]) - band), std::array::from_fn(|k| s.a[k].max(s.b[k]) + band)) else { continue };
                let [bx, by, bz] = [s.b[0] - s.a[0], s.b[1] - s.a[1], s.b[2] - s.a[2]];
                let bb = bx * bx + by * by + bz * bz;
                let bb = if bb == 0.0 { 1.0 } else { bb };
                for z in first[2]..=last[2] {
                    for y in first[1]..=last[1] {
                        let (py, pz) = (self.lo[1] + y as f64 * cell - s.a[1], self.lo[2] + z as f64 * cell - s.a[2]);
                        for (x, i) in (first[0]..=last[0]).zip(z * sheet + y * row + first[0]..) {
                            let px = self.lo[0] + x as f64 * cell - s.a[0];
                            let t = 1f64.min(0f64.max((px * bx + py * by + pz * bz) / bb));
                            let (dx, dy, dz) = (px - bx * t, py - by * t, pz - bz * t);
                            let r = least.max(s.ra + (s.rb - s.ra) * t);
                            let d = (dx * dx + dy * dy + dz * dz).sqrt() - r;
                            if !(d >= f64::from(d32[i])) {
                                if d32[i] == f32::INFINITY {
                                    touched.push(i);
                                }
                                d32[i] = d as f32;
                                k32[i] = 0.03f64.max(0.55 * r) as f32;
                            }
                        }
                    }
                }
            }
            for i in &touched {
                let (a, d, k) = (f64::from(self.f[*i]), f64::from(d32[*i]), f64::from(k32[*i]));
                let h = (k - (a - d).abs()).max(0.0) / k;
                self.f[*i] = (a.min(d) - h * h * k * 0.25) as f32;
                d32[*i] = f32::INFINITY;
            }
        }
    }
    /// What its breaks took, then the bits of wood left held by nothing.
    fn torn(&mut self, cuts: &[Cut]) {
        let (cell, row, sheet) = (self.cell, self.row(), self.sheet());
        for c in cuts {
            let far = c.far();
            let Some((first, last)) = self.span(std::array::from_fn(|k| c.p[k] - far), std::array::from_fn(|k| c.p[k] + far)) else { continue };
            for z in first[2]..=last[2] {
                for y in first[1]..=last[1] {
                    for x in first[0]..=last[0] {
                        let i = z * sheet + y * row + x;
                        if f64::from(self.f[i]) < cell {
                            self.f[i] = f64::from(self.f[i]).max(c.at(self.place(x, y, z))) as f32;
                        }
                    }
                }
            }
        }
        if !cuts.is_empty() {
            self.loose();
        }
    }
    /// A break's cut through a root or a bough leaves its end in the air: each piece on its own under a fortieth of the biggest is gone (or hardly more,
    /// and high over the ground); a trunk's fallen top, far more than that, stays.
    fn loose(&mut self) {
        let (row, sheet, [nx, ny, nz]) = (self.row(), self.sheet(), self.n);
        let mut of = vec![0u32; self.f.len()];
        let mut pieces: Vec<Vec<usize>> = Vec::new();
        for s in 0..self.f.len() {
            if self.f[s] >= 0.0 || of[s] != 0 {
                continue;
            }
            let mut mine = vec![s];
            of[s] = pieces.len() as u32 + 1;
            let mut k = 0;
            while k < mine.len() {
                let i = mine[k];
                let (x, y, z) = (i % row, (i / row) % ny, i / sheet);
                let to = [
                    (x > 0).then(|| i - 1),
                    (x < nx - 1).then(|| i + 1),
                    (y > 0).then(|| i - row),
                    (y < ny - 1).then(|| i + row),
                    (z > 0).then(|| i - sheet),
                    (z < nz - 1).then(|| i + sheet),
                ];
                for j in to.into_iter().flatten() {
                    if self.f[j] < 0.0 && of[j] == 0 {
                        of[j] = of[i];
                        mine.push(j);
                    }
                }
                k += 1;
            }
            pieces.push(mine);
        }
        let most = pieces.iter().fold(0, |s, p| s.max(p.len())) as f64;
        let floor = 3 * row;
        for p in &pieces {
            let n = p.len() as f64;
            if n < most / 40.0 || (n < most / 8.0 && p.iter().all(|i| i % sheet > floor)) {
                for i in p {
                    self.f[*i] = 1.0;
                }
            }
        }
    }
    /// Surface nets: a corner in each cell the surface crosses, at the mean of its crossings; a quad round each edge it crosses.
    fn nets(&self) -> (Vec<f64>, Vec<u32>) {
        let (cell, row, sheet, [nx, ny, nz], f) = (self.cell, self.row(), self.sheet(), self.n, &self.f);
        let mut vid = vec![-1i32; f.len()];
        let (mut first, mut crossed): (Vec<f64>, Vec<usize>) = (Vec::new(), Vec::new());
        let c = [0, 1, row, row + 1, sheet, sheet + 1, sheet + row, sheet + row + 1];
        const E: [usize; 24] = [0, 1, 2, 3, 4, 5, 6, 7, 0, 2, 1, 3, 4, 6, 5, 7, 0, 4, 1, 5, 2, 6, 3, 7];
        for z in 0..nz - 1 {
            for y in 0..ny - 1 {
                for x in 0..nx - 1 {
                    let i = z * sheet + y * row + x;
                    let inside = c.iter().filter(|q| f[i + **q] < 0.0).count();
                    if inside == 0 || inside == 8 {
                        continue;
                    }
                    let (mut sx, mut sy, mut sz, mut n) = (0.0, 0.0, 0.0, 0.0);
                    for e in E.chunks_exact(2) {
                        let (p, q) = (e[0], e[1]);
                        let (a, b) = (f64::from(f[i + c[p]]), f64::from(f[i + c[q]]));
                        if (a < 0.0) == (b < 0.0) {
                            continue;
                        }
                        let t = a / (a - b);
                        let bit = |v: usize, k: usize| ((v >> k) & 1) as f64;
                        sx += bit(p, 0) + (bit(q, 0) - bit(p, 0)) * t;
                        sy += bit(p, 1) + (bit(q, 1) - bit(p, 1)) * t;
                        sz += bit(p, 2) + (bit(q, 2) - bit(p, 2)) * t;
                        n += 1.0;
                    }
                    vid[i] = (first.len() / 3) as i32;
                    first.extend([self.lo[0] + (x as f64 + sx / n) * cell, self.lo[1] + (y as f64 + sy / n) * cell, self.lo[2] + (z as f64 + sz / n) * cell]);
                    crossed.push(i);
                }
            }
        }
        let mut tris: Vec<u32> = Vec::new();
        let mut quad = |a: i32, b: i32, c: i32, d: i32, flip: bool| {
            if a < 0 || b < 0 || c < 0 || d < 0 {
                return;
            }
            let [a, b, c, d] = [a, b, c, d].map(i32::cast_unsigned);
            tris.extend(if flip { [a, d, c, a, c, b] } else { [a, b, c, a, c, d] });
        };
        // (From each crossed cell's own first corner, the edges along x, y and z: the four cells round each make a quad.)
        for i in crossed {
            let v0 = f[i] < 0.0;
            if i % row == 0 || (i / row) % ny == 0 || i / sheet == 0 {
                continue;
            }
            if v0 != (f[i + 1] < 0.0) {
                quad(vid[i - row - sheet], vid[i - sheet], vid[i], vid[i - row], v0);
            }
            if v0 != (f[i + row] < 0.0) {
                quad(vid[i - 1 - sheet], vid[i - 1], vid[i], vid[i - sheet], v0);
            }
            if v0 != (f[i + sheet] < 0.0) {
                quad(vid[i - 1 - row], vid[i - row], vid[i], vid[i - 1], v0);
            }
        }
        (first, tris)
    }
    /// The field at any place, between its eight nearest.
    fn sample(&self, p: V3) -> f64 {
        let at: V3 = std::array::from_fn(|k| (p[k] - self.lo[k]) / self.cell);
        let whole: [f64; 3] = std::array::from_fn(|k| ((self.n[k] - 2) as f64).min(0f64.max(at[k].floor())));
        let [u, v, w] = [at[0] - whole[0], at[1] - whole[1], at[2] - whole[2]];
        let (row, i) = (self.row(), whole[2] as usize * self.sheet() + whole[1] as usize * self.row() + whole[0] as usize);
        let f = |o: usize| f64::from(self.f[i + o]);
        let g = |o: usize| (f(o) * (1.0 - u) + f(o + 1) * u) * (1.0 - v) + (f(o + row) * (1.0 - u) + f(o + row + 1) * u) * v;
        g(0) * (1.0 - w) + g(self.sheet()) * w
    }
}
/// Its lengths by chain, in the order each chain first comes.
fn chains(segs: &[Seg]) -> Vec<Vec<usize>> {
    let mut at: HashMap<u32, usize> = HashMap::new();
    let mut out: Vec<Vec<usize>> = Vec::new();
    for (i, s) in segs.iter().enumerate() {
        let k = *at.entry(s.chain).or_insert(out.len());
        if k == out.len() {
            out.push(Vec::new());
        }
        out[k].push(i);
    }
    out
}

/// A tree's thick wood, to be laid into a mesh at its full level, then at its middle one.
pub(crate) struct Wood {
    grid: Grid,
    segs: Vec<Seg>,
    ways: Vec<V3>,
    cuts: Vec<Cut>,
    folder: Folder,
}
impl Wood {
    /// None, where it has no wood thick enough.
    pub fn of(segs: Vec<Seg>, size: f64, cuts: &[Cut]) -> Option<Wood> {
        if segs.is_empty() {
            return None;
        }
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for s in &segs {
            for k in 0..3 {
                let pad = s.ra.max(s.rb) * 1.6 + 0.1;
                lo[k] = lo[k].min(s.a[k] - pad).min(s.b[k] - pad);
                hi[k] = hi[k].max(s.a[k] + pad).max(s.b[k] + pad);
            }
        }
        lo[1] = lo[1].max(UNDER);
        let cell = size.max(cbrt(((hi[0] - lo[0]) * (hi[1] - lo[1]) * (hi[2] - lo[2])) / MOST));
        let n: [usize; 3] = std::array::from_fn(|k| ((hi[k] - lo[k]) / cell).ceil() as usize + 1);
        let mut grid = Grid { lo, cell, n, f: vec![1.0; n[0] * n[1] * n[2]] };
        // (A wide tree's grid is coarser than asked: thinner than it holds, a limb came out in bits that hung in the air.)
        grid.blend(&segs, if cell > size * 1.001 { 0.9 * cell } else { 0.0 });
        grid.torn(cuts);
        let (first, tris) = grid.nets();
        let ways = segs
            .iter()
            .map(|s| {
                let [x, y, z] = [s.b[0] - s.a[0], s.b[1] - s.a[1], s.b[2] - s.a[2]];
                let long = length([x, y, z]);
                let l = if long == 0.0 { 1.0 } else { long } * if x * 0.2 + y + z * 0.1 < 0.0 { -1.0 } else { 1.0 };
                [x / l, y / l, z / l]
            })
            .collect();
        Some(Wood { grid, segs, ways, cuts: cuts.to_vec(), folder: Folder::new(first, &tris, high_up) })
    }
    /// A corner's numbers: its normal from the field, and the way the wood runs there, blended between the limbs that meet.
    fn corner(&self, [x, y, z]: V3, mat: f64, ds: &mut [f64]) -> [f64; 12] {
        let (e, g) = (self.grid.cell * 0.7, &self.grid);
        let n = [g.sample([x + e, y, z]) - g.sample([x - e, y, z]), g.sample([x, y + e, z]) - g.sample([x, y - e, z]), g.sample([x, y, z + e]) - g.sample([x, y, z - e])];
        let or_one = |l: f64| if l == 0.0 { 1.0 } else { l };
        let ln = or_one(length(n));
        let mut best = f64::INFINITY;
        for (i, s) in self.segs.iter().enumerate() {
            let [bx, by, bz, px, py, pz] = [s.b[0] - s.a[0], s.b[1] - s.a[1], s.b[2] - s.a[2], x - s.a[0], y - s.a[1], z - s.a[2]];
            let t = 1f64.min(0f64.max((px * bx + py * by + pz * bz) / or_one(bx * bx + by * by + bz * bz)));
            let (dx, dy, dz) = (px - bx * t, py - by * t, pz - bz * t);
            ds[i] = (dx * dx + dy * dy + dz * dz).sqrt() - (s.ra + (s.rb - s.ra) * t);
            if ds[i] < best {
                best = ds[i];
            }
        }
        let mut w = [0.0; 3];
        for (d, way) in ds.iter().zip(&self.ways) {
            let k = exp((best - d) / 0.06);
            if k >= 0.01 {
                for q in 0..3 {
                    w[q] += way[q] * k;
                }
            }
        }
        let lw = or_one(length(w));
        [x, y, z, n[0] / ln, n[1] / ln, n[2] / ln, w[0] / lw, w[1] / lw, w[2] / lw, mat, 0.0, 0.0]
    }
    /// Laid at a level (0 full, then 1 its middle one, then 2 its far one), in `most` triangles or so. Where a break took the wood, each triangle wholly on it is flat, torn.
    pub fn lay(&mut self, m: &mut Mesh, level: usize, most: f64) {
        self.folder.down(STRAYS[level], most);
        let mut tol = 2.0 * STRAYS[level];
        while self.folder.left as f64 > 1.15 * most && tol < 1.0 {
            self.folder.down(tol, most);
            tol *= 2.0;
        }
        let (verts, kept) = self.folder.now();
        let at = |c: u32| -> V3 { std::array::from_fn(|k| verts[3 * c as usize + k]) };
        let mut ds = vec![0.0; self.segs.len()];
        let mut look: HashMap<u32, [f64; 12]> = HashMap::new();
        let mut broke: HashMap<u32, bool> = HashMap::new();
        let cell = self.grid.cell;
        for three in kept.chunks_exact(3) {
            let soft: [[f64; 12]; 3] = std::array::from_fn(|k| *look.entry(three[k]).or_insert_with(|| self.corner(at(three[k]), mat::BARK, &mut ds)));
            let on_break = |c: u32, broke: &mut HashMap<u32, bool>| *broke.entry(c).or_insert_with(|| self.cuts.iter().any(|t| t.at(at(c)) > -0.45 * cell));
            if self.cuts.is_empty() || !three.iter().all(|c| on_break(*c, &mut broke)) {
                for own in soft {
                    m.out.extend(own);
                }
                continue;
            }
            let [a, b, c] = [at(three[0]), at(three[1]), at(three[2])];
            let (p, q) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            let n = [p[1] * q[2] - p[2] * q[1], p[2] * q[0] - p[0] * q[2], p[0] * q[1] - p[1] * q[0]];
            let ln = length(n);
            let ln = if ln == 0.0 { 1.0 } else { ln };
            let way = if n[0] * soft[0][3] + n[1] * soft[0][4] + n[2] * soft[0][5] < 0.0 { -1.0 } else { 1.0 };
            let n = [(way * n[0]) / ln, (way * n[1]) / ln, (way * n[2]) / ln];
            for (k, own) in soft.iter().enumerate() {
                let p = at(three[k]);
                m.out.extend([p[0], p[1], p[2], n[0], n[1], n[2], own[6], own[7], own[8], mat::TORN, 0.0, 0.0]);
            }
        }
    }
}

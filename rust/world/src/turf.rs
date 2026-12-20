//! A patch of ground for the grass on it, as the card's tufts read it (today's `camera/turf.ts` patches, `land.ts` `groundPatch`, `coversAt`):
//! four metres a side on the chart, 48 numbers: its corner, and its middle's height; how its places map onto a grid of six by six heights, then
//! those heights (the corners of the finest pieces' grid round it, so that its grass stands on the very triangles the land is drawn by; where
//! those are too many, or on two faces of the map's cube, the ground itself every fifth of its side); its covers at its four corners, packed in
//! two numbers.
use std::collections::HashMap;

use rules::light::V3;

use crate::map::ways::{face_way, way_face};
use crate::moment::Chart;
use crate::pieces::nodes::{GRID, LEAF, across};
use crate::worlds::{Covered, Ground, Placed, Squares};

/// A patch's side, m; how many corners of the ground's grid it holds each way; how many numbers it is told in.
pub const PATCH: f64 = 4.0;
pub const BLOCK: usize = 6;
pub const NUMBERS: usize = 4 + 4 + 2 + BLOCK * BLOCK + 2;
/// So many corners' covers kept at the most.
const KEPT: usize = 4000;

pub struct Turf {
    reader: Ground,
    /// The covers at the patches' corners, by their place in the grid of patches: read once a chart.
    corners: HashMap<(i32, i32), Covered>,
    chart: Option<Chart>,
}
impl Turf {
    /// For maps of so many cells along a face's side.
    pub fn new(size: usize) -> Turf {
        Turf { reader: Ground::new(size), corners: HashMap::with_capacity(KEPT + 4), chart: None }
    }
    /// The ground's height at a place of the chart, m over the gate's; none while its squares are not there.
    fn bed(&mut self, p: &Placed, way: V3, squares: &Squares) -> Option<f64> {
        self.reader.hold(p, way, |k| squares.get(k)).then(|| self.reader.bed(p, way))
    }
    /// The covers at a corner of the grid of patches, soft over a patch's width.
    fn corner(&mut self, p: &Placed, chart: &Chart, squares: &Squares, at: (i32, i32)) -> Option<Covered> {
        if let Some(c) = self.corners.get(&at) {
            return Some(*c);
        }
        let way = chart.way([f64::from(at.0) * PATCH, f64::from(at.1) * PATCH], p.globe.radius);
        if !self.reader.hold(p, way, |k| squares.get(k)) {
            return None;
        }
        let c = self.reader.covers(p, way, PATCH);
        if self.corners.len() >= KEPT {
            self.corners.clear();
        }
        self.corners.insert(at, c);
        Some(c)
    }
    /// The patch whose corner is (i, j) patches from the chart's middle: its numbers. None: its ground's squares are not there yet.
    pub fn patch(&mut self, p: &Placed, chart: &Chart, squares: &Squares, (i, j): (i32, i32)) -> Option<[f32; NUMBERS]> {
        if self.chart != Some(*chart) {
            (self.chart, _) = (Some(*chart), self.corners.clear());
        }
        let (r, whole) = (p.globe.radius, f64::from(GRID * across(LEAF)));
        let (x0, z0) = (f64::from(i) * PATCH, f64::from(j) * PATCH);
        let mut out = [0f32; NUMBERS];
        let middle = self.bed(p, chart.way([x0 + PATCH / 2.0, z0 + PATCH / 2.0], r), squares)?;
        (out[0], out[1], out[2], out[3]) = (x0 as f32, z0 as f32, 1.0, middle as f32);
        // (Where a place of the chart is on the finest pieces' grid: its face, and how many of its steps along each of its ways.)
        let grid = |x: f64, z: f64| {
            let (face, s, t) = way_face(p.globe.to_map(chart.way([x, z], r)));
            (face, s * whole, t * whole)
        };
        let corners = [grid(x0, z0), grid(x0 + PATCH, z0), grid(x0, z0 + PATCH), grid(x0 + PATCH, z0 + PATCH)];
        let [o, ex, ez, _] = corners;
        let least = |of: fn(&(usize, f64, f64)) -> f64| corners.iter().map(of).fold(f64::INFINITY, f64::min).floor();
        let most = |of: fn(&(usize, f64, f64)) -> f64| corners.iter().map(of).fold(f64::NEG_INFINITY, f64::max).floor() + 1.0;
        let (i0, j0, i1, j1) = (least(|c| c.1), least(|c| c.2), most(|c| c.1), most(|c| c.2));
        let room = (BLOCK - 1) as f64;
        if corners.iter().all(|c| c.0 == o.0) && i1 - i0 <= room && j1 - j0 <= room && i0 >= 0.0 && j0 >= 0.0 && i0 + room <= whole && j0 + room <= whole {
            let told = [(ex.1 - o.1) / PATCH, (ex.2 - o.2) / PATCH, (ez.1 - o.1) / PATCH, (ez.2 - o.2) / PATCH, o.1 - i0, o.2 - j0];
            for (k, v) in told.into_iter().enumerate() {
                out[4 + k] = v as f32;
            }
            for l in 0..BLOCK {
                for k in 0..BLOCK {
                    let way = p.globe.from_map(face_way(o.0, (i0 + k as f64) / whole, (j0 + l as f64) / whole));
                    out[10 + l * BLOCK + k] = self.bed(p, way, squares)? as f32;
                }
            }
        } else {
            let step = PATCH / room;
            (out[4], out[7]) = ((1.0 / step) as f32, (1.0 / step) as f32);
            for l in 0..BLOCK {
                for k in 0..BLOCK {
                    out[10 + l * BLOCK + k] = self.bed(p, chart.way([x0 + k as f64 * step, z0 + l as f64 * step], r), squares)? as f32;
                }
            }
        }
        let four = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].map(|at| self.corner(p, chart, squares, at));
        let [Some(a), Some(b), Some(c), Some(d)] = four else { return None };
        [out[NUMBERS - 2], out[NUMBERS - 1]] = pack_covers([&a, &b, &c, &d], None);
        Some(out)
    }
}

/// A square's covers in two numbers a card keeps whole (under 2^24), read by its tufts: its two most, how far north it is, how many of its trees
/// are left, and how much of the first at each corner (x, then z), in 31sts. At a place in the square (`place`: a far card's own), the one cover
/// there. Today's `packCovers`.
pub fn pack_covers(four: [&Covered; 4], place: Option<[f64; 2]>) -> [f32; 2] {
    let [a, b, c, d] = four;
    let [s, t] = place.unwrap_or([0.5, 0.5]);
    let by = [(1.0 - s) * (1.0 - t), s * (1.0 - t), (1.0 - s) * t, s * t];
    let most = |but: i32| {
        let (mut k, mut of) = (if but == 0 { 1 } else { 0 }, -1.0);
        for i in 0..32 {
            let v = if i as i32 == but { -1.0 } else { by[0] * f64::from(a.shares[i]) + by[1] * f64::from(b.shares[i]) + by[2] * f64::from(c.shares[i]) + by[3] * f64::from(d.shares[i]) };
            if v > of {
                (k, of) = (i, v);
            }
        }
        k
    };
    let same = a.only >= 0 && four.iter().all(|v| v.only == a.only);
    let top = if same { a.only as usize } else { most(-1) };
    let second = if same || place.is_some() { top } else { most(top as i32) };
    let of = four.map(|v| {
        let (first, both) = (f64::from(v.shares[top]), f64::from(v.shares[top]) + f64::from(v.shares[second]));
        if same || place.is_some() { 31.0 } else { base::sums::round(31.0 * if both > 0.0 { first / both } else { 1.0 }) }
    });
    let thin = four.iter().map(|v| f64::from(v.thin)).sum::<f64>() / 4.0;
    let first = top as f64 + 32.0 * (second as f64 + 32.0 * (base::sums::round(15.0 * f64::from(a.north)) + 16.0 * (of[0] + 32.0 * of[1])));
    [first as f32, (base::sums::round(255.0 * thin.clamp(0.0, 1.0)) + 256.0 * (of[2] + 32.0 * of[3])) as f32]
}

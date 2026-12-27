//! A patch of ground for the grass on it, as the card's tufts read it (today's `camera/turf.ts` patches, `land.ts` `groundPatch`, `coversAt`):
//! four metres a side on the chart, 48 numbers: its corner, and its middle's height; how its places map onto a grid of six by six heights, then
//! those heights (the corners of the finest pieces' grid round it, so that its grass stands on the very triangles the land is drawn by; where
//! those are too many, or on two faces of the map's cube, the ground itself every fifth of its side); its covers at its four corners, packed in
//! two numbers.
use base::quick::QuickMap;
use rules::light::V3;

use crate::map::ways::{face_way, way_face};
use crate::moment::Chart;
use crate::numbers::grass::GRASSY;
use crate::pieces::nodes::{GRID, LEAF, across};
use crate::worlds::{Covered, Ground, Own, Placed, Squares};

/// A patch's side, m; how many corners of the ground's grid it holds each way; how many numbers it is told in.
pub const PATCH: f64 = 4.0;
pub const BLOCK: usize = 6;
pub const NUMBERS: usize = 4 + 4 + 2 + BLOCK * BLOCK + 2;
/// So many corners' covers kept at the most.
const KEPT: usize = 4000;

pub struct Turf {
    reader: Ground,
    /// The squares its far cells read.
    own: Own,
    /// The covers at the patches' corners, by their place in the grid of patches: read once a chart.
    corners: QuickMap<(i32, i32), Covered>,
    chart: Option<Chart>,
}
impl Turf {
    /// For maps of so many cells along a face's side.
    pub fn new(size: usize) -> Turf {
        Turf { reader: Ground::new(size), own: Own::default(), corners: QuickMap::with_capacity_and_hasher(KEPT + 4, Default::default()), chart: None }
    }
    /// The ground's height at a place of the chart, m over the gate's; none while its squares are not there.
    fn bed(&mut self, p: &Placed, way: V3, squares: &Squares) -> Option<f64> {
        self.reader.hold(p, way, |k| squares.get(k)).then(|| self.reader.bed(p, way))
    }
    /// The same at every place of a grid of them: eight at a time off its first's tile, one or two of the drawn land's steps past its edge at the most.
    fn beds<const N: usize>(&mut self, p: &Placed, way: impl Fn(usize) -> V3, squares: &Squares) -> Option<[f64; N]> {
        let ways: [V3; N] = core::array::from_fn(way);
        let mut out = [0.0; N];
        if !Ground::one_tile(p, &ways) {
            for (o, w) in out.iter_mut().zip(ways) {
                *o = self.bed(p, w, squares)?;
            }
        } else if self.reader.hold(p, ways[0], |k| squares.get(k)) {
            self.reader.beds(p, &ways, &mut out);
        } else {
            return None;
        }
        Some(out)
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
        let high: [f64; BLOCK * BLOCK];
        if corners.iter().all(|c| c.0 == o.0) && i1 - i0 <= room && j1 - j0 <= room && i0 >= 0.0 && j0 >= 0.0 && i0 + room <= whole && j0 + room <= whole {
            let told = [(ex.1 - o.1) / PATCH, (ex.2 - o.2) / PATCH, (ez.1 - o.1) / PATCH, (ez.2 - o.2) / PATCH, o.1 - i0, o.2 - j0];
            for (k, v) in told.into_iter().enumerate() {
                out[4 + k] = v as f32;
            }
            let way = |n: usize| p.globe.from_map(face_way(o.0, (i0 + (n % BLOCK) as f64) / whole, (j0 + (n / BLOCK) as f64) / whole));
            high = self.beds(p, way, squares)?;
        } else {
            let step = PATCH / room;
            (out[4], out[7]) = ((1.0 / step) as f32, (1.0 / step) as f32);
            high = self.beds(p, |n| chart.way([x0 + (n % BLOCK) as f64 * step, z0 + (n / BLOCK) as f64 * step], r), squares)?;
        }
        out[10..].iter_mut().zip(high).for_each(|(o, h)| *o = h as f32);
        let four = [(i, j), (i + 1, j), (i, j + 1), (i + 1, j + 1)].map(|at| self.corner(p, chart, squares, at));
        let [Some(a), Some(b), Some(c), Some(d)] = four else { return None };
        [out[NUMBERS - 2], out[NUMBERS - 1]] = pack_covers([&a, &b, &c, &d], None);
        Some(out)
    }
}

/// A ring of the grass far off (today's `grassCards.ts` `ringOf`): where it begins, m (it ends twice as far); its cells' side, m; how wide its
/// cards are, m; how many cards a cell of it has, along x and along z; at how many places a side its ground is read (every 2 m to 128 m
/// off: a wood's hollows are some 6 m across), and its covers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub inner: f64,
    pub cell: f64,
    pub across: f64,
    pub along: [usize; 2],
    reads: usize,
    covers: usize,
}
/// Where blades end and cards begin, m.
pub const CARDS_FROM: f64 = 32.0;
/// Numbers a card is told in: where it stands on the chart, its ground's height there, how wide it is; its ground's slope along x and z, its
/// covers (two numbers).
pub const CARD: usize = 8;
pub fn ring(r: usize) -> Ring {
    let by = f64::from(1u32 << r);
    Ring { inner: CARDS_FROM * by, cell: 8.0 * by, across: by, along: if r > 0 { [14, 12] } else { [16, 16] }, reads: if r > 0 { 9 } else { 5 }, covers: if r > 0 { 4 } else { 2 } }
}
impl Ring {
    /// How many cards a cell of it has.
    pub fn cards(&self) -> usize {
        self.along[0] * self.along[1]
    }
}

impl Turf {
    /// A cell of a ring of far grass, (i, j) cells from the chart's middle: its cards written into `cards` (emptied first; `CARD` numbers each),
    /// each anywhere in its share of the cell, on its ground, with its covers there; its middle (x, y, z on the chart) and how far round it its
    /// cards reach, m. It reads squares of its own (`Ground::hold_own`): for a job's thread. Today's `FarGrass.make`.
    pub fn cell(&mut self, p: &Placed, chart: &Chart, r: usize, (i, j): (i32, i32), cards: &mut Vec<f32>) -> Option<[f64; 4]> {
        let of = ring(r);
        let (cell, radius) = (of.cell, p.globe.radius);
        let (x0, z0) = (f64::from(i) * cell, f64::from(j) * cell);
        // (Its ground at so many places a side: within some centimetres of the ground drawn.)
        let n = of.reads;
        let step = cell / (n - 1) as f64;
        let mut high = [0f32; 81];
        for b in 0..n {
            let ways: [V3; 9] = core::array::from_fn(|a| chart.way([x0 + a.min(n - 1) as f64 * step, z0 + b as f64 * step], radius));
            let one = Ground::one_tile(p, &[ways[0], ways[n - 1]]);
            let mut row = [0.0; 9];
            for a in 0..n {
                if (a == 0 || !one) && !self.reader.hold_own(p, ways[a], &mut self.own) {
                    return None;
                }
                if !one {
                    row[a] = self.reader.bed(p, ways[a]);
                }
            }
            if one {
                self.reader.beds(p, &ways[..n], &mut row[..n]);
            }
            (0..n).for_each(|a| high[b * n + a] = row[a] as f32);
        }
        // (The height at a place in it, shares of its side, and its slope there along x and z.)
        let height_in = |u: f64, v: f64| -> [f64; 3] {
            let (a, b) = (((u * (n - 1) as f64).floor() as usize).min(n - 2), ((v * (n - 1) as f64).floor() as usize).min(n - 2));
            let (s, t) = (u * (n - 1) as f64 - a as f64, v * (n - 1) as f64 - b as f64);
            let at = |k: usize| f64::from(high[k]);
            let (h00, h10, h01, h11) = (at(b * n + a), at(b * n + a + 1), at((b + 1) * n + a), at((b + 1) * n + a + 1));
            [(h00 * (1.0 - s) + h10 * s) * (1.0 - t) + (h01 * (1.0 - s) + h11 * s) * t, ((h10 - h00) * (1.0 - t) + (h11 - h01) * t) / step, ((h01 - h00) * (1.0 - s) + (h11 - h10) * s) / step]
        };
        // (Its covers at its squares' corners, each read as it is asked for: each card's own between them. One alone, where the cell's corners and its
        // middle have no other: most cells, the rest of their places left unread.)
        let m = of.covers;
        let mut read: [Option<Covered>; 25] = [None; 25];
        let mut covers = |turf: &mut Turf, a: usize, b: usize| -> Option<Covered> {
            let k = b * (m + 1) + a;
            if read[k].is_none() {
                let way = chart.way([x0 + a as f64 * cell / m as f64, z0 + b as f64 * cell / m as f64], radius);
                if !turf.reader.hold_own(p, way, &mut turf.own) {
                    return None;
                }
                read[k] = Some(turf.reader.covers(p, way, cell / m as f64));
            }
            read[k]
        };
        let ends = [covers(self, 0, 0)?, covers(self, m, 0)?, covers(self, 0, m)?, covers(self, m, m)?];
        let middle = covers(self, m / 2, m / 2)?;
        let one = (ends.iter().chain([&middle]).all(|c| c.only >= 0 && c.only == ends[0].only)).then(|| pack_covers([&ends[0], &ends[1], &ends[2], &ends[3]], Some([0.5, 0.5])));
        let seed = (i.wrapping_mul(73_856_093) ^ j.wrapping_mul(19_349_663) ^ (r as i32 + 1).wrapping_mul(83_492_791)).unsigned_abs() % 2_147_483_647;
        let mut random = base::stream::Stream::new(seed, 4);
        let [nx, nz] = of.along;
        cards.clear();
        for t in 0..of.cards() {
            let (u, v) = (((t % nx) as f64 + random.share()) / nx as f64, ((t / nx) as f64 + random.share()) / nz as f64);
            let [y, dx, dz] = height_in(u, v);
            let (a, b) = (((u * m as f64).floor() as usize).min(m - 1), ((v * m as f64).floor() as usize).min(m - 1));
            let cover = match one {
                Some(c) => c,
                None => {
                    let four = [covers(self, a, b)?, covers(self, a + 1, b)?, covers(self, a, b + 1)?, covers(self, a + 1, b + 1)?];
                    pack_covers([&four[0], &four[1], &four[2], &four[3]], Some([u * m as f64 - a as f64, v * m as f64 - b as f64]))
                }
            };
            let wide = of.across * (0.8 + 0.4 * random.share());
            cards.extend([(x0 + u * cell) as f32, (z0 + v * cell) as f32, y as f32, wide as f32, dx as f32, dz as f32, cover[0], cover[1]]);
        }
        let (low, top) = high[..n * n].iter().fold((f32::INFINITY, f32::NEG_INFINITY), |(l, t), h| (l.min(*h), t.max(*h)));
        let (low, top) = (f64::from(low), f64::from(top));
        Some([x0 + cell / 2.0, (low + top) / 2.0, z0 + cell / 2.0, base::sums::length([cell * core::f64::consts::FRAC_1_SQRT_2, (top - low) / 2.0]) + of.across])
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

/// Whether any grass can stand on a patch (its numbers): one of its two covers, as `pack_covers` told them, has some. On none, the card is not told of it:
/// each tuft worked out there would be of no height (`grass/tuft.wgsl`, `grassyOf`).
pub fn grows(patch: &[f32; NUMBERS]) -> bool {
    let covers = patch[NUMBERS - 2] as u32;
    [covers & 31, (covers >> 5) & 31].iter().any(|c| GRASSY[*c as usize] > 0.0)
}

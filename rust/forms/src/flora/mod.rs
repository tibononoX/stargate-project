//! The plants that grow among the trees and the stones (bushes, ferns, flowers, mushrooms, shrubs, tussocks, reeds), made by code as today's game
//! makes them (the flora's makers, `trees/make.ts`, moved line for line: the forest's own trees are grown another way, `grow`). A plant is made twice,
//! in full and at its middle level, from the same draws. Held to today's to the last place: `tests/plants.rs`.
pub mod cacti;
pub mod culms;
pub mod fungi;
pub mod herbs;
pub mod kinds;
pub mod makers;
pub mod more;
pub mod parts;
pub mod remains;
pub mod ribbed;
pub mod shrubs;
pub mod year;

use base::sums::length;

pub type V3 = [f64; 3];
pub type Uv = [f64; 2];
pub(crate) fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(crate) fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub(crate) fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(crate) fn unit(a: V3) -> V3 {
    let l = length(a);
    mul(a, 1.0 / if l == 0.0 { 1.0 } else { l })
}
pub(crate) fn mix(a: V3, b: V3, t: f64) -> V3 {
    add(a, mul(sub(b, a), t))
}

/// The makers' own run of numbers (today's `rng`): each maker's from its seed.
#[derive(Clone, Debug)]
pub struct Rng(u32);
impl Rng {
    pub fn new(seed: f64) -> Rng {
        // (As today's takes a seed: its whole part, the 32 bits of it.)
        Rng(seed as i64 as u32)
    }
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(self.0) / 4_294_967_296.0
    }
}

/// The materials' numbers, as the trees' shader paints them.
pub mod mat {
    pub const SMOOTH_BARK: f64 = 7.0;
    pub const BIRCH_LEAF: f64 = 17.0;
    pub const TWIG: f64 = 20.0;
    pub const OAK_BARK: f64 = 28.0;
    pub const RINGS: f64 = 32.0;
    pub const BUD: f64 = 34.0;
    /// A ribbed cactus's skin (a crest at each whole uv.x), a pad's or a tubercle's (dotted, uv in metres).
    pub const CACTUS: f64 = 35.0;
    pub const PADS: f64 = 36.0;
    pub const EARTH: f64 = 37.0;
    pub const STRAP: f64 = 38.0;
    pub const BLADE: f64 = 39.0;
    pub const CUP: f64 = 40.0;
    pub const SPIKE: f64 = 41.0;
    pub const UMBEL: f64 = 42.0;
    pub const GLOBE: f64 = 43.0;
    pub const FUNGUS: f64 = 46.0;
    pub const LOG: f64 = 47.0;
    pub const BEAD: f64 = 48.0;
    pub const FERN: f64 = 25.0;
    pub const LILY: f64 = 53.0;
}
/// The forest's bark, the colour a bare twig has where none is said.
pub(crate) const BARK: V3 = [0.29, 0.21, 0.155];

/// A plant's corners as they are made: twelve numbers each (its place, the way it is lit from, its colour or the way its wood runs, its material with
/// a leaf's own number over it, its two own), three corners a triangle; its bark's colour.
#[derive(Clone, Debug)]
pub struct Mesh {
    pub out: Vec<f64>,
    pub bark: V3,
}
impl Default for Mesh {
    fn default() -> Mesh {
        Mesh { out: Vec::new(), bark: BARK }
    }
}
impl Mesh {
    /// A triangle: lit by its own way out (turned away from `from`, if said), or each corner by its own.
    pub fn tri(&mut self, p: [V3; 3], uv: [Uv; 3], col: V3, mat: f64, normals: Option<[V3; 3]>, from: Option<V3>) {
        let mut n = unit(cross(sub(p[1], p[0]), sub(p[2], p[0])));
        if let Some(from) = from
            && dot(n, sub(mul(add(add(p[0], p[1]), p[2]), 1.0 / 3.0), from)) < 0.0
        {
            n = mul(n, -1.0);
        }
        for i in 0..3 {
            self.out.extend(p[i]);
            self.out.extend(normals.map_or(n, |all| all[i]));
            self.out.extend(col);
            self.out.push(mat);
            self.out.extend(uv[i]);
        }
    }
    pub fn quad(&mut self, p: [V3; 4], uv: [Uv; 4], col: V3, mat: f64, n: Option<[V3; 4]>) {
        self.tri([p[0], p[1], p[2]], [uv[0], uv[1], uv[2]], col, mat, n.map(|n| [n[0], n[1], n[2]]), None);
        self.tri([p[0], p[2], p[3]], [uv[0], uv[2], uv[3]], col, mat, n.map(|n| [n[0], n[2], n[3]]), None);
    }
}

/// What a maker is told as it runs: whether the middle level is being made; each leaf's own number, 0 to 1, drawn as it is made (what the season does
/// to it: over its material's, by 0.449).
pub struct Level {
    pub mid: bool,
    loose: Rng,
}
impl Level {
    pub fn new(mid: bool) -> Level {
        Level { mid, loose: Rng::new(4099.0) }
    }
    /// A leaf's material with its own number over it.
    pub fn own(&mut self, mat: f64) -> f64 {
        mat + 0.449 * self.loose.next()
    }
    /// Its own number alone.
    pub fn loose(&mut self) -> f64 {
        0.449 * self.loose.next()
    }
    /// So many at the full level, half as many (no fewer than a half asks) at the middle one.
    pub fn half(&self, n: f64) -> f64 {
        if self.mid { (n / 2.0).ceil() } else { n }
    }
}

/// A plant in full and at its middle level, its bounds and its crown: as a tree is kept.
#[derive(Clone, Debug)]
pub struct Plant {
    pub full: Vec<f32>,
    pub mid: Vec<f32>,
    pub bark: V3,
    pub crown: V3,
    pub crown_size: V3,
    pub centre: V3,
    pub radius: f64,
}
/// Floats a corner.
pub const STRIDE: usize = 12;

/// A plant from its maker, run twice: in full, then at its middle level; its bounds and its crown worked out (today's `treeOf`).
pub fn plant_of(grow: impl Fn(&mut Level) -> Mesh) -> Plant {
    let m = grow(&mut Level::new(false));
    let mid = grow(&mut Level::new(true));
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    let mut all = [[f64::INFINITY; 3], [f64::NEG_INFINITY; 3]];
    for c in m.out.chunks_exact(STRIDE) {
        let leaf = crate::mesh::mat::LEAVES.contains(&(base::sums::round(c[9]) as u32));
        for k in 0..3 {
            let v = c[k];
            all[0][k] = all[0][k].min(v);
            all[1][k] = all[1][k].max(v);
            if leaf {
                lo[k] = lo[k].min(v);
                hi[k] = hi[k].max(v);
            }
        }
    }
    // (Its foot at the ground: nothing under it is seen.)
    all[0][1] = all[0][1].max(0.0);
    let centre = mul(add(all[0], all[1]), 0.5);
    let mut radius = 0f64;
    for c in m.out.chunks_exact(STRIDE).filter(|c| c[1] >= 0.0) {
        radius = radius.max(length([c[0] - centre[0], c[1] - centre[1], c[2] - centre[2]]));
    }
    let kept = |out: &[f64]| out.iter().map(|v| *v as f32).collect();
    Plant { full: kept(&m.out), mid: kept(&mid.out), bark: m.bark, crown: mul(add(lo, hi), 0.5), crown_size: mul(sub(hi, lo), 0.5), centre, radius }
}

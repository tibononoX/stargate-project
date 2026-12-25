// A grown skeleton made a tree: its thick wood one smooth surface, its thin wood tubes, its last shoots twig cards, its leaves cards on them, lit a clump at
// a time; its middle level from the same skeleton: the same wood coarser, its leaves fewer and bigger. As today's game meshes it, corner for corner.
use std::f64::consts::PI;

use base::sums::{cos, length, sin};

use crate::grow::{V3, add, cross, dot, mul, sub, unit};

pub(crate) mod fold;
mod fronds;
mod lay;
mod leaves;
pub mod packed;
pub mod tree;
mod wood;

/// Numbers a corner: its place, the way it is lit from, its colour (or the way its wood runs), its material, its two own.
pub const STRIDE: usize = 12;
/// Materials, as the trees' shader paints them: a bare twig, a cactus's skin (its ribs by u, a crest at each whole number; its spines along them by
/// v, m), a spray of leaves, bark, torn wood, a tuft's frond, a bamboo's culm (its wax, -1 a shoot in its sheaths, how dry, how far up it in its colour; u
/// round it, v how many internodes lie below, less an even number a culm: a node at each whole one, its branch and its groove on u 0 over an even one, 0.5
/// an odd one).
pub mod mat {
    pub const TWIG: f64 = 20.0;
    pub const CACTUS: f64 = 35.0;
    pub const SPRAY: f64 = 55.0;
    pub const BARK: f64 = 56.0;
    pub const TORN: f64 = 57.0;
    pub const PLUME: f64 = 58.0;
    pub const CULM: f64 = 59.0;
    /// A small plant's frond or leaf, its flower's head, a horsetail's whorl, cut by its kind's numbers (draw/shaders/herbs.wgsl); its stem, whose colour is its year's.
    pub const FROND: f64 = 60.0;
    pub const HEAD: f64 = 61.0;
    pub const WHORL: f64 = 62.0;
    pub const STEM: f64 = 63.0;
    /// What climbs a tree and hangs from it (draw/shaders/climbers.wgsl), its own number which of its trees show it: a rope or a stem, a card of leaves
    /// green all year, one whose leaves go with its host's, a card of strands, a shelf of fungus.
    pub const ROPE: f64 = 64.0;
    pub const CREEPER: f64 = 65.0;
    pub const CREEPER_FALLS: f64 = 66.0;
    pub const BEARD: f64 = 67.0;
    pub const SHELF: f64 = 68.0;
    /// A cholla's (draw/shaders/chollas.wgsl): a card of a joint in its coat of spines, a joint's own skin or bark, a chain of its fruit.
    pub const COAT: f64 = 69.0;
    pub const JOINT: f64 = 70.0;
    pub const CHAIN: f64 = 71.0;
    /// What is left on the ground (draw/shaders/remains.wgsl): dead wood, earth.
    pub const LEFT_WOOD: f64 = 72.0;
    pub const LEFT_EARTH: f64 = 73.0;
    /// Those that are leaves (a crown's, darker inside it): today's list whole, the hand-made trees' too.
    pub const LEAVES: [u32; 31] = [13, 12, 15, 17, 18, 19, 21, 22, 24, 25, 26, 27, 34, 38, 39, 40, 41, 42, 43, 46, 48, 49, 50, 51, 53, 55, 58, 60, 61, 62, 63];
}
type Uv = [f64; 2];

/// Corners as they are laid, three a triangle.
pub(crate) struct Mesh {
    pub out: Vec<f64>,
}
impl Mesh {
    pub fn corner(&mut self, p: V3, n: V3, col: V3, mat: f64, uv: Uv) {
        self.out.extend([p[0], p[1], p[2], n[0], n[1], n[2], col[0], col[1], col[2], mat, uv[0], uv[1]]);
    }
    pub fn tri(&mut self, p: [V3; 3], uv: [Uv; 3], col: V3, mat: f64, normals: [V3; 3]) {
        for i in 0..3 {
            self.corner(p[i], normals[i], col, mat, uv[i]);
        }
    }
    pub fn quad(&mut self, p: [V3; 4], uv: [Uv; 4], col: V3, mat: f64, n: [V3; 4]) {
        self.tri([p[0], p[1], p[2]], [uv[0], uv[1], uv[2]], col, mat, [n[0], n[1], n[2]]);
        self.tri([p[0], p[2], p[3]], [uv[0], uv[2], uv[3]], col, mat, [n[0], n[2], n[3]]);
    }
    pub fn triangles(&self) -> f64 {
        (self.out.len() / (3 * STRIDE)) as f64
    }
}
/// The level being made (0 in full, 1 its middle one, 2 its far one, made as the middle one is, simpler still), and the leaves' own numbers as they are
/// laid: a stream apart from the tree's.
pub(crate) struct Level {
    pub mid: bool,
    pub far: bool,
    loose: u32,
}
impl Level {
    pub fn new(level: usize) -> Level {
        Level { mid: level > 0, far: level > 1, loose: 4099 }
    }
    /// A leaf's material with its own number over it, 0 to 1 as 0.449 times it: what the season does to it.
    pub fn own_leaf(&mut self, mat: f64) -> f64 {
        self.loose = self.loose.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        mat + 0.449 * (f64::from(self.loose) / 4_294_967_296.0)
    }
}

/// The way wood runs, as a corner's colour carries it: any two pointing the same way round (ways, not directions).
fn way_of(d: V3) -> V3 {
    let w = unit(d);
    if dot(w, [0.2, 1.0, 0.1]) < 0.0 { mul(w, -1.0) } else { w }
}
/// A limb along points, its radius at each; u round it, v metres along; its colour the way it runs (the bark's is the tree's).
pub(crate) fn limb(m: &mut Mesh, pts: &[V3], radii: &[f64], sides: u32, mat: f64) {
    let mut along = 0.0;
    let mut prev: Option<(Vec<V3>, f64)> = None;
    let around = f64::from(sides);
    for i in 0..pts.len() {
        let way = unit(sub(pts[(i + 1).min(pts.len() - 1)], pts[i.saturating_sub(1)]));
        let u = unit(cross(way, if way[1].abs() > 0.95 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let w = cross(way, u);
        // (Today's wobble is none here: times one, as it is written.)
        let rr = radii[i];
        if i > 0 {
            along += length(sub(pts[i], pts[i - 1]));
        }
        let ring: Vec<V3> = (0..=sides)
            .map(|k| {
                let a = (f64::from(k) / around) * 2.0 * PI;
                add(pts[i], add(mul(u, cos(a) * rr), mul(w, sin(a) * rr)))
            })
            .collect();
        if let Some((before, v)) = &prev {
            let (cp, cc) = (pts[i - 1], pts[i]);
            let n = |p: V3, c: V3| unit(sub(p, c));
            for k in 0..sides as usize {
                let [a, b, c, d] = [before[k], before[k + 1], ring[k + 1], ring[k]];
                let (u0, u1) = (k as f64 / around, (k + 1) as f64 / around);
                m.quad([a, b, c, d], [[u0, *v], [u1, *v], [u1, along], [u0, along]], way_of(sub(cc, cp)), mat, [n(a, cp), n(b, cp), n(c, cc), n(d, cc)]);
            }
        }
        prev = Some((ring, along));
    }
}
/// A card from a to b, so wide to each side: u 0 to 1 along it, v -1 to 1 across; facing `up` round its line. `look`: the way each corner is lit from.
pub(crate) fn card(m: &mut Mesh, [a, b]: [V3; 2], wide: f64, up: V3, col: V3, mat: f64, look: impl Fn(V3) -> V3) {
    let side = unit(cross(unit(sub(b, a)), up));
    let [a0, a1, b0, b1] = [add(a, mul(side, -wide)), add(a, mul(side, wide)), add(b, mul(side, -wide)), add(b, mul(side, wide))];
    m.quad([a0, a1, b1, b0], [[0.0, -1.0], [0.0, 1.0], [1.0, 1.0], [1.0, -1.0]], col, mat, [look(a0), look(a1), look(b1), look(b0)]);
}

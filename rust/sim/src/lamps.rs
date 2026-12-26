//! The small lamps that light what is round them, whatever carries them: a chevron, a fire (docs/rust-plan/15-the-new-light, L3c). As many as wanted: each lights
//! no farther than its light shows, and a place asks those alone that reach it, by the ground round them cut in boxes, each with the list of its own.
use base::sums::sqrt;

type V3 = [f64; 3];

/// How many there may be at once: the first so many of those told are lit.
pub const MOST: usize = 128;
/// How many boxes a side the ground they light is cut in; the least one is, m.
pub const SIDE: usize = 24;
const LEAST_BOX: f64 = 1.0;
/// The least light worth asking for, as the scene's picture holds it: what a middling ground gives back of ten lamps that each end there is under one of a screen's 255.
pub const LEAST: f64 = 0.0002;
/// How big a flame is, by its square, m²: what keeps its light from growing without end beside it (the shader's `lampsNear_`).
pub const SOFT: f64 = 0.05;

/// One: where it is on the chart, m; its light by colour a metre from it, told as open as the eye is; how far it lights at the most, m (no end: as far as it shows).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lamp {
    pub at: V3,
    pub light: V3,
    pub far: f64,
    /// How spread what gives it is, m², past a flame (`SOFT`): what many small lights over a patch are as one.
    pub soft: f64,
}
/// How far its light shows, m.
pub fn reach(light: V3) -> f64 {
    let most = light.iter().fold(0.0, |a: f64, b| a.max(*b));
    sqrt((most / LEAST - SOFT).max(0.0))
}
/// How far the light of a face of so many m² shows, `light` of it by colour what each of its points is as bright as (the gate's disc, its kawoosh): at most as if it faced one.
pub fn face_reach(light: V3, wide: f64) -> f64 {
    reach(light.map(|c| c * wide))
}

/// As the card has them (`Gate_`, its last three): the boxes' first corner on the chart, x and z, how many of them a metre is, how many lamps there are; each one's place
/// and reach, then its light and how spread it is; each box's lamps, a bit each.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub grid: [f32; 4],
    pub lamps: [[[f32; 4]; 2]; MOST],
    pub boxes: [[u32; 4]; SIDE * SIDE],
}
impl Default for Block {
    fn default() -> Block {
        Block { grid: [0.0; 4], lamps: [[[0.0; 4]; 2]; MOST], boxes: [[0; 4]; SIDE * SIDE] }
    }
}

/// The nearest a value of `from..to` is to `at`, less it.
fn aside(at: f64, from: f64, to: f64) -> f64 {
    at.clamp(from, to) - at
}
/// All of them, laid out for the card: none that lights nothing.
pub fn block(all: &[Lamp]) -> Block {
    let mut out = Block::default();
    let lit: Vec<(Lamp, f64)> = all.iter().map(|l| (*l, reach(l.light).min(l.far))).filter(|(_, r)| *r > 0.0).take(MOST).collect();
    if lit.is_empty() {
        return out;
    }
    let edge = |k: usize, way: f64| lit.iter().map(|(l, r)| way * l.at[k] + r).fold(f64::NEG_INFINITY, f64::max) * way;
    let (from, to) = ([edge(0, -1.0), edge(2, -1.0)], [edge(0, 1.0), edge(2, 1.0)]);
    let wide = ((to[0] - from[0]).max(to[1] - from[1]) / SIDE as f64).max(LEAST_BOX);
    out.grid = [from[0], from[1], 1.0 / wide, lit.len() as f64].map(|v| v as f32);
    for (k, (l, r)) in lit.iter().enumerate() {
        out.lamps[k] = [[l.at[0] as f32, l.at[1] as f32, l.at[2] as f32, *r as f32], [l.light[0] as f32, l.light[1] as f32, l.light[2] as f32, l.soft as f32]];
        let [across, along] = [(l.at[0], from[0]), (l.at[2], from[1])].map(|(at, from)| {
            let of = |m: f64| (((m - from) / wide).max(0.0) as usize).min(SIDE - 1);
            of(at - r - wide)..=of(at + r + wide)
        });
        for i in along.flat_map(|j| across.clone().map(move |i| j * SIDE + i)) {
            let [x, z] = [from[0] + (i % SIDE) as f64 * wide, from[1] + (i / SIDE) as f64 * wide];
            // (A hair wider than it is: a place on its edge is rounded to either side of it.)
            let slack = 1e-3 * wide;
            let [dx, dz] = [aside(l.at[0], x - slack, x + wide + slack), aside(l.at[2], z - slack, z + wide + slack)];
            if dx * dx + dz * dz <= r * r {
                out.boxes[i][k / 32] |= 1 << (k % 32);
            }
        }
    }
    out
}
/// Which lamps a place of the chart asks, as the shader finds them.
pub fn asked(b: &Block, [x, z]: [f64; 2]) -> Vec<usize> {
    let [i, j] = [(x - f64::from(b.grid[0])) * f64::from(b.grid[2]), (z - f64::from(b.grid[1])) * f64::from(b.grid[2])];
    let side = SIDE as f64;
    if b.grid[3] < 0.5 || !(0.0..side).contains(&i) || !(0.0..side).contains(&j) {
        return Vec::new();
    }
    let mine = b.boxes[j as usize * SIDE + i as usize];
    (0..MOST).filter(|k| mine[k / 32] >> (k % 32) & 1 == 1).collect()
}
/// Their light on what faces `n` at a place, all of them asked (`every`) or its box's own alone: the shader's `lampsNear_`.
pub fn light_at(b: &Block, at: V3, n: V3, every: bool) -> V3 {
    let whose = if every { (0..b.grid[3] as usize).collect() } else { asked(b, [at[0], at[2]]) };
    let mut sum = [0.0; 3];
    for k in whose {
        let [place, light] = b.lamps[k].map(|v| v.map(f64::from));
        let v: V3 = core::array::from_fn(|c| place[c] - at[c]);
        let d2 = v.iter().map(|c| c * c).sum::<f64>();
        let far = (d2 / (place[3] * place[3])).min(1.0);
        let faces = (v.iter().zip(&n).map(|(a, b)| a * b).sum::<f64>() / sqrt(d2 + 0.01)).max(0.0);
        let ends = (1.0 - far * far) * (1.0 - far * far);
        for c in 0..3 {
            sum[c] += light[c] * faces * ends / (d2 + SOFT + light[3]);
        }
    }
    sum
}

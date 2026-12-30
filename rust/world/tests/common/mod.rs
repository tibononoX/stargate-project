#![allow(dead_code, clippy::unwrap_used)]

use base::bytemuck;
use base::num::*;
use world::given::{Lattices, World_};

pub const POINTS: usize = 100_000;

#[derive(Clone, Copy, bytemuck::Pod, bytemuck::Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
#[repr(C)]
pub struct Point {
    pub q: V3<f32>,
    pub over: f32,
    pub up: V3<f32>,
    pub px: f32,
    pub land: V2<f32>,
    pub climate: V3<f32>,
    pub pad: [f32; 3],
    /// How its squares have its land lie there: the way up its slope, how high it stands over its stream's bed.
    pub lies: V4<f32>,
}

pub fn given(kind: &str) -> (World_, Lattices) {
    let bytes = std::fs::read(format!("{}/tests/given/{kind}.bin", env!("CARGO_MANIFEST_DIR"))).unwrap();
    // (Written before a world's trees were told in its block, 208 bytes of it, and before its flat sheets were in its lattices.)
    let (w, l) = bytes.split_at(208);
    (as_far(w), as_far(l))
}

/// Places some 30 km round the eye, on the ball; each with a country of its own, as its seed has it.
pub fn points(world: &World_, n: usize) -> Vec<Point> {
    let mut seed = 1u32;
    let mut next = move || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    (0..n)
        .map(|_| {
            let (x, z) = (60_000.0 * next() - 30_000.0, 60_000.0 * next() - 30_000.0);
            let up = normalize(V3::new(x / world.R_, 1.0, z / world.R_));
            let q = V3::new(x, world.R_ * (up.y - 1.0), z);
            let land = V2::new((1.4 * next() - 0.2).max(0.0).min(1.0), (1.6 * next() - 0.6).max(0.0).min(1.0));
            let (over, climate) = (4500.0 * next() - 500.0, V3::new(40.0 * next() - 10.0, 3.0 * next(), 0.5 * next()));
            // (As steep as it is mountains, half and more where all is; its way up on its ground.)
            let (a, b) = ((1.2 * next() - 0.6) * land.x, (1.2 * next() - 0.6) * land.x);
            Point { q, over, up, px: 0.0, land, climate, pad: [0.0; 3], lies: V4::new(a, -(a * up.x + b * up.z) / up.y, b, next()) }
        })
        .collect()
}

pub fn eight<T: Wide + Copy>(p: &[Point], f: impl Fn(&Point) -> T) -> T::W {
    T::lanes(|k| f(&p[k]))
}

/// One point's answers: the land's height, what its slope lacks, its craters, how fresh they are, the sums.
pub type Answers = [f32; 10];

pub fn one(world: &World_, lattices: &Lattices, p: &Point, px: f32) -> Answers {
    let mut s = world::land::one::State::new(world, lattices);
    let h = s.reliefHere(p.q, p.land, p.over, p.climate, px, 3.0 * px, p.up, p.lies);
    let v = s.slopesHere(p.q, p.land, p.over, p.climate, px, 150.0, p.up, p.lies);
    let c = s.cratersHere(p.q, p.up, p.over, px, 7);
    let f = s.freshHere(p.q, p.up, p.over, px);
    let t = s.sumsHere(p.climate.x, p.climate.y);
    [h, v.x, v.y, v.z, c, f, t.x, t.y, t.z, t.w]
}

pub fn eights(world: &World_, lattices: &Lattices, p: &[Point], px: f32) -> [Answers; 8] {
    let mut s = world::land::eight::State::new(world, lattices);
    let on = M8::all(true);
    let (q, land, over, climate, up) = (eight(p, |p| p.q), eight(p, |p| p.land), eight(p, |p| p.over), eight(p, |p| p.climate), eight(p, |p| p.up));
    let lies = eight(p, |p| p.lies);
    let h = s.reliefHere(on, q, land, over, climate, px, 3.0 * px, up, lies);
    let v = s.slopesHere(on, q, land, over, climate, px, 150.0, up, lies);
    let c = s.cratersHere(on, q, up, over, px, 7);
    let f = s.freshHere(on, q, up, over, px);
    let t = s.sumsHere(on, climate.x, climate.y);
    let all = [h, v.x, v.y, v.z, c, f, t.x, t.y, t.z, t.w].map(F8::array);
    std::array::from_fn(|k| all.map(|a| a[k]))
}

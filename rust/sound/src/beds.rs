//! Wide sounds heard from the land that makes them: the land round the ear sampled on a ring, each wide sound's level at the ear and the sides it
//! comes from (the surf as a line along the shore, a river along its bed, leaves overhead and round, the insects from the grass). Asked a few
//! times a second, never on the sound's thread.
use base::glam::Vec3;

use crate::mixer::STREAMS;

/// What lies at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Water {
    Dry,
    Sea,
    Lake,
    /// How much it carries, 0 to 1.
    River(f32),
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    pub water: Water,
    /// 0 to 1.
    pub trees: f32,
    pub grass: f32,
}
pub const BARE: Patch = Patch { water: Water::Dry, trees: 0.0, grass: 0.0 };
/// The land, asked along the ground: at so many metres east (x) and north (z) of the ear.
pub trait Land {
    fn at(&self, east: f32, north: f32) -> Patch;
}
pub const DIRS: usize = 16;
pub const DISTS: [f32; 7] = [6.0, 15.0, 35.0, 80.0, 180.0, 400.0, 900.0];
/// The land round the ear: each direction's patches outwards, and what is right under it.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub here: Patch,
    pub out: [[Patch; DISTS.len()]; DIRS],
}
pub fn dir_of(k: usize) -> Vec3 {
    let a = k as f32 / DIRS as f32 * std::f32::consts::TAU;
    Vec3::new(a.sin(), 0.0, a.cos())
}
pub fn ring(land: &dyn Land) -> Ring {
    let mut out = [[BARE; DISTS.len()]; DIRS];
    for (k, row) in out.iter_mut().enumerate() {
        let d = dir_of(k);
        for (j, p) in row.iter_mut().enumerate() {
            *p = land.at(d.x * DISTS[j], d.z * DISTS[j]);
        }
    }
    Ring { here: land.at(0.0, 0.0), out }
}
/// A wide sound as heard: its level at the ear (dB over its level at a metre: add the row's), its sides, how spread, how far its mean is (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    pub db: f32,
    pub sides: [(Vec3, f32); STREAMS],
    pub spread: f32,
    pub far: f32,
}
pub const NONE: Heard = Heard { db: -200.0, sides: [(Vec3::Z, 0.0); STREAMS], spread: 1.0, far: 0.0 };
/// What makes a wide sound, and how it falls off: over an area (each ring as loud as the last, but for the ground's own hush), or along a line.
#[derive(Clone, Copy, Debug)]
pub enum Spread {
    /// Each patch's share (0 to 1), how far until it is lost in the ground (m), and its share right over the ear.
    Area(fn(&Patch) -> f32, f32, f32),
    /// Each patch's share, as a line nearest along each direction.
    Line(fn(&Patch) -> f32),
}
/// One wide sound from the ring; `above`: its share straight over the ear, heard from above.
pub fn heard(r: &Ring, spread: Spread) -> Heard {
    let mut power = [0.0f32; DIRS];
    let mut above = 0.0;
    let mut far = 0.0;
    match spread {
        Spread::Area(f, hush, over) => {
            above = f(&r.here) * over;
            for (k, row) in r.out.iter().enumerate() {
                for (j, p) in row.iter().enumerate() {
                    let w = f(p) * (-DISTS[j] / hush).exp() / DIRS as f32 * 0.4;
                    power[k] += w;
                    far += w * DISTS[j];
                }
            }
        }
        Spread::Line(f) => {
            for (k, row) in r.out.iter().enumerate() {
                let here = f(&r.here);
                if let Some(j) = (0..DISTS.len()).find(|j| f(&row[*j]) > 0.0) {
                    let d = if here > 0.0 { 1.0 } else if j == 0 { DISTS[0] * 0.5 } else { (DISTS[j - 1] * DISTS[j]).sqrt() };
                    let w = f(&row[j]) * std::f32::consts::TAU / DIRS as f32 / (2.0 * d) * (-d / 3000.0).exp();
                    power[k] += w;
                    far += w * d;
                }
            }
        }
    }
    let all = power.iter().sum::<f32>() + above;
    if all <= 1e-9 {
        return NONE;
    }
    let mut h = Heard { db: 10.0 * all.log10(), far: far / all, ..NONE };
    sides(&power, above, &mut h);
    h
}
/// Sixteen directions into four sides: centred on the strongest, each its directions' mean way and their share; what is above, up.
fn sides(power: &[f32; DIRS], above: f32, h: &mut Heard) {
    let all = power.iter().sum::<f32>() + above;
    let top = (0..DIRS).max_by(|a, b| power[*a].total_cmp(&power[*b])).unwrap_or(0);
    let mut spread = 0.0;
    for s in 0..STREAMS {
        let mut v = Vec3::ZERO;
        let mut p = 0.0;
        for i in 0..DIRS / STREAMS {
            let k = (top + DIRS - DIRS / STREAMS / 2 + s * (DIRS / STREAMS) + i) % DIRS;
            v += dir_of(k) * power[k];
            p += power[k];
        }
        if s == 0 {
            v += Vec3::Y * above;
            p += above;
        }
        let len = v.length();
        spread += if p > 0.0 { p - len } else { 0.0 };
        h.sides[s] = (if len > 1e-9 { v / len } else { Vec3::Y }, p / all);
    }
    h.spread = (0.25 + spread / all).clamp(0.25, 0.9);
}
pub fn trees(p: &Patch) -> f32 {
    p.trees
}
pub fn green(p: &Patch) -> f32 {
    (p.grass + 0.6 * p.trees).min(1.0)
}
pub fn shore(p: &Patch) -> f32 {
    if p.water == Water::Sea { 1.0 } else { 0.0 }
}
pub fn lake(p: &Patch) -> f32 {
    if p.water == Water::Lake { 1.0 } else { 0.0 }
}
pub fn river(p: &Patch) -> f32 {
    if let Water::River(f) = p.water { 0.3 + 0.7 * f } else { 0.0 }
}
pub fn wet(p: &Patch) -> f32 {
    if p.water == Water::Dry { 0.0 } else { 1.0 }
}
pub fn anywhere(_: &Patch) -> f32 {
    1.0
}

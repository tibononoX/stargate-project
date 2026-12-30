//! The wind, asked by place and hour: its speed and the way it comes from. Steady (no weather yet): its speed by the spot, today's breeze
//! (`spatial/air.ts` `breezeAt`), its way the planet's own winds there by their latitude (`world`'s `Winds::at`, given in the spot). Its gusts are
//! heard as they go by (`gust`): the breeze they are of stays the same. Storms will only change its answer.
use base::glam::Vec3;

use crate::dsp::smooth;

/// m/s at `BREEZE_AT` m over open ground.
pub const BREEZE: f32 = 6.0;
pub const BREEZE_AT: f32 = 10.0;
/// So many times the breeze, at the most, high in the free air.
const FREE_AIR: f32 = 2.5;
/// Where the wind is asked: how hard it blows over open ground, at `BREEZE_AT` m (m/s: `BREEZE`, till the weather says); how high over the ground
/// (m), how rough the ground is (its roughness length, m: ice 0.001, grass 0.03, woods 1), how far it stands over the land round it (m: a crest, or
/// under it a hollow), and the way the planet's winds come from there (a unit along the ground, in the ear's frame; none where it has none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub breeze: f32,
    pub high: f32,
    pub rough: f32,
    pub rise: f32,
    pub from: Vec3,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wind {
    /// m/s.
    pub speed: f32,
    /// The way it comes from (a unit, or none in a calm).
    pub from: Vec3,
}
/// How high the crowns stand over ground so rough, m; none where no wood stands.
pub fn crown(rough: f32) -> f32 {
    if rough > 0.1 { 10.0 * rough } else { 0.0 }
}
/// The wind at a spot at an hour (s of the world's clock).
pub fn wind(at: &Spot, _hour: f64) -> Wind {
    let z0 = at.rough.max(0.0002);
    let h = at.high.max(1.5);
    // (Under a wood's canopy, some ten times its roughness high, the wind falls away as it goes down: Cionco's, 2.5 a canopy.)
    let canopy = crown(z0);
    let top = h.max(canopy);
    let profile = ((top + z0) / z0).ln() / ((BREEZE_AT.max(canopy) + z0) / z0).ln() * if h < canopy { (-2.5 * (1.0 - h / canopy)).exp() } else { 1.0 };
    let exposed = 1.0 + 0.3 * (at.rise / 40.0).clamp(-1.0, 1.0) * (1.0 - (at.high.max(0.0) / 150.0).min(1.0));
    Wind { speed: (at.breeze * profile * exposed).min(FREE_AIR * at.breeze), from: at.from.normalize_or_zero() }
}
/// How the wind comes and goes at an instant (s), times its speed: a gust each quarter of a minute or so, a flurry each few seconds, quick to rise, slower to
/// fall; 1 in the mean. The same for all who ask at that instant.
pub fn gust(t: f64) -> f32 {
    let n: f32 = [(13.0, 0.26), (4.7, 0.15), (1.9, 0.07)].iter().enumerate().map(|(k, (long, much))| much * wander(t / long, k as u32)).sum();
    (1.25 * n).exp() / 1.04
}
/// From -1 to 1, another each whole number, quick to rise and slower to fall between them.
pub(crate) fn wander(t: f64, of: u32) -> f32 {
    let at = |k: f64| {
        let mut h = (k.rem_euclid(65_536.0) as u32).wrapping_mul(7).wrapping_add(of).wrapping_mul(0x9E37_79B9);
        h = (h ^ (h >> 16)).wrapping_mul(0x85EB_CA6B);
        ((h ^ (h >> 13)) >> 8) as f32 / (1u32 << 23) as f32 - 1.0
    };
    let (k, u) = (t.floor(), t.rem_euclid(1.0) as f32);
    let (a, b) = (at(k), at(k + 1.0));
    a + (b - a) * if b > a { smooth(0.0, 0.6, u) } else { smooth(0.0, 1.0, u) }
}
/// The gusts as they are seen to cross the grass and the trees (`draw/shaders/sway.wgsl` `blows_`, `grass/blade_corners.wgsl`): fronts one after another along the
/// wind, each as strong as its own number says; told each beat, so that what is heard is what goes by.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fronts {
    /// How many of them along the ear is now: whole where one has just come over it, less as time goes.
    pub at: f64,
    /// The way they come from (a unit along the ground, in the ear's frame).
    pub from: Vec3,
}
/// Fronts a metre; fronts a second.
pub const FRONTS: f64 = 0.045;
pub const FRONTS_PASS: f64 = 0.16;
/// How hard it blows in the mean of them, as they are drawn.
const DRAWN: f32 = 0.6125;
impl Fronts {
    /// How hard it blows so far from the ear (m), as it is drawn there.
    pub fn blows(&self, to: Vec3) -> f32 {
        let along = self.at - f64::from(to.dot(self.from)) * FRONTS;
        let front = along.rem_euclid(1.0) as f32;
        let own = (along.floor() * 0.618_034).rem_euclid(1.0) as f32;
        0.25 + smooth(1.0, 0.86, front) * smooth(0.0, 0.86, front) * (0.45 + 0.55 * own)
    }
    /// The same, times what it is in the mean, over all that is heard that way out to there; less up and down than one blade goes.
    pub fn heard(&self, to: Vec3) -> f32 {
        ([0.1, 0.25, 0.5].iter().map(|k| self.blows(to * *k)).sum::<f32>() / 3.0 / DRAWN).powf(0.7)
    }
}
/// The gust now at a place so far from the ear (m): it goes by with the wind, first where the wind comes from; the fronts seen, where some are.
pub fn gust_at(t: f64, w: &Wind, fronts: Option<Fronts>, to: Vec3) -> f32 {
    if let Some(f) = fronts {
        return f.heard(to);
    }
    gust(t + f64::from((to.dot(w.from) / w.speed.max(2.0)).clamp(-8.0, 8.0)))
}
/// A ground's roughness length (m) by what covers it: trees, grass and shrubs (0 to 1 each), the rest bare (snow and ice smoother).
pub fn rough_of(trees: f32, grass: f32, icy: bool) -> f32 {
    let bare = if icy { 0.001 } else { 0.01 };
    bare + 0.03 * grass.clamp(0.0, 1.0) + 1.0 * trees.clamp(0.0, 1.0)
}

//! The wind, asked by place and hour: its speed and the way it comes from. Steady (no weather yet): its speed by the spot, today's breeze
//! (`spatial/air.ts` `breezeAt`), its way the planet's own winds there by their latitude (`world`'s `Winds::at`, given in the spot). Gusts and
//! storms will only change its answer.
use base::glam::Vec3;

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
/// A ground's roughness length (m) by what covers it: trees, grass and shrubs (0 to 1 each), the rest bare (snow and ice smoother).
pub fn rough_of(trees: f32, grass: f32, icy: bool) -> f32 {
    let bare = if icy { 0.001 } else { 0.01 };
    bare + 0.03 * grass.clamp(0.0, 1.0) + 1.0 * trees.clamp(0.0, 1.0)
}

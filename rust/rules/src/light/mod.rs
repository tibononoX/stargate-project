//! Light through an air: what it scatters and takes, how much of a star's is left at each height, what the whole sky sends down, how a planet's air looks from
//! far off, its aurora.
pub mod air;
pub mod atmosphere;
pub mod aurora;
pub mod planet_air;
pub mod low_sun;
pub mod rim;
pub mod sky_light;
pub mod star_light;

use base::sums::pow;

pub type V3 = [f64; 3];

/// What a thing as bright as the Sun's light from Earth sends, cd/m².
pub const SUN_CD: f64 = 127_000.0;

/// How bright a colour is to the eye.
pub fn lum(c: V3) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}
pub fn each(f: impl FnMut(usize) -> f64) -> V3 {
    core::array::from_fn(f)
}
/// A colour as written (sRGB, 0 to 1) made light.
pub fn reflects(c: f64) -> f64 {
    if c <= 0.04045 { c / 12.92 } else { pow((c + 0.055) / 1.055, 2.4) }
}
/// Light, 0 to 1, as a screen's color is written (sRGB, 0 to 1): `reflects` the other way.
pub fn written(light: f64) -> f64 {
    if light <= 0.003_130_8 { 12.92 * light } else { 1.055 * pow(light, 1.0 / 2.4) - 0.055 }
}

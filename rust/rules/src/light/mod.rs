//! Light through an air: what it scatters and takes, how much of a star's is left at each height, what the whole sky sends down, how a planet's air looks from
//! far off, its aurora.
pub mod air;
pub mod atmosphere;
pub mod aurora;
pub mod planet_air;
pub mod sky_light;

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

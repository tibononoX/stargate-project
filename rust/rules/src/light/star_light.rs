//! What an eye has of a star's light, by its warmth: its colour, how much of its heat's worth an eye sees, how bright its surface is.
//! The science and its figures: docs/render-tricks/09-what-a-sun-looks-like.md, 17.1 and 17.2.
use base::sums::{exp, log, mix, pow};

use super::{V3, each, lum};

/// The Sun's surface, K, as `star_color` and the stars' own laws have it.
pub const SUN_K: f64 = 5778.0;
/// The Sun's surface to an eye outside the air, cd/m² (17.1).
pub const SUN_SURFACE: f64 = 1.85e9;

/// The eye's curves (CIE 1931) as Wyman, Sloan and Shirley fitted them in 2013: how much, where, how wide under and over it, nm.
type Lobe = (f64, f64, f64, f64);
const X: [Lobe; 3] = [(1.056, 599.8, 37.9, 31.0), (0.362, 442.0, 16.0, 26.7), (-0.065, 501.1, 20.4, 26.2)];
const Y: [Lobe; 2] = [(0.821, 568.8, 46.9, 40.5), (0.286, 530.9, 16.3, 31.1)];
const Z: [Lobe; 2] = [(1.217, 437.0, 11.8, 36.0), (0.681, 459.0, 26.0, 13.8)];
/// From the eye's three to a screen's red, green and blue, as light (sRGB's).
const TO_SCREEN: [V3; 3] = [[3.2406, -1.5372, -0.4986], [-0.9689, 1.8758, 0.0415], [0.0557, -0.2040, 1.0570]];
/// What an eye sees, nm, and by how much it is walked.
const SEEN: (i32, i32, usize) = (380, 780, 10);

fn curve(lobes: &[Lobe], nm: f64) -> f64 {
    lobes.iter().fold(0.0, |sum, (much, mid, under, over)| {
        let off = (nm - mid) / if nm < *mid { under } else { over };
        sum + much * exp(-0.5 * off * off)
    })
}
/// A black body's light at a warmth, as the eye's three; in units of its own.
fn in_the_eye(kelvin: f64) -> V3 {
    let mut sum = [0.0; 3];
    for nm in (SEEN.0..=SEEN.1).step_by(SEEN.2) {
        let nm = f64::from(nm);
        let sent = pow(560.0 / nm, 5.0) / (exp(1.438_777e7 / (nm * kelvin)) - 1.0);
        for (s, lobes) in sum.iter_mut().zip([&X[..], &Y[..], &Z[..]]) {
            *s += sent * curve(lobes, nm);
        }
    }
    sum
}
/// A colour made as bright as 1.
fn as_bright_as_one(c: V3) -> V3 {
    let l = lum(c);
    c.map(|v| v / l)
}
fn on_a_screen([x, y, z]: V3) -> V3 {
    each(|c| (TO_SCREEN[c][0] * x + TO_SCREEN[c][1] * y + TO_SCREEN[c][2] * z).max(0.0))
}

/// A black body's surface, beside the Sun's, as an eye has it.
pub fn surface(kelvin: f64) -> f64 {
    if kelvin > 0.0 { in_the_eye(kelvin)[1] / in_the_eye(SUN_K)[1] } else { 0.0 }
}
/// How much light an eye gets of a star so warm, for the same heat from the Sun: 1.
pub fn eye_share(kelvin: f64) -> f64 {
    if kelvin > 0.0 { surface(kelvin) * pow(SUN_K / kelvin, 4.0) } else { 0.0 }
}
/// The colour of a black body's light outside any air, the Sun's white, as bright as 1.
pub fn glow_color(kelvin: f64) -> V3 {
    let (own, sun) = (on_a_screen(in_the_eye(kelvin.max(COLDEST))), on_a_screen(in_the_eye(SUN_K)));
    as_bright_as_one(each(|c| own[c] / sun[c]))
}
/// Cooler than it, what little a body gives an eye is the darkest red: its colour is told as one so warm's, K.
const COLDEST: f64 = 1000.0;

/// What dwarf stars' light is to an eye with no air between, worked out from their spectra (Harre and Heller, 2021): K; red, green, blue, the most 1.
const DWARFS: [(f64, V3); 10] = [
    (2300.0, [1.0, 0.49, 0.14]),
    (3000.0, [1.0, 0.64, 0.29]),
    (3900.0, [1.0, 0.64, 0.35]),
    (4400.0, [1.0, 0.70, 0.47]),
    (5300.0, [1.0, 0.87, 0.75]),
    (5800.0, [1.0, 0.93, 0.905]),
    (6500.0, [0.87, 0.87, 1.0]),
    (10_000.0, [0.48, 0.59, 1.0]),
    (16_000.0, [0.41, 0.54, 1.0]),
    (55_000.0, [0.36, 0.49, 1.0]),
];
fn of_dwarfs(kelvin: f64) -> V3 {
    let last = DWARFS.len() - 1;
    let k = DWARFS.iter().position(|(t, _)| kelvin < *t).unwrap_or(last).clamp(1, last);
    let ((from, a), (to, b)) = (DWARFS[k - 1], DWARFS[k]);
    let way = (log(kelvin / from) / log(to / from)).clamp(0.0, 1.0);
    each(|c| mix(a[c], b[c], way))
}
/// The colour of a star's of the main sequence, the same way: red dwarfs less red than a black body as warm, hot stars bluer.
pub fn dwarf_color(kelvin: f64) -> V3 {
    let (own, sun) = (of_dwarfs(kelvin), of_dwarfs(SUN_K));
    as_bright_as_one(each(|c| own[c] / sun[c]))
}

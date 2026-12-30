//! What each kind of star has beside its edge, its spots and its corona, as the card draws it (draw/shaders/kinds.wgsl): two tones of its light, the one laid over
//! the other by its great cells, its straight bands or its poles; its oval; a black hole's disc, and the one hole that is seen from its world. Made with a face,
//! kept with it.
use base::sums::{exp, log, pow, sin_cos, smooth, sqrt};
use rules::collapsed::collapsed;
use rules::face::{Face, HoleDisc};
use rules::light::star_light::{SUN_K, glow_color, surface};
use rules::light::{V3, each, lum};
use rules::oval::Oval;
use rules::stars::{HoleView, Star, StellarKind};
use std::f64::consts::PI;

/// Which way its two tones are laid: the numbers kinds.wgsl knows them by.
const PLAIN: f64 = 0.0;
const CELLS: f64 = 1.0;
const BANDS: f64 = 2.0;
const POLES: f64 = 3.0;
pub(super) const DEAD: f64 = 4.0;
pub(super) const HOLE_DISC: f64 = 5.0;
pub(super) const HOLE: f64 = 6.0;
pub(super) const HOLE_BARE: f64 = 7.0;

/// How much of a face its paler tone takes, by cells (kinds.wgsl's own thresholds); by bands, few enough that each star's are counted (`banded`).
const PALE: f64 = 0.42;
/// How much brighter a brown dwarf's pale bands are than the whole of it: as Jupiter's zones over its belts.
const BANDED: f64 = 0.3;
/// A hole's disc by how it is seen: its height beside its width; how wide its swollen middle is, to its end, a share of its radius (a disc is thickest where it is hottest).
const FLAT: [f64; 2] = [0.07, 0.8];
const SWOLLEN: f64 = 0.15;
/// A neutron star's ground and its caps, where its beams go up from, beside its mean light (true ones are a tenth to a half hotter there).
const CAPS: [V3; 2] = [[0.8, 0.86, 0.92], [2.3, 2.1, 1.9]];
/// The strongest wind of a hot star beside a Wolf-Rayet's.
const WIND: f64 = 0.24;
/// A dead star's own radius, km, and how wide a hole of the Sun's mass would be: what its pull makes of its light.
const DEAD_KM: f64 = 11.8;
const HOLE_KM: f64 = 2.953;
/// How fast it darkens outwards, a share of what is true (all of it, nothing but its middle is seen): the dark glass's, as the star map's.
const DARKENS: f64 = 0.25;
/// The hole seen from its world (the owner's choice, 2026-12-23: the show's, for that world alone): how wide its disc there, radians from its middle; how far it lies over; the
/// disc's inner edge and its outer, in the hole's radii, whose middle is dark over a tenth of it.
pub(super) const SHOWN_WIDE: f64 = 13.0 * PI / 180.0;
const SHOWN_FLAT: f64 = 0.42;
pub(super) const SHOWN_FROM: [f64; 2] = [3.4, 32.0];
/// Its colours, from the show: near its mouth, along its arms, at its rim (docs/rust-plan/19-the-suns/03-the-lore.md).
const SHOWN_TONES: [V3; 2] = [[0.62, 0.74, 1.0], [0.60, 0.50, 0.72]];

/// A sun's own look, told with its face.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Look {
    pub kind: f64,
    /// Its waist over its pole, 1 round; a hole's disc: its height over its width.
    pub tall: f64,
    /// How wide it is drawn beside its star's own round radius.
    pub wide: f64,
    /// By its poles: the power of the sine of its latitude that takes it from one tone to the other. A hole's disc: its swollen middle.
    pub power: f64,
    /// Its darker tone and its paler, beside its mean light, by colour: between its cells and on them, its bands, its waist and its poles; a hole's rim and its middle.
    pub low: V3,
    pub high: V3,
    /// How many cells across it; a hole's disc: where its light is whole, a share of its radius; one with neither cells nor bands: how strong its wind is, a white dwarf 2.
    pub fine: f64,
}
impl Look {
    const NONE: Look = Look { kind: PLAIN, tall: 1.0, wide: 1.0, power: 1.0, low: [1.0; 3], high: [1.0; 3], fine: 0.0 };

    pub fn of(star: &Star, face: &Face, oval: Option<Oval>, seed: u32) -> Look {
        let t = star.temperature;
        if let Some(d) = &face.disc {
            return if collapsed(seed) { shown() } else { disc_of(d) };
        }
        if star.kind == StellarKind::BlackHole {
            return Look { kind: HOLE_BARE, ..Look::NONE };
        }
        if matches!(star.kind, StellarKind::NeutronStar | StellarKind::Pulsar | StellarKind::Magnetar) {
            // (Its light bent by its pull: over the half, all of its ground would be seen at once.)
            let pulls = (star.mass * HOLE_KM / DEAD_KM).min(0.49);
            return Look { kind: DEAD, power: 1.0 / (1.0 - pulls), low: CAPS[0], high: CAPS[1], ..Look::NONE };
        }
        if let Some(o) = oval {
            return oval_of(t, &o);
        }
        if let Some(c) = face.cells {
            let [low, high] = tones(t, c.bright, PALE);
            return Look { kind: CELLS, low, high, fine: c.across, ..Look::NONE };
        }
        if face.bands > 0.0 {
            let [low, high] = tones(t, BANDED * face.bands, banded(face.own));
            return Look { kind: BANDS, low, high, ..Look::NONE };
        }
        // (What its ground is from close: `sunOther_`, close.wgsl.)
        let fine = match star.kind {
            StellarKind::WolfRayet => 1.0,
            StellarKind::WhiteDwarf => 2.0,
            _ => blows(t),
        };
        Look { fine, ..Look::NONE }
    }
    /// How bright a hole's disc is there where one stands, so far from its middle, a share of its radius, beside its mean: never told less than that.
    pub fn bright_at(&self, r: f64) -> f64 {
        if self.kind == HOLE_DISC { lum(each(|c| self.high[c] * out_on(r, self.fine, each(|c| self.low[c] / self.high[c]))[c])).max(1.0) } else { 1.0 }
    }
    /// How much more or less light its disc gives than a round one's of its star's radius drawn as bright, seen with its axis so far from the way to it
    /// (the cosine): what it is drawn brighter by, so that it gives its own.
    pub fn of_round(&self, along: f64) -> f64 {
        let (waist, pole) = (self.wide, self.wide / self.tall);
        if self.kind == POLES { 1.0 / (waist * sqrt(waist * waist * along * along + pole * pole * (1.0 - along * along))) } else { 1.0 / (self.wide * self.wide) }
    }
}
/// How strong the wind is that a hot star's own light drives off it, a Wolf-Rayet's 1 (`sunWind_`, close.wgsl): none on one no hotter than Vega.
fn blows(kelvin: f64) -> f64 {
    WIND * smooth(10_000.0, 24_000.0, kelvin)
}
/// A light so warm, by colour, beside another's.
fn beside(kelvin: f64, own: f64) -> V3 {
    let (a, b, k) = (glow_color(kelvin), glow_color(own), surface(kelvin) / surface(own).max(1e-30));
    // (Where it has none of a colour, none is shown either way.)
    each(|c| if b[c] > 1e-6 { (k * a[c] / b[c]).max(1e-6) } else { 1.0 })
}
/// How warm a surface is that is so many times as bright as one so warm.
fn as_bright(own: f64, times: f64) -> f64 {
    let (mut low, mut high) = (0.4 * own, 2.0 * own);
    for _ in 0..30 {
        let mid = 0.5 * (low + high);
        if surface(mid) / surface(own) < times { low = mid } else { high = mid }
    }
    0.5 * (low + high)
}
/// The darker and the paler tone of a face so warm, whose paler parts are brighter than the whole by so much and take so much of it: together, its own light.
fn tones(own: f64, bright: f64, pale: f64) -> [V3; 2] {
    let high = beside(as_bright(own, 1.0 + bright), own);
    let low = beside(as_bright(own, ((1.0 - pale * (1.0 + bright)) / (1.0 - pale)).max(0.05)), own);
    let mean = each(|c| (1.0 - pale) * low[c] + pale * high[c]);
    [each(|c| low[c] / mean[c]), each(|c| high[c] / mean[c])]
}
/// How much of a brown dwarf's face its pale bands take, seen from over its waist: summed over its height, by the shader's own lines (kinds.wgsl `sunSoft_`, along its axis).
fn banded(own: f64) -> f64 {
    let number = |x: i32, y: i32, z: i32| {
        let h = (x as u32).wrapping_mul(374_761_393).wrapping_add((y as u32).wrapping_mul(668_265_263)).wrapping_add((z as u32).wrapping_mul(1_440_662_683));
        let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        f64::from((h ^ (h >> 16)) & 65535) / 65535.0
    };
    let round = |i: i32| (number(0, i, 0) + number(1, i, 0) + number(0, i, 1) + number(1, i, 1)) / 4.0;
    const STEPS: usize = 200;
    let (mut pale, mut all) = (0.0, 0.0);
    for i in 0..STEPS {
        let z = 2.0 * (i as f64 + 0.5) / STEPS as f64 - 1.0;
        let at = z * 4.5 + own;
        let f = at - at.floor();
        let m = round(at.floor() as i32) + (round(at.floor() as i32 + 1) - round(at.floor() as i32)) * f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
        let u = ((m - 0.36) / 0.28).clamp(0.0, 1.0);
        let wide = sqrt(1.0 - z * z);
        (pale, all) = (pale + wide * u * u * (3.0 - 2.0 * u), all + wide);
    }
    (pale / all).clamp(0.05, 0.9)
}
fn oval_of(own: f64, o: &Oval) -> Look {
    let (low, high) = (beside(o.waist_k, own), beside(o.pole_k, own));
    // (Their mean over all of its ball: its brightness goes as z to `power` from one to the other.)
    let mean = each(|c| low[c] + (high[c] - low[c]) / (o.power() + 1.0));
    Look { kind: POLES, tall: o.waist / o.pole, wide: o.waist, power: o.power(), low: each(|c| low[c] / mean[c]), high: each(|c| high[c] / mean[c]), fine: blows(own) }
}
/// A body's light so warm beside one so much warmer, by colour, both as bright: by the three ways of light a screen's colours are nearest to, so that none is ever
/// nought (`glow_color` gives a coal no blue at all, and a disc reddened by it was yellow, then green).
fn warmed(kelvin: f64, own: f64) -> V3 {
    let of = |t: f64| -> V3 {
        let c = [0.611e-6, 0.549e-6, 0.464e-6].map(|l| 1.0 / (exp(1.4388e-2 / (l * t)) - 1.0) * (exp(1.4388e-2 / (l * SUN_K)) - 1.0));
        c.map(|x| x / lum(c))
    };
    let (a, b) = (of(kelvin), of(own));
    each(|c| a[c] / b[c])
}
/// How bright a hole's disc is so far out, a share of its radius, its middle's light 1: by its two ends, as kinds.wgsl draws it (`holeWarm_`).
fn out_on(r: f64, from: f64, low: V3) -> V3 {
    let u = ((pow(r.max(from) / from, 0.75) - 1.0) / (pow(1.0 / from, 0.75) - 1.0)).clamp(0.0, 1.0);
    low.map(|c| exp(log(c.max(1e-9)) * u))
}
fn disc_of(d: &HoleDisc) -> Look {
    let (edge, within) = (d.view == HoleView::Edge, d.within.max(d.rim));
    // (Such a disc's warmth goes as its radius to the power -3/4: where it is as warm as its middle, from its rim.)
    let from = pow(d.rim / within, 4.0 / 3.0).clamp(0.05, 0.6);
    let k = pow(surface(d.rim) / surface(within), DARKENS);
    let low = warmed(d.rim, within).map(|c| k * c);
    let (tall, power) = if edge { (FLAT[0], SWOLLEN) } else { (FLAT[1], 0.0) };
    // (All of it together as bright as its star, its middle of its star's own colour: summed over it, its swollen middle over its line.)
    const STEPS: usize = 64;
    let mut sum = [0.0; 3];
    for i in 0..STEPS {
        for j in 0..STEPS {
            let (r, (s, c)) = ((i as f64 + 0.5) / STEPS as f64, sin_cos((j as f64 + 0.5) / STEPS as f64 * 0.5 * PI));
            let (x, y) = (r * c, r * s);
            let mut out = sqrt(x * x + (y / tall) * (y / tall));
            if power > 0.0 {
                out = out.min(r / power);
            }
            if out < 1.0 {
                let light = out_on(out, from, low);
                sum = each(|k| sum[k] + light[k] * 2.0 * r / (STEPS * STEPS) as f64);
            }
        }
    }
    Look { kind: HOLE_DISC, tall, wide: 1.0, power, low: low.map(|c| c / lum(sum)), high: [1.0 / lum(sum); 3], fine: from }
}
fn shown() -> Look {
    let [high, low] = SHOWN_TONES.map(|t| t.map(|c| c / lum(t)));
    Look { kind: HOLE, tall: SHOWN_FLAT, wide: 1.0, power: SHOWN_FROM[1], low, high, fine: SHOWN_FROM[0] }
}

//! The light the event horizon gives off now, as today's measures it from the surface itself (`web/src/lib/horizonGlow.ts`, to the bit): the picture
//! of the surface drawn a second time, very small, read back from the card, its mean colour; the light's colour is a slow mean of it, its strength
//! how far the picture now is from that mean, made larger. While it opens or closes the foam's light is said instead
//! (`sim::vortex::disc::glow_of`, its strength times how much the surface shows). Then an iris closing over it. No clock of its own and no chance:
//! the moments are those the pictures were asked at.
use base::sums::exp;

/// What the surface gives off now: the light's colour at strength 1; its strength now (0 when dark).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glow {
    pub color: [f64; 3],
    pub level: f64,
}

/// The strongest channel of the light's colour at strength 1.
pub const GLOW_PEAK: f64 = 1.1;
/// How much larger than the surface's own the flicker is on the ground, and its bounds.
pub const FLICKER_GAIN: f64 = 4.0;
pub const FLICKER_MIN: f64 = 0.55;
pub const FLICKER_MAX: f64 = 1.45;
/// Seconds over which the surface's mean light is taken (the flicker is measured against it).
const MEAN_SECONDS: f64 = 1.5;
/// Before anything is measured: the light of the default look.
pub const DEFAULT_GLOW_COLOR: [f64; 3] = [0.4, 0.64, 1.1];
/// The gate's iris takes this long to close or open, ms.
pub const IRIS_MS: f64 = 3000.0;

/// The mean colour (0 to 1) of a square picture of the disc, `size` across, four bytes a pixel (premultiplied, clear outside it), over the disc's own
/// area.
pub fn disc_average(pixels: &[u8], size: f64) -> [f64; 3] {
    let mut sum = [0.0; 3];
    for p in pixels.chunks_exact(4) {
        for (to, v) in sum.iter_mut().zip(p) {
            *to += f64::from(*v);
        }
    }
    let area = (std::f64::consts::PI / 4.0) * size * size * 255.0;
    sum.map(|v| v / area)
}

fn luminance(c: [f64; 3]) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}
/// A colour's hue at the light's strength: its strongest channel brought to `GLOW_PEAK`.
pub fn light_color(c: [f64; 3]) -> [f64; 3] {
    let top = f64::max(f64::max(c[0], c[1]), c[2]);
    if top <= 0.0 {
        return DEFAULT_GLOW_COLOR;
    }
    c.map(|v| (v / top) * GLOW_PEAK)
}

/// Follows the surface's measured light: a slow mean (its colour) and how far the light now is from it (the flicker).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Meter {
    mean: Option<[f64; 3]>,
    level: f64,
}
impl Default for Meter {
    fn default() -> Self {
        Meter { mean: None, level: 1.0 }
    }
}
impl Meter {
    /// One measurement (the surface's mean colour at full strength), `dt` seconds after the last.
    pub fn add(&mut self, avg: [f64; 3], dt: f64) -> Glow {
        let mean = match self.mean {
            None => avg,
            Some(mean) => {
                let k = 1.0 - exp(-f64::max(0.0, dt) / MEAN_SECONDS);
                [0, 1, 2].map(|i| mean[i] + (avg[i] - mean[i]) * k)
            }
        };
        self.mean = Some(mean);
        let l = luminance(mean);
        self.level = if l > 0.0 { f64::min(FLICKER_MAX, f64::max(FLICKER_MIN, 1.0 + FLICKER_GAIN * (luminance(avg) / l - 1.0))) } else { 1.0 };
        self.glow()
    }
    pub fn glow(&self) -> Glow {
        Glow { color: self.mean.map_or(DEFAULT_GLOW_COLOR, light_color), level: self.level }
    }
}

/// How much of the surface's light an iris lets out, `since` ms after it started closing, or opening.
pub fn past_iris(closed: bool, since: f64) -> f64 {
    let t = f64::min(1.0, f64::max(0.0, since / IRIS_MS));
    let k = t * t * (3.0 - 2.0 * t);
    if closed { 1.0 - k } else { k }
}
/// The light said last, past its iris (today's `shown`): `closed`, how the iris is or is going; `since`, ms since it began to move (no end of them:
/// it never did, or was found so).
pub fn shown(current: Option<Glow>, closed: bool, since: f64) -> Option<Glow> {
    let glow = current?;
    Some(if since < IRIS_MS {
        Glow { level: glow.level * past_iris(closed, since), ..glow }
    } else if closed {
        Glow { level: 0.0, ..glow }
    } else {
        glow
    })
}

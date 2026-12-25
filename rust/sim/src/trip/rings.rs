//! The tube as drawn round the eye (today's `tunnel.ts`, its second half): its own sway, and its rings from a little behind the eye to far ahead,
//! closer together the nearer, as the card reads them from a picture (`told`: `u_rings`).
use super::tunnel::{Tunnel, V3, least, most, place_along, unit};
use base::sums::{exp, log, sin};
use std::f64::consts::PI;

/// Its own sway, to its side and over, in its radii: how far at most, over how long a stretch.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sway {
    pub far: f64,
    pub long: f64,
}
/// Where its sway has it, so far along (its radii), by its seed: two slow waves each way, none a multiple of another. To its side, over.
pub fn sway_at(Sway { far, long }: Sway, along: f64, seed: u32) -> [f64; 2] {
    let k = (2.0 * PI) / long;
    let p = f64::from(seed % 997) * 0.731;
    [
        far * (0.62 * sin(k * along + p) + 0.38 * sin(1.73 * k * along + 2.1 * p + 1.3)),
        far * (0.62 * sin(0.83 * k * along + 1.7 * p + 2.2) + 0.38 * sin(1.49 * k * along + 0.6 * p + 4.1)),
    ]
}

/// The tube's rings: how many, from how far (behind the eye), and the two numbers of their spacing (the shaders have the same).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rings {
    pub many: usize,
    pub from: f64,
    pub wide: f64,
    pub k: f64,
}
pub const RINGS: Rings = Rings { many: 300, from: -3.0, wide: 26.7, k: 0.0075 };
/// Numbers kept a ring: its middle and how far along, its side, its over (the card reads them from a picture of that many rows of 4).
pub const ROWS: usize = 3;

/// How far ahead that ring is, in radii.
pub fn ring_far(i: f64) -> f64 {
    RINGS.from + RINGS.wide * (exp(RINGS.k * i) - 1.0)
}
/// The number of the ring so far ahead (between two: a fraction).
pub fn ring_at(far: f64) -> f64 {
    least(RINGS.many as f64 - 1.001, most(0.0, log((far - RINGS.from) / RINGS.wide + 1.0) / RINGS.k))
}

/// Where the tube is round the eye: `u` along the way, so much of it (`left`, radii) to go, `gone` radii behind.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Along {
    pub u: f64,
    pub left: f64,
    pub gone: f64,
    /// How straight it is drawn ahead, 0 (its own bends) to 1.
    pub straight: f64,
}
impl Along {
    /// A place of it so far ahead, straightened: on from here the way it goes here, its two sides as here.
    fn drawn(&self, far: f64, here: &[f64; 12], (mut middle, mut held): (V3, [f64; 12])) -> (V3, [f64; 12]) {
        if self.straight > 0.0 {
            let on = |a: f64, b: f64| a + (b - a) * self.straight;
            for j in 0..3 {
                middle[j] = on(middle[j], here[3 + j] * far);
            }
            for j in 3..12 {
                held[j] = on(held[j], here[j]);
            }
            for k in [6, 9] {
                let one = unit([held[k], held[k + 1], held[k + 2]]);
                held[k..k + 3].copy_from_slice(&one);
            }
        }
        (middle, held)
    }
}

/// A place so far ahead as seen from the tube's middle where the eye is (`here`, swayed by `hx`, `hy`): its middle, and the place itself.
fn ahead(tunnel: &Tunnel, at: (f64, f64), here: &[f64; 12], [hx, hy]: [f64; 2], [x, y]: [f64; 2]) -> (V3, [f64; 12]) {
    let (u, big) = at;
    let held = place_along(tunnel, u);
    let mut out = [0.0; 3];
    for j in 0..3 {
        out[j] = (held[j] - here[j]) * big + held[6 + j] * x + held[9 + j] * y - here[6 + j] * hx - here[9 + j] * hy;
    }
    (out, held)
}

/// Where the tube's middle is so far ahead (its radii), from its middle where the eye is.
pub fn ahead_of(tunnel: &Tunnel, along: Along, sway: Sway, seed: u32, far: f64) -> V3 {
    let Along { u, left, gone, .. } = along;
    let big = left / most(1e-6, 1.0 - u);
    let here = place_along(tunnel, u);
    along.drawn(far, &here, ahead(tunnel, (u + far / big, big), &here, sway_at(sway, gone, seed), sway_at(sway, gone + far, seed))).0
}
/// Its rings, as seen from the tube's middle where the eye is: each one's middle and how far ahead it is, its side and its over, into `out` (`ROWS`
/// rows of `RINGS.many`, 4 numbers each; the fourth of the last two rows is left as it was, 0).
pub fn rings_of(tunnel: &Tunnel, along: Along, sway: Sway, seed: u32, out: &mut [f32]) {
    let Along { u, left, gone, .. } = along;
    // (What is left of the way, as long as it is to be: a copy of it, so many radii long.)
    let share = most(1e-6, 1.0 - u);
    let big = left / share;
    let here = place_along(tunnel, u);
    let swayed = sway_at(sway, gone, seed);
    let n = RINGS.many;
    for i in 0..n {
        let far = ring_far(i as f64);
        let (middle, held) = along.drawn(far, &here, ahead(tunnel, (u + far / big, big), &here, swayed, sway_at(sway, gone + far, seed)));
        for j in 0..3 {
            out[4 * i + j] = middle[j] as f32;
            out[4 * (n + i) + j] = held[6 + j] as f32;
            out[4 * (2 * n + i) + j] = held[9 + j] as f32;
        }
        out[4 * i + 3] = far as f32;
    }
}

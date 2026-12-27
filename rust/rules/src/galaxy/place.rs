//! How thick with stars the galaxy is at a place, and where an address is. A glyph is a direction, two a sheet, three sheets meet at one point; equal steps of
//! that space hold equal shares of the stars.
use base::sums::{asinh, atan2, cos, cosh, exp, log, power, sin, tan, tanh};
use std::f64::consts::PI;

use crate::RAD;
use crate::address::ADDRESS_LENGTH;
use crate::glyphs::{GLYPHS, glyph_by_letter};
use crate::light::V3;
use crate::vec3::{cross3, dot3};
use base::sums::length;

pub mod way;

/// Light years.
const RADIUS: f64 = 52_000.0;
const STARS: f64 = 2e11;
/// Its thin disc, the thick one, its halo: their share of the stars, how high they go.
const LAYERS: [(f64, f64); 3] = [(0.86, 980.0), (0.125, 2900.0), (0.015, 7500.0)];
const STEPS: usize = 2000;
/// Each constellation's middle in our sky: hours, degrees; in the order addresses have the glyphs.
const SKY: [(f64, f64); 38] = [
    (11.4, -16.0),
    (13.4, -4.0),
    (14.7, 31.0),
    (13.1, -47.0),
    (15.2, -15.0),
    (15.8, 11.0),
    (16.0, -52.0),
    (16.9, -31.0),
    (18.6, -41.0),
    (18.7, -10.0),
    (18.4, -29.0),
    (19.7, 3.0),
    (20.9, -36.0),
    (21.0, -18.0),
    (22.3, -31.0),
    (21.2, 8.0),
    (22.3, -11.0),
    (22.7, 20.0),
    (0.4, -32.0),
    (0.5, 14.0),
    (0.8, 37.0),
    (2.2, 31.0),
    (2.6, 21.0),
    (3.2, 45.0),
    (1.7, -7.0),
    (4.7, 15.0),
    (6.1, 42.0),
    (3.3, -29.0),
    (5.6, 6.0),
    (7.7, 6.0),
    (7.1, 1.0),
    (7.1, 23.0),
    (9.5, -9.0),
    (8.0, 47.0),
    (8.6, 20.0),
    (10.3, -3.0),
    (10.2, 32.0),
    (10.7, 13.0),
];
/// The galaxy's axes in the sky's.
const GALACTIC: [V3; 3] = [[-0.0548756, -0.8734371, -0.483835], [0.4941094, -0.4448296, 0.7469822], [-0.8676661, -0.1980764, 0.4559838]];
const GLYPHS_OF_AN_ADDRESS: usize = SKY.len();
/// Three pairs of glyphs, each its own signals' delays; how that space spreads over the galaxy: far from its middle, round it, high.
const DELAYS: usize = 3 * GLYPHS_OF_AN_ADDRESS * GLYPHS_OF_AN_ADDRESS;
const SPREADS: [usize; 3] = [201, 49, 201];
static CHART: &[u8] = include_bytes!("chart.f64");
static SUNS: &[u8] = include_bytes!("suns.f64");

fn numbers(bytes: &[u8]) -> Vec<f64> {
    bytes.chunks_exact(8).map(|b| f64::from_le_bytes(b.try_into().unwrap_or_default())).collect()
}
/// The sun of a world the show names.
#[derive(Clone, Copy, Debug)]
pub struct Sun {
    pub seed: u32,
    pub at: V3,
    pub luminosity: f64,
    pub temperature: f64,
}
/// What is worked out once of it: some 60 KB.
pub struct Galaxy {
    /// The mass within each distance from its middle.
    within: Vec<f64>,
    all: f64,
    chart: Vec<f64>,
    pub suns: Vec<Sun>,
}
impl Default for Galaxy {
    fn default() -> Galaxy {
        Galaxy::new()
    }
}
fn disc(r: f64) -> f64 {
    exp(-r / 11_000.0)
}
fn bulge(r: f64) -> f64 {
    2.2 * exp(-(r / 3600.0 * (r / 3600.0)))
}
/// Four arms: where they are, as an angle, so far from the middle; how much they draw in there.
pub(super) fn arm_angle(r: f64) -> f64 {
    log(r.max(4000.0) / 4000.0) / tan(12.5 * RAD)
}
pub(super) fn arm_share(r: f64) -> f64 {
    (0.85 * (r / 12_000.0).min(1.0) * disc(r)) / (disc(r) + bulge(r))
}
/// The height so many of the stars are lower than.
fn height_at(share: f64) -> f64 {
    let below = |z: f64| LAYERS.iter().fold(0.0, |sum, (s, h)| sum + (s * (1.0 + tanh(z / 2.0 / h))) / 2.0);
    let (mut lo, mut hi) = (-30_000.0, 30_000.0);
    for _ in 0..40 {
        let m = (lo + hi) / 2.0;
        if below(m) < share { lo = m } else { hi = m }
    }
    lo
}
/// Where a value stands in a rising table, 0 to 1.
fn share_of(table: &[f64], v: f64) -> f64 {
    let (mut lo, mut hi) = (0, table.len() - 1);
    while hi - lo > 1 {
        let m = (lo + hi) >> 1;
        if table[m] <= v { lo = m } else { hi = m }
    }
    let wide = table[hi] - table[lo];
    (lo as f64 + ((v - table[lo]) / if wide == 0.0 { 1.0 } else { wide }).max(0.0).min(1.0)) / (table.len() - 1) as f64
}

impl Galaxy {
    pub fn new() -> Galaxy {
        let mut within = vec![0.0; STEPS + 1];
        for i in 0..STEPS {
            let r = ((i as f64 + 0.5) / STEPS as f64) * RADIUS;
            within[i + 1] = within[i] + (disc(r) + bulge(r)) * r;
        }
        let suns = numbers(SUNS);
        let suns = suns.chunks_exact(6).map(|v| Sun { seed: v[0] as u32, at: [v[1], v[2], v[3]], luminosity: v[4], temperature: v[5] });
        Galaxy { all: within[STEPS], within, chart: numbers(CHART), suns: suns.collect() }
    }
    /// How much of its stars is nearer its middle than so far, 0 to 1.
    pub(super) fn share_within(&self, r: f64) -> f64 {
        let at = (r / RADIUS * STEPS as f64).clamp(0.0, STEPS as f64);
        let k = (at as usize).min(STEPS - 1);
        (self.within[k] + (self.within[k + 1] - self.within[k]) * (at - k as f64)) / self.all
    }
    /// Stars in a cubic light year.
    pub fn stars_at(&self, [x, y, z]: V3) -> f64 {
        let r = length([x, y]);
        let surface = (STARS / (2.0 * PI * self.all * (RADIUS / STEPS as f64))) * (disc(r) + bulge(r)) * (1.0 + arm_share(r) * cos(4.0 * (atan2(y, x) - arm_angle(r))));
        surface
            * LAYERS.iter().fold(0.0, |sum, (share, height)| {
                let c = cosh(z / 2.0 / height);
                sum + share / (4.0 * height * (c * c))
            })
    }
    /// A world's: where the show's are, or where its address is: the book's (Earth's, whose sun is among none of them), or its seed's own. Light years.
    pub fn place_of_seed(&self, seed: u32) -> Option<V3> {
        let named = self.suns.iter().find(|s| s.seed == seed).map(|s| s.at);
        let book = || crate::canon::canon_of(seed).and_then(|c| self.place_of(c.address));
        named.or_else(book).or_else(|| self.place_of(&crate::address::seeded_address(seed, |_| false)?.0))
    }
    /// None: not six of the 38 glyphs, each once.
    pub fn place_of(&self, address: &str) -> Option<V3> {
        self.glyphs_of(address).map(|at| self.named(&at))
    }
    /// An address's glyphs, as the dial numbers them.
    fn glyphs_of(&self, address: &str) -> Option<Vec<usize>> {
        let dial: Vec<char> = GLYPHS.iter().filter(|g| !g.exclusive).map(|g| g.letter).collect();
        let at: Vec<usize> = address.chars().filter_map(|c| dial.iter().position(|l| *l == c).filter(|_| glyph_by_letter(c).is_some())).collect();
        let once = (0..at.len()).all(|k| !at[..k].contains(&at[k]));
        (at.len() == ADDRESS_LENGTH && address.chars().count() == ADDRESS_LENGTH && once).then_some(at)
    }
    fn named(&self, address: &[usize]) -> V3 {
        let s = self.met(address);
        let far = length([s[0], s[1]]);
        let far = if far == 0.0 { 1e-9 } else { far };
        self.spread(far, atan2(s[1], s[0]), s[2] / far)
    }
    /// Where an address's three sheets meet, in subspace.
    fn met(&self, address: &[usize]) -> V3 {
        let ways: [V3; ADDRESS_LENGTH] = core::array::from_fn(|k| direction(address[k]));
        let normals: [V3; 3] = core::array::from_fn(|k| core::array::from_fn(|i| ways[2 * k][i] - ways[2 * k + 1][i]));
        let delays: [f64; 3] = core::array::from_fn(|k| self.chart[(k * GLYPHS_OF_AN_ADDRESS + address[2 * k]) * GLYPHS_OF_AN_ADDRESS + address[2 * k + 1]]);
        let [p, q, r] = normals;
        let c = [cross3(q, r), cross3(r, p), cross3(p, q)];
        let d = dot3(p, c[0]);
        core::array::from_fn(|i| (0..3).fold(0.0, |sum, k| sum + delays[k] * (c[k][i] / d)))
    }
    fn spread(&self, far: f64, angle: f64, rise: f64) -> V3 {
        let (fars, rest) = self.chart[DELAYS..].split_at(SPREADS[0]);
        let (rounds, highs) = rest.split_at(SPREADS[1]);
        let r = share_of(&self.within, share_of(fars, log(far)) * self.all) * RADIUS;
        // The arms draw the places in.
        let even = -PI + 2.0 * PI * share_of(rounds, angle);
        let (share, arm) = (arm_share(r), arm_angle(r));
        let (mut lo, mut hi) = (even - 0.3, even + 0.3);
        for _ in 0..36 {
            let m = (lo + hi) / 2.0;
            if m + (share / 4.0) * sin(4.0 * (m - arm)) < even { lo = m } else { hi = m }
        }
        [r * cos(lo), r * sin(lo), height_at(share_of(&highs[..SPREADS[2]], asinh(rise)))]
    }
}
/// A glyph's, in the galaxy's axes.
fn direction(glyph: usize) -> V3 {
    let (hours, dec) = SKY[glyph];
    way_of(hours, dec)
}
/// A way in our sky, hours and degrees, in the galaxy's axes.
pub(super) fn way_of(hours: f64, dec: f64) -> V3 {
    let e = [cos(dec * RAD) * cos(hours * 15.0 * RAD), cos(dec * RAD) * sin(hours * 15.0 * RAD), sin(dec * RAD)];
    GALACTIC.map(|g| g[0] * e[0] + g[1] * e[1] + g[2] * e[2])
}
/// A magnitude as a share of one of 0.
pub(super) fn of_magnitude(mag: f64) -> f64 {
    power(10.0, -0.4 * mag)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Earth, whose sun is not among the show's, is where its address puts it, as whoever dials it finds it: on our Sun's own ring (ticket 161).
    #[test]
    fn earth_is_where_its_address_is() {
        let g = Galaxy::new();
        let at = g.place_of_seed(0).expect("a place");
        assert_eq!(Some(at), g.place_of("bZEjKc"));
        let far = length([at[0], at[1]]);
        assert!((26_000.0..27_500.0).contains(&far), "{far} light years from the middle");
    }
    /// Every world of the book has a place in the galaxy, its address one of its own.
    #[test]
    fn every_world_of_the_book_has_a_place() {
        let g = Galaxy::new();
        assert!(crate::canon::CANON.iter().all(|c| g.place_of_seed(c.seed).is_some()));
    }
}

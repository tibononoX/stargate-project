//! The galaxies near enough to be seen from a place in ours: those of our sky where they are, and the show's.
use base::sums::{atan, cos, length, log10, sin};
use serde::Serialize;
use std::f64::consts::PI;

use super::place::of_magnitude;
use super::{SUN, TEN_PC, dust_between};
use crate::RAD;
use crate::light::V3;
use crate::vec3::{cross3, dot3};

/// How its light falls off from its middle, its disc's edge 1: its disc, its bulge.
pub const SMUDGE_FALL: f64 = 0.35;
pub const SMUDGE_BULGE: f64 = 0.07;
const FAINTEST: f64 = 10.0;

struct Other {
    id: &'static str,
    /// From the Earth: galactic longitude and latitude, degrees; light years; how narrow its disc looks; how far it is turned, degrees.
    seen: [f64; 5],
    radius: f64,
    /// Its absolute magnitude.
    abs: f64,
    irregular: bool,
    color: V3,
}
const fn other(id: &'static str, seen: [f64; 5], radius: f64, abs: f64, irregular: bool, color: V3) -> Other {
    Other { id, seen, radius, abs, irregular, color }
}
const OTHERS: [Other; 7] = [
    other("lmc", [280.5, -32.9, 163_000.0, 0.85, 170.0], 7000.0, -18.1, true, [0.92, 0.95, 1.0]),
    other("smc", [302.8, -44.3, 203_000.0, 0.6, 45.0], 3500.0, -16.8, true, [0.92, 0.95, 1.0]),
    other("andromeda", [121.2, -21.6, 2_540_000.0, 0.31, 38.0], 67_000.0, -21.5, false, [1.0, 0.93, 0.82]),
    other("triangulum", [133.6, -31.3, 2_730_000.0, 0.6, 23.0], 30_000.0, -18.8, false, [0.95, 0.96, 1.0]),
    other("pegasus", [205.0, 38.0, 3_000_000.0, 0.5, 120.0], 50_000.0, -20.5, false, [0.97, 0.96, 1.0]),
    other("ida", [62.0, -55.0, 5_200_000.0, 0.4, 70.0], 60_000.0, -21.0, false, [1.0, 0.94, 0.86]),
    other("destiny", [300.0, 20.0, 4e9, 0.7, 10.0], 50_000.0, -21.0, false, [1.0, 0.95, 0.9]),
];
fn unit(v: V3) -> V3 {
    let l = length(v);
    v.map(|c| c / l)
}
impl Other {
    fn placed(&self) -> (V3, V3) {
        let [l, b, far, q, angle] = self.seen;
        let way = [cos(b * RAD) * cos(l * RAD), cos(b * RAD) * sin(l * RAD), sin(b * RAD)];
        let side = unit(cross3(way, [0.0, 0.0, 1.0]));
        let up = cross3(side, way);
        let tilt = cross3(way, unit(core::array::from_fn(|i| side[i] * cos(angle * RAD) + up[i] * sin(angle * RAD))));
        (core::array::from_fn(|i| SUN[i] + way[i] * far), unit(core::array::from_fn(|i| -way[i] * q + tilt[i] * (1.0 - q * q).sqrt())))
    }
}
/// `wide`: its disc's radius, radians; `light`: at its middle, a steradian, by colour, a share of a star of magnitude 0.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct GalaxySeen {
    pub id: &'static str,
    pub way: V3,
    pub wide: f64,
    pub axis: V3,
    pub bulge: f64,
    pub light: V3,
    pub lumpy: f64,
    pub mag: f64,
}
/// In ours' own ways as today's have them (galaxies.ts `frameOf`): a quarter turn from those its stars are in.
fn own(v: V3) -> V3 {
    [-v[1], v[0], v[2]]
}
pub fn galaxies_from(place: V3) -> Vec<GalaxySeen> {
    let seen = |g: &Other| {
        let (at, axis) = g.placed();
        let to = [at[0] - place[0], at[1] - place[1], at[2] - place[2]];
        let far = length(to);
        let way = to.map(|v| v / far);
        let mag = g.abs + 5.0 * log10(far / TEN_PC) + dust_between(place, core::array::from_fn(|k| place[k] + way[k] * 60_000.0));
        let (wide, bulge) = (atan(g.radius / far), if g.irregular { 0.5 } else { 3.0 });
        let sum = 2.0 * PI * (SMUDGE_FALL * SMUDGE_FALL) + bulge * PI * (SMUDGE_BULGE * SMUDGE_BULGE);
        let middle = of_magnitude(mag) / (wide * wide * dot3(axis, way).abs().max(0.1) * sum);
        (mag <= FAINTEST).then(|| GalaxySeen { id: g.id, way: own(way), wide, axis: own(axis), bulge, light: g.color.map(|c| c * middle), lumpy: f64::from(g.irregular), mag })
    };
    OTHERS.iter().filter_map(seen).collect()
}

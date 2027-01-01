//! A world's colours as they are written, in its summer; what it reflects on the whole by them and its map.
use base::sums::pow;
use rules::color::Rgb;
use rules::environment::{Biome, Environment, Variant};
use rules::heavens::{CLOUD_DEPTH, Veil, planet_albedo};
use rules::light::air::AirLayers;
use rules::light::{V3, each, reflects};
use rules::palette::land_cover;

use crate::map::GlobeMap;
use crate::map::ways::way_face;
use crate::map::ways::CHANNELS;

pub(super) fn of(c: Rgb, k: f64) -> V3 {
    [(c.r / 255.0) * k, (c.g / 255.0) * k, (c.b / 255.0) * k]
}

/// Its colours as they are written: its grass, its leaves, its rock, its woods' floor.
#[derive(Clone, Copy, Debug)]
pub struct Colors {
    pub grass: V3,
    pub leaf: V3,
    pub soil: V3,
    pub rock: V3,
    pub floor: V3,
}
/// Its bedrock's colour, as its ground and its own stones are painted.
pub fn rock_of(env: &Environment, seed: u32) -> [f64; 3] {
    colors_of(env, seed).rock
}
pub(super) fn colors_of(env: &Environment, seed: u32) -> Colors {
    let c = land_cover(&in_summer(env), seed);
    Colors { grass: of(c.grass, 1.0), leaf: of(c.forest, 1.3), soil: [0.4, 0.325, 0.22], rock: of(c.rock, 1.0), floor: [0.33, 0.25, 0.155] }
}
/// What the planet reflects on the whole: its sea, its ice and its land as its map has them, under its air and its clouds.
pub(super) fn reflected(map: &GlobeMap, env: &Environment, colors: &Colors, air: AirLayers) -> (V3, ByPlace) {
    let (water, cold) = (map.kit.no_water == 0.0 && map.land.sea > 0.0, if map.kit.no_water == 0.0 { -1.0 } else { map.kit.caps });
    let (mut all, mut sea, mut ice) = (0.0, 0.0, 0.0);
    let mut places = vec![[0.0f64; 3]; 6 * PLACES * PLACES];
    for (c, (cell, climate)) in map.cells.chunks_exact(CHANNELS).zip(map.climate.chunks_exact(CHANNELS)).enumerate() {
        let on = |k: usize| (2 * k + 1) as f64 / map.size as f64 - 1.0;
        let (a, b) = (on(c % map.size), on(c / map.size % map.size));
        let w = pow(1.0 + a * a + b * b, -1.5);
        let there = &mut places[ByPlace::of(c / (map.size * map.size), c / map.size % map.size * PLACES / map.size, c % map.size * PLACES / map.size)];
        (all, there[0]) = (all + w, there[0] + w);
        if f64::from(cell[1]) + f64::from(climate[0]) < cold {
            (ice, there[2]) = (ice + w, there[2] + w);
        } else if water && cell[0] < 0.0 {
            (sea, there[1]) = (sea + w, there[1] + w);
        }
    }
    let leaf = colors.leaf.map(|v| v / 1.3 * 1.02);
    let land = each(|c| (reflects(colors.grass[c]) + reflects(leaf[c]) + reflects(colors.soil[c]) + reflects(colors.rock[c])) / 4.0);
    let clouds = if env.atmosphere.pressure > 0.0 { env.atmosphere.clouds } else { 0.0 };
    let veil = Veil { air, clouds, cloud_depth: CLOUD_DEPTH };
    let of = |[all, sea, ice]: [f64; 3]| planet_albedo(&veil, sea / all, ice / all, land);
    (of([all, sea, ice]), ByPlace(places.into_iter().map(of).collect()))
}
/// How many places of each side of the map's six faces are told apart in what it reflects by place.
const PLACES: usize = 16;
/// The same by place, its air and its clouds over it: what each part of its face sends back to space.
pub(super) struct ByPlace(Vec<V3>);
impl ByPlace {
    fn of(face: usize, row: usize, column: usize) -> usize {
        (face * PLACES + row) * PLACES + column
    }
    /// The way `d` of its map, evenly from one place to the next.
    pub fn at(&self, d: V3) -> V3 {
        let (face, s, t) = way_face(d);
        let on = |v: f64| {
            let v = (v * PLACES as f64 - 0.5).clamp(0.0, (PLACES - 1) as f64);
            let k = (v as usize).min(PLACES - 2);
            (k, v - k as f64)
        };
        let ((i, a), (j, b)) = (on(s), on(t));
        let [p, q, r, u] = [(j, i), (j, i + 1), (j + 1, i), (j + 1, i + 1)].map(|(j, i)| self.0[ByPlace::of(face, j, i)]);
        each(|c| (p[c] * (1.0 - a) + q[c] * a) * (1.0 - b) + (r[c] * (1.0 - a) + u[c] * a) * b)
    }
}

/// Its colours in its summer.
pub(super) fn in_summer(env: &Environment) -> Environment {
    let mut out = env.clone();
    out.variant = match env.biome {
        Biome::Forest => Some(Variant::Mixed),
        Biome::Taiga => Some(Variant::Spruce),
        Biome::Tundra => Some(Variant::Summer),
        Biome::Savanna => Some(Variant::Green),
        _ => env.variant,
    };
    out
}

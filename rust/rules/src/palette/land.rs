use base::stream::Stream;
use serde::Serialize;

use super::{Pair, Pairs, alien_pigment, hex, in_pigment, mix, plant_color, rock_colors, shade};
use crate::color::Rgb;
use crate::environment::{Biome::*, Environment, Variant, rock_of, surface_temperature, variant_of};

/// What a biome's ground and hills are made of.
struct Made {
    plants: Rgb,
    /// Its bedrock.
    rock: Rgb,
    alien: Rgb,
}

fn shades(c: Rgb, low: f64, high: f64) -> Pair {
    (shade(c, low), shade(c, high))
}
fn pairs_of(ground: Pair, hills: Pair) -> Pairs {
    Pairs { ground, hills }
}

/// Before the seed has varied it: the Earth's own.
fn earthly(env: &Environment, m: &Made, random: &mut Stream) -> Pairs {
    let (plants, soil, straw) = (m.plants, hex(0x6b5a44), hex(0xc9b36a));
    match env.biome {
        Desert => {
            let sand = if random.share() < 0.25 { hex(0xc27a4e) } else { mix(hex(0xd9b77a), hex(0xe6c995), random.share()) };
            pairs_of(shades(sand, 0.86, 1.06), shades(sand, 1.08, 0.96))
        }
        Forest => pairs_of(shades(mix(plants, soil, 0.35), 0.95, 1.45), shades(plants, 0.9, 1.2)),
        Jungle => pairs_of(shades(plants, 1.05, 1.6), shades(plants, 0.85, 1.15)),
        Plains => pairs_of(shades(mix(plants, straw, 0.4 + random.share() * 0.2), 1.05, 1.35), shades(mix(plants, straw, 0.25), 1.15, 1.4)),
        Ice => pairs_of((hex(0xd4e2ef), hex(0xeef5fb)), (hex(0xb8cfe4), hex(0xdce8f4))),
        Beach => {
            let kind = random.share();
            let (sand, sea) = if kind < 0.17 {
                (hex(0x4a4440), hex(0x1c4a66))
            } else if kind < 0.5 {
                (hex(0xece1c4), mix(hex(0x1c8a9a), hex(0x2a9aa8), random.share()))
            } else {
                (mix(hex(0xd8be86), hex(0xe3cc98), random.share()), mix(hex(0x1d5a80), hex(0x1f6d88), random.share()))
            };
            pairs_of(shades(sand, 0.88, 1.05), shades(sea, 0.8, 1.2))
        }
        Swamp => pairs_of(shades(mix(plants, hex(0x4c4a32), 0.5), 0.8, 1.15), shades(plants, 0.85, 1.1)),
        Savanna => {
            let grass = mix(hex(0xc9a95c), hex(0xb88a4a), random.share() * 0.6);
            pairs_of(shades(grass, 0.86, 1.08), shades(mix(plants, hex(0xa89058), 0.55), 0.95, 1.2))
        }
        Taiga => pairs_of(shades(mix(plants, hex(0x5a5236), 0.45 + random.share() * 0.15), 0.85, 1.2), shades(plants, 0.62, 0.85)),
        Tundra => {
            let heath = mix(mix(plants, hex(0x8a7a52), 0.6), hex(0x9a6a48), random.share() * 0.35);
            pairs_of(shades(heath, 0.9, 1.2), (mix(heath, hex(0xc9ccc8), 0.35), mix(heath, hex(0xe8ecef), 0.55)))
        }
        Mediterranean => {
            let earth = mix(hex(0xc2a675), hex(0xb8875a), random.share() * 0.5);
            pairs_of(shades(earth, 0.88, 1.08), shades(mix(plants, hex(0x8a8f6a), 0.5), 0.9, 1.15))
        }
        Heath => {
            let heather = mix(mix(hex(0x7a4a6a), hex(0x6a5a3a), random.share() * 0.6), plants, 0.2);
            pairs_of((shade(mix(heather, hex(0x4a3a2a), 0.3), 0.9), shade(heather, 1.15)), shades(heather, 0.85, 1.05))
        }
        _ => {
            // (The geothermal basins'.)
            let sinter = mix(hex(0xcfc4a8), hex(0xb8b0a0), random.share());
            pairs_of(shades(sinter, 0.82, 1.04), shades(mix(plants, hex(0x8a8a5a), 0.35), 0.9, 1.15))
        }
    }
}
/// And those of bare rock, of the sea, of caves, of no Earth.
fn strange(env: &Environment, m: &Made, random: &mut Stream) -> Option<Pairs> {
    let (plants, rock, alien) = (m.plants, m.rock, m.alien);
    Some(match env.biome {
        Volcanic => pairs_of((hex(0x2a2523), hex(0x3d3531)), (hex(0x4a403a), hex(0x5a4d45))),
        Rocky => {
            let stone = mix(mix(hex(0x8a8178), hex(0x8c7a66), random.share()), rock, 0.55);
            pairs_of(shades(stone, 0.8, 1.1), shades(stone, 0.95, 1.15))
        }
        Undersea => {
            let kind = random.share();
            let sand = if kind < 0.2 {
                hex(0x5a5650)
            } else if kind < 0.6 {
                mix(hex(0xd8ccae), hex(0xe6dcc0), random.share())
            } else {
                mix(hex(0xa89e88), hex(0xbcb29a), random.share())
            };
            let reef = mix(rock, mix(plants, hex(0x8a7a5a), 0.5), 0.35);
            pairs_of(shades(sand, 0.86, 1.04), shades(reef, 0.82, 1.05))
        }
        Cavern => {
            let stone = mix(rock, hex(0x6a6258), 0.3 + random.share() * 0.2);
            pairs_of(shades(stone, 0.7, 0.95), (shade(mix(stone, hex(0xc8bca4), 0.25), 0.85), shade(mix(stone, hex(0xd8ccb4), 0.3), 1.05)))
        }
        Icecave => {
            let ice = mix(hex(0x7fb4d0), hex(0xa8d0e2), random.share() * 0.5);
            let floor = (shade(mix(ice, rock, 0.35), 0.8), shade(mix(ice, hex(0xe8f2f6), 0.3), 1.0));
            pairs_of(floor, (shade(ice, 0.8), shade(mix(ice, hex(0xe0eef4), 0.35), 1.05)))
        }
        Crystal => {
            let glass = mix(hex(0x8a74b8), hex(0x5f8fa8), random.share() * 0.5);
            pairs_of(shades(glass, 0.85, 1.2), shades(glass, 1.0, 1.25))
        }
        Fungal => {
            let humus = mix(hex(0x3d3034), hex(0x4a3a2c), random.share());
            pairs_of((shade(humus, 0.9), shade(mix(humus, hex(0xa8988a), 0.18), 1.15)), shades(mix(alien, humus, 0.25), 0.78, 1.02))
        }
        Frond => pairs_of(shades(mix(mix(hex(0xb9aa8c), hex(0xa09684), random.share()), alien, 0.18), 0.82, 1.02), shades(alien, 0.82, 1.08)),
        Lantern => pairs_of(shades(mix(hex(0x26332f), hex(0x2e2c26), random.share() * 0.5), 0.85, 1.3), shades(alien, 0.85, 1.15)),
        Saltflat => {
            let tint = if random.share() < 0.3 { hex(0xecd8d4) } else { hex(0xdcdcd8) };
            let salt = mix(hex(0xece8e0), tint, random.share());
            pairs_of((shade(salt, 0.9), salt), (shade(hex(0xc8a878), 0.95), hex(0xd4b88a)))
        }
        Floaters => {
            let moss = mix(mix(plants, hex(0x6a7a5a), 0.4), alien, 0.12);
            pairs_of(shades(moss, 0.9, 1.25), shades(mix(moss, alien, 0.25), 0.9, 1.12))
        }
        Spires => pairs_of(shades(mix(hex(0xd8c4a0), alien, 0.15), 0.86, 1.05), shades(alien, 0.85, 1.05)),
        _ => return None,
    })
}

/// What a look changes of it; `snows`: its winters freeze on the plain.
fn varied(of: Pairs, variant: Variant, plants: Rgb, random: &mut Stream, snows: bool) -> Pairs {
    let usual = |c: Rgb| shades(c, 0.88, 1.08);
    let ground = mix(of.ground.0, of.ground.1, 0.5);
    let hills = mix(of.hills.0, of.hills.1, 0.5);
    match variant {
        Variant::Autumn => {
            let to = if random.share() < 0.5 { hex(0xa83a22) } else { hex(0xd8a83a) };
            let leaves = mix(hex(0xc8782e), to, random.share() * 0.6);
            pairs_of(usual(mix(leaves, hex(0x6a4a2e), 0.55)), shades(leaves, 0.85, 1.05))
        }
        Variant::Spring => {
            let leaves = mix(plants, in_pigment(hex(0x8ac850), plants), 0.45);
            pairs_of(shades(mix(ground, leaves, 0.45), 0.9, 1.1), shades(leaves, 0.88, 1.1))
        }
        Variant::Winter => {
            let under = if snows { (hex(0xd8e0e8), hex(0xeef2f6)) } else { usual(mix(ground, hex(0x7a6a50), 0.55)) };
            pairs_of(under, shades(mix(hex(0x6a5e54), shade(plants, 0.6), 0.3), 0.9, 1.1))
        }
        Variant::Thaw => pairs_of(usual(mix(ground, hex(0x7a6e58), 0.4)), of.hills),
        Variant::Snowbound => pairs_of((hex(0xd8e0e8), hex(0xeef2f6)), shades(mix(hills, hex(0xdfe6ee), 0.35), 0.9, 1.1)),
        Variant::Fall => pairs_of(shades(mix(hex(0xa8502e), hex(0xc8783a), random.share()), 0.86, 1.05), shades(mix(hex(0xa8603a), hills, 0.3), 0.9, 1.08)),
        Variant::Polar => pairs_of((hex(0xd8e2ec), hex(0xeef3f8)), (hex(0xc4d2e0), hex(0xe2eaf2))),
        Variant::Lakes => pairs_of(usual(mix(ground, hex(0x6a6040), 0.4)), usual(mix(hills, hex(0x8a8a6a), 0.3))),
        Variant::Larch => pairs_of(of.ground, shades(mix(hex(0xc8a040), hills, 0.3), 0.85, 1.05)),
        Variant::Green => {
            let grass = mix(plants, in_pigment(hex(0x6a8a3a), plants), 0.4);
            pairs_of(shades(mix(ground, grass, 0.65), 0.9, 1.12), shades(mix(plants, in_pigment(hex(0x5a7a3a), plants), 0.3), 0.9, 1.15))
        }
        Variant::Canyon => {
            let red = mix(hex(0xb8643a), hex(0xc87a4a), random.share());
            pairs_of(shades(red, 0.86, 1.04), shades(mix(red, hex(0xd8a878), 0.25), 0.9, 1.05))
        }
        Variant::Glass => pairs_of(shades(mix(hex(0x2a2630), hex(0x3a3448), random.share()), 0.85, 1.2), shades(mix(hills, hex(0x3a3448), 0.6), 0.9, 1.15)),
        Variant::Cliffs => {
            let shingle = mix(hex(0x8a8680), hex(0x9a9488), random.share());
            pairs_of(shades(shingle, 0.88, 1.06), shades(mix(hex(0x2a4a5a), hex(0x365a66), random.share()), 0.8, 1.2))
        }
        Variant::Lava => pairs_of(shades(hex(0x221e1e), 0.9, 1.25), shades(hex(0x2e2826), 0.9, 1.15)),
        Variant::Pack => pairs_of((hex(0xd8e4ee), hex(0xeef4f8)), (hex(0xc4d4e4), hex(0xe0eaf2))),
        Variant::Mangrove => pairs_of(usual(mix(ground, hex(0x4a4a32), 0.3)), shades(mix(plants, hex(0x2e4a2a), 0.3), 0.85, 1.1)),
        Variant::Bog => pairs_of(usual(mix(ground, hex(0x5a5a32), 0.5)), usual(mix(hills, hex(0x6a6a3a), 0.5))),
        _ => of,
    }
}

/// What covers most of the hills.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Cover {
    Forest,
    Grass,
    Soil,
    Rock,
    Snow,
}
/// The land's colours, unlit.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct LandCover {
    /// Trees from afar.
    pub forest: Rgb,
    /// Whatever grows low.
    pub grass: Rgb,
    pub soil: Rgb,
    pub rock: Rgb,
    pub snow: Rgb,
    pub cover: Cover,
    /// A beach's.
    pub sea: Option<Rgb>,
}

pub fn land_cover(env: &Environment, seed: u32) -> LandCover {
    let plants = plant_color(env.star.temperature, env.star.insolation);
    let rock = rock_colors(rock_of(env, seed)).rgb();
    let made = Made { plants, rock, alien: alien_pigment(env.biome, seed) };
    let mut random = Stream::new(seed, 30);
    let first = strange(env, &made, &mut random).unwrap_or_else(|| earthly(env, &made, &mut random));
    let variant = variant_of(env, seed);
    let of = varied(first, variant, plants, &mut Stream::new(seed, 36), surface_temperature(env) < 14.0);
    let k = 0.94 + random.share() * 0.12;
    let ground = shade(mix(of.ground.0, of.ground.1, 0.6), k);
    let hills = shade(mix(of.hills.0, of.hills.1, 0.5), k);
    let mut random = Stream::new(seed, 35);
    let straw = hex(0xc9b36a);
    let base = LandCover {
        rock: mix(rock, hex(0x7a7266), 0.18 + random.share() * 0.17),
        soil: mix(ground, hex(0x6b5a44), 0.25),
        grass: shade(mix(plants, straw, 0.3), 1.25),
        forest: shade(plants, 0.8),
        snow: mix(hex(0xeef3f8), hex(0xf4f1ea), random.share() * 0.5),
        cover: Cover::Soil,
        sea: None,
    };
    covered(env, variant, &Seen { base, ground, hills, plants })
}

/// A planet's colours as its biome puts them on its land.
struct Seen {
    base: LandCover,
    ground: Rgb,
    hills: Rgb,
    plants: Rgb,
}
fn covered(env: &Environment, variant: Variant, seen: &Seen) -> LandCover {
    use Cover::*;
    let Seen { base, ground, hills, plants } = *seen;
    let straw = hex(0xc9b36a);
    let soil = |to: u32, t: f64| mix(hills, hex(to), t);
    let wooded = LandCover { cover: Forest, ..base };
    let grassy = LandCover { grass: hills, soil: ground, cover: Grass, ..base };
    let rocky = LandCover { rock: hills, soil: ground, cover: Rock, ..base };
    match env.biome {
        Desert if variant == Variant::Canyon => LandCover { soil: ground, rock: shade(mix(ground, hex(0xc87a4a), 0.4), 0.95), grass: mix(plants, ground, 0.6), ..base },
        Desert => LandCover { soil: ground, rock: shade(mix(base.rock, ground, 0.35), 0.9), grass: mix(mix(plants, straw, 0.6), ground, 0.35), ..base },
        crate::environment::Biome::Forest => LandCover { forest: shade(hills, 0.82), grass: shade(mix(hills, straw, 0.25), 1.2), soil: soil(0x6b5a44, 0.6), ..wooded },
        Jungle => LandCover { forest: shade(hills, 0.9), grass: shade(hills, 1.25), soil: soil(0x5a4630, 0.6), ..wooded },
        Plains => LandCover { forest: shade(mix(plants, hills, 0.3), 0.8), soil: soil(0x6b5a44, 0.55), ..grassy },
        Ice => LandCover { snow: shade(hills, 1.06), soil: soil(0x9fb6cc, 0.35), rock: shade(base.rock, 0.72), cover: Snow, ..base },
        Beach => LandCover { soil: ground, grass: shade(plants, 1.15), forest: shade(plants, 0.85), sea: Some(hills), ..wooded },
        Volcanic => LandCover { rock: shade(hills, 0.82), soil: shade(mix(hills, ground, 0.5), 1.08), grass: mix(plants, hills, 0.6), ..rocky },
        Rocky => LandCover { soil: shade(mix(hills, ground, 0.5), 1.08), ..rocky },
        Undersea => LandCover { grass: shade(mix(plants, hills, 0.55), 0.95), forest: shade(mix(plants, hills, 0.4), 0.75), ..rocky },
        Cavern => LandCover { soil: shade(ground, 1.05), grass: shade(mix(plants, ground, 0.6), 0.8), ..rocky },
        Icecave => LandCover { snow: shade(hills, 1.15), ..rocky },
        Crystal => LandCover { soil: shade(ground, 0.95), ..rocky },
        Swamp => LandCover { forest: shade(mix(plants, hex(0x2c3326), 0.3), 0.8), grass: hills, soil: ground, ..wooded },
        Savanna => LandCover { grass: ground, forest: shade(hills, 0.82), soil: mix(hex(0x9a5a38), ground, 0.4), ..grassy },
        Taiga => LandCover { forest: hills, grass: ground, soil: mix(ground, hex(0x5a5236), 0.4), ..wooded },
        Tundra => LandCover { grass: ground, forest: shade(plants, 0.7), soil: mix(ground, hex(0x6a5a44), 0.4), ..grassy },
        Mediterranean => LandCover { forest: shade(mix(plants, hills, 0.5), 0.75), ..grassy },
        Fungal => LandCover { forest: hills, grass: mix(hills, hex(0x8a9a6a), 0.3), soil: ground, ..wooded },
        Frond => LandCover { forest: hills, grass: shade(hills, 1.15), soil: ground, ..wooded },
        Lantern => LandCover { forest: shade(hills, 0.7), ..grassy },
        Heath => LandCover { forest: shade(mix(plants, hills, 0.4), 0.7), soil: mix(ground, hex(0x3a2e24), 0.4), ..grassy },
        Saltflat => LandCover { soil: ground, rock: shade(mix(base.rock, hills, 0.3), 0.92), grass: mix(mix(plants, straw, 0.6), hills, 0.35), ..base },
        Geothermal => LandCover { forest: shade(plants, 0.78), ..grassy },
        Floaters => LandCover { forest: shade(hills, 0.82), ..grassy },
        Spires => LandCover { rock: hills, soil: ground, grass: mix(plants, ground, 0.5), ..base },
    }
}

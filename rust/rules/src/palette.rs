mod land;

use base::stream::Stream;
use base::sums::{expm1, log2, pow};

use crate::color::{Hex, Rgb, rgb};
use crate::environment::{Biome, Rock};
use crate::whole;
pub use land::{Cover, LandCover, land_cover};

pub(crate) const fn hex(of: u32) -> Rgb {
    Hex(of).rgb()
}
pub(crate) fn mix(a: Rgb, b: Rgb, t: f64) -> Rgb {
    rgb(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t)
}
pub(crate) fn shade(a: Rgb, k: f64) -> Rgb {
    rgb(255f64.min(a.r * k), 255f64.min(a.g * k), 255f64.min(a.b * k))
}

/// What plants can use of a black body's light, of 400 to 700 nm, over all it gives.
fn photons(t: f64) -> f64 {
    let sum = (0..24).fold(0.0, |sum, i| {
        let lambda = (400.0 + (f64::from(i) + 0.5) * 12.5) * 1e-9;
        sum + (lambda / pow(lambda, 5.0)) / expm1(0.014388 / (lambda * t))
    });
    sum / pow(t, 4.0)
}
/// The light plants can use, Earth's = 1; of a star of so many K, that gives so much.
pub fn usable_light(temperature: f64, insolation: f64) -> f64 {
    insolation * (photons(1500f64.max(temperature)) / photons(5778.0))
}

/// What colour plants take by the light on them: violet under red dwarfs, green under a Sun, brown under hotter stars; dark where there is little.
pub fn plant_color(temperature: f64, insolation: f64) -> Rgb {
    const STOPS: [(f64, u32); 8] =
        [(2600.0, 0x2c1030), (3200.0, 0x4a1a46), (3800.0, 0x5c1e3a), (4500.0, 0x682a28), (5200.0, 0x46482a), (5800.0, 0x2f5128), (6600.0, 0x4f5426), (8000.0, 0x6e4a24)];
    let pigment = if temperature <= STOPS[0].0 {
        hex(STOPS[0].1)
    } else {
        let between = STOPS.windows(2).find(|w| temperature <= w[1].0);
        between.map_or(hex(STOPS[7].1), |w| mix(hex(w[0].1), hex(w[1].1), (temperature - w[0].0) / (w[1].0 - w[0].0)))
    };
    let light = usable_light(temperature, insolation);
    if light < 1.0 {
        return shade(pigment, 0.35 + 0.65 * 0f64.max(light).sqrt());
    }
    let more = 1f64.min(log2(light) / 2.0);
    shade(mix(pigment, hex(0x8a4a2a), 0.3 * more), 1.0 + 0.15 * more)
}
/// A green of the Sun's light, as plants of another colour have it.
pub fn in_pigment(green: Rgb, plants: Rgb) -> Rgb {
    let sun = plant_color(5778.0, 1.0);
    rgb(255f64.min((green.r * plants.r) / sun.r), 255f64.min((green.g * plants.g) / sun.g), 255f64.min((green.b * plants.b) / sun.b))
}

/// Freshly broken.
pub const fn rock_colors(rock: Rock) -> Hex {
    Hex(match rock {
        Rock::Granite => 0x9b958d,
        Rock::Basalt => 0x45423f,
        Rock::Sandstone => 0xb07a52,
        Rock::Limestone => 0xcdc6b5,
        Rock::Slate => 0x5d6267,
        Rock::Quartz => 0xc9c3d8,
    })
}

/// What lives on a world of no Earth, by seed.
pub fn alien_pigment(biome: Biome, seed: u32) -> Rgb {
    let mut random = Stream::new(seed, 31);
    let (list, to, most): (&[u32], u32, f64) = match biome {
        Biome::Fungal => (&[0x8a5a6e, 0xa2683e, 0xc2ad86, 0x5e6a8a, 0x7a4a3a], 0x6a5a5a, 0.25),
        Biome::Frond => (&[0x9a3e52, 0x2e7470, 0xa8602e, 0x6a4a8a, 0x8a3a2e], 0x5a5a4a, 0.2),
        Biome::Floaters => (&[0xc8a0d8, 0x9ad0c8, 0xe0b890, 0xa8b8e8, 0xd89aa8], 0xd8d0c8, 0.3),
        Biome::Spires => (&[0xc86a4a, 0xd8b878, 0x8a9ac8, 0xb87aa8, 0xe0d0b0], 0xa89888, 0.25),
        _ => (&[0x24403e, 0x2a3a48, 0x34442e], 0x2a3434, 0.3),
    };
    let one = list[whole(&mut random, list.len() as f64) as usize];
    mix(hex(one), hex(to), random.share() * most)
}

/// From the bottom up.
pub(crate) type Pair = (Rgb, Rgb);
/// A planet's ground and its hills.
#[derive(Clone, Copy)]
pub(crate) struct Pairs {
    pub ground: Pair,
    pub hills: Pair,
}

//! What is round the ear in a world flown over, for what is heard (docs/systems/what-is-heard.md): its land asked east and north of the ear (its sea,
//! its cover by the biome), what a ray meets of its ground, its air, where the wind is asked; the ground underfoot.
use base::glam::Vec3;
use rules::environment::Biome;
use sound::beds::{BARE, Land, Patch, Water};
use sound::foley::Ground;
use sound::place::{Air, Around, Met, NO_AIR, Stuff};
use sound::wind::{Spot, rough_of};
use world::moment::{Chart, Under};

/// The ground underfoot by the biome, till the land's own cover is read.
pub fn ground_of(b: Biome) -> Ground {
    match b {
        Biome::Desert | Biome::Saltflat => Ground::Sand,
        Biome::Beach => Ground::Sand,
        Biome::Ice | Biome::Icecave => Ground::Snow,
        Biome::Rocky | Biome::Volcanic | Biome::Crystal | Biome::Cavern | Biome::Geothermal => Ground::Rock,
        Biome::Swamp => Ground::Mud,
        Biome::Forest | Biome::Jungle | Biome::Taiga | Biome::Fungal => Ground::Litter,
        _ => Ground::Grass,
    }
}
/// Trees and grass, 0 to 1, by the biome.
fn cover(b: Biome) -> (f32, f32) {
    match b {
        Biome::Forest | Biome::Jungle | Biome::Taiga => (0.7, 0.4),
        Biome::Swamp | Biome::Mediterranean | Biome::Savanna | Biome::Fungal | Biome::Frond => (0.3, 0.6),
        Biome::Plains | Biome::Heath | Biome::Tundra | Biome::Lantern => (0.05, 0.8),
        _ => (0.0, 0.0),
    }
}
/// The land round the ear, read from the world's map: its sea, its cover by the biome; and what a ray meets of its ground.
pub struct Round<'a> {
    pub under: &'a Under,
    pub chart: Chart,
    pub r: f64,
    pub ear: [f64; 3],
    pub sea: Option<f64>,
    pub biome: Biome,
}
impl Round<'_> {
    /// The ground's height so far east and north of the ear.
    pub fn high(&self, east: f64, north: f64) -> f64 {
        self.under.coarse(self.chart.way([self.ear[0] + east, self.ear[2] - north], self.r))
    }
    /// The air at the ear: none in the void, the world's by its pressure and warmth, water under its sea.
    pub fn air(&self, airless: bool, pressure: f64, celsius: f32) -> Air {
        if airless || pressure < 1e-4 {
            return NO_AIR;
        }
        let water = self.sea.is_some_and(|w| self.ear[1] < w);
        Air { density: (1.225 * pressure * 288.0 / (273.0 + f64::from(celsius))) as f32, speed: if water { 1480.0 } else { 331.0 + 0.6 * celsius }, celsius, damp: 0.5, under_water: water }
    }
    /// Where the wind is asked: the ear over its ground, the ground's roughness by its cover, the world's way of the breeze.
    pub fn spot(&self, ground: f64, seed: u32) -> Spot {
        let (trees, grass) = cover(self.biome);
        let a = f64::from(seed % 360).to_radians();
        // (The chart's x is east, its z south.)
        let from = Vec3::new(a.sin() as f32, 0.0, -a.cos() as f32);
        Spot { high: (self.ear[1] - ground).max(0.0) as f32, rough: rough_of(trees, grass, matches!(self.biome, Biome::Ice | Biome::Tundra)), rise: 0.0, from }
    }
}
impl Land for Round<'_> {
    fn at(&self, east: f32, north: f32) -> Patch {
        let h = self.high(f64::from(east), f64::from(north));
        if self.sea.is_some_and(|s| h < s) {
            return Patch { water: Water::Sea, ..BARE };
        }
        let (trees, grass) = cover(self.biome);
        Patch { trees, grass, ..BARE }
    }
}
impl Around for Round<'_> {
    fn ray(&self, from: Vec3, dir: Vec3, far: f32) -> Option<Met> {
        let mut t = 2.0f32;
        while t < far {
            let p = from + dir * t;
            let y = self.ear[1] + f64::from(p.y);
            if y < self.high(f64::from(p.x), f64::from(p.z)) {
                let stuff = if self.sea.is_some_and(|s| y < s) { Stuff::Water } else { Stuff::Rock };
                return Some(Met { far: t, normal: Vec3::Y, stuff });
            }
            t += (t * 0.2).max(2.0);
        }
        None
    }
}

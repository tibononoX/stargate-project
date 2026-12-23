//! What is round the ear in a world flown over, for what is heard (docs/systems/what-is-heard.md): its land asked east and north of the ear (its sea,
//! its cover by the biome), what a ray meets of its ground, its air, where the wind is asked; the ground underfoot.
use base::glam::Vec3;
use rules::environment::Biome;
use sound::beds::{BARE, Land, Patch, Water};
use sound::foley::Ground;
use sound::life::Moment;
use sound::place::{Air, Around, Met, NO_AIR, Stuff};
use sound::score::{Listener, World};
use sound::wind::{BREEZE, Spot, rough_of};
use world::moment::{Chart, Under};

use crate::flown::Flown;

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
pub fn cover(b: Biome) -> (f32, f32) {
    match b {
        Biome::Forest | Biome::Jungle | Biome::Taiga => (0.7, 0.4),
        Biome::Swamp | Biome::Mediterranean | Biome::Savanna | Biome::Fungal | Biome::Frond => (0.3, 0.6),
        Biome::Plains | Biome::Heath | Biome::Tundra | Biome::Lantern => (0.05, 0.8),
        _ => (0.0, 0.0),
    }
}
/// Where the wind is asked over a biome's ground: the ear `high` over it, m, the ground's roughness by its cover, a world's way of the breeze, by its seed.
pub fn spot_over(b: Biome, high: f32, seed: u32) -> Spot {
    let (trees, grass) = cover(b);
    let a = f64::from(seed % 360).to_radians();
    // (The chart's x is east, its z south.)
    let from = Vec3::new(a.sin() as f32, 0.0, -a.cos() as f32);
    Spot { breeze: BREEZE, high, rough: rough_of(trees, grass, matches!(b, Biome::Ice | Biome::Tundra)), rise: 0.0, from }
}
/// The air at an ear, by the world's pressure (the Earth's 1) and warmth; none in the void; or the ear under its sea.
pub fn air_of(airless: bool, pressure: f64, celsius: f32, water: bool) -> Air {
    if airless || pressure < 1e-4 {
        return NO_AIR;
    }
    Air { density: (1.225 * pressure * 288.0 / (273.0 + f64::from(celsius))) as f32, speed: if water { 1480.0 } else { 331.0 + 0.6 * celsius }, celsius, damp: 0.5, under_water: water }
}
/// What a ray out of the ear, `ear` m high, meets of a ground asked its height east and north of it, its sea at `sea`.
pub fn met((from, dir, far): (Vec3, Vec3, f32), ear: f64, sea: Option<f64>, high: impl Fn(f64, f64) -> f64) -> Option<Met> {
    let mut t = 2.0f32;
    while t < far {
        let p = from + dir * t;
        let y = ear + f64::from(p.y);
        if y < high(f64::from(p.x), f64::from(p.z)) {
            let stuff = if sea.is_some_and(|s| y < s) { Stuff::Water } else { Stuff::Rock };
            return Some(Met { far: t, normal: Vec3::Y, stuff });
        }
        t += (t * 0.2).max(2.0);
    }
    None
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
        met((from, dir, far), self.ear[1], self.sea, |e, n| self.high(e, n))
    }
}

/// All a world flown over tells its sound: where the ear is and looks, in what air, over what land; its world; its sun.
pub struct There<'a> {
    pub land: Round<'a>,
    pub listener: Listener,
    pub spot: Spot,
    pub world: World,
    /// The ground's height under the ear, m, as the ear's own.
    pub ground: f64,
    /// Its gate's middle, where one stands.
    pub gate: Option<[f64; 3]>,
    /// Its sun over the horizon, degrees; whether it goes round.
    pub sun: f64,
    turns: bool,
    /// Its warmth, °C.
    celsius: f32,
}
impl There<'_> {
    pub fn of(f: &Flown) -> There<'_> {
        let place = f.over.place();
        let (facts, env) = (&place.mapped.facts, &place.gate.env);
        let (r, chart, under) = (f.over.radius(), f.over.under.chart, &f.over.under);
        let [ex, ez] = chart.flat(f.at.up, r);
        let ear = [ex, f.at.y, ez];
        let look = f.at.in_sky();
        let celsius = place.gate.place.warmth as f32;
        let land = Round { under, chart, r, ear, sea: under.sea(), biome: env.biome };
        let ground = land.high(0.0, 0.0);
        let air = air_of(f.over.light.sky.airless(), env.atmosphere.pressure, celsius, land.sea.is_some_and(|w| ear[1] < w));
        There {
            listener: Listener { at: ear, ahead: [look[0], look[1], -look[2]], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air },
            spot: spot_over(env.biome, (ear[1] - ground).max(0.0) as f32, facts.seed),
            world: World { biome: env.biome, variant: env.variant, lives: facts.body.life, habitability: facts.body.habitability as f32, seed: facts.seed },
            ground,
            gate: f.gated.as_ref().map(|g| [0.0, g.horizon.centre(), 0.0]),
            sun: f.over.light.hour.sun.at[1].clamp(-1.0, 1.0).asin().to_degrees(),
            turns: place.gate.place.locked.is_none(),
            celsius,
            land,
        }
    }
    /// The moment, to life: its sun, going up or not; the wind at the ear, m/s.
    pub fn moment(&self, rises: bool, wind: f32) -> Moment {
        Moment { sun: self.sun as f32, rising: self.turns.then_some(rises), season: None, celsius: self.celsius, wind }
    }
}

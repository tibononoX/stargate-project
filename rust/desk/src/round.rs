//! What is round the ear in a world flown over, for what is heard (docs/systems/what-is-heard.md): its land as `lay` has asked it (its covers, its waters,
//! the ground underfoot), what a ray meets of its ground, its air, where the wind is asked. A world heard by its biome alone, as the game was until its
//! land was asked: `cover`, `ground_of`, `spot_over`.
use base::glam::Vec3;
use rules::environment::{Biome, Season};
use sound::beds::{BARE, Land, Of, Patch, Ring, Water};
use sound::covers::COVERS;
use sound::foley::Ground;
use sound::hides::Thing;
use sound::life::Moment;
use sound::place::{Air, Around, Met, NO_AIR, Stuff, Trees};
use sound::score::{Listener, World};
use sound::wind::{BREEZE, Fronts, Spot, rough_of};
use world::moment::{Blows, Chart, Under};

use crate::flown::Flown;
use crate::lay::Lay;

/// The ground underfoot by the biome alone, where the land is not asked.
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
/// The ground underfoot on a flat dry place that has nothing but its cover, or its biome where none is told, and whether snow lies there.
pub fn boots(of: Of, snow: bool, b: Biome) -> Ground {
    match of {
        Of::Cover(_) if snow => Ground::Snow,
        Of::Cover(k) => COVERS[usize::from(k)].ground,
        _ => ground_of(b),
    }
}
/// Trees and grass, 0 to 1, by the biome alone.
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
    spot_on(cover(b), matches!(b, Biome::Ice | Biome::Tundra), high, seed)
}
/// The same over ground with so much of it trees and low growth, or ice.
pub fn spot_on((trees, grass): (f32, f32), icy: bool, high: f32, seed: u32) -> Spot {
    let a = f64::from(seed % 360).to_radians();
    // (The chart's x is east, its z south.)
    let from = Vec3::new(a.sin() as f32, 0.0, -a.cos() as f32);
    Spot { breeze: BREEZE, high, rough: rough_of(trees, grass, icy), rise: 0.0, from }
}
/// The way a wind on the chart comes from, in the ear's frame.
pub fn from_of(w: &Blows) -> Vec3 {
    Vec3::new(-w.to[0] as f32, 0.0, w.to[1] as f32)
}
/// The same by the land round the ear: as its trees and low growth stand near, smoother over ice.
pub fn spot_in(ring: &Ring, high: f32, seed: u32) -> Spot {
    let icy = matches!(ring.here.of, Of::Cover(c) if COVERS[usize::from(c)].ground == Ground::Snow);
    spot_on(ring.stands(), icy, high, seed)
}
/// The air at an ear, by the world's pressure (the Earth's 1) and warmth; none in the void; or the ear under its sea.
pub fn air_of(airless: bool, pressure: f64, celsius: f32, water: bool) -> Air {
    if airless || pressure < 1e-4 {
        return NO_AIR;
    }
    Air {
        density: (1.225 * pressure * 288.0 / (273.0 + f64::from(celsius))) as f32,
        speed: if water { 1480.0 } else { 331.0 + 0.6 * celsius },
        celsius,
        damp: 0.5,
        under_water: water,
    }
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
/// A cave round the ear, its rock to the rays (docs/rust-plan/27-caves.md, C8): the ear on the chart, and how high the land is there.
pub(crate) struct InCave<'a> {
    pub hollows: &'a crate::caved::met::Hollows,
    pub ear: [f64; 3],
    pub land: &'a dyn Fn(f64, f64) -> f64,
}
impl Around for InCave<'_> {
    fn ray(&self, from: Vec3, dir: Vec3, far: f32) -> Option<Met> {
        // (The ear's frame has its north ahead, the chart its south.)
        let turned = |v: Vec3| [f64::from(v.x), f64::from(v.y), -f64::from(v.z)];
        let begins = turned(from);
        let (t, n) = self.hollows.met(core::array::from_fn(|k| self.ear[k] + begins[k]), turned(dir), f64::from(far), self.land)?;
        Some(Met { far: t as f32, normal: Vec3::new(n[0] as f32, n[1] as f32, -n[2] as f32), stuff: if self.hollows.lime() { Stuff::Limestone } else { Stuff::Lava } })
    }
}
/// How much of the wind and of what is outside a cave keeps out where no daylight comes in; at the most, in the walls of a cabin.
const KEPT_OUT: f64 = 0.85;
const AT_MOST: f64 = 2.5;
/// How shut in one is where so much of the daylight comes: far in, what is outside comes by its mouth alone, as the light does (ten times less of it is 10 dB).
fn shut_by(day: f64) -> f64 {
    let day = day.clamp(1e-6, 1.0);
    (KEPT_OUT * (1.0 - day)).max(-0.5 * day.log10()).min(AT_MOST)
}
/// The land round the ear: as its lay was asked; what a ray meets of its ground, by its map's coarse heights.
pub struct Round<'a> {
    pub under: &'a Under,
    pub lay: &'a Lay,
    pub chart: Chart,
    pub r: f64,
    pub ear: [f64; 3],
    pub sea: Option<f64>,
    /// How far the ground under the ear stands over its map's coarse height there, m: the hills between two of the map's cells.
    lift: f64,
    /// The world whose things stand round the ear: none where a tool made the land alone.
    stands: Option<&'a Flown>,
}
/// m: a tree of less is no bird's.
const PERCHED: f64 = 3.0;
/// m from the ear at which the map's own heights are as good as what is known of the ground under it.
const KNOWN: f64 = 400.0;
impl<'a> Round<'a> {
    /// Round an ear on its chart (east, up over the gate's ground, south).
    pub fn new(under: &'a Under, lay: &'a Lay, ear: [f64; 3]) -> Round<'a> {
        let mut land = Round { under, lay, chart: under.chart, r: under.radius(), ear, sea: under.sea(), lift: 0.0, stands: None };
        // (Over its sea the ground read is its top: none of it is a hill; nor is one known where its map is not at hand.)
        land.lift = if lay.at(0.0, 0.0).is_none() || land.sea.is_some_and(|s| under.high <= s) { 0.0 } else { under.high - land.coarse(0.0, 0.0) };
        land
    }
    /// The wind over the ground here, as what grows is moved by it (`Under::wind`), asked so high.
    pub fn spot(&self, high: f32) -> Spot {
        let w = self.under.wind();
        Spot { breeze: w.speed as f32, from: from_of(&w), ..spot_in(&self.lay.ring(), high, 0) }
    }
    /// The ground's height so far east and north of the ear: its map's, lifted as it is under the ear (by the map alone an ear on a hill was some metres in the
    /// air, and one in a hollow under the ground, all it heard hidden from it).
    pub fn high(&self, east: f64, north: f64) -> f64 {
        self.coarse(east, north) + self.lift * (-base::sums::length([east, north]) / KNOWN).exp()
    }
    fn coarse(&self, east: f64, north: f64) -> f64 {
        self.under.coarse(self.chart.way([self.ear[0] + east, self.ear[2] - north], self.r))
    }
}
impl Land for Round<'_> {
    fn at(&self, east: f32, north: f32) -> Patch {
        // (Not at hand yet, from high up and at speed: its sea alone, by its map.)
        self.lay.at(east, north).unwrap_or_else(|| {
            let sea = self.sea.is_some_and(|s| self.coarse(f64::from(east), f64::from(north)) < s);
            Patch { water: if sea { Water::Sea } else { Water::Dry }, of: Of::Unknown, ..BARE }
        })
    }
}
impl Around for Round<'_> {
    fn ray(&self, from: Vec3, dir: Vec3, far: f32) -> Option<Met> {
        if let Some(f) = self.stands.filter(|f| f.walking.hollows.within()) {
            return InCave { hollows: &f.walking.hollows, ear: self.ear, land: &|x, z| self.high(x - self.ear[0], self.ear[2] - z) }.ray(from, dir, far);
        }
        met((from, dir, far), self.ear[1], self.sea, |e, n| self.high(e, n))
    }
    fn ground(&self, east: f32, north: f32) -> Option<f32> {
        let high = self.high(f64::from(east), f64::from(north));
        Some((self.sea.map_or(high, |s| high.max(s)) - self.ear[1]) as f32)
    }
    fn things(&self, each: &mut dyn FnMut(Thing)) {
        if let Some(f) = self.stands {
            crate::between::things(f, self.ear, each);
        }
    }
    fn tree(&self, at: [f32; 2], within: f32) -> Trees {
        let Some(f) = self.stands else { return Trees::Untold };
        let on = [self.ear[0] + f64::from(at[0]), self.ear[2] - f64::from(at[1])];
        match f.forest().stands_near(f.over.place(), &self.chart, on, (f64::from(within), PERCHED)) {
            None => Trees::Later,
            Some(None) => Trees::None,
            Some(Some(([x, foot, z], high))) => Trees::Tree(Vec3::new((x - self.ear[0]) as f32, (foot - self.ear[1]) as f32, (self.ear[2] - z) as f32), high as f32),
        }
    }
}

/// All a world flown over tells its sound: where the ear is and looks, in what air, over what land; its world; its sun.
pub struct There<'a> {
    pub land: Round<'a>,
    pub listener: Listener,
    pub spot: Spot,
    /// The gusts seen to cross its grass.
    pub fronts: Fronts,
    pub world: World,
    /// The ground's height under the ear, m, as the ear's own.
    pub ground: f64,
    /// The ear is under its sea.
    pub drowned: bool,
    /// How far in a cave the ear is, 0 to 1 where none of what is outside comes to it.
    pub deep: f64,
    /// What the boots meet there.
    pub underfoot: Ground,
    /// Its gate's middle, where one stands.
    pub gate: Option<[f64; 3]>,
    /// Its sun over the horizon, degrees; whether it goes round.
    pub sun: f64,
    turns: bool,
    /// How warm it is there now, °C, by its season; its gate's year's mean until the land is asked.
    celsius: f32,
    /// What time of its year it is there: none where a year is no warmer nor colder.
    pub season: Option<Season>,
}
/// °C from a place's year's mean to its height, from which it has seasons to the ear.
const SWINGS: f32 = 3.0;
/// Its winter is one to the ear (nothing sings, twigs bare) under so many °C: where it is as warm as a summer elsewhere, life goes on.
const COLD: f32 = 12.0;
/// The time of year `years` from the middle of its summer, where the year swings so many °C each way and it is so warm now.
pub fn season_of(years: f64, swing: f32, celsius: f32) -> Option<Season> {
    const OF: [Season; 4] = [Season::Summer, Season::Autumn, Season::Winter, Season::Spring];
    (swing >= SWINGS).then(|| OF[(years.rem_euclid(1.0) * 4.0 + 0.5) as usize % 4]).filter(|s| *s != Season::Winter || celsius < COLD)
}
impl There<'_> {
    pub fn of(f: &Flown) -> There<'_> {
        let place = f.over.place();
        let (facts, env) = (&place.mapped.facts, &place.gate.env);
        let under = &f.over.under;
        let [ex, ez] = under.chart.flat(f.at.up, f.over.radius());
        let ear = [ex, f.at.y, ez];
        let look = f.at.in_sky();
        let celsius = f.lay.warmth().unwrap_or(place.gate.place.warmth as f32);
        let land = Round { stands: Some(f), ..Round::new(under, &f.lay, ear) };
        let ground = land.high(0.0, 0.0);
        let drowned = land.sea.is_some_and(|w| ear[1] < w);
        // (Thinner the higher one is.)
        let thins = crate::airs::thins(f, ear[1] - land.sea.unwrap_or(0.0));
        let air = air_of(f.over.light.sky.airless(), env.atmosphere.pressure * if drowned { 1.0 } else { thins }, celsius, drowned);
        let wind = under.wind();
        let caved = f.walking.hollows.within().then(|| f.cave_lit(ear)).flatten().map(|[day, _]| shut_by(day));
        let (deep, spot) = (caved.unwrap_or(0.0), land.spot((ear[1] - ground).max(0.0) as f32));
        There {
            deep,
            fronts: Fronts { at: wind.fronts([ex, ez], f.when.played / 1000.0, under.grass_by), from: from_of(&wind) },
            listener: Listener { at: ear, ahead: [look[0], look[1], -look[2]], top: f.at.overhead(), up: [0.0, 1.0, 0.0], air },
            spot: Spot { breeze: spot.breeze * (1.0 - deep).max(0.0) as f32, ..spot },
            world: World { biome: env.biome, variant: env.variant, lives: facts.body.life, habitability: facts.body.habitability as f32, seed: facts.seed },
            ground,
            drowned,
            underfoot: if caved.is_some() { Ground::Rock } else { f.lay.underfoot().unwrap_or_else(|| ground_of(env.biome)) },
            gate: f.gated.as_ref().map(|g| [0.0, g.horizon.centre(), 0.0]),
            sun: f.over.light.hour.sun.at[1].clamp(-1.0, 1.0).asin().to_degrees(),
            turns: place.gate.place.locked.is_none(),
            celsius,
            season: season_of(f.over.light.hour.season + if f.lay.south() { f.over.light.sky.tones.later() } else { 0.0 }, f.lay.swing(), celsius),
            land,
        }
    }
    /// The moment, to life: its sun, going up or not; the wind at the ear, m/s.
    pub fn moment(&self, rises: bool, wind: f32) -> Moment {
        Moment { sun: self.sun as f32, rising: self.turns.then_some(rises), season: self.season, celsius: self.celsius, wind }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_has_its_own_season_and_none_where_its_year_is_even() {
        // (Years from the middle of its summer: a quarter of autumn, a half of winter; the south's half a year later.)
        assert_eq!(
            [0.0, 0.25, 0.5, 0.75, 0.95, 1.1].map(|y| season_of(y, 9.0, 2.0)),
            [Season::Summer, Season::Autumn, Season::Winter, Season::Spring, Season::Summer, Season::Summer].map(Some)
        );
        assert_eq!(season_of(-0.5, 9.0, 2.0), Some(Season::Winter));
        assert_eq!(season_of(0.5, 1.0, 2.0), None);
        // (A winter of 20 °C silences nobody; its summer is one.)
        assert_eq!((season_of(0.5, 3.5, 20.0), season_of(0.0, 3.5, 27.0)), (None, Some(Season::Summer)));
    }
}

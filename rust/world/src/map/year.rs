use core::f64::consts::PI;

use base::sums::{self, smooth};

use super::climate::*;
use super::crew::Crew;
use super::currents::{Coasts, Seas};
use super::ways::{Grid, RAD, V3, cell_around, cross, dot, long, noise3, unit};
use crate::weather::{Belts, Coasted, Table};

/// Earth's sunlight, W/m².
const SOLAR: f64 = 1361.0;
/// Its seas' own year: how far it goes from the world's mean; how its cold currents chill it; under what year its winters lie under ice, and how that swings
/// and lasts.
struct SeaYear {
    even: f64,
    chill: [f64; 3],
    ices: [f64; 2],
    swings: f64,
    half: f64,
    strong: [f64; 2],
    holds: f64,
    melts: f64,
    colder: f64,
    /// How much less a sea swings under its jets, where the westerlies mix its water deep, and how wide that is, degrees (docs/terrain/4.10,
    /// fix 4: the Southern Ocean at 55° froze in winter).
    mixed: [f64; 2],
}
const SEAS: SeaYear = SeaYear { even: 0.8, chill: [0.6, 8.0, 0.0], ices: [1.0, -6.0], swings: 1.5, half: 0.15, strong: [20.0, 0.8], holds: -5.0, melts: 0.5, colder: 2.0, mixed: [0.5, 10.0] };
/// How much of its sun's swing a land keeps (docs/terrain/4.10, fix 2, 2026-12-22): of its winter half, where the world has the Earth's sea
/// and air (the sea's air the winds carry over it holds the rest back: the Earth's land winters were 5.9 °C too cold, its summers right); of
/// its summer half under ice all year (its white sends the rest back: Antarctica's summers were 18 °C too warm).
struct Held {
    winter: f64,
    ice_summer: f64,
}
const HELD: Held = Held { winter: 0.55, ice_summer: 0.35 };
/// What a land's winter half keeps of its sun's swing, by how much sea and air its world has (a dry world, or one of thin air, keeps all).
fn winter_kept(sea_share: f64, pressure: f64) -> f64 {
    1.0 - (1.0 - HELD.winter) * (sea_share / super::climate::EARTH_SEA).min(1.0) * pressure.min(1.0)
}
/// How warm the summers of a sea that freezes can get, °C: by its year, and how much its ice swings there.
fn thawed(year: f64, swing: f64) -> f64 {
    SEAS.melts - SEAS.holds + year + SEAS.half * swing + SEAS.strong[1] * (swing - SEAS.strong[0]).max(0.0)
}
/// How much of its winters a sea lies under ice, by its year's warmth, 0 to 1.
fn icy(year: f64) -> f64 {
    smooth(SEAS.ices[0], SEAS.ices[1], year)
}
/// Its hottest seasons held: over `from` °C each degree more is worth less, never so many more.
fn held(warmth: f64, year: f64) -> f64 {
    const MOST: f64 = 55.0;
    let from = year.max(45.0);
    if warmth <= from { warmth } else { from + MOST * (1.0 - sums::exp(-(warmth - from) / MOST)) }
}
/// How far the rain belt follows the sun over the sea, degrees, and over a continent, of the tilt; never past so much of its tropics' cell.
struct Follows {
    sea: f64,
    land: f64,
    whole: f64,
    most: f64,
    cell: f64,
    beyond: f64,
}
const FOLLOWS: Follows = Follows { sea: 7.0, land: 0.6, whole: 0.8, most: 25.0, cell: 0.5, beyond: 0.45 };
/// Over the land, more rain under the belt than over the sea by so much, as wide as it is, degrees.
const MONSOON_MORE: f64 = 0.25;
const MONSOON_WIDE: f64 = 12.0;
/// Its trades of both sides meet over so many degrees either side of it; those gone over the equator are turned from the west so far beyond.
const MEETS: f64 = 4.0;
const MONSOON_TURNS: f64 = 4.0;
/// The dry season, where the belt's air comes down: how much rain it takes, from and to so far from the belt, where it ends, how soon one cell has all its air.
struct Sinks {
    dry: f64,
    from: f64,
    whole: f64,
    ends: [f64; 2],
    lean: f64,
    spent: f64,
}
const SINKS: Sinks = Sinks { dry: 0.95, from: 0.45, whole: 0.85, ends: [0.67, 1.1], lean: 6.0, spent: 250.0 };
/// Its belts bend along their way: so many degrees, in swirls some km across. As far as the Earth's own wander (its 16 made the Earth's rain
/// 2 points of class worse: docs/terrain/4.10, fix 3).
const BENDS_BY: f64 = 5.0;
const BENDS_SWIRLS: f64 = 4000.0;
/// The world's mean rain, m a year, at 15 °C; more a degree; each season's by its own warmth.
pub struct Rain {
    pub mean: f64,
    pub per_degree: f64,
    pub season: f64,
}
pub const RAIN: Rain = Rain { mean: 1.0, per_degree: 0.025, season: 0.03 };
/// How far the wind carries the sea's water over the land before it has lost half of it, km; how much of the sea's rain is left however far.
struct Carried {
    bare: f64,
    forest: f64,
    rainforest: f64,
    desert: f64,
    least: f64,
    forests: f64,
    rainforests: f64,
}
const CARRIED: Carried = Carried { bare: 500.0, forest: 1500.0, rainforest: 3000.0, desert: 0.03, least: 0.2, forests: 0.45, rainforests: 0.6 };
const DESERT: [f64; 2] = [0.95, 0.5];
const WOODED: [f64; 2] = [0.7, 1.2];
const RAINFOREST_WET: [f64; 2] = [0.9, 1.4];
const RAINFOREST_WARM: [f64; 2] = [18.0, 25.0];
/// The rain belt's year lies towards the hemisphere with more land within so many degrees, so many degrees for all of the band more, at most.
const OFFSET_WITHIN: f64 = 35.0;
const OFFSET_BY: f64 = 30.0;
const OFFSET_MOST: f64 = 6.0;
/// Tropical cyclones over seas this warm, °C, more than this far from the equator, degrees.
const CYCLONES_SEA: f64 = 26.5;
const CYCLONES_FROM: f64 = 5.0;
/// The dry edge where no plant grows, m a year: over any rain.
const BARREN: f64 = 20.0;

/// Where a world's air has the pressure it is given, m over its heights' zero: its sea's level, 0, where it has one; else its ground's mean, by area.
pub fn ground_of(grid: &Grid, above: &[f32], ocean: &[u8]) -> f64 {
    match ocean.iter().any(|o| *o != 0) {
        true => 0.0,
        false => (0..grid.len()).map(|c| grid.area(c) * f64::from(above[c])).sum::<f64>() / grid.total,
    }
}
/// What a climate is worked out from: each cell's height over its sea, m, 1 where it is its ocean's; how fast its air cools with height, °C a km; its year's
/// mean warmth at its sea by latitude, every tenth of a degree; its year, days; its tilt, degrees; its spin, hours; its size, Earth's radii; its air, bar.
pub struct ClimateFacts<'a> {
    pub grid: &'a Grid,
    pub above: &'a [f32],
    pub ocean: &'a [u8],
    pub lapse: f64,
    pub zonal: &'a [f32],
    pub sunward: Option<V3>,
    pub year: f64,
    /// Its orbit's eccentricity, and when it is nearest its sun (`MapOrbit::round`).
    pub orbit: (f64, f64),
    pub tilt: f64,
    pub day_hours: f64,
    pub retrograde: bool,
    pub radius: f64,
    pub pressure: f64,
    pub insolation: f64,
    pub liquid: bool,
    pub plants: bool,
    pub tropics: f64,
    /// Where its air has the pressure it is given, m over its heights' zero: its sea's level, 0; a dry world's mean ground (`ground_of`, docs/terrain/4.10,
    /// fix 6: Mars over its lowest place was 23 °C too cold).
    pub ground: f64,
    pub radius_km: f64,
    pub seed: u32,
}
impl ClimateFacts<'_> {
    pub fn land(&self, c: usize) -> bool {
        self.ocean[c] == 0
    }
    /// How high it lies over where its air has its pressure, m: over its sea, its floor taken as its level; on a dry world, under its mean ground
    /// less (warmer, its air thicker).
    pub fn high(&self, c: usize) -> f64 {
        match self.ground {
            0.0 => f64::from(self.above[c]).max(0.0),
            g => f64::from(self.above[c]) - g,
        }
    }
    /// A smooth wandering the way d, -0.5 to 0.5, its swirls some km across, one more for each `other`.
    pub fn wander(&self, d: V3, km: f64, other: f64) -> f64 {
        let (k, e) = (self.radius_km / km, (3.0 * self.radius_km) / km);
        let o = other * (31.0 + f64::from(self.seed.cast_signed().unsigned_abs() % 997));
        let swirls = noise3(d[0] * k + 5.3 + o, d[1] * k + 1.7, d[2] * k + 9.1 - o, 2052);
        let eddies = noise3(d[0] * e + 2.9 - o, d[1] * e + 7.3, d[2] * e + 4.1 + o, 2053);
        (swirls + 0.5 * eddies) / 1.5 - 0.5
    }
}

/// What a map keeps of its climate, each cell's: its year's warmth at its height, °C; how much warmer its warmest moment is; its rain, m a year; what its sun
/// and air could evaporate, m a year; its class; what the land's rules read of it (four a cell); its jets a hemisphere.
pub struct Climate {
    pub warmth: Vec<f32>,
    pub summer: Vec<f32>,
    pub rain: Vec<f32>,
    pub pet: Vec<f32>,
    pub koppen: Vec<u8>,
    pub cells: Vec<f32>,
    pub jets: usize,
    /// Each cell's warmth at each of its four moments, °C, and its rain at each, m a year.
    pub seasons: Vec<[f32; MOMENTS]>,
    pub rains: Vec<[f32; MOMENTS]>,
    /// What the weather reads of it.
    pub table: Table,
}

/// Rain on a range against at its foot (Roe 2005): growing with height up to some 2.5 km, to some 1.25 km in the tropics, drier above.
pub fn rain_up(over: f64, latitude: f64, tropics: f64) -> f64 {
    if over <= 0.0 {
        return 1.0;
    }
    let top = 1250.0 + 1250.0 * smooth(tropics - 5.0, tropics + 5.0, latitude.abs());
    if over < top { 1.0 + (0.6 * over) / top } else { (1.6 - (0.5 * (over - top)) / top).max(0.6) }
}
/// How many times its belts' rain the land gets where it lies, with the rain belt so far north, its sea so far upwind (km).
pub fn on_land(latitude: f64, belt: f64, upwind: f64, tropics: f64) -> f64 {
    let off = latitude - belt;
    let sign = if off == 0.0 { 0.0 } else { side(off) };
    let cell = 0.5 - 0.5 * sign * (belt / SINKS.lean).min(1.0).max(-1.0);
    let ends = 1.0 - smooth(SINKS.ends[0] * tropics, SINKS.ends[1] * tropics, latitude.abs());
    let sinks = cell * smooth(SINKS.from * tropics, SINKS.whole * tropics, off.abs()) * ends;
    (1.0 - SINKS.dry * sinks * (1.0 - sums::pow(0.5, upwind / SINKS.spent))) * (1.0 + MONSOON_MORE * bell(off, MONSOON_WIDE))
}

/// Its sun, its belts and its ways, worked out for all its cells before its seasons are.
pub struct Skies<'a> {
    pub f: &'a ClimateFacts<'a>,
    pub lats: Vec<f32>,
    /// Each place's latitude as its rain's belts have it, which bend along their way.
    pub bent: Vec<f32>,
    pub east: Vec<V3>,
    pub north: Vec<V3>,
    pub winds: Winds,
    pub bands: Bands,
    /// How much its highs and its currents have of its spin's turning.
    pub turning: f64,
    suns: Vec<[f32; MOMENTS]>,
    year_suns: Vec<f32>,
    /// How far its sun stands from its equator at each moment, of its tilt.
    leans: [f64; MOMENTS],
    band_mean: f64,
    days: f64,
    thick: f64,
    follows: f64,
    at_sea: f64,
    offset: f64,
    sea_share: f64,
    /// How much of its day side is sea, on a world locked to its sun.
    day_sea: Option<f64>,
}

impl<'a> Skies<'a> {
    fn new(f: &'a ClimateFacts<'a>, crew: Crew<'_>) -> Skies<'a> {
        let grid = f.grid;
        let n = grid.len();
        let axis = f.sunward.unwrap_or([0.0, 1.0, 0.0]);
        let lats: Vec<f32> = crew.fill(n, |c| (sums::asin(dot(grid.ways[c], axis).min(1.0).max(-1.0)) / RAD) as f32);
        let sea = (0..n).filter(|c| !f.land(*c)).fold(0.0, |s, c| s + grid.area(c));
        let quarter = |k: usize| (k as f64 * PI) / 2.0;
        let declinations: [f64; MOMENTS] = core::array::from_fn(|k| f.tilt * RAD * sums::cos(quarter(k)));
        let (e, perihelion) = f.orbit;
        let nearer: [f64; MOMENTS] = core::array::from_fn(|k| sums::pow((1.0 + e * sums::cos(quarter(k) - perihelion)) / (1.0 - e * e), 2.0));
        let s = SOLAR * f.insolation;
        let suns: Vec<[f32; MOMENTS]> = crew.fill(n, |c| {
            let lat = f64::from(lats[c]) * RAD;
            let still = sums::sin(lat).max(0.0);
            core::array::from_fn(|k| (s * (if f.sunward.is_some() { still } else { daylight(lat, declinations[k]) }) * nearer[k]) as f32)
        });
        let year_suns = suns.iter().map(|s| ((f64::from(s[0]) + f64::from(s[1]) + f64::from(s[2]) + f64::from(s[3])) / MOMENTS as f64) as f32).collect();
        // Winds and belts (a locked world's: no jet, no belt, a storm under its sun).
        let jets = if f.sunward.is_some() { 0 } else { jet_count(f.tropics, f.day_hours, f.radius) };
        let facing = f.sunward.map(|s| day_side(grid, |c| !f.land(c), s));
        let bands = Bands::new(f.tropics, jets, facing.map(|(day_sea, under)| Storm::new(under, day_sea)));
        let band_mean = (0..180).fold(0.0, |s, k| {
            let lat = -89.5 + f64::from(k);
            s + (bands.at(lat, lat) * sums::cos(lat * RAD)) / 114.59
        });
        let bent = crew.fill(n, |c| {
            let lat = f64::from(lats[c]);
            if f.sunward.is_some() { lats[c] } else { (lat + 2.0 * BENDS_BY * f.wander(grid.ways[c], BENDS_SWIRLS, 1.0)).min(90.0).max(-90.0) as f32 }
        });
        // (East and north round its axis: on a locked world, round its sun and towards it.)
        let east = crew.fill(n, |c| {
            let a = cross(axis, grid.ways[c]);
            match long(a) < 1e-9 {
                true if f.sunward.is_some() => [0.0, 1.0, 0.0],
                true => [1.0, 0.0, 0.0],
                false => unit(a),
            }
        });
        let north = (0..n).map(|c| cross(grid.ways[c], east[c])).collect();
        let winds = Winds { tropics: f.tropics, jets, retrograde: f.retrograde, sunward: f.sunward };
        let mut skies = Skies {
            f,
            lats,
            bent,
            east,
            north,
            winds,
            bands,
            turning: 1.0 - smooth(50.0, 70.0, f.tropics),
            suns,
            year_suns,
            leans: declinations.map(|d| if f.tilt > 0.01 { sums::sin(d) / sums::sin(f.tilt * RAD) } else { 0.0 }),
            band_mean,
            days: f.year,
            thick: (1.0 + 0.35 * f.pressure) / 1.35,
            follows: 0.0,
            at_sea: 0.0,
            offset: 0.0,
            sea_share: sea / grid.total,
            day_sea: facing.map(|(day_sea, _)| day_sea),
        };
        skies.belts();
        skies
    }
    /// How far its rain belt follows the sun, as far as its ground's warmth does, and where it lies over the year.
    fn belts(&mut self) {
        let f = self.f;
        let answered = |earths: f64| swings_in(earths, self.days).0 / earths / self.thick;
        let land = f.tilt * FOLLOWS.whole.min(FOLLOWS.land * answered(SWINGS.coast * SWINGS.inland));
        self.follows = land.min(FOLLOWS.most).min(FOLLOWS.cell * f.tropics);
        self.at_sea = (FOLLOWS.sea * answered(SWINGS.sea)).min(f.tilt).min(self.follows);
        let (mut north, mut south, mut band) = (0.0, 0.0, 0.0);
        for (c, lat) in self.lats.iter().enumerate().filter(|(_, lat)| f64::from(**lat).abs() < OFFSET_WITHIN) {
            let area = f.grid.area(c);
            band += area;
            if f.land(c) {
                *(if *lat > 0.0 { &mut north } else { &mut south }) += area;
            }
        }
        // (By how much more land one side has, over the whole band: one island moves nothing.)
        if band > 0.0 && f.sunward.is_none() {
            self.offset = ((OFFSET_BY * (north - south)) / band).min(OFFSET_MOST).max(-OFFSET_MOST);
        }
    }
    fn belt_at(&self, c: usize, k: usize) -> f64 {
        let far = if self.f.land(c) { self.follows } else { self.at_sea };
        let beyond = smooth(self.f.tropics - 10.0, self.f.tropics + 10.0, f64::from(self.bent[c]).abs());
        (self.offset + self.leans[k] * far) * (1.0 - FOLLOWS.beyond * beyond)
    }
    pub fn lat(&self, c: usize) -> f64 {
        f64::from(self.lats[c])
    }
    /// Its windward sea at a moment: how far (km), how much what the wind crosses rises over the cell's ground (m), how much its first step climbs (m).
    fn windward(&self, c: usize, k: usize) -> [f64; 3] {
        let mut out = [0.0; 3];
        if !self.f.land(c) {
            return out;
        }
        for (w, de, dn) in self.ways(c, k).into_iter().flatten() {
            let s = self.sweep(c, de, dn, super::currents::SWEEP_FAR);
            out = [out[0] + w * s.far, out[1] + w * s.rise, out[2] + w * s.climb];
        }
        out
    }
    /// How far it lies from its rain belt at a moment, degrees.
    fn band(&self, c: usize, k: usize) -> f64 {
        f64::from(self.bent[c]) - self.belt_at(c, k)
    }
    /// The ways its wind comes from at a moment, over land or sea, each with its share.
    fn ways(&self, c: usize, k: usize) -> [Option<Wind>; 2] {
        let (lat, band) = (self.lat(c), self.band(c, k));
        let turns = if self.f.retrograde { -1.0 } else { 1.0 };
        // (Between the equator and its rain belt drawn over the land in its summer, the trades of the other hemisphere come across the equator turned from the
        // west: a monsoon. On a locked world the air flows along the ground from its night to the storm under its sun.)
        match self.f.sunward {
            Some(_) => [Some((1.0, 0.0, -1.0)), None],
            // (Under its belt the trades of both sides meet; the monsoon turns as the belt goes over: neither at one line, `winds.wgsl` `windOver` the same.)
            None if band.abs() < MEETS => {
                let north = smooth(-MEETS, MEETS, band);
                [(1.0 - north, -1.0), (north, 1.0)].map(|(w, pole)| {
                    let monsoon = smooth(0.0, MONSOON_TURNS, -lat * pole);
                    Some((w, 0.85 * turns * (1.0 - 2.0 * monsoon), 0.45 * pole))
                })
            }
            None if lat * band < 0.0 => {
                let monsoon = smooth(0.0, MONSOON_TURNS, lat.abs());
                [Some((monsoon, -0.85 * turns, 0.45 * side(band))), Some((1.0 - monsoon, 0.85 * turns, 0.45 * side(band)))]
            }
            None => self.winds.eased(band),
        }
    }
    /// Its belts, as the weather's winds are told them (world/rules/winds.wgsl).
    fn told(&self) -> Belts {
        Belts {
            // (With no jet its trades reach its poles.)
            edges: if self.winds.jets == 0 { [120.0, 140.0] } else { [self.f.tropics, self.winds.easterlies()] },
            turns: if self.f.retrograde { -1.0 } else { 1.0 },
            offset: self.offset,
            follows: [self.follows, self.at_sea],
            swirls: 31.0 + f64::from(self.f.seed.cast_signed().unsigned_abs() % 997),
        }
    }
}

/// How much each place swings with its sun, by how long its year is, and its year where it lies.
#[derive(Clone, Copy, Default)]
struct Swing {
    year: f32,
    once: f32,
    twice: f32,
    wave: f32,
}
/// A cell's four moments: their warmth, °C, their rain, m a year; and its year's rain by its belts alone.
#[derive(Clone, Copy, Default)]
struct Moments {
    seasons: [f32; MOMENTS],
    rains: [f32; MOMENTS],
    base: f32,
}
/// What a cell's moments are worked out from, over the whole map.
struct Seasons<'a> {
    s: &'a Skies<'a>,
    seas: Seas,
    coasts: Coasts,
    zonal: Vec<f32>,
    mean_t: f64,
    mean_rain: f64,
    swept: Vec<[[f64; 3]; MOMENTS]>,
    /// What its belts and its ocean's high bring each place at each moment, over the world's mean; and over the year.
    belts: Vec<[f64; MOMENTS]>,
    year_belt: Vec<f32>,
    swings: Vec<Swing>,
    /// How much a sea's ice swings there, over its year: as a coast in so long a year.
    ice: (f64, f64),
    /// What a land's winter half keeps of its sun's swing (`winter_kept`).
    winter: f64,
}

/// The climate map: its passes over every cell, at four moments of its year, nothing iterated to convergence.
pub fn climate_of(f: &ClimateFacts<'_>, crew: Crew<'_>) -> Climate {
    let skies = Skies::new(f, crew);
    let seasons = Seasons::new(&skies, crew);
    let n = f.grid.len();
    let moments = softened(f.grid.size, crew.fill(n, |c| seasons.storms(c, seasons.moments(c))), crew);
    let years = crew.fill(n, |c| seasons.year(c, &moments[c]));
    let (coasts, seas) = (&seasons.coasts.of, &seasons.seas);
    let table = Table {
        size: f.grid.size,
        belts: skies.told(),
        land: (0..n).map(|c| f32::from(u8::from(f.land(c)))).collect(),
        inland: Vec::new(),
        rises: Vec::new(),
        warmth: moments.iter().map(|m| m.seasons).collect(),
        rain: moments.iter().map(|m| m.rains).collect(),
        dries: years.iter().map(|y| y.pets).collect(),
        band: crew.fill(n, |c| core::array::from_fn(|k| if f.sunward.is_some() { skies.lats[c] } else { skies.band(c, k) as f32 })),
        windward: seasons.swept.iter().map(|s| s.map(|s| s[0] as f32)).collect(),
        class: years.iter().map(|y| y.koppen).collect(),
        coast: (0..n).map(|c| Coasted { gyre: seas.gyres[c], fog: seas.beside[c].fog, warm: seas.beside[c].warm, storms: coasts[c].storms, stormy: coasts[c].stormy, mild: coasts[c].mild }).collect(),
    }
    .with_coasts();
    Climate {
        warmth: years.iter().map(|y| y.warmth).collect(),
        summer: years.iter().map(|y| y.summer).collect(),
        rain: years.iter().map(|y| y.rain).collect(),
        pet: years.iter().map(|y| y.pet).collect(),
        koppen: years.iter().map(|y| y.koppen).collect(),
        cells: years.iter().flat_map(|y| y.cells).collect(),
        jets: skies.winds.jets,
        seasons: moments.iter().map(|m| m.seasons).collect(),
        rains: moments.iter().map(|m| m.rains).collect(),
        table,
    }
}

/// Each moment's rain a little smoothed over the cells round each, over its faces' edges too: what was worked out along a few ways.
fn softened(size: usize, of: Vec<Moments>, crew: Crew<'_>) -> Vec<Moments> {
    crew.fill(of.len(), |c| {
        let (i, j, f) = ((c % size) as i32, (c / size % size) as i32, c / size / size);
        let mut m = of[c];
        for k in 0..MOMENTS {
            let mut sum = f64::from(of[c].rains[k]);
            for (b, a) in (-1..=1).flat_map(|b| (-1..=1).map(move |a| (b, a))) {
                sum += f64::from(of[cell_around(f, i + a, j + b, size)].rains[k]);
            }
            m.rains[k] = (sum / 10.0) as f32;
        }
        m
    })
}

impl<'a> Seasons<'a> {
    fn new(s: &'a Skies<'a>, crew: Crew<'_>) -> Seasons<'a> {
        let f = s.f;
        let n = f.grid.len();
        let coasts = Coasts::new(s, crew);
        let seas = Seas::new(s, &coasts, crew);
        // (Read off its table: worked out for each cell and moment, it cost most of a second.)
        let zonal: Vec<f32> = s.lats.iter().map(|lat| between(f.zonal, f64::from(*lat)) as f32).collect();
        let mean_t = (0..n).fold(0.0, |t, c| t + f.grid.area(c) * f64::from(zonal[c])) / f.grid.total;
        // (On a world locked to its sun, what its day side's sea gives its air: land under its sun dries it out, by its square.)
        let open = s.day_sea.map_or_else(|| sums::pow((s.sea_share / 0.5).min(1.0), 0.5), |d| sums::pow(d, 2.0));
        let mean_rain = if f.liquid { RAIN.mean * sums::exp(RAIN.per_degree * (mean_t - 15.0)) * open } else { 0.0 };
        let swept = crew.fill(n, |c| core::array::from_fn(|k| s.windward(c, k)));
        let (one, two) = swings_in(SEAS.swings * SWINGS.coast, s.days);
        let ice = (one / s.thick, two / s.thick);
        let mut all = Seasons { s, seas, coasts, zonal, mean_t, mean_rain, swept, belts: Vec::new(), year_belt: Vec::new(), swings: Vec::new(), ice, winter: winter_kept(s.sea_share, f.pressure) };
        all.belts = crew.fill(n, |c| core::array::from_fn(|k| all.belt(c, k)));
        all.year_belt = all.belts.iter().map(|b| ((b[0] + b[1] + b[2] + b[3]) / MOMENTS as f64) as f32).collect();
        all.swings = crew.fill(n, |c| all.swing(c));
        all
    }
    /// Over the land, wet and dry seasons.
    fn belt(&self, c: usize, k: usize) -> f64 {
        let (s, t) = (self.s, self.s.f.tropics);
        let (lat, belt) = (f64::from(s.bent[c]), s.belt_at(c, k));
        let land = s.f.land(c) && s.f.sunward.is_none();
        let seasons = if land { on_land(lat, belt, self.swept[c][k][0], t) } else { 1.0 };
        (s.bands.at(lat - belt, lat) / s.band_mean) * self.seas.highs(s, c, s.leans[k]) * seasons
    }
    fn water(&self, c: usize) -> bool {
        !self.s.f.land(c) && self.s.f.liquid && self.s.f.sunward.is_none()
    }
    fn swing(&self, c: usize) -> Swing {
        let (s, f) = (self.s, self.s.f);
        let (zonal, gyre) = (f64::from(self.zonal[c]), f64::from(self.seas.gyres[c]));
        let sea = self.water(c);
        let along = if sea { self.mean_t + SEAS.even * (zonal - self.mean_t) } else { zonal };
        let drawn = if sea && gyre < 0.0 { gyre * (1.0 - SEAS.chill[0] * smooth(SEAS.chill[1], SEAS.chill[2], along)) } else { gyre };
        let b = &self.seas.beside[c];
        let high = (f.lapse * f.high(c)) / 1000.0;
        let year = (along - high - 5.0 * f64::from(b.fog) + f64::from(b.warm) + f64::from(self.coasts.of[c].mild) + drawn) as f32;
        let earths = if f.land(c) {
            let inland = (smooth(0.0, SWINGS.far, (self.swept[c][0][0] + self.swept[c][1][0] + self.swept[c][2][0] + self.swept[c][3][0]) / MOMENTS as f64)) as f32;
            SWINGS.coast * (1.0 + (SWINGS.inland - 1.0) * f64::from(inland))
        } else {
            SWINGS.sea + if sea { icy(f64::from(year)) * (SEAS.swings * SWINGS.coast - SWINGS.sea) } else { 0.0 }
        };
        let (one, two) = swings_in(earths, s.days);
        // (Under its jets the westerlies mix its sea's water deep: it swings less.)
        let a = s.lat(c).abs();
        let jets = s.bands.peaks.iter().fold(0.0f64, |m, j| m.max(super::climate::bell(a - j, SEAS.mixed[1])));
        let mixed = if sea { 1.0 - SEAS.mixed[0] * jets } else { 1.0 };
        let (one, two) = (one * mixed, two * mixed);
        let sun = s.suns[c].map(f64::from);
        Swing { year, once: (one / s.thick) as f32, twice: (two / s.thick) as f32, wave: ((sun[0] + sun[2] - sun[1] - sun[3]) / 4.0) as f32 }
    }
    /// Its warmth at each moment, and how much of its year's rain falls in each by its own warmth.
    fn warmths(&self, c: usize) -> ([f32; MOMENTS], [f64; MOMENTS]) {
        let (s, w) = (self.s, &self.swings[c]);
        let year = f64::from(w.year);
        let at = |k: usize, one: f64, two: f64| {
            let wave = if k % 2 == 1 { -f64::from(w.wave) } else { f64::from(w.wave) };
            one * (f64::from(s.suns[c][k]) - f64::from(s.year_suns[c]) - wave) + two * wave
        };
        // (A sea that freezes: its summers no warmer than its ice lets them be.)
        let swing = || (0..MOMENTS).fold(0.0f64, |m, k| m.max(at(k, self.ice.0, self.ice.1)));
        let thaws = if self.water(c) && icy(year) > 0.0 { thawed(year, swing()) } else { f64::INFINITY };
        let cold_half = if s.f.land(c) { self.winter } else { 1.0 };
        let made = |warm_half: f64| -> [f32; MOMENTS] {
            core::array::from_fn(|k| {
                let d = at(k, f64::from(w.once), f64::from(w.twice));
                thaws.min(held(year + if d < 0.0 { cold_half * d } else { warm_half * d }, year)) as f32
            })
        };
        let mut seasons = made(1.0);
        if s.f.land(c) && s.f.liquid && seasons.iter().all(|t| *t < -1.0) {
            seasons = made(HELD.ice_summer);
        }
        let still = 1.0 - f64::from(self.coasts.of[c].stormy);
        let warmer = |t: f32| if s.f.land(c) && s.f.sunward.is_none() { sums::exp(RAIN.season * still * (f64::from(t) - year)) } else { 1.0 };
        (seasons, seasons.map(warmer))
    }
    /// Warmth by its sunlight, its height, its windward sea's distance and its currents; rain by its bands, carried from the sea, lost over the land and its
    /// ranges, more where it climbs; then the ice's white in one step.
    fn moments(&self, c: usize) -> Moments {
        let f = self.s.f;
        let (mut seasons, warmer) = self.warmths(c);
        let all = (warmer[0] + warmer[1] + warmer[2] + warmer[3]) / MOMENTS as f64;
        // (How dry its belts leave it all year: nothing falls again far inland under the highs. A locked world's has its own.)
        let desert = if f.sunward.is_some() { 0.0 } else { smooth(DESERT[0], DESERT[1], f64::from(self.year_belt[c])) };
        let mut m = Moments::default();
        for (k, warmer) in warmer.into_iter().enumerate() {
            let r = (self.mean_rain * self.belts[c][k] * warmer) / all;
            m.base = (f64::from(m.base) + r / MOMENTS as f64) as f32;
            m.rains[k] = if f.land(c) { self.inland(c, k, r, desert) } else { r } as f32;
        }
        // Under ice all year (land whose summer stays under -1 °C; sea whose ice lasts, little by little) colder still.
        let warmest = seasons.iter().fold(f64::NEG_INFINITY, |a, b| a.max(f64::from(*b)));
        let colder = match f.land(c) {
            true if warmest < -1.0 => 2.0,
            true => 0.0,
            false => SEAS.colder * smooth(SEAS.melts, -2.0, warmest),
        };
        if colder > 0.0 {
            seasons = seasons.map(|t| (f64::from(t) - colder) as f32);
        }
        m.seasons = seasons;
        m
    }
    /// What is left inland of the rain its belts bring, m a year: carried far under forests, soon lost over dry land.
    fn inland(&self, c: usize, k: usize, r: f64, desert: f64) -> f64 {
        let f = self.s.f;
        let [far, rise, climb] = self.swept[c][k];
        let h = f.high(c);
        // (Its forests' own rain in their wet season, by the moment's belt; their standing, by its year's.)
        let wet = f64::from(self.year_belt[c]).min(self.belts[c][k]);
        let warm = f64::from(self.zonal[c]) - (f.lapse * h) / 1000.0;
        let wooded = if f.plants { smooth(WOODED[0], WOODED[1], wet) } else { 0.0 };
        let tropical = if f.plants { smooth(RAINFOREST_WET[0], RAINFOREST_WET[1], wet) * smooth(RAINFOREST_WARM[0], RAINFOREST_WARM[1], warm) } else { 0.0 };
        let half = CARRIED.bare + (CARRIED.forest - CARRIED.bare) * wooded;
        let windward = sums::pow(0.5, far / (half + (CARRIED.rainforest - half) * tropical)) / (1.0 + rise.max(0.0) / 1200.0);
        let carried = windward.max(f64::from(self.coasts.of[c].storms));
        let bare = CARRIED.least + (CARRIED.desert - CARRIED.least) * desert;
        let forests = bare + (CARRIED.forests - bare) * wooded;
        let least = forests + (CARRIED.rainforests - forests) * tropical;
        let fog = f64::from(self.seas.beside[c].fog);
        r * rain_up(h, self.s.lat(c), f.tropics) * ((least + (1.0 - least) * carried) * (1.0 - (1.0 - 0.3) * fog) + 0.3 * (climb / 1500.0).min(2.0).max(0.0))
    }
    /// Tropical cyclones on the warm coasts of warm seas, more rain in their summer.
    fn storms(&self, c: usize, mut m: Moments) -> Moments {
        let (s, f, warm) = (self.s, self.s.f, f64::from(self.seas.beside[c].warm));
        let a = s.lat(c).abs();
        if !f.liquid || s.winds.jets == 0 || !f.land(c) || a < CYCLONES_FROM || warm == 0.0 {
            return m;
        }
        let summer = if s.lats[c] >= 0.0 { 0 } else { 2 };
        let at_sea = f64::from(m.seasons[summer]) + (f.lapse * f.high(c)) / 1000.0;
        let cyclones = (warm * smooth(CYCLONES_SEA - 1.0, CYCLONES_SEA + 1.0, at_sea) * smooth(CYCLONES_FROM, CYCLONES_FROM + 5.0, a)) as f32;
        m.rains[summer] = (f64::from(m.rains[summer]) * (1.0 + 0.4 * f64::from(cyclones))) as f32;
        m
    }
    /// Its year: its mean warmth, swing, rain and its season; what the air can take back from the sunlight its ground keeps; its class.
    fn year(&self, c: usize, m: &Moments) -> Year {
        let (s, f) = (self.s, self.s.f);
        let (t, r) = (m.seasons.map(f64::from), m.rains.map(f64::from));
        let lat = s.lat(c);
        let summer = if lat >= 0.0 { 0 } else { 2 };
        let of = |v: f64| v as f32;
        let warmth = of((t[0] + t[1] + t[2] + t[3]) / MOMENTS as f64);
        let over = of(t.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b)) - f64::from(warmth));
        let rain = of((r[0] + r[1] + r[2] + r[3]) / MOMENTS as f64);
        let (warm, wet) = (f64::from(warmth), f64::from(rain));
        let share = if wet > 0.0 { of((r[summer] + 0.5 * (r[1] + r[3])) / (4.0 * wet)) } else { 0.5 };
        let mut term = season_term(f64::from(share));
        let mut edge = of(edge_of(warm, term));
        let dry = 0.15 * smooth(0.8, 0.3, wet / f64::from(edge));
        let cloud = of((0.2 + 0.35 * (wet / self.mean_rain.max(0.05)).min(2.0) - dry + 0.5 * f64::from(self.seas.beside[c].fog)).max(0.0).min(1.0));
        let (cloud, half) = (f64::from(cloud), f64::from(edge) / 2.0);
        let pets: [f64; MOMENTS] = core::array::from_fn(|k| {
            let albedo = match f.land(c) {
                false => 0.06,
                true if t[k] < -1.0 => 0.6,
                true if r[k] < half => 0.3,
                true => 0.15,
            };
            // (What it radiates away: more under a clear sky, a desert's some 100 W/m², a cloudy place's some 50.)
            let net = (0.75 - 0.4 * cloud) * (1.0 - albedo) * f64::from(s.suns[c][k]) - (40.0 + 70.0 * (1.0 - cloud));
            priestley_taylor(net, t[k], f.pressure)
        });
        let pet = of(pets.iter().fold(0.0, |sum, v| sum + v) / MOMENTS as f64);
        if f.sunward.is_some() {
            edge = of(if lat < LOCKED.dark { BARREN } else { (LOCKED.edge * f64::from(pet)).max(LOCKED.least) });
            // (As its card and its gate read it: over 0.02 m a degree of its year's warmth.)
            term = f64::from(edge) - 0.02 * warm;
        }
        let thousandth = |v: f64| of(sums::round(v * 1000.0) / 1000.0);
        let least = r.iter().fold(f64::INFINITY, |a, b| a.min(*b));
        let driest = if wet > 0.0 { thousandth(least / wet) } else { 0.0 };
        let cells = [of(sums::round(f64::from(over) * 10.0) / 10.0), thousandth(term), driest, thousandth(f64::from(m.base))];
        let koppen = if f.land(c) { koppen_of(t, r, summer, f.sunward.map(|_| f64::from(edge))) as u8 } else { SEA };
        Year { warmth, summer: over, rain, pet, pets: pets.map(of), koppen, cells }
    }
}
#[derive(Clone, Copy, Default)]
struct Year {
    warmth: f32,
    summer: f32,
    rain: f32,
    pet: f32,
    pets: [f32; MOMENTS],
    koppen: u8,
    cells: [f32; 4],
}

/// A table by latitude, every tenth of a degree from the south pole, read between its numbers.
fn between(table: &[f32], lat: f64) -> f64 {
    let k = ((lat + 90.0) * 10.0).max(0.0).min(1799.999);
    let i = k as usize;
    let (a, b) = (f64::from(table[i]), f64::from(table[i + 1]));
    a + (b - a) * (k - i as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_land_s_winter_is_held_by_its_sea_s_air() {
        let earth = winter_kept(super::super::climate::EARTH_SEA, 1.0);
        assert!((earth - HELD.winter).abs() < 1e-12, "the Earth's: {earth}");
        assert_eq!(winter_kept(0.0, 1.0), 1.0, "a dry world keeps all its winter");
        assert!(winter_kept(0.71, 0.006) > 0.99, "nor does a thin air hold it: {}", winter_kept(0.71, 0.006));
        assert!(winter_kept(0.3, 1.0) > earth && winter_kept(0.3, 1.0) < 1.0);
    }

    /// A dry world's air has its pressure at its mean ground, whatever its heights' zero; a world with a sea, at its sea.
    #[test]
    fn a_dry_world_s_air_stands_on_its_mean_ground() {
        let grid = Grid::new(8, super::super::crew::Crew(None));
        let above: Vec<f32> = (0..grid.len()).map(|c| 1000.0 + 3000.0 * grid.ways[c][1] as f32).collect();
        let dry = vec![0u8; grid.len()];
        let mean = (0..grid.len()).map(|c| grid.area(c) * f64::from(above[c])).sum::<f64>() / grid.total;
        assert!((ground_of(&grid, &above, &dry) - mean).abs() < 1e-6);
        let raised: Vec<f32> = above.iter().map(|h| h + 7500.0).collect();
        assert!((ground_of(&grid, &raised, &dry) - mean - 7500.0).abs() < 1e-3, "its heights' zero moves its ground with it");
        let mut sea = dry.clone();
        sea[0] = 1;
        assert_eq!(ground_of(&grid, &above, &sea), 0.0, "a world with a sea has its air's pressure at its sea");
    }
}

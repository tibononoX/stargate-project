use core::f64::consts::PI;

use base::stream::Stream;
use base::sums::{self, smooth};
use serde::Serialize;

use super::ways::{Grid, RAD, V3, cross, dot, unit};

/// A year's four moments: the northern summer's solstice, the equinox after, the northern winter's, the equinox after.
pub const MOMENTS: usize = 4;
/// Köppen's classes as the map tells them apart: tropical, dry, temperate, continental, polar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[repr(u8)]
pub enum Koppen {
    Af,
    Am,
    Aw,
    BWh,
    BWk,
    BSh,
    BSk,
    Cs,
    Cw,
    Cfa,
    Cfb,
    Db,
    Dc,
    ET,
    EF,
}
/// A sea cell's class.
pub const SEA: u8 = 255;
/// Which classes are deserts, dry at all, warm and wet at least a season.
pub fn desert(class: u8) -> bool {
    class == Koppen::BWh as u8 || class == Koppen::BWk as u8
}
pub fn dry(class: u8) -> bool {
    (Koppen::BWh as u8..=Koppen::BSk as u8).contains(&class)
}
pub fn rotting(class: u8) -> bool {
    class <= Koppen::Aw as u8 || class == Koppen::Cw as u8 || class == Koppen::Cfa as u8
}

/// Earth's spin, hours; its share of sea; its year, days.
pub const EARTH_DAY: f64 = 23.93;
pub const EARTH_SEA: f64 = 0.71;
pub const EARTH_YEAR: f64 = 365.25;
/// How many degrees a cell's seasons swing for each W/m² its sunlight swings, in Earth's year under Earth's air: over the sea, on a coast, and how many
/// times more so far inland, km.
pub struct Swings {
    pub sea: f64,
    pub coast: f64,
    pub inland: f64,
    pub far: f64,
}
pub const SWINGS: Swings = Swings { sea: 0.02, coast: 0.033, inland: 3.0, far: 2000.0 };
/// What a wave of sunlight without end would swing, °C for each W/m²; how long land and sea take to answer their sun, days; how much less the wave twice a
/// year swings.
pub struct Answers {
    pub whole: f64,
    pub land: f64,
    pub sea: f64,
    pub twice: f64,
}
pub const ANSWERS: Answers = Answers { whole: 0.21, land: 32.0, sea: 607.0, twice: 0.584 };

/// How far a place's land is from the sea's air, from how much it swings in Earth's year: 1 with no sea at all, infinite at sea.
fn apart_from(earths: f64) -> f64 {
    let by = |days: f64| sums::pow((2.0 * PI * days) / EARTH_YEAR, 2.0);
    let (u, v) = (by(ANSWERS.sea), by(ANSWERS.land));
    let q = sums::pow(earths / ANSWERS.whole, 2.0) * (1.0 + u);
    if q <= 1.0001 { f64::INFINITY } else { ((u - q * v) / (q - 1.0)).max(1.0) }
}
/// How many degrees a place swings for each W/m² its sunlight does, by how long its year is (days), from how many it does in Earth's: its wave once a year,
/// then its wave twice a year.
pub fn swings_in(earths: f64, year: f64) -> (f64, f64) {
    let x = apart_from(earths);
    let swing = |share: f64, apart: f64, wave: f64| {
        let by = |days: f64| sums::pow((2.0 * PI * days * share) / wave, 2.0);
        let (u, v) = (by(ANSWERS.sea), by(ANSWERS.land));
        ANSWERS.whole * share * (if apart.is_infinite() { 1.0 / sums::sqrt(1.0 + u) } else { sums::sqrt((apart + u) / ((1.0 + u) * (apart + v))) })
    };
    // (As far from the sea's air at either wave: its exchange with it the same, what it loses to the sky not.)
    let twice = if x.is_infinite() { x } else { sums::pow(1.0 + ANSWERS.twice * (sums::sqrt(x) - 1.0), 2.0) };
    (swing(1.0, x, year), swing(ANSWERS.twice, twice, year / 2.0))
}

/// Its year as today's climate drew it from its seed alone, which no sky showed (an eccentricity most under 0.05, a few up to 0.3; when it is nearest,
/// radians of its year): only for what is held to today's game (`Facts::orbits`). The game's is its system's (`SystemBodies::round_of`).
pub fn today_s_round(seed: u32) -> (f64, f64) {
    let mut random = Stream::new(seed, 2014);
    let (a, b, c) = (random.share(), random.share(), random.share());
    let e = if a < 0.85 { 0.05 * b } else { 0.05 + 0.25 * b * b };
    (sums::round(e * 1000.0) / 1000.0, c * 2.0 * PI)
}
/// A planet of the Sun's real orbit, as `SystemBodies::round_of` tells a seed's world's: its eccentricity, and when it is nearest the Sun, radians of its year from its
/// northern summer's solstice (Ls 90°); none for a seed's own planets.
pub fn real_orbit(id: &str) -> Option<(f64, f64)> {
    let o = rules::ephemeris::planet_orbit(id)?;
    let season = rules::solar_bodies::nearest_season(id).unwrap_or(90.0);
    Some((o.e, ((season - 90.0) * RAD).rem_euclid(2.0 * PI)))
}
/// Where a world with one face for ever to its sun has it overhead: on its equator.
pub fn sunward_of(seed: u32) -> V3 {
    let a = Stream::new(seed, 2021).share() * 2.0 * PI;
    [sums::sin(a), 0.0, sums::cos(a)]
}
/// How far east of there a place is, degrees, -180 to 180.
pub fn past_noon(d: V3, sunward: V3) -> f64 {
    let a = (sums::atan2(d[0], d[2]) - sums::atan2(sunward[0], sunward[2])) / RAD;
    a - 360.0 * sums::round(a / 360.0)
}
/// A place's latitude, degrees; on a world locked to its sun, how high that stands there.
pub fn latitude_of(d: V3, sunward: Option<V3>) -> f64 {
    sums::asin(sunward.map_or(d[1], |s| dot(d, s)).min(1.0).max(-1.0)) / RAD
}

/// A day's mean sunlight at a latitude when the sun's declination is so much, of the sunlight at its distance (radians).
pub fn daylight(latitude: f64, declination: f64) -> f64 {
    let x = -sums::tan(latitude) * sums::tan(declination);
    let h0 = match x {
        x if x >= 1.0 => 0.0,
        x if x <= -1.0 => PI,
        x => sums::acos(x),
    };
    let (lat, dec) = (sums::sin_cos(latitude), sums::sin_cos(declination));
    ((h0 * lat.0 * dec.0 + lat.1 * dec.1 * sums::sin(h0)) / PI).max(0.0)
}
/// What its rain's season adds to Köppen's dry edge, m a year, by the share of it that falls in summer.
pub fn season_term(summer_share: f64) -> f64 {
    0.14 * (1.0 + ((summer_share - 0.5) / 0.2).min(1.0).max(-1.0))
}
/// Köppen's dry edge, m a year: under half of it a desert, under it a steppe.
pub fn edge_of(warmth: f64, term: f64) -> f64 {
    (0.02 * warmth + term).max(0.02)
}
/// Its driest month's rain over which it is wet all year, mm.
pub fn wet_enough(year_mm: f64) -> f64 {
    (100.0 - year_mm / 25.0).min(60.0)
}
/// What the sun and air could evaporate from wet ground, m a year (Priestley and Taylor): the sunlight it keeps less what it radiates, W/m²; °C; bar.
pub fn priestley_taylor(net: f64, warmth: f64, pressure: f64) -> f64 {
    if net <= 0.0 || warmth < -30.0 {
        return 0.0;
    }
    let es = 0.6108 * sums::exp((17.27 * warmth) / (warmth + 237.3));
    let delta = (4098.0 * es) / sums::pow(warmth + 237.3, 2.0);
    let gamma = 0.000665 * 101.3 * pressure.max(0.01);
    (1.26 * (delta / (delta + gamma)) * ((net * 0.0864) / 2.45) * 365.0) / 1000.0
}
/// A place's class from its warmth at each moment (°C), its rain at each (m a year), which moment is its summer; its dry edge where it is not Köppen's.
pub fn koppen_of(ts: [f64; MOMENTS], rs: [f64; MOMENTS], summer: usize, edge_here: Option<f64>) -> Koppen {
    let (warmest, coldest) = (ts.iter().fold(f64::NEG_INFINITY, |a, b| a.max(*b)), ts.iter().fold(f64::INFINITY, |a, b| a.min(*b)));
    let mean = (ts[0] + ts[1] + ts[2] + ts[3]) / 4.0;
    let year = (rs[0] + rs[1] + rs[2] + rs[3]) / 4.0;
    if warmest < 10.0 {
        return if warmest > 0.0 { Koppen::ET } else { Koppen::EF };
    }
    let share = if year > 0.0 { (rs[summer] + 0.5 * (rs[(summer + 1) % 4] + rs[(summer + 3) % 4])) / (4.0 * year) } else { 0.5 };
    let edge = edge_here.unwrap_or_else(|| edge_of(mean, season_term(share)));
    if year < edge {
        return match (year < edge / 2.0, mean >= 18.0) {
            (true, true) => Koppen::BWh,
            (true, false) => Koppen::BWk,
            (false, true) => Koppen::BSh,
            (false, false) => Koppen::BSk,
        };
    }
    // (A moment's rain as a month's, mm.)
    let month = |r: f64| (r * 1000.0) / 12.0;
    if coldest >= 18.0 {
        return match month(rs.iter().fold(f64::INFINITY, |a, b| a.min(*b))) {
            driest if driest >= 60.0 => Koppen::Af,
            driest if driest >= wet_enough(year * 1000.0) => Koppen::Am,
            _ => Koppen::Aw,
        };
    }
    let (in_summer, in_winter) = (rs[summer], rs[(summer + 2) % 4]);
    let dry_summer = month(in_summer) < 40.0 && in_summer < in_winter / 3.0;
    match coldest > -3.0 {
        true if dry_summer => Koppen::Cs,
        true if in_winter < in_summer / 10.0 => Koppen::Cw,
        true if warmest >= 22.0 => Koppen::Cfa,
        true => Koppen::Cfb,
        false if warmest >= 17.0 => Koppen::Db,
        false => Koppen::Dc,
    }
}

/// How far apart its equator and its poles are, by how warm the world is, °C.
pub struct Contrast {
    pub earth: f64,
    pub per_degree: f64,
    pub least: f64,
    pub most: f64,
    pub held: f64,
}
pub const CONTRAST: Contrast = Contrast { earth: 15.0, per_degree: 0.025, least: 0.5, most: 1.4, held: 90.0 };
pub fn contrast_by(mean: f64) -> f64 {
    (1.0 - CONTRAST.per_degree * (mean - CONTRAST.earth)).max(CONTRAST.least).min(CONTRAST.most)
}
/// Its year's mean warmth at its sea's level by latitude: from what its air alone makes it there.
#[derive(Clone, Copy, Debug)]
pub struct Zonal {
    mean: f64,
    warmer: f64,
    scale: f64,
}
impl Zonal {
    /// `apart`: how far apart its equator and its poles are by its air alone, °C.
    pub fn new(mean: f64, apart: f64, day_hours: f64, sea_share: f64, e: f64, wet: bool) -> Zonal {
        let spin = sums::pow(EARTH_DAY / day_hours.max(0.1), 0.15);
        let made = ((spin * (1.0 - 0.2 * sea_share)) / (1.0 - 0.2 * EARTH_SEA)).max(0.1).min(1.5) * (if wet { contrast_by(mean) } else { 1.0 });
        let scale = made.min(CONTRAST.held / apart.abs().max(1.0));
        let warmer = (mean + 273.15) * (sums::pow(1.0 - e * e, -0.125) - 1.0);
        Zonal { mean, warmer, scale }
    }
    pub fn at(&self, by_air: f64) -> f64 {
        self.mean + self.warmer + (by_air - self.mean) * self.scale
    }
}

/// A world with one face for ever to its sun: how much warmer it is under its sun than in its night, °C, its one storm, its rain in its night.
pub struct LockedWorld {
    pub dry: f64,
    pub air: f64,
    pub sea: f64,
    pub vapour: f64,
    pub sea_air: f64,
    pub most: f64,
    pub storm: [f64; 2],
    pub day: f64,
    pub night: f64,
    pub night_dry: f64,
    pub under: f64,
    pub edge: f64,
    pub least: f64,
    pub dark: f64,
}
pub const LOCKED: LockedWorld = LockedWorld {
    dry: 189.0,
    air: 0.35,
    sea: 37.0,
    vapour: 35.0,
    sea_air: 0.05,
    most: 0.65,
    storm: [7.0, 50.0],
    day: 0.05,
    night: 0.05,
    night_dry: 0.3,
    under: 50.0,
    edge: 0.4,
    least: 0.06,
    dark: -4.0,
};
/// How far such a world goes from a sea's (0) to a dry one's (1), by how much of its day side is sea.
fn dryness(day_sea: f64) -> f64 {
    sums::pow(1.0 - day_sea, 3.0)
}
/// Its year's mean warmth at its sea by how high its sun stands, degrees.
#[derive(Clone, Copy, Debug)]
pub struct Locked {
    mean: f64,
    apart: f64,
    k: f64,
}
impl Locked {
    /// `air`: its air's pressure over its gravity, Earth's 1.
    pub fn new(mean: f64, air: f64, day_sea: f64) -> Locked {
        let d = dryness(day_sea);
        let dry = LOCKED.dry / (1.0 + LOCKED.air * air);
        let sea = (LOCKED.most * dry).min((LOCKED.sea * sums::exp(-mean / LOCKED.vapour)) / (1.0 + LOCKED.sea_air * air));
        Locked { mean, apart: sea + (dry - sea) * d, k: 0.8 - 0.3 * d }
    }
    pub fn at(&self, height: f64) -> f64 {
        let m = ((sums::sin(height * RAD) + 0.03) / 1.03).max(0.0);
        self.mean + self.apart * (m * (1.0 + self.k * (1.0 - m)) - (0.2575 + 0.0858 * self.k))
    }
}
/// And its rain, as shares of its mean.
#[derive(Clone, Copy, Debug)]
pub struct Storm {
    n: f64,
    night: f64,
}
impl Storm {
    pub fn new(under: f64, day_sea: f64) -> Storm {
        let n = LOCKED.storm[0] + LOCKED.storm[1] * sums::pow(under, 3.0);
        Storm { n, night: LOCKED.night + (LOCKED.night_dry - LOCKED.night) * dryness(day_sea) }
    }
    pub fn at(&self, height: f64) -> f64 {
        let up = sums::sin(height * RAD).max(0.0);
        (1.0 - LOCKED.day - self.night) * 2.0 * (self.n + 1.0) * sums::pow(up, self.n) + 4.0 * LOCKED.day * up + self.night
    }
}
/// How much of a world's day side is sea, and how much of what lies under its sun is land, 0 to 1.
pub fn day_side(grid: &Grid, sea: impl Fn(usize) -> bool, sunward: V3) -> (f64, f64) {
    let (mut day, mut wet, mut near, mut land) = (0.0, 0.0, 0.0, 0.0);
    let close = sums::cos(LOCKED.under * RAD);
    for (c, d) in grid.ways.iter().enumerate() {
        let up = dot(*d, sunward);
        if up <= 0.0 {
            continue;
        }
        let area = grid.area(c);
        day += area;
        wet += if sea(c) { area } else { 0.0 };
        if up >= close {
            near += area;
            land += if sea(c) { 0.0 } else { area };
        }
    }
    (wet / day.max(1e-9), land / near.max(1e-9))
}

/// The edge of its tropics' cell, degrees from its equator: Earth's 30, wider the slower it spins and the smaller it is.
pub fn tropics_of(day_hours: f64, radius: f64) -> f64 {
    ((30.0 * sums::sqrt(day_hours / 24.0)) / sums::sqrt(radius)).max(12.0).min(90.0)
}
/// Its j-th jet's latitude, of so many a hemisphere.
pub fn jet_at(tropics: f64, jets: usize, j: usize) -> f64 {
    tropics + ((j as f64 + 0.5) * (85.0 - tropics) * 0.8) / jets as f64
}
/// How many jets a hemisphere has: none in one great cell, else as its spin and size make them.
pub fn jet_count(tropics: f64, day_hours: f64, radius: f64) -> usize {
    if tropics >= 70.0 { 0 } else { sums::round(sums::sqrt((EARTH_DAY / day_hours.max(0.1)) * radius)).max(1.0) as usize }
}

/// A side by a number's sign, a zero's the first.
pub fn side(v: f64) -> f64 {
    if v < 0.0 { -1.0 } else { 1.0 }
}
/// A wind's share, and which way it comes from: its east and its north.
pub type Wind = (f64, f64, f64);
/// Which way its winds come from: the trades in its tropical cell, the westerlies under its jets, the polar easterlies beyond; all reversed on a backwards
/// spinner; on a world locked to its sun, from its night.
#[derive(Clone, Copy, Debug)]
pub struct Winds {
    pub tropics: f64,
    pub jets: usize,
    pub retrograde: bool,
    pub sunward: Option<V3>,
}
/// How far one wind gives way to the next, degrees either side of where they meet.
pub const EASED: f64 = 4.0;
impl Winds {
    /// Where its polar easterlies begin, degrees from its rain belt.
    pub fn easterlies(&self) -> f64 {
        jet_at(self.tropics, self.jets, self.jets.max(1) - 1) + 10.0
    }
    /// At a latitude counted from its rain belt, as an east and a north share.
    pub fn from(&self, band: f64) -> (f64, f64) {
        let (a, sign, pole) = (band.abs(), if self.retrograde { -1.0 } else { 1.0 }, side(band));
        if a < self.tropics || self.jets == 0 {
            (0.85 * sign, 0.45 * pole)
        } else if a > self.easterlies() {
            (0.85 * sign, 0.3 * pole)
        } else {
            (-0.95 * sign, -0.3 * pole)
        }
    }
    /// The same, eased where one gives way to the next.
    pub fn eased(&self, band: f64) -> [Option<Wind>; 2] {
        let (a, pole) = (band.abs(), side(band));
        for edge in [self.tropics, self.easterlies()] {
            if self.jets > 0 && (a - edge).abs() < EASED {
                let t = smooth(edge - EASED, edge + EASED, a);
                let (p, q) = (self.from(pole * (edge - EASED - 0.01)), self.from(pole * (edge + EASED + 0.01)));
                return [Some((1.0 - t, p.0, p.1)), Some((t, q.0, q.1))];
            }
        }
        let p = self.from(band);
        [Some((1.0, p.0, p.1)), None]
    }
    /// The way its wind comes from at a place, along its ground.
    pub fn at(&self, d: V3) -> V3 {
        if let Some(s) = self.sunward {
            let up = dot(d, s);
            return unit([d[0] * up - s[0], d[1] * up - s[1], d[2] * up - s[2]]);
        }
        let (e, n) = self.from(latitude_of(d, None));
        let east = unit([d[2], 0.0, -d[0]]);
        let north = cross(d, east);
        [east[0] * e + north[0] * n, east[1] * e + north[1] * n, east[2] * e + north[2] * n]
    }
}

/// How deep the dry belt at the tropics' edge cuts its rain.
pub const DRY_BELT: f64 = 0.35;
/// A bell, its width a standard deviation.
pub fn bell(x: f64, w: f64) -> f64 {
    sums::exp(-(x * x) / (2.0 * w * w))
}
/// Its rain's bands by latitude from its rain belt, in shares of its mean before they are averaged; or its one storm's.
#[derive(Clone, Debug)]
pub struct Bands {
    tropics: f64,
    pub peaks: Vec<f64>,
    k: f64,
    storm: Option<Storm>,
}
impl Bands {
    pub fn new(tropics: f64, jets: usize, storm: Option<Storm>) -> Bands {
        Bands { tropics, peaks: (0..jets).map(|j| jet_at(tropics, jets, j)).collect(), k: sums::sqrt(jets.max(1) as f64), storm }
    }
    pub fn at(&self, band: f64, latitude: f64) -> f64 {
        if let Some(storm) = self.storm {
            return storm.at(latitude);
        }
        let a = band.abs();
        let mut v = 2.4 * bell(band, 12.0) + 0.55;
        for p in &self.peaks {
            v += (1.25 * bell(a - p, 16.0 / self.k)) / self.k;
        }
        v *= 1.0 - DRY_BELT * bell(a - self.tropics + 3.0, 9.0);
        for two in self.peaks.windows(2) {
            v *= 1.0 - 0.5 * bell(a - (two[0] + two[1]) / 2.0, 6.0);
        }
        v * (1.0 - 0.65 * smooth(62.0, 85.0, latitude.abs()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_earth_has_its_tropics_and_its_jet() {
        let t = tropics_of(24.0, 1.0);
        assert_eq!((t, jet_count(t, EARTH_DAY, 1.0)), (30.0, 1));
        let w = Winds { tropics: t, jets: 1, retrograde: false, sunward: None };
        assert!(w.from(10.0).0 > 0.0 && w.from(50.0).0 < 0.0 && w.from(80.0).0 > 0.0);
        let (once, _) = swings_in(SWINGS.coast, EARTH_YEAR);
        assert!((once - SWINGS.coast).abs() < 1e-9, "Earth's year swings as Earth's: {once}");
    }
}

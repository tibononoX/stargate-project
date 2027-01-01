//! What each climate has of clouds and rain over its season: how much of its sky each layer covers in the mean, how often it rains, how hard while it does. By the map's own
//! rain, warmth, dryness, seas and coasts, till the map makes them itself (docs/rust-weather-plan/12, weather 1b); against the Earth's figures of the plan's parts 02 and 03.
use base::sums::{exp, smooth};

use super::table::{Four, Table, falls_in, in_season};
use crate::map::ways::{V3, around};

/// A place in its season, as the rule of its weather is told it (`weather.wgsl` `weatherAt`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ground {
    /// 1 on land; °C.
    pub land: f32,
    pub warmth: f32,
    /// How heaped its low clouds are of themselves, 0 a sheet to 1 cumulus; how far its air is from its dew point, °C.
    pub heaped: f32,
    pub dry: f32,
    /// The mean cover of its low, middle and high clouds and of its towers.
    pub skies: [f32; 4],
    /// The share of its hours with steady rain, and with showers over it; how hard each falls, mm/h, while it does.
    pub falls: [f32; 4],
    /// How its land rises east and north, m a m; its cold coast's fog, 0 to 1; how far its days stray from their season's warmth, °C.
    pub place: [f32; 4],
}
impl Ground {
    /// Its first four, as the rule and the card have them.
    pub fn on(&self) -> [f32; 4] {
        [self.land, self.warmth, self.heaped, self.dry]
    }
}
/// Rain of 1 m a year, mm/h all year long.
const EVEN: f64 = 1000.0 / 8766.0;
/// How hard the steady rain and the showers fall at 10 °C, mm/h, their least and their most; how much more a °C.
const STEADY: [f64; 3] = [0.5, 0.12, 2.0];
const SHOWERS: [f64; 3] = [1.9, 0.5, 6.0];
const WARMER: f64 = 0.05;
/// How wide the ramp of each layer's cover is over its cut, at most: `weather.wgsl` `RAMPS_`.
const RAMPS: [f64; 4] = [0.6, 0.5, 0.8, 0.3];

/// A cell's clouds and rain by its rain (m a year, as it falls in its season), its warmth, what its air could dry up (m a year); `any`: whether its world has rain at all.
fn shares(cell: Cell, any: f64) -> Ground {
    let Cell { land, inland, rain, warmth, dries, colder, fog, rises, strays } = cell;
    let wet = 1.0 - exp(-rain / 0.8);
    // (Rain that falls from towers: little in the cold, most of it in the tropics.)
    let towering = 0.08 + 0.52 * smooth(2.0, 27.0, warmth);
    let cool = 1.0 - smooth(8.0, 25.0, warmth);
    let damp = rain / (rain + 0.5 * dries.max(0.05));
    // (The seas grey under their lid, most where they are cool; the land by how damp it stays.)
    let sea = 0.26 + 0.32 * cool + 0.22 * colder + 0.12 * fog + 0.08 * wet;
    let ground = 0.06 + damp * (0.25 + 0.22 * cool) + 0.15 * fog;
    let low = sea + (ground - sea) * inland;
    let middle = 0.07 + 0.34 * wet * (1.0 - 0.45 * towering) + 0.05 * cool * damp;
    let high = 0.15 + 0.32 * wet * (0.65 + 0.6 * towering);
    let tower = 0.2 * towering * wet;
    let skies = [low, middle, high, tower].map(|s| (s * any).clamp(0.0, 0.92));
    // (Often and softly where the air stays damp, seldom and hard where it is dry.)
    let softer = 1.25 - 0.85 * damp;
    let hard = |of: [f64; 3]| (softer * of[0] * exp(WARMER * (warmth - 10.0))).clamp(of[1], of[2]);
    // (Never more often than under the thick of the cloud it falls from: what is over falls harder.)
    let under = |much: f64, of: [f64; 3], sky: f64, ramp: f64| {
        let often = (much * EVEN / hard(of)).min(sky - 0.12 * ramp.min(2.0 * sky)).max(0.0);
        [often, if often > 1e-5 { much * EVEN / often } else { 0.0 }]
    };
    let steady = under(rain * (1.0 - towering), STEADY, skies[1], RAMPS[1]);
    let showers = under(rain * towering, SHOWERS, skies[3], RAMPS[3]);
    // (Heaps where the ground or the sea warms the air from under; flat grey under the lid of a cool sea.)
    let heaped = 0.15 + 0.75 * smooth(4.0, 24.0, warmth) - 0.35 * colder * (1.0 - inland);
    let dry = (2.5 + 1.5 * (1.0 - cool)) * (1.0 - inland) + (2.5 + 17.0 * (1.0 - damp)) * inland;
    Ground { land: land as f32, warmth: warmth as f32, heaped: heaped.clamp(0.0, 1.0) as f32, dry: dry as f32, skies: skies.map(|s| s as f32), falls: [steady[0], showers[0], steady[1], showers[1]].map(|v| v as f32), place: [rises[0], rises[1], (fog * any) as f32, strays as f32] }
}
/// What a cell's shares are worked out from.
#[derive(Clone, Copy, Debug)]
struct Cell {
    land: f64,
    /// The same, eased over its coasts.
    inland: f64,
    rain: f64,
    warmth: f64,
    dries: f64,
    /// How much colder its sea runs than its latitude's, 0 to 1; its coast's fog.
    colder: f64,
    fog: f64,
    rises: [f32; 2],
    strays: f64,
}
/// How far a place's days stray from their season's warmth, °C, one standard deviation: little in the tropics, most in a continent's winter (Europe's west 3 to 4, its east 5 to 6,
/// Canada's north 9 to 10; the summer's half that). `far`: degrees from its rain belt; `range`: its year's; `now`: 1 as its year is coldest.
fn strays(far: f64, range: f64, now: f64, inland: f64) -> f64 {
    let winter = (2.8 + 0.2 * range).min(11.0);
    let summer = (3.6 + 0.03 * range).min(5.0);
    0.6 + smooth(12.0, 38.0, far) * (summer + (winter - summer) * now) * (0.65 + 0.35 * inland)
}
/// A world's grounds in one season: by its climate's cells.
#[derive(Clone, Debug, Default)]
pub struct Grounds {
    size: usize,
    pub of: Vec<Ground>,
}
impl Grounds {
    /// At a phase of its year (`Clock::phase`).
    pub fn new(table: &Table, phase: f64) -> Grounds {
        let mut g = Grounds::default();
        g.turned(table, phase);
        g
    }
    /// The same in the room there is.
    pub fn turned(&mut self, t: &Table, phase: f64) {
        self.of.clear();
        self.more(t, (phase, Grounds::any(t)), t.land.len());
    }
    /// How far it rains on this world at all, 0 to 1.
    fn any(t: &Table) -> f64 {
        let mean = |v: &Four| v.iter().map(|v| f64::from(*v)).sum::<f64>() / v.len() as f64;
        smooth(0.0, 0.1, t.rain.iter().map(mean).sum::<f64>() / t.rain.len().max(1) as f64)
    }
    /// So many cells more, after those it has.
    fn more(&mut self, t: &Table, (phase, any): (f64, f64), most: usize) {
        self.size = t.size;
        let from = self.of.len();
        self.of.extend((from..t.land.len().min(from.saturating_add(most))).map(|c| {
            let of = t.coast[c];
            let warmth = in_season(t.warmth[c], phase);
            let (least, most) = t.warmth[c].iter().fold((f64::MAX, f64::MIN), |(a, b), v| (a.min(f64::from(*v)), b.max(f64::from(*v))));
            let now = ((most - warmth) / (most - least).max(0.5)).clamp(0.0, 1.0);
            let cell = Cell {
                land: f64::from(t.land[c]),
                inland: f64::from(t.inland[c]),
                rain: falls_in(t.rain[c], phase),
                warmth,
                dries: falls_in(t.dries[c], phase),
                colder: smooth(0.5, 5.0, -f64::from(of.gyre)),
                fog: f64::from(of.fog).clamp(0.0, 1.0),
                rises: t.rises.get(c).copied().unwrap_or_default(),
                strays: strays(in_season(t.band[c], phase).abs(), most - least, now, f64::from(t.inland[c])),
            };
            shares(cell, any)
        }));
    }
    /// The way `d` (its map's frame), between its cells.
    pub fn at(&self, d: V3) -> Ground {
        let a = around(self.size, d);
        let of = |f: &dyn Fn(&Ground) -> f32| a.mix(|c| f64::from(f(&self.of[c]))) as f32;
        Ground { land: of(&|g| g.land), warmth: of(&|g| g.warmth), heaped: of(&|g| g.heaped), dry: of(&|g| g.dry), skies: core::array::from_fn(|k| of(&|g| g.skies[k])), falls: core::array::from_fn(|k| of(&|g| g.falls[k])), place: core::array::from_fn(|k| of(&|g| g.place[k])) }
    }
}
/// A season's grounds worked out a share at a time, ahead of the beat that wants them: a world's whole took 25 to 75 ms of one (2026-12-31).
#[derive(Clone, Debug)]
pub struct Coming {
    grounds: Grounds,
    by: (f64, f64),
}
impl Coming {
    pub fn new(t: &Table, phase: f64) -> Coming {
        Coming { grounds: Grounds::default(), by: (phase, Grounds::any(t)) }
    }
    /// One part of `parts` more; whether all of it is there.
    pub fn go(&mut self, t: &Table, parts: usize) -> bool {
        self.grounds.more(t, self.by, t.land.len().div_ceil(parts.max(1)).max(1));
        self.grounds.of.len() == t.land.len()
    }
    /// What it has, whole once `go` said so.
    pub fn had(self) -> Grounds {
        self.grounds
    }
}

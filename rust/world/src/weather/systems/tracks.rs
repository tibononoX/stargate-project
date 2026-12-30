//! A world's storm tracks: under each of its jets a ring of slots its lows are born in, as many as its spin and its size make (docs/rust-weather-plan/19).
use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{asin, cos, sin};

use crate::map::climate::{Winds, jet_at};
use crate::map::ways::{RAD, V3};
use crate::weather::{Clock, Table};

/// The Earth's: how far apart its lows grow, km; how fast they go along, km/h; so how long after one the next comes by, h.
const APART: f64 = 4000.0;
pub const GOES: f64 = 45.0;
const DAY: f64 = 24.0;
/// Its slots at most, a ring and all together: a world that spins fast has more and smaller lows than these; its own are made as few, and as much larger.
const SLOTS: [usize; 2] = [8, 24];
/// Bins of longitude its births are favoured by.
pub const BINS: usize = 64;

/// A world as its systems read it, made once with it.
#[derive(Clone, Debug)]
pub struct Tracks {
    pub seed: u32,
    pub radius: f64,
    pub clock: Clock,
    /// 1, or -1 where it turns backwards: which way downstream is.
    pub turns: f64,
    pub tropics: f64,
    /// Hours a turn; the Earth's pressure 1.
    pub day: f64,
    pub air: f64,
    /// How far its rain belt lies north over its year, and follows its sun at sea, degrees.
    pub belt: [f64; 2],
    /// How much its seasons change its storms: none without a tilt.
    pub seasons: f64,
    pub rings: Vec<Ring>,
    pub locked: bool,
}
/// One ring: its lows go round with it, born in its slots.
#[derive(Clone, Debug)]
pub struct Ring {
    pub id: i32,
    /// 1 north, -1 south.
    pub half: f64,
    /// Its steep line's latitude in the mean, degrees from the equator.
    pub band: f64,
    pub slots: usize,
    /// How much larger its lows are than the Earth's; how much longer all takes.
    pub large: f64,
    pub slow: f64,
    /// Hours between two families of a slot.
    pub every: f64,
    /// Radians an hour; at the epoch.
    pub turn: f64,
    pub from: f64,
    /// How much more likely a low is born there, by longitude, 1 in the mean.
    pub favour: [f64; BINS],
}
/// The steep line's long waves: how many round, how far each goes north and south, radians, and where it is.
pub type Waves = [[f64; 3]; 3];

impl Tracks {
    /// `sunward`: the way to the sun it is locked to.
    pub fn new(seed: u32, table: &Table, clock: Clock, winds: Winds, (radius, day, air): (f64, f64, f64)) -> Tracks {
        let b = &table.belts;
        let locked = winds.sunward.is_some();
        let turns = if winds.retrograde { -1.0 } else { 1.0 };
        let mut t = Tracks {
            seed,
            radius,
            clock,
            turns,
            tropics: winds.tropics,
            day,
            air,
            belt: [b.offset, b.follows[1]],
            seasons: (clock.tilt() / 15.0).min(1.0),
            rings: Vec::new(),
            locked,
        };
        let jets = if locked { 0 } else { winds.jets };
        let most = SLOTS[0].min(SLOTS[1] / (2 * jets.max(1))).max(2);
        for j in 0..jets {
            for half in [1.0, -1.0] {
                let band = jet_at(winds.tropics, jets, j);
                let round = 2.0 * PI * radius * cos(band * RAD);
                let slots = (base::sums::round(round / (APART * day / DAY)) as usize).clamp(2, most);
                let large = round / slots as f64 / APART;
                let id = (2 * j) as i32 + i32::from(half < 0.0);
                let mut own = Stream::new(seed, 7000 + id.cast_unsigned());
                t.rings.push(Ring {
                    id,
                    half,
                    band,
                    slots,
                    large,
                    slow: large,
                    every: APART * large / GOES,
                    turn: turns * GOES / (radius * cos(band * RAD)),
                    from: own.share() * 2.0 * PI,
                    favour: favoured(table, half * band, turns),
                });
            }
        }
        t
    }
    /// 1 in the middle of a half's winter, 0 in its summer's.
    pub fn winter(&self, half: f64, t: f64) -> f64 {
        0.5 - 0.5 * half * self.seasons * self.clock.lean_at(t)
    }
    /// How far north its belts lie at a moment, at its jets, degrees.
    pub fn shift(&self, t: f64) -> f64 {
        0.55 * (self.belt[0] + self.clock.lean_at(t) * self.belt[1])
    }
}
impl Ring {
    pub fn salt(&self, seed: u32) -> u32 {
        seed.wrapping_mul(0x9e37_79b1) ^ (self.id.cast_unsigned() + 1).wrapping_mul(0x51ed_270b)
    }
    /// How far round it has gone, radians: its speed changes with the year, never with a spell.
    pub fn angle(&self, of: &Tracks, t: f64) -> f64 {
        let year = of.clock.hours();
        let a = 2.0 * PI * (t / year + 0.16);
        (self.from + self.turn * t + 0.1 * self.turn * year / (2.0 * PI) * sin(a)) % (2.0 * PI)
    }
    /// Its steep line's latitude at a moment, radians north, before its waves.
    pub fn steep(&self, of: &Tracks, t: f64) -> f64 {
        (self.half * self.band + of.shift(t)) * RAD
    }
    /// The long waves that stand and drift along it.
    pub fn waves(&self, of: &Tracks, t: f64) -> Waves {
        let mut own = Stream::new(self.salt(of.seed), 3);
        let days = t / self.slow;
        [(2.0, 0.5, 260.0, -0.0012), (3.0, 0.6, 210.0, 0.001), (5.0, 0.35, 170.0, 0.005)].map(|(many, wide, spell, goes)| {
            let (at, late) = (own.share() * 2.0 * PI, own.share() * 2.0 * PI);
            let swell = 1.0 + 0.6 * sin(days / spell + late);
            [many, wide * swell * 5.0 * RAD * self.large.min(1.0), (at + of.turns * goes * days) % (2.0 * PI)]
        })
    }
    /// The steep line's latitude at a longitude, radians north.
    pub fn line(&self, of: &Tracks, t: f64, longitude: f64) -> f64 {
        along(self.steep(of, t), &self.waves(of, t), longitude)
    }
    pub fn favours(&self, longitude: f64) -> f64 {
        let x = (longitude / (2.0 * PI)).rem_euclid(1.0) * BINS as f64;
        let (a, u) = (x as usize % BINS, x - x.floor());
        self.favour[a] * (1.0 - u) + self.favour[(a + 1) % BINS] * u
    }
}
pub fn along(steep: f64, waves: &Waves, longitude: f64) -> f64 {
    steep + waves.iter().map(|w| w[1] * sin(w[0] * longitude - w[2])).sum::<f64>()
}
/// The way to a place by its latitude and its longitude (radians; east as its map has it).
pub fn way(latitude: f64, longitude: f64) -> V3 {
    let c = cos(latitude);
    [c * sin(longitude), sin(latitude), c * cos(longitude)]
}
pub fn longitude_of(d: V3) -> f64 {
    base::sums::atan2(d[0], d[2])
}
pub fn latitude_of(d: V3) -> f64 {
    asin(d[1].clamp(-1.0, 1.0))
}
/// More lows are born where a land gives way to the sea downstream (warm water beside cold air), and over the sea; fewer inland.
fn favoured(table: &Table, latitude: f64, turns: f64) -> [f64; BINS] {
    let land: [f64; BINS] = core::array::from_fn(|k| {
        let lon = 2.0 * PI * k as f64 / BINS as f64;
        (-2..=2).map(|j| table.land_at(way((latitude + 5.0 * f64::from(j)) * RAD, lon))).sum::<f64>() / 5.0
    });
    let near = |k: usize, by: i32| land[(k as i32 + by).rem_euclid(BINS as i32) as usize];
    let raw: [f64; BINS] = core::array::from_fn(|k| {
        let side = |s: i32| (1..=4).map(|j| near(k, s * j)).sum::<f64>() / 4.0;
        let (up, down) = if turns > 0.0 { (side(-1), side(1)) } else { (side(1), side(-1)) };
        1.0 + 0.45 * (up - down) - 0.25 * near(k, 0)
    });
    let mean = raw.iter().sum::<f64>() / BINS as f64;
    raw.map(|v| (v / mean).clamp(0.65, 1.35))
}

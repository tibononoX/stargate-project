//! The weather's systems: every low, block, cyclone and easterly wave of a world alive at a moment, in closed form from its seed; what they bring to a place is
//! `world/rules/weather.wgsl`, the same on the card.
mod blocks;
mod evened;
mod find;
mod lows;
mod shape;
mod tracks;
mod tropics;

use base::num::V4;

pub use blocks::Block;
pub use evened::{BANDS, Evened, KNOTS};
pub use find::{Found, What};
pub use lows::{Lows, Now as Low};
pub use tracks::{Tracks, latitude_of, longitude_of, way};
pub use tropics::{Cyclone, WarmSea, Wave};

pub use crate::given::Systems_;
use crate::given::World_;
use crate::map::ways::{V3, cross, dot};
use crate::weather::Ground;

/// Those the card is told of, at most (an Earth has some 30 at once, 64 at the very most: `the_systems_are_few`).
pub const MOST: usize = 96;
/// How long its noise takes from one age to the next, h.
const AGES: f64 = 30.0;

/// The systems of one moment, and the block the rule reads them by.
#[derive(Clone, Debug, Default)]
pub struct Systems {
    pub hours: f64,
    pub lows: Vec<Low>,
    pub blocks: Vec<Block>,
    pub cyclones: Vec<Cyclone>,
    pub waves: Vec<Wave>,
}
impl Systems {
    pub fn new() -> Systems {
        Systems { hours: 0.0, lows: Vec::with_capacity(MOST), blocks: Vec::with_capacity(16), cyclones: Vec::with_capacity(32), waves: Vec::with_capacity(32) }
    }
    pub fn len(&self) -> usize {
        self.lows.len() + self.blocks.len() + self.cyclones.len() + self.waves.len()
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
/// A world's weather: what is made once with it, and the room its moments are worked out in.
#[derive(Clone, Debug)]
pub struct Made {
    pub tracks: Tracks,
    pub sea: WarmSea,
    pub evened: Evened,
    /// Its sun, where its day goes round: none on a world locked to it.
    pub sun: Option<super::Sunned>,
}
impl Made {
    /// All that is alive so many hours since the epoch.
    pub fn at(&self, table: &super::Table, hours: f64, room: &mut Lows, out: &mut Systems) {
        let of = &self.tracks;
        out.hours = hours;
        out.lows.clear();
        out.blocks.clear();
        out.cyclones.clear();
        out.waves.clear();
        blocks::at(of, hours, |b| out.blocks.push(b));
        let (lows, standing) = (&mut out.lows, &out.blocks);
        room.at(of, hours, |mut l| {
            // (A block turns what comes by poleward round it, more the nearer.)
            let (lat, lon) = (latitude_of(l.at), longitude_of(l.at));
            let ring = l.id.0;
            let by: f64 = standing.iter().filter(|b| b.ring == ring).map(|b| b.turns(lon)).sum();
            if by > 1e-6 {
                let half = of.rings[ring].half;
                l.at = way((lat + half * by).clamp(-1.45, 1.45), lon);
            }
            lows.push(l);
        });
        tropics::cyclones(of, table, &self.sea, hours, |c| out.cyclones.push(c));
        tropics::waves(of, hours, |w| out.waves.push(w));
    }
}
impl Systems {
    /// Told to the block its rule reads (`weather.wgsl` `Systems_`), with what makes them even.
    pub fn give(&self, of: &Made, w: &mut Systems_) {
        self.told(&of.tracks, w);
        of.evened.give(&of.tracks.clock, self.hours, &mut w.even);
        // (A short day warms and cools its ground the less.)
        w.sun = of.sun.as_ref().map_or(V4::from([0.0; 4]), |s| {
            let d = s.way(self.hours);
            V4::from([d[0], d[1], d[2], (1.33 * s.day / (s.day + 8.0)).min(1.0)].map(|v| v as f32))
        });
    }
    /// Themselves alone, its lows first.
    fn told(&self, of: &Tracks, w: &mut Systems_) {
        let hours = self.hours;
        let four = |v: [f64; 4]| V4::from(v.map(|v| v as f32));
        let ages = hours / AGES;
        let turn = 2.0 * std::f64::consts::PI;
        // (km/h: the trades' clouds and the westerlies'.)
        let gone = |kmh: f64| (of.turns * kmh * hours / of.radius).rem_euclid(turn);
        w.drift = four([gone(-22.0), gone(38.0), ages - ages.floor(), of.clock.lean_at(hours)]);
        w.season = four([of.winter(1.0, hours), of.winter(-1.0, hours), of.air, 0.0]);
        let mut n = 0;
        let mut put = |at: V3, wide: f64, down: V3, hand: f64, c: [f64; 4], e: [f64; 4]| {
            if n < MOST {
                let row = 4 * n;
                w.told[row] = four([at[0], at[1], at[2], wide / of.radius]);
                w.told[row + 1] = four([down[0], down[1], down[2], hand]);
                w.told[row + 2] = four(c);
                w.told[row + 3] = four(e);
                n += 1;
            }
        };
        for l in &self.lows {
            put(l.at, l.radius, l.down, l.hand, [l.shown, l.strong, l.age, 0.0], [l.wound, l.off, l.tail, l.deep]);
        }
        for b in &self.blocks {
            put(b.at, b.radius, b.down, b.hand, [b.shown, 1.0, 0.5, 1.0], [0.0, 0.0, 0.0, b.high]);
        }
        for c in &self.cyclones {
            // (Its bands wind by its half's hand, whichever way it goes.)
            let down = east_of(c.at);
            put(c.at, c.radius, down, if c.at[1] < 0.0 { -1.0 } else { 1.0 } * of.turns, [c.shown, 1.0, c.age, 2.0], [0.0, 0.0, 0.0, c.deep * c.shown]);
        }
        for v in &self.waves {
            put(v.at, v.radius, v.down, v.hand, [v.shown, v.strong, 0.5, 3.0], [0.0; 4]);
        }
        w.many = V4::from([n as i32, (ages.floor() as i64).rem_euclid(1 << 20) as i32, (of.seed % 9973) as i32 * 4, 0]);
    }
}
fn east_of(at: V3) -> V3 {
    let l = base::sums::far(at[0], at[2]).max(1e-9);
    [at[2] / l, 0.0, -at[0] / l]
}

/// What the systems bring to a place, as the processor has it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Over {
    /// Its clouds, 0 to 1: low, middle, high; its towers.
    pub low: f32,
    pub middle: f32,
    pub high: f32,
    pub tower: f32,
    /// mm/h; how much of it is no shower's.
    pub rain: f32,
    pub steady: f32,
    /// hPa from its belt's own.
    pub press: f32,
    /// How far its nearest front is, km, + on the cold side; which arm of it: -1 a cold front, 1 a warm one, 0 none near.
    pub front: f32,
    pub arm: f32,
    /// How heaped its low clouds and its middle ones are, how streaked its high ones, how much anvils cover; its low ones' bases and tops, km.
    pub kinds: [f32; 4],
    pub heights: [f32; 2],
    /// The wind that combs them, m/s, in the map's frame.
    pub combed: [f32; 3],
    /// The wind 10 m over open ground there, m/s, the way it blows to, in the map's frame.
    pub wind: [f32; 3],
    /// How thick its fog lies, 0 to 1; how warm it is there now, °C; how hard the land lifts its wind, -1 (down a lee) to 1.
    pub fog: f32,
    pub warmth: f32,
    pub lift: f32,
}
/// At the way `d` of its map's frame, over such a ground.
pub fn over(world: &World_, systems: &Systems_, d: V3, on: &Ground) -> Over {
    over_and_aloft(world, systems, d, on).0
}
/// The same, and which way what is there goes on aloft, km/h east and north.
pub fn over_and_aloft(world: &World_, systems: &Systems_, d: V3, on: &Ground) -> (Over, [f64; 2]) {
    let mut s = crate::weatherRule::one::State::new(world, systems);
    let c = s.weatherOf(base::num::V3::from(d.map(|c| c as f32)), V4::from(on.on()), V4::from(on.skies), V4::from(on.falls), V4::from(on.place));
    let own = s.weatherPlace();
    let (u, k, h) = (s.weatherUnder(), s.sky_.kinds, s.sky_.heights);
    let aloft = s.weatherAloft(base::num::V3::from(d.map(|c| c as f32)));
    let wind = s.weatherWind(base::num::V3::from(d.map(|c| c as f32)), on.land);
    let over = Over { low: c.x, middle: c.y, high: c.z, tower: c.w, rain: u.x, press: u.y, front: u.z, arm: u.w, kinds: [k.x, k.y, k.z, k.w], heights: [h.x, h.y], wind: [wind.x, wind.y, wind.z], combed: [s.combed_.x, s.combed_.y, s.combed_.z], fog: own.x, warmth: own.y, lift: own.z, steady: own.w };
    (over, [f64::from(aloft.x), f64::from(aloft.y)])
}
/// How far apart two ways are on the ground, km.
pub fn apart(a: V3, b: V3, radius: f64) -> f64 {
    let c = cross(a, b);
    base::sums::atan2(base::sums::length(c), dot(a, b)) * radius
}

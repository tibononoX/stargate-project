//! What goes round its tropics: cyclones, born over its warm seas and carried off by its winds; the easterly waves (docs/rust-weather-plan/19).
use std::f64::consts::PI;

use base::stream::{Stream, cell};
use base::sums::{cos, exp, mix, sin, smooth, sqrt};

use super::apart;
use super::tracks::{Tracks, latitude_of, longitude_of, way};
use crate::map::climate::MOMENTS;
use crate::map::ways::{RAD, V3, face_way};
use crate::weather::{Table, in_season};

/// The Earth's 86 a year over its seas so warm past 5 degrees, some 39 million km2 in the year's mean on the map's own Earth (`tests/earth/weather.rs`).
const BORN: f64 = 86.0 / 8766.0 / 38.6e6;
/// °C the air over its sea must have (`Table::warmth` is the air's, some 1.3 colder than the water its cyclones live on: 25.8 and 28); at most so many may be born in a step, h; lives, h: the shortest, how much longer in the mean, the longest.
const WARM: [f64; 2] = [24.5, 26.7];
const LANES: i32 = 3;
const STEP: f64 = 72.0;
const LIVES: [f64; 3] = [48.0, 130.0, 720.0];
/// How wide it is, km, and how its size spreads; how deep one is, hPa.
const WIDE: [f64; 2] = [423.0, 0.36];
const DEEP: [f64; 2] = [18.0, 95.0];
/// A path is followed by so many steps at most, h each.
const FOLLOWED: usize = 64;

/// The warm sea its cyclones are born over.
#[derive(Clone, Debug, Default)]
pub struct WarmSea {
    /// By cell: where, how likely at the year's four moments, km2.
    cells: Vec<(V3, [f32; MOMENTS])>,
    /// Their most, summed.
    sum: Vec<f64>,
}
impl WarmSea {
    pub fn of(table: &Table, of: &Tracks) -> WarmSea {
        let mut w = WarmSea::default();
        // (None where it turns too slowly to wind one, as none is born near its equator.)
        if of.locked || of.day > 200.0 {
            return w;
        }
        let n = table.size;
        let area = 4.0 * PI * of.radius * of.radius / (6 * n * n) as f64;
        for c in 0..n * n * 6 {
            let d = face_way(c / n / n, ((c % n) as f64 + 0.5) / n as f64, ((c / n % n) as f64 + 0.5) / n as f64);
            let lat = latitude_of(d).abs() / RAD;
            let near = smooth(4.0, 8.0, lat) * (1.0 - smooth(0.7 * of.tropics, of.tropics, lat));
            if table.land[c] > 0.5 || near <= 0.0 {
                continue;
            }
            let how = table.warmth[c].map(|t| (area * near * smooth(WARM[0], WARM[1], f64::from(t))) as f32);
            let most = how.iter().fold(0f32, |a, b| a.max(*b));
            if most > 0.0 {
                w.cells.push((d, how));
                w.sum.push(w.sum.last().copied().unwrap_or(0.0) + f64::from(most) * 1.3);
            }
        }
        w
    }
    /// How many are born in an hour at a year's phase.
    pub fn rate(&self, phase: f64) -> f64 {
        BORN * self.cells.iter().map(|c| in_season(c.1, phase).max(0.0)).sum::<f64>()
    }
    fn draw(&self, share: f64) -> Option<(V3, [f32; MOMENTS], f64)> {
        let at = share * self.sum.last()?;
        let k = self.sum.partition_point(|s| *s <= at).min(self.sum.len() - 1);
        let most = self.sum[k] - if k > 0 { self.sum[k - 1] } else { 0.0 };
        Some((self.cells[k].0, self.cells[k].1, most))
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Cyclone {
    pub at: V3,
    /// Which way it goes, along the ground; which hand poleward is of downstream.
    pub down: V3,
    pub hand: f64,
    pub radius: f64,
    pub deep: f64,
    pub shown: f64,
    pub age: f64,
    pub id: (i32, i32),
}
/// Two that come near one another are one, the elder: how far the other shows still by how far apart they are, of both their radii.
const SWALLOWS: [f64; 2] = [0.35, 0.7];
/// So many are looked at for that, at most.
const NEAR: usize = 32;
/// Every cyclone alive at a moment. Each path followed from its birth over the land and the sea it meets: `FOLLOWED` steps at most.
pub fn cyclones(of: &Tracks, table: &Table, sea: &WarmSea, t: f64, mut each: impl FnMut(Cyclone)) {
    let Some(all) = sea.sum.last() else { return };
    let now = (t / STEP).floor() as i32;
    let back = (LIVES[2] / STEP).ceil() as i32 + 1;
    let (mut elders, mut many) = ([([0.0; 3], 0.0, 0.0); NEAR], 0);
    for g in now - back..=now {
        for lane in 0..LANES {
            let mut own = Stream::new(cell(lane, g, 2, of.seed.cast_signed()), 3);
            let [late, place, odds, life, deep, wide, odd] = core::array::from_fn(|_| own.share());
            let born = (f64::from(g) + late) * STEP;
            let life = (LIVES[0] - LIVES[1] * base::sums::log(1.0 - 0.999 * life)).min(LIVES[2]);
            let age = t - born;
            if age < 0.0 || age >= life {
                continue;
            }
            let Some((from, how, most)) = sea.draw(place) else { return };
            let expected = all * BORN * STEP / f64::from(LANES);
            if odds > expected * in_season(how, of.clock.phase_at(born)).max(0.0) / most {
                continue;
            }
            // (Its size as the Earth's are spread; on a world that spins fast, no wider than its turn lets it be.)
            let normal = sqrt(-2.0 * base::sums::log(1.0 - 0.999 * wide)) * cos(2.0 * PI * odd);
            let radius = WIDE[0] * exp(WIDE[1] * normal.clamp(-2.0, 2.0)) * (of.day / 24.0).min(1.0) * 1.6;
            let path = followed(of, table, sea, from, (born, age, life));
            if path.alive > 0.02 {
                let half = if path.at[1] < 0.0 { -1.0 } else { 1.0 };
                let mut shown = path.alive * smooth(0.0, 30.0, age) * smooth(0.0, 36.0, life - age);
                let own = (path.at, radius, shown);
                for &(at, wide, there) in &elders[..many] {
                    shown *= 1.0 - there * (1.0 - smooth(SWALLOWS[0], SWALLOWS[1], apart(at, own.0, of.radius) / (wide + radius)));
                }
                if many < NEAR {
                    elders[many] = own;
                    many += 1;
                }
                each(Cyclone { at: path.at, down: path.goes, hand: half * of.turns, radius, deep: mix(DEEP[0], DEEP[1], deep * deep), shown, age: age / life, id: (g, lane) });
            }
        }
    }
}
struct Path {
    at: V3,
    goes: V3,
    /// What the land and the cold sea have left of it.
    alive: f64,
}
/// Along the trades and slowly poleward, then round the subtropical high and off with the westerlies; its strength lost over land and over cold sea.
fn followed(of: &Tracks, table: &Table, _: &WarmSea, from: V3, (born, age, life): (f64, f64, f64)) -> Path {
    let step = (life / FOLLOWED as f64).max(3.0);
    let (mut lat, mut lon) = (latitude_of(from), longitude_of(from));
    let half = if lat < 0.0 { -1.0 } else { 1.0 };
    let (mut alive, mut gone, mut on) = (1.0, 0.0, [0.0, 0.0]);
    while gone < age {
        let h = step.min(age - gone);
        let past = lat.abs() / RAD - half * of.shift(born);
        let turned = smooth(0.7 * of.tropics, 1.1 * of.tropics, past);
        // (km/h: with the trades some 5 m/s, poleward 2; in the westerlies 12 and 5.)
        on = [of.turns * mix(-19.0, 45.0, turned), half * mix(6.5, 18.0, turned)];
        lat = (lat + on[1] * h / of.radius).clamp(-1.4, 1.4);
        lon += on[0] * h / (of.radius * cos(lat));
        let d = way(lat, lon);
        let land = table.land_at(d);
        let sea = crate::map::ways::around(table.size, d).mix(|c| in_season(table.warmth[c], of.clock.phase_at(born)));
        let loses = land / 14.0 + (1.0 - land) * (1.0 - smooth(17.7, 24.2, sea)) / 40.0;
        alive *= exp(-loses * h);
        gone += h;
    }
    let l = base::sums::length(on).max(1e-9);
    let (e, n) = (on[0] / l, on[1] / l);
    let (east, north) = ([cos(lon), 0.0, -sin(lon)], [-sin(lat) * sin(lon), cos(lat), -sin(lat) * cos(lon)]);
    Path { at: way(lat, lon), goes: core::array::from_fn(|k| east[k] * e + north[k] * n), alive }
}

/// An easterly wave: a trough that goes west in the trades, its showers behind it.
#[derive(Clone, Copy, Debug)]
pub struct Wave {
    pub at: V3,
    pub down: V3,
    pub hand: f64,
    pub radius: f64,
    pub shown: f64,
    pub strong: f64,
}
/// How far apart they come, km; how fast, km/h; at most so many slots a side; h between a slot's two, and a life's.
const WAVES: (f64, f64, usize) = (2300.0, 30.0, 14);
const COMES: f64 = 200.0;
pub fn waves(of: &Tracks, t: f64, mut each: impl FnMut(Wave)) {
    if of.locked {
        return;
    }
    for half in [1.0, -1.0] {
        let salt = of.seed.wrapping_mul(0x2c1b_3c6d) ^ u32::from(half < 0.0);
        let band = (0.33 * of.tropics).min(14.0);
        let round = 2.0 * PI * of.radius * cos(band * RAD);
        let slots = (base::sums::round(round / WAVES.0) as usize).clamp(3, WAVES.2);
        let apart = round / slots as f64;
        let turn = -of.turns * WAVES.1 / (of.radius * cos(band * RAD));
        let now = (t / COMES).floor() as i32;
        for g in now - 2..=now {
            for slot in 0..slots {
                let mut own = Stream::new(cell(slot as i32, g, 3, salt.cast_signed()), 4);
                let [late, odds, life, strong, at, north] = core::array::from_fn(|_| own.share());
                let born = (f64::from(g) + late) * COMES;
                let (age, life) = (t - born, 100.0 + 90.0 * life);
                // (In the half where the rain belt lies: its summer.)
                let summer = 1.0 - of.winter(half, born);
                if age < 0.0 || age >= life || odds > 0.15 + 0.6 * summer {
                    continue;
                }
                let longitude = (turn * t) % (2.0 * PI) + 2.0 * PI * (slot as f64 + 0.35 * (at - 0.5)) / slots as f64;
                let latitude = (half * band * (0.75 + 0.5 * north) + 0.6 * of.shift(t)) * RAD;
                each(Wave {
                    at: way(latitude, longitude),
                    down: [of.turns * cos(longitude), 0.0, -of.turns * sin(longitude)],
                    hand: half * of.turns,
                    radius: 0.24 * apart,
                    shown: smooth(0.0, 24.0, age) * smooth(0.0, 24.0, life - age),
                    strong: 0.4 + 0.6 * strong,
                });
            }
        }
    }
}

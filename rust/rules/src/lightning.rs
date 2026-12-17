use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{atan2, cos, length, log, pow, sin};
use serde::Serialize;

use crate::weather::clamp01;
use crate::whole;

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Flash {
    pub id: i64,
    /// The server's ms.
    pub at: f64,
    /// In the view: 0 left, 1 right.
    pub x: f64,
    /// km.
    pub distance: f64,
    /// It strikes there; else it stays in its cloud.
    pub ground: bool,
    /// Its place in its outbreak, from 0, and how many that has.
    pub nth: usize,
    pub of: usize,
}

/// What one episode may begin in, the longest one, ms.
const SLOT: f64 = 8000.0;
const LONGEST: f64 = 45_000.0;
/// Flashes in an outbreak.
const MOST: f64 = 14.0;
const FEWEST: f64 = 3.0;
/// The least between two, ms: more than three flickers a second can harm a viewer.
pub const FLASHES_APART: f64 = 900.0;
/// A storm's cells at a time, how long each lives (ms), how fast it drifts (km a ms).
const CELLS: i64 = 3;
const CELL_LIFE: f64 = 360_000.0;
const DRIFT: f64 = 8e-6;

/// Its middle so many km upwind, its cells up to `spread` km round it, `rate` flashes a second at full strength; `strikes`: the share more that reach the ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Storm {
    pub seed: u32,
    pub salt: u32,
    pub strength: f64,
    pub direction: f64,
    pub middle: f64,
    pub spread: f64,
    pub rate: f64,
    pub strikes: f64,
}

fn outbreak_share(strength: f64) -> f64 {
    0.25 + 0.25 * strength
}
fn outbreak_range(strength: f64) -> f64 {
    2.0 + (MOST - FEWEST - 1.0) * strength
}
/// An episode's flashes on average.
fn mean_size(strength: f64) -> f64 {
    let range = outbreak_range(strength);
    let mut extra = 0.0;
    let mut n = 1.0;
    while n < range {
        extra += 1.0 - (n / range).sqrt();
        n += 1.0;
    }
    let q = outbreak_share(strength);
    1.0 - q + q * (FEWEST + extra)
}

/// ms after the first; km from the cell's middle.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Outburst {
    pub after: f64,
    pub dx: f64,
    pub dy: f64,
}
pub fn outbreak(random: &mut Stream, n: u32, radius: f64) -> Vec<Outburst> {
    let mut flashes = Vec::with_capacity(n as usize);
    let mut after = 0.0;
    let mut dx = radius * (random.share() - 0.5);
    let mut dy = radius * (random.share() - 0.5);
    for k in 0..n {
        if k > 0 {
            let edge = if n > 2 { ((2.0 * (f64::from(k) - 0.5)) / f64::from(n - 1) - 1.0).abs() } else { 0.0 };
            after += 1000.0 * (1.0 + (0.5 + 1.8 * pow(edge, 1.5)) * 3f64.min(-log(1.0 - random.share())));
            dx = 0.6 * dx + radius * (random.share() - 0.5) * 1.3;
            dy = 0.6 * dy + radius * (random.share() - 0.5) * 1.3;
        }
        if after > LONGEST {
            break;
        }
        flashes.push(Outburst { after, dx, dy });
    }
    flashes
}

/// km from the gate: to the right, away from it.
fn place_in(storm: &Storm, random: &mut Stream) -> (f64, f64) {
    let rho = storm.spread * pow(random.share(), 0.7);
    let theta = 2.0 * PI * random.share();
    (-storm.middle * cos(storm.direction) + rho * cos(theta), -storm.middle * sin(storm.direction) + rho * sin(theta))
}
fn cell_at(storm: &Storm, cell: i64, t: f64) -> (f64, f64) {
    let age = t / CELL_LIFE + cell as f64 / CELLS as f64;
    let life = age.floor();
    let one = (life as i64 * CELLS + cell) as u32;
    let mut random = Stream::new(storm.seed.wrapping_mul(7919) ^ one.wrapping_mul(0x85eb_ca6b), 73 + storm.salt);
    let (x, y) = place_in(storm, &mut random);
    let gone = DRIFT * CELL_LIFE * (age - life - 0.5);
    (x + gone * cos(storm.direction), y + gone * sin(storm.direction))
}

fn episode(storm: &Storm, slot: i64, out: &mut Vec<Flash>) {
    let strength = clamp01(storm.strength);
    let mut stream = Stream::new(storm.seed.wrapping_mul(31) ^ (slot as u32).wrapping_mul(0x9e37_79b1), 62 + storm.salt);
    let random = &mut stream;
    if random.share() * mean_size(strength) >= (storm.rate * strength * SLOT) / 1000.0 {
        return;
    }
    let start = (slot as f64 + random.share()) * SLOT;
    let breaks = random.share() < outbreak_share(strength);
    let cell = i64::from(whole(random, CELLS as f64));
    let (cx, cy) = if breaks || random.share() < 0.5 { cell_at(storm, cell, start) } else { place_in(storm, random) };
    let size = if breaks { FEWEST as u32 + (outbreak_range(strength) * pow(random.share(), 2.0)) as u32 } else { 1 };
    let radius = 0.8 + 0.8 * random.share();
    let flashes = outbreak(random, size, radius);
    let grounds = 0.33 - 0.23 * strength + storm.strikes;
    let of = flashes.len();
    for (nth, Outburst { after, dx, dy }) in flashes.into_iter().enumerate() {
        let (x, y) = (cx + dx, cy + dy);
        let late = if size > 1 { 0.5 + nth as f64 / f64::from(size - 1) } else { 1.0 };
        out.push(Flash {
            id: (slot * 16 + nth as i64) % 0x7fff_ffff,
            at: start + after,
            x: 0.5 + (0.8 * atan2(x, y.abs())) / PI,
            distance: 0.15f64.max(length([x, y])),
            ground: random.share() < grounds * late,
            nth,
            of,
        });
    }
}

/// Those that begin from a moment to before another, ms, in order.
pub fn flashes_of(storm: &Storm, from: f64, to: f64) -> Vec<Flash> {
    if storm.strength <= 0.0 || to <= from {
        return Vec::new();
    }
    let mut all = Vec::new();
    let mut slot = ((from - LONGEST - FLASHES_APART) / SLOT).floor() as i64;
    while (slot as f64) * SLOT < to {
        episode(storm, slot, &mut all);
        slot += 1;
    }
    all.sort_by(|a, b| a.at.total_cmp(&b.at));
    let alone = |i: usize| i == 0 || all[i].at - all[i - 1].at >= FLASHES_APART;
    (0..all.len()).filter(|i| all[*i].at >= from && all[*i].at < to && alone(*i)).map(|i| all[i]).collect()
}

/// Radians, as a `Wind`'s.
pub fn prevailing_wind(seed: u32) -> f64 {
    Stream::new(seed, 90).share() * PI * 2.0
}
/// How much oftener a violent world's storms flash.
pub fn flash_pace(power: f64) -> f64 {
    2.2f64.min(pow(0.5f64.max(power), 0.5))
}
/// Over the gate, at a weather's `lightning`, on a world of that `power`.
pub fn storm_flashes(seed: u32, from: f64, to: f64, strength: f64, power: f64) -> Vec<Flash> {
    let violent = clamp01((power - 1.5) / 2.5);
    let storm = Storm {
        seed,
        salt: 0,
        strength,
        direction: prevailing_wind(seed),
        middle: 18.0 * 0f64.max(1.0 - strength) * (1.0 - 0.4 * violent),
        spread: 4.5 - 2.8 * violent,
        rate: 0.18 * flash_pace(power),
        strikes: 0.28 * violent,
    };
    flashes_of(&storm, from, to)
}

/// How long one shows, ms.
const SHOWS: f64 = 260.0;
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Lit {
    pub brightness: f64,
    pub x: f64,
    pub id: i64,
    pub distance: f64,
    pub ground: bool,
}
pub fn lightning_at(seed: u32, now: f64, strength: f64, power: f64) -> Lit {
    let flashes = storm_flashes(seed, now - SHOWS, now + 1.0, strength, power);
    let Some(f) = flashes.iter().rfind(|f| f.at <= now) else { return Lit::default() };
    let dt = now - f.at;
    let brightness = if dt < 110.0 {
        1.0 - dt / 160.0
    } else if (170.0..SHOWS).contains(&dt) {
        0.55 * (1.0 - (dt - 170.0) / 90.0)
    } else {
        0.0
    };
    if brightness > 0.0 { Lit { brightness, x: f.x, id: f.id, distance: f.distance, ground: f.ground } } else { Lit::default() }
}
/// ms; within half a minute.
pub fn next_lightning(seed: u32, now: f64, strength: f64, power: f64) -> Option<f64> {
    storm_flashes(seed, now, now + 30_000.0, strength, power).iter().find(|f| f.at > now).map(|f| f.at)
}

//! Its lightning: each flash an event of a storm, the same for all, and thinned as it is made: the world in regions some 20 km wide, each with its own turns of 1.1 s,
//! no two that touch in the same one, nor any two of them within 0.9 s (docs/rust-weather-plan/04, "Flashes"). By the wall clock, which at once life's own speed is the shared moment.
use super::cells::{SLOT, Shower};
use crate::map::ways::V3;

/// A region's side, km; a turn, ms, and how far into it a flash may come; how many turns before a region has its own again: the regions are cubes in space, so that no seam of a map's faces parts them.
const REGION: f64 = 20.0;
pub const TURN: i64 = 1100;
const LATER: f64 = 200.0;
pub const TURNS: i64 = 8;
/// How many flashes a minute a storm throws at its height, by how much stronger it is than so many times its place's mean; over the sea, of that. (One shower in twenty throws any: some 40 a
/// second over an Earth, as the Earth has.) None under so cold a ground, all over so warm, °C.
const RATE: f64 = 1.2;
const STRONG: f64 = 3.0;
const AT_SEA: f64 = 0.1;
const WARM: [f64; 2] = [2.0, 22.0];
/// So many in one turn at the most, all told.
const MOST: usize = 64;
/// How many of them reach the ground.
const GROUND: f64 = 0.25;

/// One flash.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flash {
    /// ms since 1970.
    pub at: i64,
    /// Over the ground there; whether it comes down to it; how many strokes; its own number, by which its bolt goes.
    pub over: V3,
    pub ground: bool,
    pub strokes: u8,
    pub key: u32,
}
/// How many flashes a minute one throws at an age.
pub fn rate(s: &Shower, age: f64) -> f64 {
    let height = if (0.25..0.85).contains(&age) { 1.0 } else { 0.0 };
    RATE * (s.strong - STRONG).max(0.0) * (AT_SEA + (1.0 - AT_SEA) * s.land) * ((s.warmth - WARM[0]) / (WARM[1] - WARM[0])).clamp(0.0, 1.0) * height
}
fn region(at: V3, radius: f64) -> [i64; 3] {
    at.map(|v| (v * radius / REGION).floor() as i64)
}
/// Whose turn it is in a region, of `TURNS`: no two that touch have the same.
fn turn_of(r: [i64; 3]) -> i64 {
    r[0].rem_euclid(2) + 2 * r[1].rem_euclid(2) + 4 * r[2].rem_euclid(2)
}
/// Those of `showers` in the turn that holds the wall clock's `ms`, `hours` the world's moment then. A region has one flash a turn at most: its first storm's to draw one.
pub fn flashes(showers: &[Shower], radius: f64, salt: u32, (ms, hours): (i64, f64), mut each: impl FnMut(Flash)) {
    let turn = ms.div_euclid(TURN);
    let mut taken: [Option<[i64; 3]>; MOST] = [None; MOST];
    let mut many = 0;
    for s in showers {
        let often = rate(s, s.age(hours));
        if often <= 0.0 {
            continue;
        }
        if many == MOST {
            return;
        }
        let at = s.at(hours);
        let r = region(at, radius);
        if turn_of(r) != turn.rem_euclid(TURNS) || taken[..many].contains(&Some(r)) {
            continue;
        }
        let key = base::stream::cell(s.key.cast_signed(), turn as i32, (turn >> 32) as i32, salt.cast_signed());
        let u = |k: i32| f64::from(base::stream::cell(key.cast_signed(), k, 0, 0)) / 4_294_967_296.0;
        // (It has one turn of so many: as often as asked, till it has one each.)
        if u(0) >= often * (TURN * TURNS) as f64 / 60_000.0 {
            continue;
        }
        taken[many] = Some(r);
        many += 1;
        each(Flash {
            at: turn * TURN + (u(1) * LATER) as i64,
            over: at,
            ground: u(2) < GROUND,
            strokes: 1 + (u(3) * u(3) * 6.0) as u8,
            key,
        });
    }
}
/// How long before one is born its slot may be asked for, h: what a job makes ahead.
pub const AHEAD: f64 = SLOT;

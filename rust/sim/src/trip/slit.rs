//! The stars that close in to a slit, half way through the wormhole (today's `web/src/lib/wormhole/slit.ts`): a black hole ringed with stars closes
//! in from the corners of the view, then is squeezed flat, its width kept, its height gone. Each star is lit on the hole's edge as it closes; it
//! flies on inward a little, stops, and falls back outward past the eye, faster and faster, drawn out into a streak. After the slit, more go on
//! streaming out of it between the bands. Pure, the hole and a star's way told once: the shader's text is made of the same numbers (today's
//! `SLIT_VS`, `SLIT_FS`: not here). Lengths in half heights of the view, times in s from the first star, at the show's pace.
use super::tunnel::{most, smooth};
use base::sums::{cos, exp, power, sin, sqrt};

/// The last star is lit; none is left; the bands begin to come, above and below; the world there may be seen no sooner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slit {
    pub lit: f64,
    pub gone: f64,
    pub bands: f64,
    pub ends: f64,
}
pub const SLIT: Slit = Slit { lit: 3.5, gone: 4.9, bands: 2.8, ends: 5.7 };
/// As many a second until then, fewer and fewer after.
pub const THINS: f64 = 2.2;
/// The hole's half width and half height, each the exponential of a smooth curve: its width is least at `waist` s, then its two ends run out of the
/// view as it flattens; its height only falls.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoleShape {
    pub waist: f64,
    pub least: f64,
    pub closes: f64,
    pub opens: f64,
    pub high: f64,
    pub falls: f64,
    pub faster: f64,
    pub first: f64,
    pub soon: f64,
}
pub const HOLE: HoleShape = HoleShape { waist: 1.85, least: -0.11, closes: 0.39, opens: 0.58, high: 0.62, falls: 0.5, faster: 0.115, first: 0.5, soon: 0.35 };
/// How far inside its edge a few of its stars are lit, of its size: at first, at the end.
pub const INSIDE: [f64; 2] = [0.2, 0.95];
/// A star's way from where it was lit, how deep it is there 1: how fast it flies on away (a second), how hard it falls back (a second, a second);
/// how long it shows in one picture, s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StarWay {
    pub away: f64,
    pub back: f64,
    pub shows: f64,
}
pub const STAR: StarWay = StarWay { away: 0.5, back: 1.5, shows: 0.19 };
/// As the hole flattens, what its stars do by themselves: spread aside, close up, a second, once it is so (from, to, s).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Squeeze {
    pub aside: f64,
    pub up: f64,
    pub from: f64,
    pub to: f64,
}
pub const SQUEEZE: Squeeze = Squeeze { aside: 0.55, up: 0.35, from: 1.0, to: 2.3 };
/// The way is straight ahead from the first star on; its bends come back, and what is left of the stars goes, from so long after it to so long, s at the
/// show's pace (the 1994 film's: the last star gone at 5, its bands swinging from 6 on; the owner:
/// "the bending should start really when the stars are really almost not there anymore").
pub const BENDS: [f64; 2] = [4.7, 7.0];
pub const GOES: [f64; 2] = [3.5, 4.9];
pub const STARS_LIT: usize = 10_000;
/// How deep in the tube the hole's edge is, as it looks in the view: the tube the stars are lit round is so many of its radii wide; they follow its
/// bends so far ahead at most, radii.
pub const DEEP: f64 = 9.0;
pub const BENDS_FROM: f64 = 24.0;
/// Those that go on streaming out of the slit: so many at a time, each lit once a cycle so long, s, from so long after the first star; how wide and
/// how high the slit they come out of is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stream {
    pub many: usize,
    pub cycle: f64,
    pub from: f64,
    pub wide: f64,
    pub high: f64,
}
pub const STREAM: Stream = Stream { many: 520, cycle: 2.2, from: 3.0, wide: 1.2, high: 0.5 };

/// The hole so long after the first star: its half width, its half height; how pointed its two ends are (0: an oval, 1: a lens made of two bows).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub wide: f64,
    pub high: f64,
    pub pointed: f64,
}
pub fn hole_at(t: f64) -> Hole {
    let d = t - HOLE.waist;
    Hole {
        wide: exp(HOLE.least + (if d < 0.0 { HOLE.closes } else { HOLE.opens }) * d * d),
        high: exp(HOLE.high - HOLE.falls * t - HOLE.faster * t * t + HOLE.first * exp(-t / HOLE.soon)),
        pointed: 0.9 * smooth(0.9, 2.6, t),
    }
}
/// The share of them lit while they come as many a second.
pub const EVEN: f64 = THINS / (THINS + (SLIT.lit - THINS) / 2.0);
/// When each of them is lit, s after the first: `share`, how many of them all before it, 0 to 1.
pub fn lit_at(share: f64) -> f64 {
    if share < EVEN { (share / EVEN) * THINS } else { THINS + (SLIT.lit - THINS) * (1.0 - sqrt(most(0.0, 1.0 - (share - EVEN) / (1.0 - EVEN)))) }
}
/// Where a star is, so long after the first: lit at `lit` s, `turn` radians round the hole (none: not lit yet, or past the eye). Across, up, how deep.
pub fn star_at(lit: f64, turn: f64, t: f64) -> Option<[f64; 3]> {
    let age = t - lit;
    let deep = 1.0 + STAR.away * age - 0.5 * STAR.back * age * age;
    if age < 0.0 || deep <= 0.0 {
        return None;
    }
    let Hole { wide, high, pointed } = hole_at(lit);
    let flat = smooth(SQUEEZE.from, SQUEEZE.to, lit) * age;
    let up = sin(turn);
    Some([(wide * cos(turn) * exp(SQUEEZE.aside * flat)) / deep, (high * up * power(up.abs(), pointed) * exp(-SQUEEZE.up * flat)) / deep, deep])
}

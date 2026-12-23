//! The vortex itself: how far out and how wide it is, the puffs it is made of and the bubbles on its column, at a moment.
use base::stream::Stream;
use base::sums::{atan2, cos, mix, power, sin, sqrt};
use std::f64::consts::PI;

use super::own::{Own, Shape, leant};
use super::{WHEN, along, clamp01, eased};

/// How wide it is at each of its moments, of its full width: bursting out, all out, drawn back, back in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Widths {
    pub burst: f64,
    pub out: f64,
    pub back: f64,
    pub into: f64,
}

/// How far along its way back in it is, 0 to 1: from a stop, gently, then faster and faster.
fn drawn_back(ms: f64) -> f64 {
    let k = along(ms, WHEN.back, WHEN.flat);
    k * k * (1.6 - 0.6 * k)
}
/// How much of its length is left to come once it is "all out".
const LAST: f64 = 0.05;
/// How far out it is, m (0: in), so long at its most. One movement, however close its moments are set: slower and slower, over "all out" without a
/// jolt, to a stop as it starts to be drawn back.
pub fn reach_at(t: f64, length: f64) -> f64 {
    let (burst, full, back, flat) = (WHEN.burst, WHEN.full, WHEN.back, WHEN.flat);
    if t <= burst || t >= flat {
        return 0.0;
    }
    if t >= back {
        return length * (1.0 - drawn_back(t));
    }
    if t >= full {
        let left = 1.0 - along(t, full, back);
        return length * (1.0 - LAST * (left * left));
    }
    let k = along(t, burst, full);
    // (Its pace at "all out": what is left to come goes on from it.)
    let pace = f64::min(1.5, (2.0 * LAST * (full - burst)) / (1.0 - LAST) / f64::max(1.0, back - full));
    (1.0 - LAST) * length * (1.0 - (1.0 - k) * (1.0 - k) + pace * k * k * (k - 1.0))
}

/// How wide it is, of its full width: it starts as a small ball and widens as it comes, and narrows as it goes.
pub fn width_at(ms: f64, p: &Widths) -> f64 {
    let held = mix(p.out, p.back, eased(along(ms, WHEN.full, WHEN.back)));
    let out = mix(p.burst, held, 1.0 - power(1.0 - along(ms, WHEN.burst, WHEN.full + 350.0), 1.6));
    mix(out, p.into, eased(along(ms, WHEN.back, WHEN.flat)))
}

/// Its head's length at its widest, m: a round cap; then it narrows to the neck over `NARROWS`.
pub const CAP: f64 = 2.0;
pub const NARROWS: f64 = 2.8;
/// Its radius `back` m behind its tip, `wide` of its full width: of a head and a neck so wide (m), the head so pointed (1: round).
pub fn radius_at(back: f64, head: f64, neck: f64, head_long: f64, wide: f64) -> f64 {
    let cap = CAP * head_long * wide;
    if back <= 0.0 {
        return 0.0;
    }
    if back < cap {
        let short = 1.0 - back / cap;
        return wide * head * sqrt(1.0 - short * short);
    }
    wide * mix(head, neck, eased(clamp01((back - cap) / NARROWS)))
}

/// What it is made of (it goes forward as a flux, bubbles getting over one another, not as one shape pushed along): puffs, each coming up between the
/// others somewhere on its front, swelling over them, then passed by the next ones and carried out to its side. `after`, how far into the flux it
/// comes; `pace`, some go faster than others; `from`, where on the head, 0 its tip to 1 its side, and the way round (radians); its size, and its own
/// number.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Puff {
    pub after: f64,
    pub pace: f64,
    pub from: f64,
    pub turn: f64,
    pub size: f64,
    pub seed: f64,
}
/// How many come as the flux goes by 1, and how much of it has come as it bursts out.
const THICK: f64 = 46.0;
const AHEAD: f64 = 1.1;
pub const PUFFS: usize = 256;
/// The farthest from its tip they come up, of a quarter turn.
const FRONT: f64 = 0.66;
/// Those of an opening, by its own number (`Own::seed`).
pub fn puffs_of(seed: f64) -> Vec<Puff> {
    let mut random = Stream::new((1.0 + (seed * 2_147_483_000.0).floor()) as u32, 977);
    let first = random.share();
    // (Evenly all over its front, two in a row never side by side.)
    (0..PUFFS)
        .map(|n| {
            let i = n as f64;
            Puff {
                after: (i + random.share()) / THICK - AHEAD,
                pace: 0.94 + 0.16 * random.share(),
                from: FRONT * power((((i * 7.0) % 12.0) + random.share()) / 12.0, 1.05),
                turn: 2.0 * PI * ((first + i * 0.618_033_988_7 + 0.08 * random.share()) % 1.0),
                size: 0.65 + 0.6 * random.share(),
                seed: random.share(),
            }
        })
        .collect()
}

/// How far its flux has come: with the way it goes, and on as it stands out there, slower and slower; then it is sucked back in, faster and faster.
/// Each puff goes back its own way (`place_puffs`): never the way out played backwards.
const WAY: f64 = 1.5;
const ROLLS: f64 = 1.6;
const SUCKED: f64 = 2.1;
/// The last of its way out, over which it slows to a stop.
const SLOWS: f64 = 0.25;
fn rolled(k: f64) -> f64 {
    let over = f64::max(0.0, k - 1.0 + SLOWS);
    k - (0.5 * (over * over)) / SLOWS
}
pub fn flux_at(ms: f64, length: f64) -> f64 {
    if ms < WHEN.back { (WAY * reach_at(ms, length)) / length + ROLLS * rolled(along(ms, WHEN.burst, WHEN.back)) } else { WAY + ROLLS * rolled(1.0) - SUCKED * drawn_back(ms) }
}
/// How turbulent it is, 0 to 1: dragged back in, it churns, but keeps its form.
pub fn turbulent_at(ms: f64) -> f64 {
    eased(along(ms, WHEN.back - 150.0, WHEN.back + 400.0))
}

/// A puff takes so many numbers: its middle (from the gate's, m), its radius; the way round, how far round the head (radians), its number, how fresh
/// it is (1: just out).
pub const PUFF_FLOATS: usize = 8;
/// A puff's life, in flux: it is out, it begins to sink among the others, it is under them; how far round the head it is carried by then, in quarter
/// turns.
const LIFE_OUT: f64 = 0.3;
const LIFE_SINKS: f64 = 0.5;
const LIFE_UNDER: f64 = 1.5;
const CARRIED: f64 = 0.95;
/// How much further its puffs stand out as it is dragged back in, m.
pub const ROUGH: f64 = 0.05;
fn put(into: &mut [f32], at: usize, of: [f64; PUFF_FLOATS]) {
    for (to, v) in into[at * PUFF_FLOATS..].iter_mut().zip(of) {
        *to = v as f32;
    }
}
/// The puffs to draw at a moment, written into `into` (room for `PUFFS` of them): how many. `reach`: how far out it is.
pub fn place_puffs(puffs: &[Puff], own: &Own, ms: f64, reach: f64, into: &mut [f32]) -> usize {
    let (p, lean) = (&own.shape, own.lean);
    // (Sucked back: how much of its flux it has given back, and how far along that is.)
    let most = if ms > WHEN.back { flux_at(WHEN.back, p.length) } else { flux_at(ms, p.length) };
    let given = most - flux_at(ms, p.length);
    let gone = eased(along(ms, WHEN.back, WHEN.flat));
    let wide = width_at(ms, &p.widths());
    let cap = CAP * p.head_long * wide;
    let rough = turbulent_at(ms);
    let lumps = p.lumps + ROUGH * rough;
    let mut n = 0;
    for puff in puffs {
        // (Each swings about its own way.)
        let swings = |i: f64| rough * sin((ms / 1000.0) * (6.0 + 5.0 * ((puff.seed * 7.0 + i * 0.37) % 1.0)) + puff.seed * 50.0 + i * 2.1);
        // (On its way back each goes at its own pace, to its own place nearer the middle.)
        let (its, other) = ((puff.seed * 17.3) % 1.0, (puff.seed * 31.7) % 1.0);
        let age = most * puff.pace - puff.after - given * (0.4 + 1.4 * its);
        if reach <= 0.0 || age <= 0.0 || age >= LIFE_UNDER {
            continue;
        }
        let s = puff.from * mix(1.0, 0.2 + 0.7 * other, gone) + (CARRIED * age) / LIFE_UNDER;
        let phi = f64::min(1.0, s) * (PI / 2.0);
        let back = cap * (1.0 - cos(phi)) + f64::max(0.0, s - 1.0) * 3.0;
        let out = eased(clamp01(age / LIFE_OUT));
        let radius = (1.0 + 0.1 * swings(0.0)) * 0.49 * p.lump_size * puff.size * wide * mix(0.45, 1.0, eased(clamp01(age / 0.6))) * (1.0 + 0.2 * age);
        // It comes up through the others, stands over them, and is under them as they pass it.
        let lift = mix(-0.4 * radius, lumps * wide * (0.6 + 0.6 * puff.size + 0.5 * swings(1.0)), out) - 0.6 * radius * along(age, LIFE_SINKS, LIFE_UNDER);
        let z = reach - back + (lift - radius) * cos(phi) + 0.06 * wide * swings(2.0);
        let turn = puff.turn + 2.0 * (other - 0.5) * gone + 0.1 * swings(3.0);
        if z + radius < 0.05 {
            continue;
        }
        let r = radius_at(back, p.head, p.neck, p.head_long, wide) + (lift - radius) * sin(phi);
        let k = leant(z, p.length);
        put(into, n, [r * cos(turn) + k * lean[0], r * sin(turn) + k * lean[1], z, radius, turn, phi, puff.seed, (1.0 - age / LIFE_UNDER) * (1.0 - 0.8 * gone)]);
        n += 1;
    }
    n
}

/// Its base at a moment, on a disc so wide: its radius there, how far out it goes on widening into it (m), how much of a base it has (just out, or
/// nearly back in: hardly any).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    pub r: f64,
    pub long: f64,
    pub based: f64,
}
pub fn base_at(p: &Shape, wide: f64, reach: f64, disc: f64) -> Foot {
    let neck = p.neck * wide;
    let least = f64::min(1.0, reach / 2.2);
    let based = least * least;
    Foot { r: neck + f64::max(0.0, 0.97 * disc - neck) * p.base_wide * based, long: f64::max(0.02, f64::min(p.base_long, 0.65 * reach)), based }
}

/// The most bubbles on its column at once; how long one lasts, ms; how far it is carried along it meanwhile, m; how far it swells out, m.
pub const BOILS: usize = 190;
const BOIL_LASTS: f64 = 620.0;
const BOIL_GOES: f64 = 0.5;
const BOIL_OUT: f64 = 0.34;
/// What the bubbles of a moment share: the column they are on.
struct Column<'a> {
    own: &'a Own,
    ms: f64,
    reach: f64,
    disc: f64,
    rounded: bool,
    wide: f64,
    end: f64,
    foot: Foot,
    comes: f64,
    pace: f64,
}
/// The bubbles on its column (it boils behind its head too), written as `place_puffs` does, from the `from`th on: each comes up somewhere on it, swells
/// over the others, carried along, and sinks back, then another elsewhere. `disc`: the event horizon's radius, m; `rounded`: its base lies down on it
/// (3D).
pub fn place_boils(own: &Own, ms: f64, reach: f64, disc: f64, into: &mut [f32], from: usize, rounded: bool) -> usize {
    let p = &own.shape;
    let wide = width_at(ms, &p.widths());
    let end = reach - 0.75 * CAP * p.head_long * wide;
    if p.body_bulge <= 0.0 || end < 0.4 {
        return 0;
    }
    // (Coming with it as it gets long enough to have a column.)
    let column =
        Column { own, ms, reach, disc, rounded, wide, end, foot: base_at(p, wide, reach, disc), comes: eased(clamp01((end - 0.4) / 0.8)), pace: p.body_speed / BOIL_LASTS };
    let mut n = 0;
    let mut i = 0.0;
    while i < BOILS as f64 * p.body_cover {
        if let Some(boil) = column.boil(i) {
            put(into, from + n, boil);
            n += 1;
        }
        i += 1.0;
    }
    n
}
impl Column<'_> {
    /// The `i`th of its bubbles, where it shows.
    fn boil(&self, i: f64) -> Option<[f64; PUFF_FLOATS]> {
        let (p, lean, seed, ms) = (&self.own.shape, self.own.lean, self.own.seed, self.ms);
        let (wide, end, foot, long) = (self.wide, self.end, self.foot.r, self.foot.long);
        // The way they are carried: out, then back.
        let carried = |t: f64| f64::min(t, WHEN.back) - 1.6 * f64::max(0.0, t - WHEN.back);
        let its = (i * 0.618_033_988_7 + seed) % 1.0;
        let each = self.pace * (0.75 + 0.5 * ((i * 0.754_877_666_2) % 1.0));
        let turns = ms * each + its;
        let which = turns.floor();
        let life = turns - which;
        let chance = |k: f64| {
            let v = sin(i * 12.9898 + which * 78.233 + k * 37.719 + seed * 61.7) * 43_758.545_3;
            v - v.floor()
        };
        let z = chance(0.0) * end + (BOIL_GOES * (carried(ms) - carried((which + 0.5 - its) / each))) / BOIL_LASTS;
        if z < 0.04 || z > end + 0.3 {
            return None;
        }
        // The column there, and the way it faces.
        let flat = 1.0 - f64::min(1.0, z / long);
        let bare = radius_at(self.reach - z, p.head, p.neck, p.head_long, 0.97 * wide);
        let e = f64::min(0.9999, power(flat, p.base_curve));
        let more = if flat > 0.0 && foot > bare { (foot - bare) * if self.rounded { 1.0 - sqrt(1.0 - e) } else { e } } else { 0.0 };
        let steep = if more > 0.0 { ((if self.rounded { (0.5 * (foot - bare) * e) / sqrt(1.0 - e) } else { more }) * p.base_curve) / f64::max(flat, 0.05) / long } else { 0.0 };
        let r = bare + more;
        let phi = atan2(1.0, steep);
        let up = power(sin(PI * life), 1.3);
        let much = self.comes * mix(p.body_base, 1.0, eased(clamp01(z / f64::max(0.8, 0.6 * end))));
        let size = 0.7 + 0.6 * chance(2.0);
        // (By the ring, never over it.)
        let room = f64::max(0.1, 0.98 * self.disc - r) + 1.2 * z;
        let radius = f64::min(room, 0.3 * p.lump_size * p.body_size * size * (0.5 + 0.5 * wide) * (1.0 + 0.35 * f64::max(0.0, p.body_bulge - 1.0)) * mix(0.55, 1.0, up));
        let lift = mix(-0.35 * radius, f64::min(1.1 * radius, BOIL_OUT * p.body_bulge * size * much), up);
        let turn = 2.0 * PI * chance(1.0) + 0.25 * (chance(4.0) - 0.5) * (life - 0.5);
        let k = leant(z, p.length);
        let across = r + (lift - radius) * sin(phi);
        Some([across * cos(turn) + k * lean[0], across * sin(turn) + k * lean[1], z + (lift - radius) * cos(phi), radius, turn, phi, chance(3.0), up])
    }
}

/// How far its front is torn into tongues, 0 to 1: longer and longer from a moment between the burst (`when` 0) and the way back (1).
pub fn torn_at(ms: f64, when: f64) -> f64 {
    eased(along(ms, mix(WHEN.burst, WHEN.back, when), mix(WHEN.full, WHEN.back + 350.0, when)))
}

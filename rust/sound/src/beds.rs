//! Wide sounds heard from the land that makes them: the land round the ear sampled on a ring, each wide sound's level at the ear and the sides it
//! comes from (the surf as a line along the shore, a river along its bed, leaves overhead and round, the insects from the grass). Asked a few
//! times a second, never on the sound's thread.
use base::glam::Vec3;

use crate::covers::COVERS;
use crate::foley::Ground;
use crate::mixer::STREAMS;

/// What lies at a place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Water {
    Dry,
    Sea,
    Lake,
    /// How much it carries, 0 to 1.
    River(f32),
}
/// How a river runs at a place, as its land tells it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Run {
    /// How fast for its own waves (its speed over theirs, Froude's number): near 1 its top breaks.
    pub froude: f32,
    /// How steep, m down a m along.
    pub fall: f32,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Patch {
    pub water: Water,
    /// 0 to 1.
    pub trees: f32,
    pub grass: f32,
    pub of: Of,
    /// What the boots meet there, where it is told apart from its cover's own; how far off the nearest running water's edge is, m (0 in it); how high the ground
    /// stands over the still water's top, m (under 0: so deep). Where the land tells them (else none, endless): what `banks` finds a water's edge by.
    pub ground: Option<Ground>,
    pub away: f32,
    pub over: f32,
    /// How its river runs there; none: its land does not tell.
    pub run: Option<Run>,
}
/// What a place is, to those that live there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// Its land does not say: as its world's biome has it, the same everywhere.
    Biome,
    /// One of the land's covers (`covers::COVERS`, by its number).
    Cover(u8),
    /// Not known yet: nothing is heard to live there.
    Unknown,
}
pub const BARE: Patch = Patch { water: Water::Dry, trees: 0.0, grass: 0.0, of: Of::Biome, ground: None, away: f32::INFINITY, over: f32::INFINITY, run: None };
/// The land, asked along the ground: at so many metres east (x) and north (z) of the ear.
pub trait Land {
    fn at(&self, east: f32, north: f32) -> Patch;
}
/// A river counts at a place if it runs within so much of how far the place is: as far as halfway to the places asked beside it, so that no stream, however
/// narrow, slips between them; under the ear within so many m.
pub const REACH: f32 = 0.4;
pub const UNDERFOOT: f32 = 2.0;
/// A place as it is told `far` m from the ear, by a land that knows how far its river is (`Patch::away`): its water there only if it runs near enough to count.
pub fn within(p: Patch, far: f32) -> Patch {
    let runs = !matches!(p.water, Water::River(_)) || p.away <= (REACH * far).max(UNDERFOOT);
    Patch { water: if runs { p.water } else { Water::Dry }, ..p }
}
pub const DIRS: usize = 16;
pub const DISTS: [f32; 7] = [6.0, 15.0, 35.0, 80.0, 180.0, 400.0, 900.0];
/// The land round the ear: each direction's patches outwards, and what is right under it.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub here: Patch,
    pub out: [[Patch; DISTS.len()]; DIRS],
}
pub fn dir_of(k: usize) -> Vec3 {
    let a = k as f32 / DIRS as f32 * std::f32::consts::TAU;
    Vec3::new(a.sin(), 0.0, a.cos())
}
impl Ring {
    /// The place asked nearest one so far east and north.
    pub fn nearest(&self, east: f32, north: f32) -> &Patch {
        asked(east, north).map_or(&self.here, |(k, j)| &self.out[k][j])
    }
    /// All the places asked, the one under the ear first, each with how far it is, m.
    pub fn all(&self) -> impl Iterator<Item = (&Patch, f32)> {
        core::iter::once((&self.here, 0.0)).chain(self.out.iter().flat_map(|row| row.iter().zip(DISTS)))
    }
    /// How much the rivers near carry, 0 to 1, the nearest first; none near.
    pub fn flow(&self) -> Option<f32> {
        let (mut sum, mut of) = (0.0f32, 0.0f32);
        for (p, far) in self.all() {
            if let Water::River(f) = p.water {
                let w = 1.0 / (far + 3.0).powi(2);
                sum += w * f;
                of += w;
            }
        }
        (of > 0.0).then(|| sum / of)
    }
    /// How much of the ground near is trees, and low growth (0 to 1 each), as far as the wind on the ear feels it: some tens of metres, the nearest most.
    pub fn stands(&self) -> (f32, f32) {
        let (mut trees, mut grass, mut of) = (0.0f32, 0.0f32, 0.0f32);
        for (p, far) in self.all().filter(|p| p.1 <= 40.0 && p.0.of != Of::Unknown) {
            let w = if far == 0.0 { 6.0 } else { (-far / 20.0).exp() };
            (trees, grass, of) = (trees + w * p.trees, grass + w * p.grass, of + w);
        }
        if of > 0.0 { (trees / of, grass / of) } else { (0.0, 0.0) }
    }
}
/// Which of the sixteen ways and seven distances a place asked by `ring` is, or the one nearest it; none: under the ear.
pub fn asked(east: f32, north: f32) -> Option<(usize, usize)> {
    let far = east.hypot(north);
    if far < 0.5 * DISTS[0] {
        return None;
    }
    let k = (east.atan2(north) / std::f32::consts::TAU * DIRS as f32).round().rem_euclid(DIRS as f32) as usize % DIRS;
    let j = (0..DISTS.len()).min_by(|a, b| (DISTS[*a] / far).ln().abs().total_cmp(&(DISTS[*b] / far).ln().abs())).unwrap_or(0);
    Some((k, j))
}
pub fn ring(land: &dyn Land) -> Ring {
    let mut out = [[BARE; DISTS.len()]; DIRS];
    for (k, row) in out.iter_mut().enumerate() {
        let d = dir_of(k);
        for (j, p) in row.iter_mut().enumerate() {
            *p = land.at(d.x * DISTS[j], d.z * DISTS[j]);
        }
    }
    Ring { here: land.at(0.0, 0.0), out }
}
/// A wide sound as heard: its level at the ear (dB over its level at a metre: add the row's), its sides, how spread, how far its mean is (m).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heard {
    pub db: f32,
    pub sides: [(Vec3, f32); STREAMS],
    pub spread: f32,
    pub far: f32,
}
pub const NONE: Heard = Heard { db: -200.0, sides: [(Vec3::Z, 0.0); STREAMS], spread: 1.0, far: 0.0 };
/// What makes a wide sound, and how it falls off: over an area (each ring as loud as the last, but for the ground's own hush), or along a line.
#[derive(Clone, Copy, Debug)]
pub enum Spread {
    /// Each patch's share (0 to 1), how far until it is lost in the ground (m), and its share right over the ear.
    Area(fn(&Patch) -> f32, f32, f32),
    /// Each patch's share, as a line nearest along each direction.
    Line(fn(&Patch) -> f32),
}
/// One wide sound from the ring; `above`: its share straight over the ear, heard from above.
pub fn heard(r: &Ring, spread: Spread) -> Heard {
    match spread {
        Spread::Area(f, hush, over) => over_area(r, f, hush, over),
        Spread::Line(f) => along_line(r, f),
    }
}
/// `Spread::Area` of any share.
pub fn over_area(r: &Ring, f: impl Fn(&Patch) -> f32, hush: f32, over: f32) -> Heard {
    from_under(r, f, (hush, over), 1.0)
}
/// The same, what is where one stands heard from over one (`lift` 1), from all round (0), from round one's feet (under it).
pub fn from_under(r: &Ring, f: impl Fn(&Patch) -> f32, (hush, over): (f32, f32), lift: f32) -> Heard {
    let mut power = [0.0f32; DIRS];
    let above = f(&r.here) * over;
    let mut far = 0.0;
    for (k, row) in r.out.iter().enumerate() {
        for (j, p) in row.iter().enumerate() {
            let w = f(p) * (-DISTS[j] / hush).exp() / DIRS as f32 * 0.4;
            power[k] += w;
            far += w * DISTS[j];
        }
    }
    gathered(&power, (above, lift), far)
}
/// `Spread::Line` of any share.
pub fn along_line(r: &Ring, f: impl Fn(&Patch) -> f32) -> Heard {
    along_line_by(r, |p, _| f(p))
}
/// The same, a patch's share by how far it is too, m: along each way, what of the line is the loudest at the ear.
pub fn along_line_by(r: &Ring, f: impl Fn(&Patch, f32) -> f32) -> Heard {
    let mut power = [0.0f32; DIRS];
    let mut far = 0.0;
    let here = f(&r.here, 0.0);
    for (k, row) in r.out.iter().enumerate() {
        let away = |j: usize| {
            if here > 0.0 {
                DISTS[j] - DISTS[0] + 1.0
            } else if j == 0 {
                DISTS[0] * 0.5
            } else {
                (DISTS[j - 1] * DISTS[j]).sqrt()
            }
        };
        let loudest = (0..DISTS.len()).map(|j| (f(&row[j], DISTS[j]) / away(j), j)).filter(|l| l.0 > 0.0).reduce(|a, b| if b.0 > a.0 { b } else { a });
        if let Some((share, j)) = loudest {
            let d = away(j);
            let w = share * std::f32::consts::TAU / DIRS as f32 / 2.0 * (-d / 3000.0).exp();
            power[k] += w;
            far += w * d;
        }
    }
    gathered(&power, (0.0, 1.0), far)
}
fn gathered(power: &[f32; DIRS], (above, lift): (f32, f32), far: f32) -> Heard {
    let all = power.iter().sum::<f32>() + above;
    if all <= 1e-9 {
        return NONE;
    }
    let mut h = Heard { db: 10.0 * all.log10(), far: far / all, ..NONE };
    sides(power, (above, lift), &mut h);
    h
}
/// Which of the four sides a direction is one of: they stay where they are, so that what each sounds of does.
pub fn side_of(k: usize) -> usize {
    (k + DIRS / STREAMS / 2) % DIRS / (DIRS / STREAMS)
}
/// Sixteen directions into four sides, each its directions' mean way and their share; what is above, up, a part of each.
fn sides(power: &[f32; DIRS], (above, lift): (f32, f32), h: &mut Heard) {
    let all = power.iter().sum::<f32>() + above;
    let mut spread = 0.0;
    for s in 0..STREAMS {
        let mut p = above / STREAMS as f32;
        let mut v = Vec3::Y * p * lift;
        for k in (0..DIRS).filter(|k| side_of(*k) == s) {
            v += dir_of(k) * power[k];
            p += power[k];
        }
        let len = v.length();
        spread += if p > 0.0 { p - len } else { 0.0 };
        h.sides[s] = (if len > 1e-9 { v / len } else { dir_of(s * DIRS / STREAMS) }, p / all);
    }
    h.spread = (0.25 + spread / all).clamp(0.25, 0.9);
}
pub fn trees(p: &Patch) -> f32 {
    p.trees
}
pub fn green(p: &Patch) -> f32 {
    (p.grass + 0.6 * p.trees).min(1.0)
}
pub fn shore(p: &Patch) -> f32 {
    if p.water == Water::Sea { 1.0 } else { 0.0 }
}
pub fn lake(p: &Patch) -> f32 {
    if p.water == Water::Lake { 1.0 } else { 0.0 }
}
/// Where waves break: the sea's shore, a lake's a little; not the pools of a marsh or a bog, still among their reeds.
pub fn breaks(p: &Patch) -> f32 {
    match (p.water, p.of) {
        (Water::Sea, _) => 1.0,
        (Water::Lake, Of::Cover(c)) if COVERS.get(usize::from(c)).is_some_and(|c| c.wet > 0.0) => 0.0,
        (Water::Lake, _) => 0.15,
        _ => 0.0,
    }
}
pub fn river(p: &Patch) -> f32 {
    if let Water::River(f) = p.water { 0.3 + 0.7 * f } else { 0.0 }
}
pub fn wet(p: &Patch) -> f32 {
    if p.water == Water::Dry { 0.0 } else { 1.0 }
}
pub fn anywhere(_: &Patch) -> f32 {
    1.0
}

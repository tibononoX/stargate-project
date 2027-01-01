//! What every cave is told by: its middle line, its two sheets, the blocks on its floor. In its own frame: metres, from the middle of its mouth, y up from its
//! floor there; its first steps go along z.
use base::sums::{length, mix, sin_cos, smooth, sqrt};

use super::halls::Halls;
use super::tube::{Mouth, Tube};

/// How far apart its middle line's points are, m.
pub const STEP: f64 = 0.5;

/// Its middle line, a point each `STEP`: where, and the way it goes there.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub at: Vec<[f64; 2]>,
    pub way: Vec<[f64; 2]>,
}
impl Line {
    /// So long, by soft bends: where each is along it, how far it turns there (radians, to the right), over how long.
    pub fn bent(long: f64, bends: &[[f64; 3]]) -> Line {
        let (mut line, mut at) = (Line { at: Vec::new(), way: Vec::new() }, [0.0, 0.0]);
        for k in 0..=(long / STEP) as usize {
            let s = k as f64 * STEP;
            let (sin, cos) = sin_cos(bends.iter().map(|[mid, turn, over]| turn * smooth(mid - over / 2.0, mid + over / 2.0, s)).sum());
            line.at.push(at);
            line.way.push([sin, cos]);
            at = [at[0] + sin * STEP, at[1] + cos * STEP];
        }
        line
    }
    pub fn long(&self) -> f64 {
        (self.at.len() - 1) as f64 * STEP
    }
    /// How far along it is nearest to a place, and how far to its right that place lies; before its first point and past its last, along the way it goes there.
    pub fn beside(&self, [x, z]: [f64; 2]) -> [f64; 2] {
        let far = |k: usize| { let [dx, dz] = [x - self.at[k][0], z - self.at[k][1]]; dx * dx + dz * dz };
        let (last, coarse) = (self.at.len() - 1, 8);
        let near = (0..=last).step_by(coarse).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(0);
        let k = (near.saturating_sub(coarse)..=(near + coarse).min(last)).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(0);
        let ([px, pz], [sin, cos]) = (self.at[k], self.way[k]);
        let (dx, dz) = (x - px, z - pz);
        [k as f64 * STEP + dx * sin + dz * cos, dx * cos - dz * sin]
    }
    /// The same, looked for by one so far along it alone.
    pub fn beside_near(&self, s: f64, [x, z]: [f64; 2]) -> [f64; 2] {
        const REACH: usize = 6;
        let far = |k: usize| { let [dx, dz] = [x - self.at[k][0], z - self.at[k][1]]; dx * dx + dz * dz };
        let last = self.at.len() - 1;
        let on = ((s / STEP).max(0.0) as usize).min(last);
        let k = (on.saturating_sub(REACH)..=(on + REACH).min(last)).min_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(0);
        let ([px, pz], [sin, cos]) = (self.at[k], self.way[k]);
        let (dx, dz) = (x - px, z - pz);
        [k as f64 * STEP + dx * sin + dz * cos, dx * cos - dz * sin]
    }
    /// The place so far along it, and so far to its right.
    pub fn place(&self, [along, right]: [f64; 2]) -> [f64; 2] {
        let k = ((along / STEP).max(0.0) as usize).min(self.at.len() - 1);
        let ([px, pz], [sin, cos], on) = (self.at[k], self.way[k], along - k as f64 * STEP);
        [px + on * sin + right * cos, pz + on * cos - right * sin]
    }
}

/// How long a way is, by a plain square root: asked a million times a cave, of places near one another (`base::sums::length` holds to the last bit, and took half of it).
pub fn length_of<const N: usize>(way: [f64; N]) -> f64 {
    sqrt(way.iter().map(|v| v * v).sum())
}

/// A floor and the roof over it, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sheets {
    pub floor: f64,
    pub roof: f64,
}
impl Sheets {
    pub fn room(&self) -> f64 {
        self.roof - self.floor
    }
}

/// A block fallen from its roof: where its middle is, how wide, how it is turned; it lies sunk in its floor by a third.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub at: [f64; 2],
    pub wide: f64,
    pub turned: f64,
}

impl Block {
    /// How high it is, of what its shape says: a slab or a block, as it broke.
    pub fn flat(&self) -> f64 {
        0.45 + 0.55 * (self.turned * 7.3).fract()
    }
}

/// Stone that dripped: from its roof so far down, so wide there; under it, what rose so high from its floor, so wide at its foot (0: nothing did). They may have met.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drip {
    pub at: [f64; 2],
    pub hangs: f64,
    pub wide: f64,
    pub rises: f64,
    pub foot: f64,
}
/// What every kind of cave tells of itself.
/// Where a hall's roof fell in, open to the sky: how far along and to its right, m; the same as a place; half how wide; where its roof was, and how high it goes now, out of the land.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hole {
    pub on: [f64; 2],
    pub at: [f64; 2],
    pub wide: f64,
    pub roof: f64,
    pub top: f64,
}
impl Hole {
    /// Whether a place is by it: of it, not of the cave's mouth.
    pub fn by(&self, at: [f64; 2]) -> bool {
        length([at[0] - self.at[0], at[1] - self.at[1]]) < 2.0 * self.wide
    }
}
pub trait Hollowed {
    fn line(&self) -> &Line;
    fn mouth(&self) -> Mouth;
    /// The most its half width comes to, m; how high it is past its mouth.
    fn half(&self) -> f64;
    fn high(&self) -> f64;
    fn half_at(&self, s: f64) -> f64;
    /// How far along its mouth's face of rock is, m: open to the sky before it.
    fn face(&self) -> f64;
    /// How far from its middle line it goes at the most so far along, its mouth's sides with it; the same of all of it.
    fn wide_at(&self, s: f64) -> f64 {
        self.half_at(s) + super::mouths::spreads(self, s)
    }
    fn widest(&self) -> f64 {
        super::mouths::widest(self)
    }
    fn blocks(&self) -> &[Block];
    fn drips(&self) -> &[Drip] {
        &[]
    }
    fn hole(&self) -> Option<Hole> {
        None
    }
    /// Its floor and its roof so far along its middle line, and so far to its right, m; none outside its walls. What stands over the land is the land's to leave out:
    /// from a hillside it runs out some way before its mouth.
    fn here(&self, along: [f64; 2]) -> Option<Sheets>;
    /// The same at a place.
    fn at(&self, place: [f64; 2]) -> Option<Sheets> {
        self.here(self.line().beside(place))
    }
}
/// A cave of any kind.
#[derive(Clone, Debug, PartialEq)]
pub enum Cave {
    Lava(Tube),
    Limestone(Halls),
}
impl core::ops::Deref for Cave {
    type Target = dyn Hollowed;
    fn deref(&self) -> &Self::Target {
        match self {
            Cave::Lava(t) => t,
            Cave::Limestone(h) => h,
        }
    }
}

/// A soft noise along a line, −1 to 1, its own by a number: one hill or hollow about each whole step.
pub fn along(x: f64, own: u32) -> f64 {
    let k = x.floor();
    mix(chance(k as i32, 0, own), chance(k as i32 + 1, 0, own), smooth(0.0, 1.0, x - k)) * 2.0 - 1.0
}
/// The same over a ground.
pub fn over([x, z]: [f64; 2], own: u32) -> f64 {
    let (i, j) = (x.floor(), z.floor());
    let row = |dj: i32| mix(chance(i as i32, j as i32 + dj, own), chance(i as i32 + 1, j as i32 + dj, own), smooth(0.0, 1.0, x - i));
    mix(row(0), row(1), smooth(0.0, 1.0, z - j)) * 2.0 - 1.0
}
pub(super) fn chance(i: i32, j: i32, own: u32) -> f64 {
    let h = (i as u32).wrapping_mul(374_761_393).wrapping_add((j as u32).wrapping_mul(668_265_263)).wrapping_add(own.wrapping_mul(1_440_662_683));
    let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    f64::from((h ^ (h >> 16)) & 0xffff) / 65535.0
}
/// How high an arch stands over its foot, 1 in its middle, `t` from 0 there to 1 at its foot: flat over the middle, upright at its feet.
pub fn arch(t: f64) -> f64 {
    let t = t.abs().min(1.0);
    sqrt(1.0 - t * t * sqrt(t))
}

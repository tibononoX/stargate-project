//! What crosses the ground leaves its track on it, kept by its place on the planet (docs/rust-plan/26-tracks.md): a boot's print, where the jumper lay. What one
//! looks like on each ground, and how deep, is the ground's to say as it is painted; here is where each is, which way it points,
//! how hard it was pressed and when.
use std::collections::VecDeque;

use base::sums::{acos, atan2, cos, exp, length, sin};
use std::f64::consts::TAU;
use rules::ephemeris::EARTH_PACE;

use crate::craft::{ALL as CRAFTS, Craft};

type V3 = [f64; 3];

/// What left it: a boot; a ship, set down.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum What {
    Left,
    Right,
    Hull(Craft),
}
/// How hard a boot presses, in a file: so many to 1. In a hull's place there, that and its craft's number (a file of before there was another ship has the jumper's).
const HARD: f32 = 40.0;
impl What {
    /// Its number on the card and in a file: never moved, added to at the end.
    pub fn number(self) -> u8 {
        match self {
            What::Left => 0,
            What::Right => 1,
            What::Hull(_) => 2,
        }
    }
    /// How far from the middle of a boot's print it reaches at the most, m, with what it throws up round it and the ground that lies deeper for it (draw/shaders/ground/tracked.wgsl).
    pub const BOOT: f64 = 0.44;
    /// The same of a place a ship bears on, so far across and along (`Spec::marks`), what it sweeps with it.
    pub fn swept([across, along]: [f64; 2]) -> f64 {
        length([across, along]) + 3.0
    }
    pub fn boot(self) -> bool {
        !matches!(self, What::Hull(_))
    }
}

/// One: where its middle is and which way its front points, level there, both from the planet's middle and one long; how hard it was pressed (a man
/// walking: 1); when, s of the worlds' clock; how long it lasts (`lasts`), hours of the world's own time.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub way: V3,
    pub to: [f32; 3],
    pub what: What,
    pub press: f32,
    pub at: f64,
    pub lasts: f32,
}
impl Track {
    /// How much of it is left at a moment of the worlds' clock, s: 1 as it is left, a third of it once it has lasted; none is older than it is by a clock set back.
    pub fn left(&self, now: f64) -> f32 {
        let hours = (now - self.at).max(0.0) * EARTH_PACE / 3600.0;
        exp(-hours / f64::from(self.lasts)) as f32
    }
}

/// What takes a print, by how it loses it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Soft {
    Snow,
    Sand,
    DampSand,
    Mud,
    /// Earth, moss, ash.
    Earth,
    /// Leaves, grass: pressed, up again.
    Grown,
    /// A dried one, of salt or mud.
    Crust,
}
/// How long a print lasts on it, hours, where the wind blows so on the mean, m/s, 10 m up: till a wind comes that moves what it is of, which then fills it within the hour
/// (docs/rust-plan/26-tracks.md, "The wind's part"). With no air over it, for ever. Of the weather, once there is any: rain and snowfall go here.
pub fn lasts(on: Soft, wind: f64, airless: bool) -> f32 {
    if airless {
        return f32::INFINITY;
    }
    // (From how strong a wind it moves, m/s; how long it lasts else.)
    let (moves, else_) = match on {
        Soft::Snow => (7.5, 480.0),
        Soft::Sand => (6.5, 720.0),
        Soft::DampSand => (f64::INFINITY, 36.0),
        Soft::Mud => (f64::INFINITY, 240.0),
        Soft::Earth => (f64::INFINITY, 96.0),
        Soft::Grown => (f64::INFINITY, 18.0),
        Soft::Crust => (f64::INFINITY, 480.0),
    };
    let blows = if wind > 0.01 { exp(-0.785 * (moves / wind).powi(2)) } else { 0.0 };
    (1.0 / (blows + 1.0 / else_)) as f32
}

/// So many are kept on a world, the oldest let go: some six km of walking.
pub const MOST: usize = 8_192;
/// Two prints of a boot nearer than this, m, one right after the other: the same foot not lifted.
const SAME: f64 = 0.03;
/// The jumper set down so near where it lay before, m, however long ago: the later takes the first's place (it is parked by a gate at each visit); within so long, s, it only bounced.
const LAIN: f64 = 0.5;
const BOUNCED: f64 = 60.0;

/// A world's tracks, the oldest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Tracks {
    each: VecDeque<Track>,
    /// How many were ever left: who reads them asks for those since.
    left: u64,
}
impl Tracks {
    /// One left on a world so large, m. Whether it is a new one.
    pub fn leave(&mut self, m: Track, radius: f64) -> bool {
        let near = |k: &Track, far: f64| k.what == m.what && off(k.way, m.way) * radius < far;
        if m.what.boot() {
            if self.each.iter().rev().take(4).any(|k| near(k, SAME)) {
                return false;
            }
        } else if let Some(was) = self.each.iter().rposition(|k| near(k, LAIN)) {
            if self.each.get(was).is_some_and(|k| (m.at - k.at).abs() < BOUNCED) {
                return false;
            }
            self.each.remove(was);
        }
        if self.each.len() == MOST {
            self.each.pop_front();
        }
        self.each.push_back(m);
        self.left += 1;
        true
    }
    pub fn len(&self) -> usize {
        self.each.len()
    }
    pub fn is_empty(&self) -> bool {
        self.each.is_empty()
    }
    /// How many were ever left on it.
    pub fn left(&self) -> u64 {
        self.left
    }
    /// Those left since it had so many, the oldest first.
    pub fn since(&self, had: u64) -> impl Iterator<Item = &Track> {
        let new = (self.left.saturating_sub(had) as usize).min(self.each.len());
        self.each.range(self.each.len() - new..)
    }
    /// Those within `reach` m of a place, the latest first.
    pub fn near(&self, way: V3, reach: f64, radius: f64) -> impl Iterator<Item = &Track> {
        let most = reach / radius;
        self.each.iter().rev().filter(move |m| off(m.way, way) <= most)
    }

    /// As a file holds them: a word, how many, then each in `EACH` bytes.
    pub fn written(&self) -> Vec<u8> {
        let mut to = Vec::with_capacity(HEAD.len() + 4 + EACH * self.each.len());
        to.extend_from_slice(HEAD);
        to.extend_from_slice(&(self.each.len() as u32).to_le_bytes());
        for m in &self.each {
            for v in on_square(m.way) {
                to.extend_from_slice(&((v * FINE).round() as u64).to_le_bytes()[..6]);
            }
            let [east, north] = beside(m.way).map(|a| (0..3).map(|k| a[k] * f64::from(m.to[k])).sum::<f64>());
            to.push((atan2(east, north) / TAU * 256.0).round().rem_euclid(256.0) as u8);
            let hard = if let What::Hull(craft) = m.what { HARD as u8 + craft.number() as u8 } else { (m.press * HARD).round() as u8 };
            to.push(m.what.number() | (hard.min(63) << 2));
            to.extend_from_slice(&(m.at.clamp(0.0, f64::from(u32::MAX)) as u32).to_le_bytes());
            to.push(if m.lasts.is_finite() { (1.0 + 16.0 * (4.0 * m.lasts).log2()).clamp(1.0, 255.0) as u8 } else { 0 });
        }
        to
    }
    /// Read back; none: not such a file, or one cut short.
    pub fn read(from: &[u8]) -> Option<Tracks> {
        let rest = from.strip_prefix(HEAD)?;
        let (many, rest) = rest.split_first_chunk::<4>()?;
        let many = u32::from_le_bytes(*many) as usize;
        if many > MOST || rest.len() != many * EACH {
            return None;
        }
        let one = |b: &[u8]| -> Option<Track> {
            let place = |k: usize| {
                let mut v = [0u8; 8];
                v[..6].copy_from_slice(b.get(6 * k..6 * k + 6)?);
                Some(u64::from_le_bytes(v) as f64 / FINE)
            };
            let way = off_square([place(0)?, place(1)?]);
            let ([east, north], a) = (beside(way), f64::from(*b.get(12)?) / 256.0 * TAU);
            let (of, lasts) = (*b.get(13)?, *b.get(18)?);
            Some(Track {
                way,
                to: [0, 1, 2].map(|k| (sin(a) * east[k] + cos(a) * north[k]) as f32),
                what: match of & 3 {
                    0 => What::Left,
                    1 => What::Right,
                    2 => What::Hull(*CRAFTS.get(usize::from((of >> 2).checked_sub(HARD as u8)?))?),
                    _ => return None,
                },
                press: if of & 3 == 2 { 1.0 } else { f32::from(of >> 2) / HARD },
                at: f64::from(u32::from_le_bytes(*b.get(14..)?.first_chunk()?)),
                lasts: if lasts == 0 { f32::INFINITY } else { ((f32::from(lasts) - 1.0) / 16.0).exp2() / 4.0 },
            })
        };
        let each: Option<VecDeque<Track>> = rest.chunks_exact(EACH).map(one).collect();
        Some(Tracks { each: each?, left: many as u64 })
    }
}
/// So many worlds' are kept, the one longest not walked on let go.
pub const WORLDS: usize = 16;
/// Each world's, by what names it (`K`), the last walked on last.
#[derive(Debug)]
pub struct Worlds<K>(Vec<(K, Tracks)>);
impl<K> Default for Worlds<K> {
    fn default() -> Worlds<K> {
        Worlds(Vec::new())
    }
}
impl<K: PartialEq> Worlds<K> {
    pub fn on(&self, world: &K) -> Option<&Tracks> {
        self.0.iter().find(|w| w.0 == *world).map(|w| &w.1)
    }
    /// That world's, to be added to.
    pub fn of(&mut self, world: K) -> &mut Tracks {
        let at = self.0.iter().position(|w| w.0 == world);
        // (The last already, but where one has just come: nothing is moved.)
        let one = match at {
            Some(k) if k + 1 == self.0.len() => None,
            Some(k) => Some(self.0.remove(k)),
            None => Some((world, Tracks::default())),
        };
        if let Some(one) = one {
            if self.0.len() == WORLDS {
                self.0.remove(0);
            }
            self.0.push(one);
        }
        let last = self.0.len() - 1;
        &mut self.0[last].1
    }
}
const HEAD: &[u8] = b"tracks 2\n";
/// Bytes one takes: its place (12: 0.05 mm on an Earth), its way (1: a degree and a half), what and how hard (1), when (4, s), how long it lasts (1, by sixteenths of a doubling).
const EACH: usize = 19;
const FINE: f64 = (1u64 << 48) as f64 - 1.0;

/// A way from the planet's middle on a square, 0 to 1 each way: an octahedron unfolded.
fn on_square([x, y, z]: V3) -> [f64; 2] {
    let by = x.abs() + y.abs() + z.abs();
    let (x, z) = (x / by, z / by);
    let [u, v] = if y >= 0.0 { [x, z] } else { [(1.0 - z.abs()) * 1f64.copysign(x), (1.0 - x.abs()) * 1f64.copysign(z)] };
    [0.5 + 0.5 * u, 0.5 + 0.5 * v]
}
fn off_square(at: [f64; 2]) -> V3 {
    let [u, v] = at.map(|v| 2.0 * v - 1.0);
    let y = 1.0 - u.abs() - v.abs();
    let (x, z) = if y >= 0.0 { (u, v) } else { ((1.0 - v.abs()) * 1f64.copysign(u), (1.0 - u.abs()) * 1f64.copysign(v)) };
    let long = length([x, y, z]);
    [x / long, y / long, z / long]
}
/// Two ways along the ground there, square to each other.
fn beside(way: V3) -> [V3; 2] {
    let from = if way[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] };
    let across = cross3(from, way);
    let long = length(across);
    let east = across.map(|v| v / long);
    [east, cross3(way, east)]
}
fn cross3(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}

/// The corner two ways make at the planet's middle, radians. By the chord: right for places a millimetre apart, where their cosine is 1.
fn off(a: V3, b: V3) -> f64 {
    let chord = length([a[0] - b[0], a[1] - b[1], a[2] - b[2]]);
    if chord < 1e-3 { chord } else { acos((1.0 - 0.5 * chord * chord).clamp(-1.0, 1.0)) }
}

#[cfg(test)]
mod tests {
    use super::*;

    const R: f64 = 6.4e6;
    fn at(x: f64, k: f64) -> Track {
        let a = x / R;
        Track { way: [base::sums::sin(a), base::sums::cos(a), 0.0], to: [1.0, 0.0, 0.0], what: if k % 2.0 == 0.0 { What::Left } else { What::Right }, press: 1.0, at: 1.8e9 + k, lasts: 40.0 }
    }

    /// Walked a long way, the latest are kept; those near a place are found; one not lifted is told once.
    #[test]
    fn a_walk_is_kept_and_its_oldest_let_go() {
        let mut m = Tracks::default();
        for k in 0..MOST + 1000 {
            assert!(m.leave(at(0.7 * k as f64, k as f64), R));
        }
        assert_eq!((m.len(), m.left()), (MOST, (MOST + 1000) as u64));
        let end = 0.7 * (MOST + 999) as f64;
        let near = m.near(at(end, 0.0).way, 7.0, R).count();
        assert!((10..=11).contains(&near), "{near}");
        assert_eq!(m.near(at(0.0, 0.0).way, 50.0, R).count(), 0, "its beginning is gone");
        assert!(!m.leave(at(end + 0.01, (MOST + 999) as f64), R), "the same foot, not lifted");
        assert_eq!(m.since(m.left() - 3).count(), 3);
    }

    /// The jumper parked where it lay a week before leaves one mark, the later; bounced as it lands, the first; set down a metre off, two.
    #[test]
    fn the_jumper_parked_again_leaves_one_mark() {
        let hull = |x: f64, k: f64| Track { what: What::Hull(Craft::Jumper), ..at(x, k) };
        let mut m = Tracks::default();
        assert!(m.leave(hull(0.0, 0.0), R));
        (0..20).for_each(|k| {
            m.leave(at(5.0 + f64::from(k), f64::from(k)), R);
        });
        assert!(!m.leave(hull(0.3, 2.0), R));
        assert!(m.leave(hull(0.3, 604_800.0), R) && m.len() == 21);
        assert_eq!(m.since(m.left() - 1).map(|k| k.at).collect::<Vec<_>>(), [1.8e9 + 604_800.0]);
        assert!(m.leave(hull(1.3, 604_801.0), R) && m.len() == 22);
    }

    /// By the wind: a print in dry sand lasts some 40 hours where it blows 3 m/s, 8 at 4, 2 or 3 at 6; in snow some 16 at 4 (the plan's own sums); in mud half of it is left
    /// after a week; none goes with no air, nor by a clock set back.
    #[test]
    fn a_print_goes_with_the_wind() {
        let hours = [(Soft::Sand, 3.0), (Soft::Sand, 4.0), (Soft::Sand, 6.0), (Soft::Snow, 4.0)].map(|(on, wind)| lasts(on, wind, false));
        for (h, [least, most]) in hours.iter().zip([[34.0, 42.0], [7.0, 9.0], [2.0, 3.0], [13.0, 17.0]]) {
            assert!((least..most).contains(h), "{hours:?}");
        }
        assert!(lasts(Soft::Sand, 0.0, false) > 24.0 * 29.0 && lasts(Soft::Snow, 9.0, true) == f32::INFINITY);
        let after = |lasts: f32, hours: f64| Track { lasts, ..at(0.0, 0.0) }.left(1.8e9 + hours * 3600.0 / EARTH_PACE);
        assert!((0.4..0.6).contains(&after(lasts(Soft::Mud, 6.0, false), 24.0 * 7.0)));
        assert_eq!((after(f32::INFINITY, 1e7), after(5.0, -30.0), after(5.0, 0.0)), (1.0, 1.0, 1.0));
    }

    /// Each world has its own; past sixteen, the one longest not walked on is let go.
    #[test]
    fn each_world_keeps_its_own() {
        let mut w = Worlds::default();
        for k in 0..WORLDS as u32 {
            w.of(k).leave(at(f64::from(k), 0.0), R);
        }
        w.of(0).leave(at(1.0, 0.0), R);
        w.of(99).leave(at(1.0, 0.0), R);
        let many = |k: u32| w.on(&k).map(Tracks::len);
        assert_eq!((many(0), many(1), many(2), many(99)), (Some(2), None, Some(1), Some(1)));
    }

    /// Written and read back, each is where it was within a tenth of a millimetre, at the same second, points the same way within a degree, lasts as long within a twentieth; a file cut short, or of another kind, is none.
    #[test]
    fn they_are_read_back_as_they_were() {
        let mut m = Tracks::default();
        (0..300).for_each(|k| {
            m.leave(at(0.7 * f64::from(k), f64::from(k)), R);
        });
        m.leave(Track { what: What::Hull(Craft::Jumper), lasts: f32::INFINITY, ..at(5.0, 0.0) }, R);
        m.leave(Track { what: What::Hull(Craft::Teltak), ..at(5.0, 0.0) }, R);
        // (On the octahedron's other half, near its folds and its corners.)
        for (k, [x, y, z]) in [[0.3, -0.9, 0.1], [-0.5, -0.01, 0.8], [0.0, -1.0, 0.0], [-0.7, 0.001, -0.7]].into_iter().enumerate() {
            let long = length([x, y, z]);
            let way = [x / long, y / long, z / long];
            m.leave(Track { way, to: beside(way)[k % 2].map(|v| v as f32), ..at(0.0, k as f64) }, R);
        }
        let w = m.written();
        assert_eq!(w.len(), HEAD.len() + 4 + 306 * EACH);
        let back = Tracks::read(&w).expect("a file of them");
        assert_eq!(back.len(), 306);
        for (a, b) in back.each.iter().zip(&m.each) {
            let along: f32 = (0..3).map(|k| a.to[k] * b.to[k]).sum();
            assert!(off(a.way, b.way) * R < 1e-4 && a.what == b.what && (a.at - b.at).abs() < 1.0 && along > 0.9998, "{a:?} for {b:?}");
            assert!((a.press - b.press).abs() < 0.02 && (a.lasts == b.lasts || (a.lasts / b.lasts - 1.0).abs() < 0.05), "{a:?} for {b:?}");
        }
        assert!(Tracks::read(&w[..w.len() - 1]).is_none() && Tracks::read(b"else").is_none() && Tracks::read(&[]).is_none());
    }
}

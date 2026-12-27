//! What crosses the ground leaves its track on it, kept by its place on the planet (docs/rust-plan/26-tracks.md): a boot's print, where the jumper lay. What one
//! looks like on each ground, and how deep, is the ground's to say as it is painted; here is where each is, which way it points,
//! how hard it was pressed and when.
use std::collections::VecDeque;

use base::sums::{acos, length};

type V3 = [f64; 3];

/// What left it. By its number on the card and in a file: never moved, added to at the end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum What {
    Left = 0,
    Right = 1,
    /// The jumper's belly, set down.
    Hull = 2,
}
impl What {
    const ALL: [What; 3] = [What::Left, What::Right, What::Hull];
    /// How far from its middle it reaches at the most, m, what it throws up round it with it.
    pub fn reach(self) -> f64 {
        match self {
            What::Left | What::Right => 0.24,
            What::Hull => 4.0,
        }
    }
    pub fn boot(self) -> bool {
        matches!(self, What::Left | What::Right)
    }
}

/// One: where its middle is and which way its front points, level there, both from the planet's middle and one long; how hard it was pressed (a man
/// walking: 1); when, s of the worlds' clock.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Track {
    pub way: V3,
    pub to: [f32; 3],
    pub what: What,
    pub press: f32,
    pub at: f64,
}

/// So many are kept on a world, the oldest let go: some twelve km of walking.
pub const MOST: usize = 16_384;
/// Two of a kind nearer than this, m, one right after the other: the same foot not lifted, the same jumper not moved. The later takes the first's place.
const SAME: [f64; 2] = [0.03, 0.25];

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
        let same = |k: &Track| k.what == m.what && off(k.way, m.way) * radius < SAME[usize::from(!m.what.boot())];
        if self.each.iter().rev().take(4).any(same) {
            return false;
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
            m.way.iter().for_each(|v| to.extend_from_slice(&v.to_le_bytes()));
            m.to.iter().chain([&m.press]).for_each(|v| to.extend_from_slice(&v.to_le_bytes()));
            to.extend_from_slice(&((m.at * 1000.0).max(0.0) as u64).to_le_bytes()[..MS]);
            to.push(m.what as u8);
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
            let long = |k: usize| Some(f64::from_le_bytes(*b.get(8 * k..)?.first_chunk()?));
            let short = |k: usize| Some(f32::from_le_bytes(*b.get(24 + 4 * k..)?.first_chunk()?));
            let mut ms = [0u8; 8];
            ms[..MS].copy_from_slice(b.get(40..40 + MS)?);
            let m = Track {
                way: [long(0)?, long(1)?, long(2)?],
                to: [short(0)?, short(1)?, short(2)?],
                press: short(3)?,
                at: u64::from_le_bytes(ms) as f64 / 1000.0,
                what: *What::ALL.get(usize::from(*b.last()?))?,
            };
            (m.way.iter().all(|v| v.is_finite()) && m.to.iter().chain([&m.press]).all(|v| v.is_finite())).then_some(m)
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
const HEAD: &[u8] = b"tracks 1\n";
/// Bytes one takes: its place (24), its way and its press (16), when (6, ms), what (1).
const EACH: usize = 47;
const MS: usize = 6;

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
        Track { way: [base::sums::sin(a), base::sums::cos(a), 0.0], to: [1.0, 0.0, 0.0], what: if k % 2.0 == 0.0 { What::Left } else { What::Right }, press: 1.0, at: 1.8e9 + k }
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

    /// Written and read back, each is where it was within a tenth of a millimetre, at the same moment; a file cut short, or of another kind, is none.
    #[test]
    fn they_are_read_back_as_they_were() {
        let mut m = Tracks::default();
        (0..300).for_each(|k| {
            m.leave(at(0.7 * f64::from(k), f64::from(k)), R);
        });
        m.leave(Track { what: What::Hull, ..at(5.0, 0.0) }, R);
        let w = m.written();
        assert_eq!(w.len(), HEAD.len() + 4 + 301 * EACH);
        let back = Tracks::read(&w).expect("a file of them");
        assert_eq!(back.len(), 301);
        assert!(back.each.iter().zip(&m.each).all(|(a, b)| a.way == b.way && a.what == b.what && (a.at - b.at).abs() < 0.002));
        assert!(Tracks::read(&w[..w.len() - 1]).is_none() && Tracks::read(b"else").is_none() && Tracks::read(&[]).is_none());
    }
}

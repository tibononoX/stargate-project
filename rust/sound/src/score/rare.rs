//! When and where the land's rare sounds happen (`crate::rare`): one every few minutes, never two close together, each on a cover that has it, near as its kind
//! is near, at a tree where it is a tree's.
use base::glam::Vec3;
use base::stream::Stream;

use super::{Hearing, How, named};
use crate::beds::{Of, Ring, Water};
use crate::covers::COVERS;
use crate::foley::Ground;
use crate::life::{Class, Moment};
use crate::made::Gen;
use crate::place::{Around, Trees};
use crate::rare::{Event, OF_COVERS, Rare, layer, nature};

/// s between two at the least, and so much more in the mean by chance; none may happen where one was looked for: looked for again after so long.
const LEAST: f64 = 60.0;
const MORE: f64 = 160.0;
const AGAIN: f64 = 15.0;
/// How far off a place is looked for, m; so many looked at.
const FROM: (f64, f64) = (3.0, 900.0);
const LOOKS: usize = 12;

#[derive(Clone, Debug)]
pub(super) struct Seldom {
    /// When one may next happen, s: none until the land is known.
    next: Option<f64>,
    stream: Stream,
}
impl Default for Seldom {
    fn default() -> Seldom {
        Seldom { next: None, stream: Stream::new(41, 5) }
    }
}
impl Seldom {
    /// Another world.
    pub(super) fn world(&mut self, seed: u32) {
        *self = Seldom { next: None, stream: Stream::new(seed, 5) };
    }
}
/// Whether it may happen in water; m from a river's edge at which something slides into it.
fn of_water(e: Event) -> bool {
    matches!(e, Event::IceCrack | Event::IceGroan | Event::Bubble | Event::Plunge | Event::Wings)
}
const EDGE: f32 = 12.0;
/// Whether it is a tree's own.
fn of_tree(e: Event) -> bool {
    matches!(e, Event::Branch | Event::Cone | Event::TrunkCrack | Event::TrunkGroan | Event::SnowSlide)
}
impl Hearing {
    /// Asked as the land is, twice a second.
    pub(super) fn happens(&mut self, r: &Ring, around: &dyn Around, m: &Moment) {
        if !self.own.songs || self.air.under_water {
            return;
        }
        let now = self.now;
        let much = if let Of::Cover(c) = r.here.of { f64::from(OF_COVERS[usize::from(c) % OF_COVERS.len()].0) } else { 1.0 };
        let wait = |s: &mut Stream| now + LEAST.max(LEAST / much) + MORE / much * -(1.0 - s.share()).max(1e-6).ln();
        let Some(next) = self.seldom.next else {
            // (Where one has just come: the first one sooner.)
            self.seldom.next = Some(wait(&mut self.seldom.stream) - 0.4 * LEAST);
            return;
        };
        if now < next {
            return;
        }
        let found = (0..LOOKS).find_map(|_| self.one(r, around, m));
        self.seldom.next = Some(if found.is_some() { wait(&mut self.seldom.stream) } else { now + AGAIN });
        let Some((e, at)) = found else { return };
        let seed = self.seldom.stream.whole();
        let row = named(nature(e).name);
        self.start(row, Some(self.here + at), 0.0, Gen::Rare(Rare::new(e, seed)), How { layer: layer(e), ..How::of(row, false) });
    }
    /// A place drawn round the ear, and one of what its cover has that may happen there now, so far off.
    fn one(&mut self, r: &Ring, around: &dyn Around, m: &Moment) -> Option<(Event, Vec3)> {
        let s = &mut self.seldom.stream;
        let (a, d) = (s.share() as f32 * std::f32::consts::TAU, (FROM.0 * (FROM.1 / FROM.0).powf(s.share())) as f32);
        let pick = s.share() as f32;
        let (east, north) = (a.sin() * d, a.cos() * d);
        let p = r.nearest(east, north);
        let Of::Cover(c) = p.of else { return None };
        if p.water == Water::Sea {
            return None;
        }
        // (Where life is of no Earth's kind, no wings beat, and what stands there is no tree.)
        let earthly = self.living.earthly();
        let (life, calm) = (earthly && self.living.richness > 0.0, self.fright.calm(Class::Bird) >= 1.0);
        let river = matches!(p.water, Water::River(_));
        let (inside, beside) = (p.water == Water::Lake || river && p.away <= 0.0, p.water == Water::Lake || river && p.away < EDGE);
        let muddy = COVERS[usize::from(c) % COVERS.len()].ground == Ground::Mud;
        let its = OF_COVERS[usize::from(c) % OF_COVERS.len()].1;
        let may = |e: Event| {
            let n = nature(e);
            let there = if e == Event::Plunge { beside || muddy } else { !inside || of_water(e) };
            there && (earthly || !of_tree(e) && e != Event::Pod) && (n.far[0]..=n.far[1]).contains(&d) && n.may(m, life && calm)
        };
        let all: f32 = its.iter().filter(|(e, _)| may(*e)).map(|(_, share)| share).sum();
        let mut left = pick * all;
        let e = its.iter().filter(|(e, _)| may(*e)).find(|(_, share)| {
            left -= share;
            left <= 0.0
        })?;
        let ground = around.ground(east, north).unwrap_or(-1.7);
        let at = match around.tree([east, north], 15.0) {
            Trees::Tree(foot, high) if of_tree(e.0) => foot + Vec3::Y * (0.4 * high).min(12.0),
            Trees::None | Trees::Later if of_tree(e.0) => return None,
            _ => Vec3::new(east, ground + 0.2, north),
        };
        // (The tree may stand nearer than where it was looked for, or farther.)
        let far = nature(e.0).far;
        (0.9 * far[0]..=1.1 * far[1]).contains(&at.length()).then_some((e.0, at))
    }
}

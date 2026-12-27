//! What a loud sound does to those who live there, and a jumper that comes low over them: they fall silent, the more the louder it is, and come back by and by, the insects first, the birds after a
//! minute or more. And what each of a kind has of its hour, its season and its weather (`life::activity`), times that.
use base::glam::Vec3;

use super::{Hearing, How, named};
use crate::layers::Layer;
use crate::life::{self, Active, Class, Moment};
use crate::made::Gen;
use crate::place::Around;
use crate::rare::{Event, Rare, nature};

/// dB SPL at the ear from which a sound startles, and at which it silences all.
const LOUD: (f32, f32) = (88.0, 100.0);
/// How much of them it silences from which a song that is being sung is cut.
const CUTS: f32 = 0.6;
/// A jumper as it goes by: m from it at which it frightens as the loudest sound does, and no more. A thing so great overhead frightens more than it is heard. It goes
/// once it is so many m from where it was half a second before: one that stands there, its engine running, is got used to.
const OVERHEAD: (f32, f32) = (12.0, 80.0);
const GOES: f64 = 0.3;
/// m from it within which birds leave their places.
const FLEES: f32 = 35.0;
/// Those that fly off are heard so near the ear, m, and so many at once.
const WINGS: (f32, usize) = (50.0, 2);
/// Insects, frogs, birds, far beasts: s each stays as silent as the loudest made it, then s from none of them to all.
const TAKES: [(f64, f32); 4] = [(8.0, 30.0), (15.0, 45.0), (25.0, 90.0), (60.0, 120.0)];
fn of(class: Class) -> Option<usize> {
    match class {
        Class::Insect => Some(0),
        Class::Frog => Some(1),
        Class::Bird | Class::Alien => Some(2),
        Class::Beast => Some(3),
        // (A sigh of the ground's, no life.)
        Class::Still => None,
    }
}
/// How much of each is silenced, 0 to 1, and until when it stays so, s.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Fright {
    gone: [(f32, f64); 4],
    jumper: Option<Passes>,
}
/// A jumper with its power up: where it is on the planet, and was at the last look at the land; whether one is in it or flies it from outside; when it was told.
#[derive(Clone, Copy, Debug)]
struct Passes {
    at: [f64; 3],
    was: [f64; 3],
    own: bool,
    now: f64,
}
impl Fright {
    /// `dt` s on: how loud the loudest is at the ear now, dB.
    fn on(&mut self, loud: f32, now: f64, dt: f32) -> f32 {
        let much = ((loud - LOUD.0) / (LOUD.1 - LOUD.0)).clamp(0.0, 1.0);
        for ((gone, until), (stays, back)) in self.gone.iter_mut().zip(TAKES) {
            if now > *until {
                *gone = (*gone - dt / back).max(0.0);
            }
            // (A lesser bang after a great one leaves them as silent as they are, and does not call them back.)
            if much > 0.0 {
                (*gone, *until) = (gone.max(much), until.max(now + stays * f64::from(much)));
            }
        }
        much
    }
    /// How much of a class is heard, 0 to 1.
    pub(super) fn calm(&self, class: Class) -> f32 {
        of(class).map_or(1.0, |k| 1.0 - self.gone[k].0)
    }
    /// How much of a kind calls now: by its hour, its season, its weather, and what startled it.
    pub(super) fn lives(&self, class: Class, active: Active, m: &Moment) -> f32 {
        life::activity(class, active, m) * self.calm(class)
    }
}
impl Hearing {
    /// Those of the birds' songs that `which` picks cut short.
    pub(super) fn birds_stop(&mut self, which: impl Fn(Option<Vec3>) -> bool) {
        let singing: Vec<_> = self.slots.iter().filter(|s| s.how.layer == Layer::Birds && which(s.at)).map(|s| super::Ticket(s.ticket)).collect();
        singing.into_iter().for_each(|t| self.stop(t));
    }
    /// Heard once a beat: the loudest of the gate's, the jumper's and the weather's, as they are outside, whatever wall is round the ear.
    pub(super) fn startles(&mut self, dt: f32) {
        let strange = |l: Layer| matches!(l, Layer::Gate | Layer::Jumper | Layer::Weather);
        let loud = self.slots.iter().filter(|s| s.playing.is_some() && s.how.with.is_none() && strange(s.how.layer)).map(|s| s.heard).fold(f32::MIN, f32::max);
        self.frightens(loud + self.shut.out().0, dt);
    }
    fn frightens(&mut self, loud: f32, dt: f32) {
        if self.fright.on(loud, self.now, dt) > CUTS {
            self.birds_stop(|_| true);
        }
    }
    /// A jumper with its power up is there now; `own`: who hears is in it, or flies it seen from outside.
    pub(crate) fn jumper_by(&mut self, at: [f64; 3], own: bool) {
        let was = self.fright.jumper.map_or(at, |p| p.was);
        self.fright.jumper = Some(Passes { at, was, own, now: self.now });
    }
    /// Asked as the land is, twice a second: where a jumper goes by, how far round it birds leave; all who live there frightened by how near it comes, to the
    /// ear, or, one's own, to the ground under it.
    pub(super) fn passes(&mut self, around: &dyn Around) -> Option<(Vec3, f32)> {
        let p = self.fright.jumper.take().filter(|p| self.now - p.now < 1.0)?;
        self.fright.jumper = Some(Passes { was: p.at, ..p });
        let moved = p.at.iter().zip(p.was).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt();
        if moved < GOES {
            return None;
        }
        let off = self.frame?.local(p.at) - self.here;
        let far = if p.own { around.ground(off.x, off.z).map_or(f32::INFINITY, |g| off.y - g) } else { off.length() };
        let much = 1.0 - (far.max(OVERHEAD.0) / OVERHEAD.0).ln() / (OVERHEAD.1 / OVERHEAD.0).ln();
        if much > 0.0 {
            self.frightens(LOUD.0 + (LOUD.1 - LOUD.0) * much, 0.0);
        }
        Some((self.here + off, FLEES))
    }
    /// Birds left where they sat: their songs cut, their wings heard.
    pub(super) fn fly_off(&mut self, from: &[Vec3]) {
        if from.is_empty() {
            return;
        }
        self.birds_stop(|at| at.is_some_and(|at| from.contains(&at)));
        let (row, here) = (named(nature(Event::Wings).name), self.here);
        for at in from.iter().filter(|at| at.distance(here) < WINGS.0).take(WINGS.1) {
            let seed = self.stream.whole();
            self.start(row, Some(*at), 0.0, Gen::Rare(Rare::new(Event::Wings, seed)), How { layer: Layer::Birds, ..How::of(row, false) });
        }
    }
}

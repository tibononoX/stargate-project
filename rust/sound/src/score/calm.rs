//! What a loud sound does to those who live there: they fall silent, the more the louder it is, and come back by and by, the insects first, the birds after a
//! minute or more. And what each of a kind has of its hour, its season and its weather (`life::activity`), times that.
use base::glam::Vec3;

use super::{Hearing, SHUT_OUT};
use crate::layers::Layer;
use crate::life::{self, Active, Class, Moment};

/// dB SPL at the ear from which a sound startles, and at which it silences all.
const LOUD: (f32, f32) = (88.0, 100.0);
/// How much of them it silences from which a song that is being sung is cut.
const CUTS: f32 = 0.6;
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
pub(super) struct Fright([(f32, f64); 4]);
impl Fright {
    /// `dt` s on: how loud the loudest is at the ear now, dB.
    fn on(&mut self, loud: f32, now: f64, dt: f32) -> f32 {
        let much = ((loud - LOUD.0) / (LOUD.1 - LOUD.0)).clamp(0.0, 1.0);
        for ((gone, until), (stays, back)) in self.0.iter_mut().zip(TAKES) {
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
        of(class).map_or(1.0, |k| 1.0 - self.0[k].0)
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
        if self.fright.on(loud + SHUT_OUT * self.shut, self.now, dt) > CUTS {
            self.birds_stop(|_| true);
        }
    }
}

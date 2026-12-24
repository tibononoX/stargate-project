//! What a loud sound does to those who live there: they fall silent, and come back by and by, the insects first, the birds after a minute or more. And what each
//! of a kind has of its hour, its season and its weather (`life::activity`), times that.
use base::glam::Vec3;

use super::Hearing;
use crate::layers::Layer;
use crate::life::{self, Active, Class, Moment};

/// dB SPL at the ear from which a sound startles, and at which it does so whole.
const LOUD: (f32, f32) = (88.0, 100.0);
/// s the birds are silent after the loudest.
const SILENT: f64 = 25.0;
/// s each is silent after the loudest, then s until all of them are back.
fn takes(class: Class) -> Option<(f64, f64)> {
    match class {
        Class::Insect => Some((8.0, 30.0)),
        Class::Frog => Some((15.0, 45.0)),
        Class::Bird | Class::Alien => Some((SILENT, 90.0)),
        Class::Beast => Some((60.0, 120.0)),
        // (A sigh of the ground's, no life.)
        Class::Still => None,
    }
}
/// When they were last startled, s, and how much, 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Fright(Option<(f64, f32)>);
impl Fright {
    /// How much of a class is heard `now`, 0 to 1.
    fn calm(self, class: Class, now: f64) -> f32 {
        let Some(((from, much), (silent, back))) = self.0.zip(takes(class)) else { return 1.0 };
        let much = f64::from(much);
        (((now - from - silent * much) / (back * (0.3 + 0.7 * much))).clamp(0.0, 1.0)) as f32
    }
    /// How much of a kind calls now: by its hour, its season, its weather, and what startled it.
    pub(super) fn lives(self, class: Class, active: Active, m: &Moment, now: f64) -> f32 {
        life::activity(class, active, m) * self.calm(class, now)
    }
}
impl Hearing {
    pub(super) fn lives(&self, class: Class, active: Active, m: &Moment) -> f32 {
        self.fright.lives(class, active, m, self.now)
    }
    /// Those of the birds' songs that `which` picks cut short.
    pub(super) fn birds_stop(&mut self, which: impl Fn(Option<Vec3>) -> bool) {
        let singing: Vec<_> = self.slots.iter().filter(|s| s.how.layer == Layer::Birds && which(s.at)).map(|s| super::Ticket(s.ticket)).collect();
        singing.into_iter().for_each(|t| self.stop(t));
    }
    /// Heard once a beat: the loudest that is neither the land's own nor one's steps; those who were singing stop.
    pub(super) fn startles(&mut self) {
        let theirs = |l: Layer| !matches!(l, Layer::Gate | Layer::Jumper | Layer::Weather);
        let strange = self.slots.iter().filter(|s| s.playing.is_some() && s.how.with.is_none() && !theirs(s.how.layer));
        let loud = strange.map(|s| s.heard).fold(f32::MIN, f32::max);
        let much = ((loud - LOUD.0) / (LOUD.1 - LOUD.0)).clamp(0.0, 1.0);
        // (A lesser one leaves those silent who were.)
        let until = |from: f64, much: f32| from + SILENT * f64::from(much);
        if much <= 0.0 || self.fright.0.is_some_and(|(from, was)| until(from, was) > until(self.now, much)) {
            return;
        }
        let sang = self.fright.calm(Class::Bird, self.now) > 0.0;
        self.fright = Fright(Some((self.now, much)));
        if sang {
            self.birds_stop(|_| true);
        }
    }
}

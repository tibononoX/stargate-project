//! How it begins: silent while its world is being loaded, then heard little by little, the ear used to the place from the first; and all of it silenced where it is.
use super::Hearing;
use crate::dsp::smooth;
use crate::loudness::QUIET;
use crate::mixer::Order;

/// s: once its world is in, heard as it is after so long.
const COMES: f32 = 1.5;
/// s: no beat brings it on by more (the first one after a load comes long after the last).
const BEAT: f32 = 0.04;

#[derive(Clone, Copy, Debug)]
pub(super) struct Begun {
    /// Silenced where it is.
    silent: bool,
    /// s since its world was in.
    since: f32,
    /// How much of it the mixer was last told to let out, 0 to 1.
    pub(super) told: f32,
}
impl Default for Begun {
    fn default() -> Begun {
        Begun { silent: false, since: f32::INFINITY, told: 1.0 }
    }
}
impl Hearing {
    /// All of it silenced where it is, or going on from there: for what is heard while its world waits, which would else sound on as it was last told.
    pub fn silence(&mut self, on: bool) {
        self.begun.silent = on;
        self.comes_out();
    }
    /// Its world is being loaded: nothing is heard, and from the first beat after it comes little by little.
    pub fn waits(&mut self) {
        self.begun.since = 0.0;
        self.comes_out();
    }
    /// The ear gets used to what lasts; as its world is just in, at once. (Used to a quiet room's as it began, it heard all of it some 10 dB too loud for a second or two.)
    pub(super) fn gets_used(&mut self, dt: f32) {
        if self.begun.since >= COMES {
            return self.ear.hear(self.lasting, dt);
        }
        self.ear.used = self.lasting.max(QUIET);
        self.begun.since += dt.min(BEAT);
        self.comes_out();
    }
    fn comes_out(&mut self) {
        let by = if self.begun.silent { 0.0 } else { smooth(0.0, COMES, self.begun.since) };
        if by != self.begun.told && self.tx.push(Order::Out(by)).is_ok() {
            self.begun.told = by;
        }
    }
}

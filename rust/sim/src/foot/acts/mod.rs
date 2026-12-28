//! What he does over walking, running and crouching: each act a rule of its own, in the list below, tried one after the other every step of time once he has
//! been moved over the ground and before the ground takes him. An act says when it begins, what it makes of him as it goes, and when it is over, by what of
//! him it changes (`Acting`); one that is not on leaves him as he is. To add one: its rule in a file here, its line in `ACTS`.
mod jump;

use super::{Input, Mover};

/// What an act has to go by: him as he was, what is asked, whether something low is over him, the step of time, s.
pub(super) struct Now<'a> {
    pub m: &'a Mover,
    pub input: &'a Input,
    pub low: bool,
    pub dt: f64,
}
/// What of him an act changes, each as `Mover` has it.
#[derive(Clone, Copy)]
pub(super) struct Acting {
    pub vy: f64,
    pub grounded: bool,
    pub leap: bool,
    pub wish: f64,
    pub off: f64,
    pub wind: f64,
}
type Act = fn(&Now<'_>, Acting) -> Acting;
const ACTS: [Act; 1] = [jump::jumps];

/// Him with every act tried.
pub(super) fn acted(now: &Now<'_>) -> Acting {
    let m = now.m;
    let as_he_is = Acting { vy: m.vy, grounded: m.grounded, leap: m.leap, wish: m.wish, off: if m.grounded { 0.0 } else { m.off + now.dt }, wind: m.wind };
    ACTS.iter().fold(as_he_is, |a, act| act(now, a))
}

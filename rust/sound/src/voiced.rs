//! The families of voices a hearing may have over the code's, beside the wind's (`blown`): water (`flowing`, along its `banks`), what hides a sound (`hides`), the
//! night's callers (`nights`). Each voice is its numbers, by names that carry their units, each between what it may be: so a file holds it, a proposition's or one
//! chosen (`own.rs`). All of them are in the game (`Own::game`).
use crate::flowing::{self, Voice};
use crate::hides::{self, Veil};
use crate::nights;

/// A number of a voice's: its name, between what it may be, where it is kept (one, or two, the lowest first).
type Each<'a> = &'a mut dyn FnMut(&'static str, [f64; 2], &mut [f32]);
/// A family's voices: their names, their numbers.
pub trait Voiced: Copy + PartialEq + core::fmt::Debug + 'static {
    type Nature: Copy + PartialEq + core::fmt::Debug;
    const ALL: &'static [Self];
    fn name(self) -> &'static str;
    /// Its numbers as the code has them.
    fn nature(self) -> Self::Nature;
    fn each(n: &mut Self::Nature, each: Each);
}
/// A voice's numbers by name, as a file holds them.
pub fn numbers<V: Voiced>(mut n: V::Nature) -> Vec<(&'static str, Vec<f64>)> {
    let mut all = Vec::new();
    // (A single's decimal, not its tail as a double: 0.6, not 0.6000000238.)
    V::each(&mut n, &mut |name, _, at| all.push((name, at.iter().map(|v| v.to_string().parse().unwrap_or(f64::from(*v))).collect())));
    all
}
/// One of them another; none: no such number, or not one it may be.
pub fn with<V: Voiced>(mut n: V::Nature, name: &str, v: &[f64]) -> Option<V::Nature> {
    let mut had = false;
    V::each(&mut n, &mut |its, ends, at| {
        if its == name && at.len() == v.len() && v.iter().all(|x| (ends[0]..=ends[1]).contains(x)) && v.is_sorted() {
            at.iter_mut().zip(v).for_each(|(at, v)| *at = *v as f32);
            had = true;
        }
    });
    had.then_some(n)
}
/// A voice of a family as a hearing has it; none: today's sound.
pub fn of<V: Voiced>(all: &[Option<V::Nature>], v: V) -> Option<V::Nature> {
    V::ALL.iter().position(|o| *o == v).and_then(|k| all[k])
}
/// A family whole, as the code proposes it.
pub fn whole<V: Voiced, const N: usize>() -> [Option<V::Nature>; N] {
    std::array::from_fn(|k| V::ALL.get(k).map(|v| v.nature()))
}

const fn one(v: &mut f32) -> &mut [f32] {
    core::slice::from_mut(v)
}
impl Voiced for Voice {
    type Nature = flowing::Nature;
    const ALL: &'static [Voice] = &flowing::ALL;
    fn name(self) -> &'static str {
        match self {
            Voice::Brook => "running water",
            Voice::Lap => "lapping",
            Voice::Sand => "a sand beach",
            Voice::Shingle => "a shingle beach",
            Voice::Rocks => "a rocky shore",
        }
    }
    fn nature(self) -> flowing::Nature {
        flowing::nature(self)
    }
    fn each(n: &mut flowing::Nature, each: Each) {
        each("runs a second", [0.0, 60.0], one(&mut n.runs));
        each("lone bubbles a second", [0.0, 3000.0], one(&mut n.alone));
        each("bubbles mm", [0.1, 30.0], &mut n.size);
        each("ring longer", [0.1, 5.0], one(&mut n.rings));
        each("splashes a second", [0.0, 2000.0], one(&mut n.splashes));
        each("splash", [0.0, 5.0], one(&mut n.splash));
        each("rush", [0.0, 5.0], one(&mut n.rush));
        each("stones a second", [0.0, 5000.0], one(&mut n.stones));
        each("level", [0.0, 10.0], one(&mut n.k));
    }
}
impl Voiced for Veil {
    type Nature = hides::Nature;
    const ALL: &'static [Veil] = &hides::ALL;
    fn name(self) -> &'static str {
        match self {
            Veil::Woods => "woods",
            Veil::Things => "things",
        }
    }
    fn nature(self) -> hides::Nature {
        hides::nature(self)
    }
    fn each(n: &mut hides::Nature, each: Each) {
        each("loss", [0.0, 40.0], one(&mut n.loss));
        each("highs", [0.0, 60.0], one(&mut n.highs));
        each("most dB", [0.0, 60.0], one(&mut n.most));
    }
}
impl Voiced for nights::Voice {
    type Nature = nights::Nature;
    const ALL: &'static [nights::Voice] = &nights::ALL;
    fn name(self) -> &'static str {
        match self {
            nights::Voice::Cricket => "cricket",
            nights::Voice::BushCricket => "bush cricket",
            nights::Voice::Frog => "frog",
            nights::Voice::Owl => "owl",
            nights::Voice::Nightjar => "nightjar",
            nights::Voice::Cicada => "cicada",
            nights::Voice::Grasshopper => "grasshopper",
        }
    }
    fn nature(self) -> nights::Nature {
        nights::nature(self)
    }
    /// (A bird has none of the callers': it sings a phrase now and then from its perch.)
    fn each(n: &mut nights::Nature, each: Each) {
        if let Some(c) = &mut n.callers {
            each("near at once", [0.0, 9.0], one(&mut c.many));
            each("near m", [1.0, 60.0], &mut c.near);
            each("rests", [0.0, 0.95], one(&mut c.rests));
            each("uneven", [0.0, 1.0], one(&mut c.uneven));
            each("hushes m", [0.0, 30.0], one(&mut c.hushes));
            each("chorus down dB", [0.0, 40.0], one(&mut c.far));
        }
        each("pitch", [0.25, 4.0], one(&mut n.pitch));
        each("body", [0.0, 5.0], one(&mut n.body));
        each("level", [0.0, 10.0], one(&mut n.k));
    }
}

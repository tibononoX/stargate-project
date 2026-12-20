//! The keys' and the dome's lights on their way to what the look asks (today's `dhd/glDhd.ts` `DhdLights`): the card's own numbers, 32 bits each,
//! each step worked out in 64 from them as today's.
use super::super::layout::MAX_KEYS;
use super::super::look::{DhdButton, DomeLight};
use super::super::sign;

/// How long a light takes to come up and to go, and a key to go down and come back, ms.
const UP: f64 = 130.0;
const DOWN: f64 = 420.0;
const PRESS: f64 = 60.0;
const BACK: f64 = 170.0;
/// A key seen lit by someone else's press still goes down, for this long, ms.
const PRESSED: f64 = 130.0;

/// A place on it: a key, by its place in the layout, or the dome.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Key(usize),
    Dome,
}
/// All it shows (today's `DhdLook`, its light aside): each key in the layout's order, the dome, whether the dome is the next thing to press, the key
/// held down and the one the keyboard is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Look<'a> {
    pub keys: &'a [DhdButton],
    pub dome: DomeLight,
    pub dome_next: bool,
    pub down: Option<Spot>,
    pub over: Option<Spot>,
}

/// One of them a step nearer `to`, `ms` on: `up` and `down` how long its whole way takes; whether it moved.
fn go(at: &mut f32, to: bool, ms: f64, up: f64, down: f64) -> bool {
    let (from, to) = (f64::from(*at), if to { 1.0 } else { 0.0 });
    if from == to {
        return false;
    }
    let step = ms / (if to > from { up } else { down });
    *at = (if (to - from).abs() <= step { to } else { from + sign(to - from) * step }) as f32;
    true
}

/// The keys' and the dome's lights on their way to what the look asks: one kept as long as its DHD is, stepped once a beat.
#[derive(Clone, Debug, PartialEq)]
pub struct DhdLights {
    /// Four numbers a key: orange, blue, down, the keyboard on it.
    pub keys: [f32; MAX_KEYS * 4],
    /// Waiting, lit, the keyboard on it, next.
    pub dome: [f32; 4],
    /// When each key was seen to light.
    pressed: [f64; MAX_KEYS],
    /// The keys of the look before, if there was one.
    was: Option<Vec<DhdButton>>,
    at: f64,
}
impl Default for DhdLights {
    fn default() -> Self {
        DhdLights { keys: [0.0; MAX_KEYS * 4], dome: [0.0; 4], pressed: [f64::NEG_INFINITY; MAX_KEYS], was: None, at: -1.0 }
    }
}
impl DhdLights {
    /// Brings them on to `now` (ms); whether anything moved. The first time, each is there at once.
    pub fn step(&mut self, look: &Look, now: f64) -> bool {
        let ms = if self.at < 0.0 {
            f64::INFINITY
        } else {
            let since = now - self.at;
            if since > 0.0 { since } else { 0.0 }
        };
        self.at = now;
        let mut moved = false;
        // (Not the keys already lit when one comes.)
        let was = self.was.as_deref().filter(|w| w.len() == look.keys.len());
        for (i, (k, four)) in look.keys.iter().zip(self.keys.chunks_exact_mut(4)).enumerate() {
            if *k == DhdButton::Active && was.is_some_and(|w| w[i] != DhdButton::Active) {
                self.pressed[i] = now;
            }
            moved |= go(&mut four[0], *k == DhdButton::Active, ms, UP, DOWN);
            moved |= go(&mut four[1], *k == DhdButton::Next, ms, UP, UP);
            moved |= go(&mut four[2], look.down == Some(Spot::Key(i)) || now - self.pressed[i] < PRESSED, ms, PRESS, BACK);
            moved |= go(&mut four[3], look.over == Some(Spot::Key(i)), ms, PRESS, PRESS);
        }
        moved |= go(&mut self.dome[0], look.dome == DomeLight::Armed, ms, DOWN, DOWN);
        moved |= go(&mut self.dome[1], look.dome == DomeLight::Lit, ms, UP * 2.0, DOWN * 2.0);
        moved |= go(&mut self.dome[2], look.over == Some(Spot::Dome), ms, PRESS, PRESS);
        moved |= go(&mut self.dome[3], look.dome_next, ms, UP, UP);
        // (The room of the look before kept: nothing is asked of memory after the first.)
        let kept = self.was.get_or_insert_with(Vec::new);
        kept.clear();
        kept.extend_from_slice(look.keys);
        moved
    }
    /// Whether any of its lights shines (today's `GateWorld.shines`, its DHD's part).
    pub fn shine(&self) -> bool {
        self.keys.chunks_exact(4).any(|k| k[0] > 0.0 || k[1] > 0.0) || self.dome[0] > 0.0 || self.dome[1] > 0.0
    }
}

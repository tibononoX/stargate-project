//! Walked to a thing by the keys and the mouse, as one does: turned to the next place of the way (`way.rs`), forward held, faster where it is long and
//! open; the way laid anew at the squares' edge, once more when he is held up, and what holds him told if that is no better.
use std::task::Poll;

use winit::keyboard::KeyCode;

use super::goals::{code, eased, found, name, still};
use super::hand::Held;
use super::meets::Meets;
use super::things::{Acts, Thing};
use super::way::{End, Stop};
use super::{Drives, Input};
use crate::flown::Flown;

/// A place of the way is come to this near, m: with something close by, and in the open. So near its end he lets go of the key: he goes on a little.
const COME: [f64; 2] = [0.12, 0.45];
const ENDS: f64 = 0.15;
const SLOWS: f64 = 30.0;
const LATE: f64 = 0.05;
/// A turn is sharp when its cosine is under this (30 degrees).
const SHARP: f64 = 0.866;
/// Off the ground this long without a jump, s (a step down over an edge is less), he fell off the way: a new one from where he comes down; so many falls for one way.
const FELL: f64 = 0.55;
const FALLS: usize = 3;
/// Forward only while he looks this near his way, degrees: with something close by, and in the open. Faster over what is longer than this, m.
const AHEAD: [f64; 2] = [5.0, 25.0];
const LONG: f64 = 5.0;
/// Held up when he has not come so much nearer, m, in so long, s.
const GAINS: f64 = 1.0;
const GIVEN: f64 = 2.0;
/// A jump: its key held so long (let go of sooner, he rises less), given up after so long, s; so many of them for one way.
const JUMPS: [f64; 2] = [0.5, 1.5];
const MOST: usize = 4;
/// He looks a little down as he goes, degrees.
const LOOKS: f64 = -8.0;

pub struct Walk {
    thing: Thing,
    stops: Vec<Stop>,
    end: End,
    meets: Meets,
    /// The place he goes to; how far off it he was when he last gained on it, and when; how often a way was laid anew for his being held up.
    k: usize,
    gained: Option<(f64, f64)>,
    held_up: u32,
    /// In a jump: since when, whether he left the ground; each jump up something: how high, m.
    jumping: Option<(f64, bool)>,
    pub jumps: Vec<f64>,
    /// Off the ground without a jump since then; how often he fell so; down again from either, not yet standing still.
    falls: Option<f64>,
    fell: usize,
    lands: bool,
}
impl Walk {
    pub fn to(f: &mut Flown, thing: Thing) -> Result<Walk, String> {
        let (stops, end, meets) = found(f, thing)?;
        if let End::Nearest(off, at) = end {
            let to = Acts::of(f, thing).place().map_or([at[0], at[2]], |p| p.0);
            let by = meets.between(f, at, to).map_or(String::new(), |w| format!(", {w} between"));
            return Err(format!("no way to {}: {off:.1} m from it at the nearest{by}", name(thing)));
        }
        Ok(Walk { thing, stops, end, meets, k: 0, gained: None, held_up: 0, jumping: None, jumps: Vec::new(), falls: None, fell: 0, lands: false })
    }
    /// The way laid anew from where he is.
    fn anew(&mut self, f: &mut Flown, held_up: u32) -> Result<(), String> {
        let jumps = std::mem::take(&mut self.jumps);
        *self = Walk { held_up, jumps, fell: self.fell, ..Walk::to(f, self.thing)? };
        Ok(())
    }
    /// A frame of it.
    pub fn beat(&mut self, p: &mut impl Drives, held: &mut Held, (now, dt): (f64, f64)) -> Poll<Result<(), String>> {
        match self.goes(p, held, (now, dt)) {
            Ok(false) => Poll::Pending,
            Ok(true) => Poll::Ready(Ok(())),
            Err(e) => Poll::Ready(Err(e)),
        }
    }
    fn goes(&mut self, p: &mut impl Drives, held: &mut Held, (now, dt): (f64, f64)) -> Result<bool, String> {
        let facing = p.facing()?;
        let f = p.world()?;
        let keys = [code(&f.controls.binds.foot.forward)?, code(&f.controls.binds.foot.sprint)?, code(&f.controls.binds.foot.jump)?];
        let feet = f.walking.feet().ok_or("not on foot")?;
        let (at, yaw) = ([feet[0], feet[2]], f.yaw());
        // (He goes on so far once the key is let go of.)
        let goes_on = f.walking.goes().map_or(0.0, |v| v * LATE + v * v / SLOWS);
        let off = |s: &Stop| (s.at[0] - at[0]).hypot(s.at[1] - at[1]);
        // (Come down from a jump or a fall, wherever that is: once he stands, the way anew from there.)
        if self.lands {
            if still(f) {
                self.anew(f, self.held_up)?;
            }
            keys.iter().for_each(|k| lets(p, held, *k));
            return Ok(false);
        }
        if self.jumping.is_none() {
            self.falls = if f.walking.goes().is_none() { self.falls.or(Some(now)) } else { None };
            if self.falls.is_some_and(|since| now - since > FELL) {
                (self.lands, self.fell) = (true, self.fell + 1);
                if self.fell > FALLS {
                    return Err(format!("fell {FALLS} times on the way to {}", name(self.thing)));
                }
                return Ok(false);
            }
        }
        // (On to the next place once he is by this one; the last is come to as near as one stops.)
        while let Some(s) = self.stops.get(self.k) {
            let last = self.k + 1 == self.stops.len() && self.end == End::There;
            // (Jumped onto: come to by the jump alone.)
            if s.leap.is_some() || off(s) > if last { ENDS } else { COME[usize::from(!s.tight)] } {
                break;
            }
            (self.k, self.gained) = (self.k + 1, None);
        }
        let Some(stop) = self.stops.get(self.k).copied() else {
            if self.end == End::There {
                keys.iter().for_each(|k| lets(p, held, *k));
                // (Stood still: he goes on a little once the key is let go of.)
                return Ok(still(p.world()?));
            }
            // (At the edge of the squares: the rest of the way from here.)
            self.anew(f, self.held_up)?;
            return Ok(false);
        };
        let far = off(&stop);
        let right = super::by_gate::aside(at, yaw, stop.at).1;
        if let Some((since, left)) = self.jumping {
            let flies = f.walking.goes().is_none();
            if left && !flies || now - since > JUMPS[1] {
                self.lands = true;
                return Ok(false);
            }
            self.jumping = Some((since, left || flies));
            press(p, held, keys[0], true);
            press(p, held, keys[2], now - since < JUMPS[0]);
            return Ok(false);
        }
        if let Some(high) = stop.leap.filter(|_| right.abs() < AHEAD[0]) {
            if self.jumps.len() >= MOST {
                return Err(format!("jumped {MOST} times at what is {high:.2} m up on the way to {}, and did not get up it", name(self.thing)));
            }
            self.jumps.push(high);
            self.jumping = Some((now, false));
            return Ok(false);
        }
        if self.gained.is_none_or(|(was, _)| was - far > GAINS) {
            self.gained = Some((far, now));
        }
        if self.gained.is_some_and(|(_, since)| now - since > GIVEN + if far < GAINS { 1.0 } else { 0.0 }) {
            if self.held_up > 0 {
                let by = self.meets.between(f, feet, stop.at).unwrap_or("something");
                return Err(format!("held up {:.1} m from the next place of the way to {}: {by} before him", far, name(self.thing)));
            }
            self.anew(f, 1)?;
            return Ok(false);
        }
        held.hears(p, Input::Mouse(eased([right, LOOKS - facing.way[1]], facing.each, dt)));
        // (Before a sharp turn, and near where he ends, he lets go in time, not to run past it.)
        let turns = self.stops.get(self.k + 1).is_some_and(|next| {
            let (a, b) = ([stop.at[0] - at[0], stop.at[1] - at[1]], [next.at[0] - stop.at[0], next.at[1] - stop.at[1]]);
            a[0] * b[0] + a[1] * b[1] < SHARP * a[0].hypot(a[1]) * b[0].hypot(b[1])
        }) || self.k + 1 == self.stops.len() && self.end == End::There;
        let ahead = stop.leap.is_none() && !(turns && far < goes_on) && right.abs() < AHEAD[usize::from(!stop.tight)];
        press(p, held, keys[0], ahead);
        press(p, held, keys[1], ahead && !stop.tight && far > LONG);
        Ok(false)
    }
}
/// A key held or let go of, if it is not already so.
pub(super) fn press(p: &mut impl Drives, held: &mut Held, key: KeyCode, down: bool) {
    if held.keys.contains(&key) != down {
        held.hears(p, Input::Key { code: key, down, text: None });
    }
}
fn lets(p: &mut impl Drives, held: &mut Held, key: KeyCode) {
    press(p, held, key, false);
}

#[cfg(test)]
mod tests {
    use sim::foot::{Ground, Input, Mover, Pace, Solid, moved};

    use super::super::way::HIGH;
    use super::JUMPS;

    /// Whether he gets up on what is so high, from so far before its edge, standing: forward held, the jump's key as long as the walk holds it.
    fn gets_up(high: f64, off: f64) -> bool {
        let edge = [Solid::boxed([-2.0, 2.0], [0.0, 8.0], high)];
        let ground = Ground { earth: &|_, _| 0.0, solids: &edge, blocks: &edge };
        const EACH: f64 = 1.0 / 60.0;
        let mut m = Mover::standing([0.0, 0.0, -off], 0.0);
        for k in 0..90 {
            let jump = f64::from(k) * EACH < JUMPS[0];
            m = moved(&m, &Input { x: 0.0, z: 1.0, pace: Pace::Run, jump, crouch: false, faces: None }, &ground, EACH, 1.0);
        }
        m.grounded && (m.y - high).abs() < 0.01
    }

    /// What a way has him jump onto, the game's jump gets him onto, from wherever the way has him jump; what is told as too high is.
    #[test]
    fn he_jumps_as_high_as_a_way_says_and_no_higher() {
        for off in [0.3, 0.4, 0.5, 0.65, 0.8, 1.0] {
            assert!(gets_up(HIGH, off), "{HIGH} m up, from {off} m");
            assert!(!gets_up(HIGH + 0.15, off), "{} m up, from {off} m", HIGH + 0.15);
        }
    }
}

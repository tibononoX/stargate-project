//! Facing where he looks, whichever way he goes: as he does through his own eyes (docs/rust-plan/30-the-person/03-moving.md). His recordings all go ahead, so aside he
//! is played along the way he goes, and back along the way he comes from, the recording run backwards; then turned from that on his own legs (`Turned::over`): his chest,
//! arms and head all the way to where he looks, his hips half of it, his boots a third, each ankle where it was. Recorded sidesteps are to come (PE5's download).
use super::Recorded;
use crate::person::feet::Him;
use crate::person::motion::{KEPT, Legs, bone_kept};
use crate::person::style::Held;
use base::sums::{atan2, sin};
use forms::person::math::{RAD, clamp, hypot2, least, most, times, toward, turn_to, turn_y};
use forms::person::skeleton::{Sided, bone, sided};
use std::f64::consts::PI;

/// He goes back once his way is this far from where he looks, and ahead or aside again once it is nearer than the second.
const BACK: [f64; 2] = [112.0 * RAD, 98.0 * RAD];
/// How far from where he looks his legs go at the most: turned faster than they follow, they are taken along.
const MOST: f64 = 112.0 * RAD;
/// How much of it his hips turn, his back's bones over them, his knees and his boots.
const HIPS: f64 = 0.5;
const SPINE: f64 = 0.66;
const CHEST: f64 = 0.85;
const KNEES: f64 = 0.42;
const BOOTS: f64 = 0.34;
/// Going right aside, each boot is so much farther ahead or behind the other's line, m, so that one passes the other.
const APART: f64 = 0.05;
/// How fast he comes to face where he looks, or no longer does, a second.
const COMES: f64 = 8.0;

/// How he is turned from the way the recording faces: how much he does (0: he faces the way he goes, as seen from behind him); by how much, radians; whether it is
/// played backwards.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Turned {
    pub much: f64,
    pub by: f64,
    pub back: bool,
}

/// Him as the recording is to have him (going ahead, always), and how he will be turned from it: `m` himself where he faces the way he goes.
pub(super) fn looking(m: &Him, was: Option<&Recorded>, dt: f64) -> (Him, Turned) {
    let to = if m.looks { 1.0 } else { 0.0 };
    let had = was.map_or(Turned { much: to, ..Turned::default() }, |r| r.turned);
    let much = if (had.much - to).abs() < 0.01 { to } else { had.much + (to - had.much) * toward(COMES, dt) };
    if !m.looks {
        return (*m, Turned { much, by: had.by, back: false });
    }
    // (Asked to stop he goes on as he went.)
    let goes = if hypot2(m.go[0], m.go[1]) > 0.05 { Some(m.go) } else { Some([m.vx, m.vz]).filter(|v| hypot2(v[0], v[1]) > 0.3) };
    let off = goes.map(|v| turn_to(m.facing, atan2(v[0], v[1])));
    let back = off.map_or(had.back, |off| off.abs() > BACK[usize::from(had.back)]);
    let k = if back { -1.0 } else { 1.0 };
    let facing = match off {
        Some(off) => m.facing + turn_to(if back { PI } else { 0.0 }, off),
        None => was.map_or(m.facing, |r| r.heading),
    };
    // (Backwards, all of his way is told turned round: where he is from the recording too.)
    let [x, z] = was.filter(|_| back).map_or([m.x, m.z], |r| [2.0 * r.x - m.x, 2.0 * r.z - m.z]);
    (Him { x, z, vx: k * m.vx, vz: k * m.vz, go: [k * m.go[0], k * m.go[1]], facing, ..*m }, Turned { much, by: had.by, back })
}
/// His legs as the recording is asked for them.
pub(super) fn legs(l: Legs, back: bool) -> Legs {
    if back { l.map(|(at, v)| (at, v.map(|c| -c))) } else { l }
}
/// How far the recording has to turn yet for its `heading` to be `to`: facing where he looks, never the way round behind him.
pub(super) fn to_turn(heading: f64, him: &Him, to: f64) -> f64 {
    if him.looks { turn_to(him.facing, to) - turn_to(him.facing, heading) } else { turn_to(heading, to) }
}
/// The recording's heading, no farther from where he looks than his legs go.
pub(super) fn held(heading: f64, him: &Him) -> f64 {
    let off = turn_to(him.facing, heading);
    if him.looks && off.abs() > MOST { him.facing + clamp(off, -MOST, MOST) } else { heading }
}
/// The way his hips face.
pub fn hips_of(r: &Recorded) -> f64 {
    r.heading + HIPS * r.turned.by
}

impl Turned {
    /// The same, the recording's heading now known.
    pub(super) fn at(self, heading: f64, him: &Him) -> Turned {
        Turned { by: if self.much > 0.0 { self.much * most(-MOST, least(MOST, turn_to(heading, him.facing))) } else { 0.0 }, ..self }
    }
    /// A moment turned so, in the recording's own terms.
    pub(super) fn over(&self, h: Held) -> Held {
        if self.by == 0.0 {
            return h;
        }
        let much = |b: usize| match b {
            bone::HIPS => HIPS,
            bone::SPINE => SPINE,
            bone::CHEST => CHEST,
            _ if (0..2).any(|s| b == sided(Sided::UpperLeg, s) || b == sided(Sided::LowerLeg, s)) => KNEES,
            _ if (0..2).any(|s| b == sided(Sided::Foot, s) || b == sided(Sided::Toes, s)) => BOOTS,
            _ => 1.0,
        };
        let mut turns = h.turns;
        for (i, q) in turns.iter_mut().enumerate().take(KEPT) {
            *q = times(turn_y(self.by * much(bone_kept(i))), *q);
        }
        let ahead = APART * sin(self.by).abs();
        let ankles = [0, 1].map(|side| {
            let [x, y, z] = h.ankles[side];
            [x + if side == 1 { -ahead } else { ahead }, y, z]
        });
        Held { turns, ankles, ..h }
    }
}

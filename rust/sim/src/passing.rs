//! Stepping through the gate: when one on foot has gone through its event horizon into the place behind it, how far in there the wormhole takes one, how
//! far aside one comes out of the gate there, how one steps out of it by oneself; where the eye may be meanwhile, and on which side of the water it is.
//! (Today's took one at the touch; the owner's videos, 2026-12-25: docs/wormhole-plan/in-and-out.md.) All in the gate's own frame: x to its side, z before
//! it, m.
use base::sums::length;

use crate::rig::smooth;

/// One goes in within so far of its middle, to either side, m.
pub const WIDE: f64 = 2.4;
/// By its back, which ends one: this near its plane, m.
pub const DEEP: f64 = 0.12;
/// One comes out no further aside than this, m.
pub const ASIDE: f64 = 1.4;

/// Whether one has just gone through its water from before it: `x`, how far aside; `before` and `z`, how far before the gate one was at the last frame
/// and is now.
pub fn goes_through(x: f64, before: f64, z: f64) -> bool {
    x.abs() < WIDE && before > 0.0 && z <= 0.0
}
/// How far past its water the wormhole takes one, m: the eye as far in as that, or, where the eye does not follow (it was behind the gate already), one's
/// own body so much further. Till then one may step back (the owner, 2026-12-25: "right through the event horizon a little bit without triggering the
/// actual trip, giving him the opportunity to step back"): by how far in one is, never by the time.
pub const TAKES: f64 = 1.3;
pub const TAKES_ALONE: f64 = 4.2;
/// Past its water by this much, m, all of one's body is through it: from there on one goes on by oneself and is not one's own master any more (the owner,
/// 2026-12-25: one "can enter and keep control to go out as long as the body isn't fully on the other side").
pub const THROUGH: f64 = 0.5;
/// Whether it takes one: `eye` and `body`, how far before its plane each is.
pub fn takes(eye: f64, body: f64) -> bool {
    body < -TAKES && eye < -TAKES || body < -TAKES_ALONE
}
/// Whether one has just gone into it by its back, which ends one: from behind it, past so far behind its plane, going on at `speed`, m/s.
pub fn steps_in_behind(x: f64, before: f64, z: f64, speed: f64) -> bool {
    x.abs() < WIDE && before <= 0.0 && z > -DEEP && speed > 0.05
}
/// Whoever is within so far of the event horizon, on either side, keeps open a gate that would shut by itself, m (the owner, 2026-12-25: "within a few meters"): nobody at its
/// DHD does, on whichever side of it (3.6 m at the nearest).
pub const CLOSE: f64 = 3.0;
/// Whether one is as close as that to it: `x` aside of its middle, `z` before or behind it, his eye `y` over its ground.
pub fn close_by(x: f64, z: f64, y: f64) -> bool {
    let (wide, high) = (crate::horizon::told::HORIZON_RADIUS, 2.0 * crate::horizon::told::HORIZON_RADIUS);
    let off = [(x.abs() - wide).max(0.0), z, (y - high).max(0.0)];
    off.iter().map(|d| d * d).sum::<f64>() < CLOSE * CLOSE
}
/// Where one is put back after an end (today's: before the gate, a little to its right, looking at it), in its frame, m.
pub const BACK: [f64; 2] = [1.6, 13.0];
/// How far aside of the gate's middle one comes out, having gone in so far aside: as far, to one's right as it was.
pub fn aside(x: f64) -> f64 {
    x.clamp(-ASIDE, ASIDE)
}

/// Coming out of the gate there: one begins so far before its middle (behind it: in the place behind its water), and walks on out through the water by
/// oneself, stopping right outside, so far before it, or after so long at most, s (the owner, 2026-12-25: "stop right on its outside and not too far like
/// today").
pub struct StepsOut {
    pub from: f64,
    pub stops: f64,
    pub most: f64,
}
pub const STEPS_OUT: StepsOut = StepsOut { from: -1.3, stops: 0.7, most: 2.6 };
/// Whether one still steps out by oneself: `out`, how far before the gate's middle one is, m; `since`, since when, s. The player has no say in it (the owner,
/// 2026-12-25: "the player getting OUT of the wormhole should be automatic, he shouldn't have the control").
pub fn steps_out(out: f64, since: f64) -> bool {
    out < STEPS_OUT.stops && since <= STEPS_OUT.most
}

/// How far behind one the camera stays in the place behind the water, m, and how far before the water it is kept while one stands outside, one's back to it.
const FOLLOWS: f64 = 2.4;
const OUTSIDE: f64 = 0.2;
/// The water's radius, m, and how far round it a camera is still kept from going behind the gate through it.
const WATER: f64 = crate::horizon::told::HORIZON_RADIUS;
const ROUND: f64 = 0.5;
/// Brought nearer one than this, m, the camera rises, so much at the most: over one's head, not into it.
const NEAR: f64 = 0.9;
const RISES: f64 = 0.45;

/// Where the way from one's own eye to the camera goes through the gate's plane: how far from its middle (`centre`, its height), m.
fn passes([ax, ay, az]: [f64; 3], [bx, by, bz]: [f64; 3], centre: f64) -> f64 {
    let k = az / (az - bz);
    length([ax + (bx - ax) * k, ay + (by - ay) * k - centre])
}
/// Whether the camera is past the water, in the place behind it: `own`, one's own eye, `eye`, the camera (each to the gate's side, over its ground, before
/// it, m); for one who has not gone round the gate to its back.
pub fn eye_within(own: [f64; 3], eye: [f64; 3], centre: f64) -> bool {
    eye[2] < 0.0 && (own[2] < 0.0 || passes(own, eye, centre) < WATER)
}
/// Where the camera is while the water is open, by one's own eye, for one who has not gone round to its back. Gone in, it comes after one: held near, so
/// that it is through the water before the wormhole takes one. Come out, it follows through the water, then stays on one's side of it as before a wall.
pub fn eye_held(own: [f64; 3], eye: [f64; 3], centre: f64) -> [f64; 3] {
    let to = [0, 1, 2].map(|k| eye[k] - own[k]);
    let far = length(to);
    // (Through one's own eyes: they are where they are, a little ahead of one's feet; at the water with them, for it is crossed as they do.)
    if far < 0.6 {
        return [eye[0], eye[1], own[2] + to[2] * smooth(0.0, 0.3, own[2].abs())];
    }
    let on = |k: f64| [0, 1, 2].map(|i| own[i] + to[i] * k);
    // (Deeper in than one: near from the start. Behind one still, nearer as one goes on.)
    let deeper = smooth(0.0, 0.3, -to[2] / far);
    let near = 1.0 + deeper * ((FOLLOWS / far).min(1.0) - 1.0);
    if own[2] <= 0.0 {
        return on(near + smooth(0.0, TAKES, -own[2]) * ((FOLLOWS / far).min(1.0) - near));
    }
    if eye[2] >= 0.0 {
        return eye;
    }
    // (None of it for a camera that sees one past the ring, not through it.)
    let (much, out) = (1.0 - smooth(WATER, WATER + ROUND, passes(own, eye, centre)), smooth(0.0, 0.6, own[2]));
    // (At the plane itself where its free place is there: no jump as it leaves the water behind.)
    let before = OUTSIDE * smooth(0.0, 1.0, -eye[2]);
    let k = near + out * (((own[2] - before) / (own[2] - eye[2])).clamp(0.0, 1.0) - near);
    let mut held = on(1.0 + much * (k - 1.0));
    held[1] += much * out * RISES * (1.0 - far * k / NEAR).max(0.0);
    held
}

//! Stepping through the gate, by today's rules (`CameraTrial.tsx`, `voyage.ts`): when one on foot has gone into its event horizon, how far
//! aside one comes out of the gate there, and how one steps out of it by oneself. All in the gate's own frame: x to its side, z before it, m.

/// One goes in within so far of its middle, to either side, m.
pub const WIDE: f64 = 2.4;
/// Past this before its plane, m; and so much sooner through one's own eyes, which would be past it before one is.
pub const DEEP: f64 = 0.12;
pub const EYES: f64 = 0.35;
/// One comes out no further aside than this, m.
pub const ASIDE: f64 = 1.4;

/// Whether one has just gone in: `x`, how far aside; `before` and `z`, how far before the gate one was at the last frame and is now; `eyes`:
/// how much one sees through one's own eyes (0 to 1). Going in: not as one comes out of it.
pub fn steps_in(x: f64, before: f64, z: f64, eyes: f64) -> bool {
    x.abs() < WIDE && before > 0.0 && z < before && z < DEEP + EYES * eyes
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

/// Coming out of the gate there (the owner, 2026-12-13: no walking on; forward through the event horizon, stopped right in front): one begins so
/// far before its middle, half in its event horizon, and steps on out by oneself, stopping so far before it, or after so long at most, s.
pub struct StepsOut {
    pub from: f64,
    pub stops: f64,
    pub most: f64,
}
pub const STEPS_OUT: StepsOut = StepsOut { from: 0.3, stops: 1.1, most: 1.2 };
/// Whether one still steps out by oneself: `out`, how far before the gate's middle one is, m; `since`, since when, s; `asks`: whether the
/// player asks to go anywhere (it ends it at once).
pub fn steps_out(out: f64, since: f64, asks: bool) -> bool {
    !asks && out < STEPS_OUT.stops && since <= STEPS_OUT.most
}

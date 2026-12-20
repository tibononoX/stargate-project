//! Through his eyes the view moves with his head (today's `tuner/camera/bob.ts`): his own head as he walks, jogs, sprints and lands, about its
//! usual place over his feet, nothing of its slow leaning; none as he stands.
use base::sums::{cos, exp, length, sin, tanh};

use crate::rig::Eye;

/// Where his eyes are, in the average man standing straight.
pub const EYES: [f64; 3] = [0.0, 1.68, 0.09];
/// Its usual place follows his head in so long, s; never as far from it as this, m; how fast it comes as he sets off and goes as he stops, a second.
const USUAL: f64 = 0.5;
const MOST: f64 = 0.09;
const COMES: f64 = 6.0;
const GOES: f64 = 3.0;
/// One keeps looking at the same place so far ahead, m; how much the view leans to the side his head goes to, radians a metre.
const LOOKS: f64 = 6.0;
const LEANS: f64 = 0.12;

/// His head's place over his own (m: ahead, to his right, up): its usual one, how far it is from that now; how much of it shows.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bob {
    pub usual: [f64; 3],
    pub off: [f64; 3],
    pub on: f64,
}
/// His head `dt` s later at `head`; `moves`: he goes somewhere, or comes down.
pub fn bobbed(b: Option<&Bob>, head: [f64; 3], moves: bool, dt: f64) -> Bob {
    let Some(b) = b else { return Bob { usual: head, off: [0.0; 3], on: 0.0 } };
    let follows = 1.0 - exp(-dt / USUAL);
    let usual: [f64; 3] = core::array::from_fn(|i| b.usual[i] + (head[i] - b.usual[i]) * follows);
    let off: [f64; 3] = core::array::from_fn(|i| head[i] - usual[i]);
    let far = length(off);
    let kept = if far > 0.0 { (MOST * tanh(far / MOST)) / far } else { 1.0 };
    let to = if moves { 1.0 } else { 0.0 };
    Bob { usual, off: off.map(|v| v * kept), on: b.on + (to - b.on) * (1.0 - exp(-dt * if moves { COMES } else { GOES })) }
}
/// His eye's place from where he stands, as he faces: what `bobbed` is told.
pub fn head_from(eyes: [f64; 3], him: [f64; 3], facing: f64) -> [f64; 3] {
    let (dx, dz) = (eyes[0] - him[0], eyes[2] - him[2]);
    let (s, c) = (sin(facing), cos(facing));
    [dx * s + dz * c, dz * s - dx * c, eyes[1] - him[1]]
}
/// An eye moved with his head, `much` of it (1: as his head is); `facing`: the way he faces.
pub fn bob_eye(eye: Eye, b: Option<&Bob>, facing: f64, much: f64) -> Eye {
    let Some(b) = b.filter(|b| b.on * much >= 1e-3) else { return eye };
    let k = b.on * much;
    let (s, c) = (sin(facing), cos(facing));
    let [ahead, right, up] = b.off.map(|v| v * k);
    let (dx, dz) = (ahead * s - right * c, ahead * c + right * s);
    // (To the view's own right.)
    let aside = dx * cos(eye.yaw) - dz * sin(eye.yaw);
    Eye { at: [eye.at[0] + dx, eye.at[1] + up, eye.at[2] + dz], yaw: eye.yaw + aside / LOOKS, pitch: eye.pitch + up / LOOKS, roll: aside * LEANS }
}

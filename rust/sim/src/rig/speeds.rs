//! How fast whoever walks is asked to go (today's `rig.ts`): by the keys or a stick, slower on slopes, gently from one speed to another.
use base::sums::{atan, power, tan};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug)]
pub struct Speeds {
    /// A stick's curve, 1 straight; without sprinting, m/s: at least, at most; from so much they jog, and then no slower than `jog_least`; sprinting.
    pub curve_walk: f64,
    pub slowest: f64,
    pub fastest: f64,
    pub jogs: f64,
    pub jog_least: f64,
    pub sprint: f64,
    /// How much slower up, and down, a slope of one in three, %; a slope up to this slows nobody, degrees.
    pub uphill: f64,
    pub downhill: f64,
    pub level: f64,
    /// Nobody sprints up a slope from this, nor down one from that, degrees; how long from one speed to another, s.
    pub sprint_up: f64,
    pub sprint_down: f64,
    pub shift: f64,
}
pub const SPEEDS: Speeds = Speeds { curve_walk: 1.4, slowest: 1.0, fastest: 3.8, jogs: 2.2, jog_least: 3.2, sprint: 6.7, uphill: 40.0, downhill: 25.0, level: 5.0, sprint_up: 18.0, sprint_down: 24.0, shift: 0.9 };

/// How fast they go without sprinting, m/s: a stick by its tilt (0 to 1), the keys as fast as the wheel has them; `top`: no faster; `jogging`: already.
pub fn speed_for(s: &Speeds, tilt: f64, keys: Option<f64>, top: f64, jogging: bool) -> f64 {
    let most = s.fastest.min(s.slowest.max(top));
    let least = s.slowest.min(most);
    let asked = match keys {
        Some(keys) => most.min(least.max(keys)),
        None => least + (most - least) * power(tilt.min(1.0), s.curve_walk),
    };
    if asked >= s.jogs - if jogging && keys.is_none() { 0.2 } else { 0.0 } { most.min(asked.max(s.jog_least)) } else { asked }
}
/// A speed asked for, on ground that rises so much the way they go (under 0: it falls): past `level`, the steeper, the slower; a jog stays one.
pub fn on_slope(s: &Speeds, speed: f64, grade: f64) -> f64 {
    let level = tan((s.level * PI) / 180.0);
    let steep = f64::max(0.0, grade.abs().min(0.8) - level) / (1.0 / 3.0 - level);
    let slowed = speed * power(1.0 - if grade > 0.0 { s.uphill } else { s.downhill } / 100.0, steep);
    if speed >= s.jogs { f64::max(speed.min(s.jogs + 0.2), slowed) } else { slowed }
}
/// Whether ground that rises so much is too steep to sprint; `was`: it already was (until it is 3 degrees less).
pub fn too_steep(s: &Speeds, grade: f64, was: bool) -> bool {
    let most = if grade > 0.0 { s.sprint_up } else { s.sprint_down };
    (atan(grade.abs()) * 180.0) / PI >= most - if was { f64::min(3.0, most / 2.0) } else { 0.0 }
}
/// The keys' speed after so many notches of the wheel (`by`, m/s); none (endless): as fast as one goes.
pub fn wheeled(s: &Speeds, keys: f64, by: f64) -> f64 {
    let next = speed_for(s, 1.0, Some(keys), f64::INFINITY, false) + by;
    let v = speed_for(s, 1.0, Some(if by < 0.0 && next >= s.jogs && next < s.jog_least { s.jogs - 0.05 } else { next }), f64::INFINITY, false);
    if v >= s.fastest { f64::INFINITY } else { v }
}
/// A spring's stiffness is this over its seconds.
pub const SPRING: f64 = 5.8;
/// What goes to a goal in so many seconds, setting off and arriving gently, never past it: where it is, how fast.
pub type Sprung = [f64; 2];
pub fn sprung([at, speed]: Sprung, goal: f64, seconds: f64, dt: f64) -> Sprung {
    let k = SPRING / seconds.max(0.05);
    let v = (speed + k * k * dt * (goal - at)) / power(1.0 + k * dt, 2.0);
    [at + v * dt, v]
}
/// The speed he is asked for, going to `goal`: at once up to a walk as he sets off, then gently.
pub fn shifted(now: Sprung, goal: f64, s: &Speeds, dt: f64) -> Sprung {
    let first = goal.min(s.jogs - 0.05);
    sprung(if now[0] < first && now[0] < s.slowest { [first, 0.0] } else { now }, goal, s.shift, dt)
}

//! The cameras on foot (today's `tuner/camera/rig.ts`): behind whoever walks, always on them, looked round by the mouse; left alone it comes round
//! behind them as they run; what is behind it brings it closer; three distances, or through their eyes; and the map, from high up. In metres, y
//! up, z towards the viewer from the gate's plane. Nothing is changed: a rig and what is asked make the next rig, and an eye.
pub mod speeds;

use base::sums::{asin, atan2, cos, exp, length, power, sin};
use std::f64::consts::PI;

pub use speeds::{Sprung, sprung};

/// Today's numbers, the owner's saved ones over the code's (`web/src/defaults/camera.ts`); the sticks' and the free flight's are not here.
#[derive(Clone, Copy, Debug)]
pub struct RigSettings {
    /// How far behind at the middle distance, m; how high over the feet it looks at.
    pub far: f64,
    pub high: f64,
    /// Over a shoulder: how far at most (m), from how far aside they go and from where wholly (degrees), after how long (s), in how long (s).
    pub side: f64,
    pub side_from: f64,
    pub side_angle: f64,
    pub side_wait: f64,
    pub drift: f64,
    /// Before that, how far they drift on the screen (m) and in how long; back to the middle in so long, but for so much; its slant at rest, degrees.
    pub slack: f64,
    pub slack_time: f64,
    pub centre: f64,
    pub keep: f64,
    pub rest: f64,
    /// As far as it looks up and down, degrees.
    pub up: f64,
    pub down: f64,
    /// It comes back behind whoever walks, left alone so long (s), at so much, only faster than this (m/s) and within this of where it looks (degrees).
    pub follows: bool,
    pub wait: f64,
    pub follow: f64,
    pub follow_from: f64,
    pub follow_angle: f64,
    /// Sprinting: how much farther back (m), how much wider it sees jogging and sprinting (degrees).
    pub back: f64,
    pub wider_jog: f64,
    pub wider: f64,
    /// The mouse's speed, the stick's across and up (degrees a second), how softly it follows them (s).
    pub mouse: f64,
    pub turn: f64,
    pub turn_up: f64,
    pub soft: f64,
    pub invert: bool,
    /// How long the view takes from one width to another, s; through their eyes, how high (m); the map: how high (m), how steep (degrees).
    pub widens: f64,
    pub eyes: f64,
    pub map_far: f64,
    pub map_tilt: f64,
    /// Their speeds (`speeds`).
    pub speeds: speeds::Speeds,
}
pub const RIG: RigSettings = RigSettings {
    far: 6.5,
    high: 1.4,
    side: 1.0,
    side_from: 50.0,
    side_angle: 80.0,
    side_wait: 0.8,
    drift: 2.5,
    slack: 0.6,
    slack_time: 1.5,
    centre: 3.5,
    keep: 0.2,
    rest: 7.0,
    up: 45.0,
    down: 60.0,
    follows: true,
    wait: 1.3,
    follow: 2.0,
    follow_from: 2.2,
    follow_angle: 110.0,
    back: 0.5,
    wider_jog: 0.0,
    wider: 4.0,
    mouse: 1.0,
    turn: 95.0,
    turn_up: 57.0,
    soft: 0.1,
    invert: false,
    widens: 1.0,
    eyes: 1.66,
    map_far: 900.0,
    map_tilt: 72.0,
    speeds: speeds::SPEEDS,
};

/// The ways of seeing, in the order they come; the last through their eyes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum View {
    Near,
    Middle,
    Far,
    Eyes,
}
impl View {
    pub const ALL: [View; 4] = [View::Near, View::Middle, View::Far, View::Eyes];
    /// How far back, of `far`.
    fn back(self) -> f64 {
        [0.62, 1.0, 1.8, 0.0][self as usize]
    }
}
/// Whoever walks: where, how fast, the way they are asked to go (as a `Mover` faces).
#[derive(Clone, Copy, Debug, Default)]
pub struct Who {
    pub at: [f64; 3],
    pub v: [f64; 2],
    pub facing: f64,
    pub sprints: bool,
    pub crouches: bool,
}
/// What it is asked since last time: the stick's (1 left, 1 up), the mouse's in pixels.
#[derive(Clone, Copy, Debug)]
pub struct Ask {
    pub turn: f64,
    pub way: f64,
    pub drag: [f64; 2],
    pub view: View,
    pub map: bool,
}
/// Where it looks and is asked to (radians), how far back it is, whom it is on, how long since it was moved by hand, how much of a jog, a sprint, a
/// crouch, how far over a shoulder and adrift, how far aside they go and since when, how much of the map.
#[derive(Clone, Copy, Debug)]
pub struct Rig {
    pub yaw: f64,
    pub pitch: f64,
    pub yaw_to: f64,
    pub pitch_to: f64,
    pub far: f64,
    pub eyes: f64,
    pub at: [f64; 3],
    pub alone: f64,
    pub jog: Sprung,
    pub dash: Sprung,
    pub low: f64,
    pub side: Sprung,
    pub slack: Sprung,
    pub aside: f64,
    pub long: f64,
    pub map: f64,
}
/// What the land is under a place; what else stops it going back from a place along a way (a unit long), as far as it can go.
pub type Land<'a> = &'a dyn Fn(f64, f64) -> f64;
pub type Stops<'a> = Option<&'a dyn Fn([f64; 3], [f64; 3], f64) -> f64>;

/// Through their eyes, the farthest down one looks, degrees: straight down is where a view sickens most, and would be into one's own collar.
const DOWN: f64 = 80.0;
fn rad(degrees: f64) -> f64 {
    (degrees * PI) / 180.0
}
pub fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// Today's `Math.sign`: nothing of nothing.
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}
impl Rig {
    pub fn at(at: [f64; 3], yaw: f64, s: &RigSettings) -> Rig {
        let z = [0.0; 2];
        Rig { yaw, yaw_to: yaw, pitch: rad(s.rest), pitch_to: rad(s.rest), far: s.far, eyes: 0.0, at, alone: 9.0, jog: z, dash: z, low: 0.0, side: z, slack: z, aside: 0.0, long: 0.0, map: 0.0 }
    }
    /// The point it turns round: over the feet, a little to the side unless through their eyes.
    fn middle(&self, s: &RigSettings) -> [f64; 3] {
        let side = (self.side[0] - self.slack[0]) * (1.0 - self.eyes);
        [self.at[0] + cos(self.yaw) * side, self.at[1] + mix(s.high, s.eyes, self.eyes) - 0.6 * self.low, self.at[2] - sin(self.yaw) * side]
    }
    /// How much wider it sees now, degrees.
    pub fn widened(&self, s: &RigSettings) -> f64 {
        s.wider_jog * self.jog[0] + s.wider * self.dash[0]
    }
}
fn behind(yaw: f64, pitch: f64) -> [f64; 3] {
    [sin(yaw) * cos(pitch), sin(pitch), cos(yaw) * cos(pitch)]
}
/// How far back it can go before the land is in its way, or what else stops it.
fn room(m: [f64; 3], way: [f64; 3], far: f64, land: Land, stops: Stops) -> f64 {
    let other = stops.map_or(far, |stops| stops(m, way, far));
    let mut d = 0.4;
    while d < far.min(other) {
        if m[1] + way[1] * d < land(m[0] + way[0] * d, m[2] + way[2] * d) + 0.3 {
            return f64::max(0.4, d - 0.2);
        }
        d += 0.2;
    }
    far.min(other)
}
/// Sideways: going forward and a little aside, they drift on the screen that way; further aside for a while, it comes over their shoulder; straight
/// on, all of it comes gently back almost to the middle; as they stop, it rests where it is.
fn sideways(r: &Rig, s: &RigSettings, aside: f64, long: f64, moving: bool, dt: f64) -> [Sprung; 2] {
    // (`other`: what else has it aside; if further, this one leaves nothing, or the two would cancel out.)
    let go = |now: Sprung, aim: f64, seconds: f64, other: Sprung| -> Sprung {
        let back = aim * now[0] >= 0.0 && aim.abs() < now[0].abs();
        let left = if now[0].abs() > other[0].abs() { now[0].abs().min(s.keep) } else { 0.0 };
        let goal = if back { sign(now[0]) * aim.abs().max(left) } else { aim };
        let t = if moving {
            if back { s.centre } else { seconds }
        } else {
            seconds.min(0.7)
        };
        sprung(now, if moving { goal } else { now[0] + (now[1] * t) / speeds::SPRING }, t, dt)
    };
    let way = sign(aside);
    let over = if long > s.side_wait { smooth(s.side_from, f64::max(s.side_from + 1.0, s.side_angle), aside.abs()) } else { 0.0 };
    [go(r.side, way * over * s.side, s.drift, r.slack), go(r.slack, way * (1.0 - over) * s.slack * f64::min(1.0, aside.abs() / 45.0), s.slack_time, r.side)]
}
/// The rig `dt` seconds later.
pub fn rigged(r: &Rig, s: &RigSettings, who: &Who, ask: &Ask, land: Land, dt: f64, stops: Stops) -> Rig {
    let near = |from: f64, goal: f64, pace: f64| goal + (from - goal) * exp(-dt * pace);
    let eyes = ask.view == View::Eyes;
    let by = ask.turn != 0.0 || ask.way != 0.0 || ask.drag != [0.0; 2];
    let alone = if by { 0.0 } else { r.alone + dt };
    let mut yaw_to = r.yaw_to + ask.turn * rad(s.turn) * dt - ask.drag[0] * 0.0026 * s.mouse;
    let speed = length(who.v);
    let off = atan2(-who.v[0], -who.v[1]) - yaw_to;
    let turned = (atan2(sin(off), cos(off)).abs() * 180.0) / PI;
    let pull = if s.follows && !eyes && !ask.map && speed > 0.6 {
        s.follow * smooth(s.wait, s.wait + 1.0, alone) * smooth(s.follow_from, s.follow_from + 1.0, speed) * (1.0 - smooth(s.follow_angle, s.follow_angle + 30.0, turned))
    } else {
        0.0
    };
    yaw_to += pull * sin(off) * dt;
    let asked = r.pitch_to + (ask.drag[1] * 0.0026 * s.mouse - ask.way * rad(s.turn_up) * dt) * if s.invert { -1.0 } else { 1.0 };
    let pitch_to = near(f64::min(rad(if eyes { DOWN } else { s.down }), f64::max(rad(if eyes { -86.0 } else { -s.up }), asked)), rad(s.rest), pull * 0.8);
    // (Lately: turning right round, they go past the side for a moment, which is nothing.)
    let aside = near(r.aside, if speed > 0.3 { (asin(sin(who.facing - r.yaw)) * 180.0) / PI } else { 0.0 }, 4.0);
    let long = if speed > 0.3 && aside.abs() > s.side_from && aside * r.aside > 0.0 { r.long + dt } else { 0.0 };
    let quick = 1.0 / s.soft.max(0.01);
    let [side, slack] = sideways(r, s, aside, long, speed > 0.3, dt);
    let mut next = Rig {
        yaw_to,
        pitch_to,
        // (Through their eyes it looks where it is turned at once.)
        yaw: if eyes { yaw_to } else { near(r.yaw, yaw_to, quick) },
        pitch: if eyes { pitch_to } else { near(r.pitch, pitch_to, quick) },
        alone,
        eyes: near(r.eyes, if eyes { 1.0 } else { 0.0 }, 10.0),
        jog: sprung(r.jog, if speed > s.speeds.jogs { 1.0 } else { 0.0 }, s.widens, dt),
        dash: sprung(r.dash, if who.sprints { 1.0 } else { 0.0 }, s.widens, dt),
        low: near(r.low, if who.crouches { 1.0 } else { 0.0 }, 9.0),
        side,
        slack,
        aside,
        long,
        map: near(r.map, if ask.map { 1.0 } else { 0.0 }, 3.2),
        // Always on whoever walks (a bump smoothed).
        at: [who.at[0], near(r.at[1], who.at[1], 14.0), who.at[2]],
        far: r.far,
    };
    let wanted = if eyes { 0.0 } else { s.far * ask.view.back() + s.back * next.dash[0] };
    let free = if eyes { 0.0 } else { room(next.middle(s), behind(next.yaw, next.pitch), wanted, land, stops) };
    // (The land in its way: it comes in quickly, and goes back out gently.)
    next.far = near(r.far, free, if eyes { 10.0 } else if free < r.far { 22.0 } else { 4.0 });
    next
}
/// An eye: where it is, how far it looks down (radians) and round.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub at: [f64; 3],
    pub pitch: f64,
    pub yaw: f64,
    pub roll: f64,
}
/// The rig's eye. `turned`: looking back while asked to.
pub fn eye_for(r: &Rig, s: &RigSettings, land: Land, turned: bool, stops: Stops) -> Eye {
    let yaw = r.yaw + if turned { PI } else { 0.0 };
    let pitch = mix(r.pitch, rad(s.map_tilt), smooth(0.0, 0.8, r.map));
    let m = r.middle(s);
    let out = if turned { r.far.min(room(m, behind(yaw, r.pitch), r.far, land, stops)) } else { r.far };
    // (Up to the map: each step as much farther as the last.)
    let far = if r.map < 0.004 { out } else { out.max(0.5) * power(s.map_far.max(60.0) / out.max(0.5), r.map) };
    let way = behind(yaw, pitch);
    let (x, z) = (m[0] + way[0] * far, m[2] + way[2] * far);
    Eye { at: [x, f64::max(land(x, z) + 0.25, m[1] + way[1] * far), z], pitch, yaw, roll: 0.0 }
}

//! The views from the puddle jumper (today's `camera/jumperFly.ts` `followed`, `orbitBack`, `eyeTurn`, and `lookRound.ts`): one that follows it
//! as it turns and is pushed, a little behind, eased; the one from outside back behind it by itself as it goes ahead; free view from its seats,
//! the mouse turning one's head while a key is held or tapped. An eye from the state, nothing changed in it. Pure.
use core::f64::consts::PI;

use base::sums::{asin, atan2, cos, exp, length, power, sin, tanh};

use crate::ship::{Body, Q, STANDS, V3, add, dot, into, matrix_of, out_of, round_up, times};

/// How a view follows, along the jumper's own axes (its pitch, its yaw, its roll; its sides, its up, its nose): so many s behind its turning,
/// never more than `most` degrees; eased in some `time` s; its shove, m per m/s², at most `reach` m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FollowHow {
    pub behind: V3,
    pub most: V3,
    pub time: f64,
    pub shove: V3,
    pub reach: V3,
}
/// From outside; from the seat.
pub const CHASE: FollowHow = FollowHow { behind: [0.2, 0.2, 0.35], most: [6.0, 6.0, 10.0], time: 0.5, shove: [0.07, 0.04, 0.04], reach: [3.0, 1.5, 1.5] };
pub const COCKPIT: FollowHow = FollowHow { behind: [0.03; 3], most: [1.2; 3], time: 0.35, shove: [0.0012; 3], reach: [0.03; 3] };
/// A following view: where it looks, how far it is turned back from the jumper and pushed (both in its own frame), each eased; its push on the
/// chart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Follow {
    pub q: Q,
    pub lag: V3,
    pub lag_v: V3,
    pub push: V3,
    pub push_v: V3,
    pub shove: V3,
}
/// A turn of a way times its angle (radians).
pub(crate) fn turn_of_way(v: V3) -> Q {
    let a = length(v);
    if a < 1e-12 {
        return [1.0, 0.0, 0.0, 0.0];
    }
    let s = sin(a / 2.0) / a;
    [cos(a / 2.0), v[0] * s, v[1] * s, v[2] * s]
}
/// `x` eased towards `to` on a spring damped just enough, `wn` its pace, its speed `v`, `h` s on.
pub(crate) fn sprung(x: V3, v: V3, to: V3, wn: f64, h: f64) -> (V3, V3) {
    let nv = [0, 1, 2].map(|i| v[i] + (wn * wn * (to[i] - x[i]) - 2.0 * wn * v[i]) * h);
    ([0, 1, 2].map(|i| x[i] + nv[i] * h), nv)
}
/// The view's turn and its shove now, `dt` s on: the jumper's turn (and so much more: `by`, in its own frame), turned back as it turns, pushed
/// against its speeding up; both eased. As much as the player's comfort allows (0 to 1: 0 rigid).
pub fn followed(was: Option<&Follow>, b: &Body, by: Q, gravity: f64, dt: f64, how: &FollowHow, comfort: f64) -> Follow {
    let c = comfort.max(0.0).min(1.0);
    let Some(was) = was.filter(|_| c > 0.0 && how.time > 0.0) else { return Follow { q: times(b.q, by), lag: [0.0; 3], lag_v: [0.0; 3], push: [0.0; 3], push_v: [0.0; 3], shove: [0.0; 3] } };
    let r = matrix_of(b.q);
    let soft = |v: f64, most: f64| if most > 0.0 { most * tanh(v / most) } else { 0.0 };
    let lag_to = [0, 1, 2].map(|i| soft(-b.w[i] * how.behind[i] * c, (how.most[i] * c * PI) / 180.0));
    let (felt, up) = (into(&r, b.felt.unwrap_or([0.0, gravity, 0.0])), into(&r, [0.0, gravity, 0.0]));
    let push_to = [0, 1, 2].map(|i| {
        let most = how.reach[i] * c;
        (-(felt[i] - up[i]) * how.shove[i] * c).min(most).max(-most)
    });
    let wn = 2.0 / (how.time * c);
    let (mut lag, mut lag_v, mut push, mut push_v) = (was.lag, was.lag_v, was.push, was.push_v);
    let steps = (dt / (1.0 / 120.0)).ceil().max(1.0).min(8.0);
    for _ in 0..steps as u32 {
        (lag, lag_v) = sprung(lag, lag_v, lag_to, wn, dt / steps);
        (push, push_v) = sprung(push, push_v, push_to, wn, dt / steps);
    }
    Follow { q: times(times(b.q, turn_of_way(lag)), by), lag, lag_v, push, push_v, shove: out_of(&r, push) }
}
/// The view from outside back behind it by itself as it goes ahead: once it has not been moved round for so long, s, its turn round the jumper
/// eased back to none and its pitch to this, the faster it goes the sooner.
pub const ORBIT_PITCH: f64 = 0.06;
const ORBIT_BACK: [f64; 4] = [1.0, 0.6, 10.0, 2.0];
pub fn orbit_back([yaw, pitch]: [f64; 2], ahead: f64, idle: f64, dt: f64) -> [f64; 2] {
    let [after, ease, fast, pace] = ORBIT_BACK;
    if ahead <= 0.5 || idle < after {
        return [yaw, pitch];
    }
    let u = ((idle - after) / ease).min(1.0);
    let k = 1.0 - exp(-dt * pace * (ahead / fast).min(1.0) * u * u * (3.0 - 2.0 * u));
    [atan2(sin(yaw), cos(yaw)) * (1.0 - k), pitch + (ORBIT_PITCH - pitch) * k]
}
/// Turned so far round its own up, then its nose down so far: where a view round the jumper looks, in its frame.
pub fn round_and_down(yaw: f64, pitch: f64) -> Q {
    times(round_up(yaw), [cos(pitch / 2.0), sin(pitch / 2.0), 0.0, 0.0])
}
/// A turn's own ways on the chart: its port (+x), up, nose (+z).
pub fn ways_in(q: Q) -> [V3; 3] {
    let r = matrix_of(q);
    [[r[0], r[1], r[2]], [r[3], r[4], r[5]], [r[6], r[7], r[8]]]
}
/// A view's turn (its yaw, its pitch, positive looking down, its roll to its right) looking along `ahead`, `right` its right.
pub fn eye_turn(ahead: V3, right: V3) -> V3 {
    let pitch = asin((-ahead[1]).min(1.0).max(-1.0));
    let yaw = atan2(-ahead[0], -ahead[2]);
    let (sa, ca, s, c) = (sin(yaw), cos(yaw), sin(pitch), cos(pitch));
    let (right0, up0) = ([ca, 0.0, -sa], [-sa * s, c, -ca * s]);
    [yaw, pitch, atan2(-dot(right, up0), dot(right, right0))]
}
/// Such a turn (`eye_turn`) between two that are near, so far on from the first, 0 to 1: by where they look and their right, not by their three figures, which
/// go half round at once as the view passes straight up or down.
pub fn eye_between(a: V3, b: V3, k: f64) -> V3 {
    if a == b {
        return b;
    }
    let ways = |[yaw, pitch, roll]: V3| {
        let (sa, ca, s, c, sr, cr) = (sin(yaw), cos(yaw), sin(pitch), cos(pitch), sin(roll), cos(roll));
        ([-sa * c, -s, -ca * c], [cr * ca + sr * sa * s, -sr * c, -cr * sa + sr * ca * s])
    };
    let ((ahead, right), (ahead_b, right_b)) = (ways(a), ways(b));
    let mixed = |p: V3, q: V3| {
        let v = [0, 1, 2].map(|i| p[i] + (q[i] - p[i]) * k);
        let long = length(v).max(1e-9);
        v.map(|c| c / long)
    };
    eye_turn(mixed(ahead, ahead_b), mixed(right, right_b))
}
/// Where the jumper stands, as it is met and seen from: its frame's foot so far under its middle along its own up; its turn's ways.
pub fn foot_of(b: &Body) -> V3 {
    let m = matrix_of(b.q);
    add(b.at, [m[3], m[4], m[5]], -STANDS)
}

/// Free view. Let go within so long, s: a tap; how fast one's head eases back ahead, a share a second; how far round one turns, and how far
/// down or up, radians.
pub const LOOK_TAP: f64 = 0.25;
pub const LOOK_BACK: f64 = 8.0;
pub const LOOK_MOST: [f64; 2] = [2.6, 1.3];
/// One's head turned from ahead (radians, right and down); its key held so long (s; none, not held); free view on by a tap; easing back ahead.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub yaw: f64,
    pub pitch: f64,
    pub held: Option<f64>,
    pub on: bool,
    pub back: bool,
}
pub const LOOK_AHEAD: Look = Look { yaw: 0.0, pitch: 0.0, held: None, on: false, back: false };
/// Free view zoomed in while the right button is held: so many times, eased.
const LOOK_ZOOM: [f64; 2] = [3.0, 10.0];
pub fn zoom_step(zoom: f64, held: bool, dt: f64) -> f64 {
    let to = f64::from(u8::from(held));
    let z = to + (zoom - to) * exp(-dt * LOOK_ZOOM[1]);
    if (z - to).abs() < 1e-3 { to } else { z }
}
pub fn zoom_by(zoom: f64) -> f64 {
    power(LOOK_ZOOM[0], zoom)
}
impl Look {
    /// Whether the mouse turns the view now, its key held or tapped, and not the jumper.
    pub fn free(&self) -> bool {
        self.on || self.held.is_some()
    }
    /// One's head turned as one looks this way as one is sat (`way`: in the jumper's own frame, a unit long), easing ahead from there.
    pub fn from(way: V3) -> Look {
        Look { yaw: atan2(-way[0], way[2]), pitch: -asin(way[1].min(1.0).max(-1.0)), held: None, on: false, back: true }
    }
    /// A beat on: its key `down` or not, `dt` s. Let go after a tap, free view on, or off if it was; let go after longer, off. Off, one's head
    /// eases ahead. `cut`: let go by the window losing the keys, no tap.
    pub fn step(&self, down: bool, dt: f64, cut: bool) -> Look {
        let mut l = *self;
        if down {
            return Look { held: Some(l.held.unwrap_or(0.0) + dt), back: false, ..l };
        }
        if let Some(held) = l.held {
            if !cut && !l.on && held < LOOK_TAP {
                return Look { held: None, on: true, back: false, ..l };
            }
            l = Look { held: None, on: false, back: true, ..l };
        }
        if !l.back {
            return l;
        }
        let ([yaw, pitch], there) = homed([l.yaw, l.pitch], [0.0; 2], dt);
        Look { yaw, pitch, back: !there, ..l }
    }
    /// The mouse moved so far (px) in free view, turning one's head so much a pixel (radians).
    pub fn moved(&self, [dx, dy]: [f64; 2], per: f64) -> Look {
        Look { yaw: (self.yaw + dx * per).max(-LOOK_MOST[0]).min(LOOK_MOST[0]), pitch: (self.pitch + dy * per).max(-LOOK_MOST[1]).min(LOOK_MOST[1]), ..*self }
    }
}
/// A view turned so eased home, `dt` s on (the short way round), and whether it is there.
pub fn homed(at: [f64; 2], home: [f64; 2], dt: f64) -> ([f64; 2], bool) {
    let k = exp(-dt * LOOK_BACK);
    let (yaw, pitch) = (atan2(sin(at[0] - home[0]), cos(at[0] - home[0])) * k, (at[1] - home[1]) * k);
    let there = yaw.abs() < 1e-3 && pitch.abs() < 1e-3;
    if there { (home, true) } else { ([home[0] + yaw, home[1] + pitch], false) }
}

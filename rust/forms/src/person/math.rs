//! Vectors and turns (unit quaternions, x y z w as glTF has them) for the characters' bones (today's `lib/character/rig/math.ts`), each sum in
//! today's order. Pure.
use base::sums::{acos, atan2, cos, exp, sin, sqrt};

pub type V3 = [f64; 3];
pub type Quat = [f64; 4];

pub const RAD: f64 = std::f64::consts::PI / 180.0;
pub const TAU: f64 = std::f64::consts::PI * 2.0;
pub const PI: f64 = std::f64::consts::PI;

/// The greater and the lesser as today's `Math.max` and `Math.min` give them (no number: none; of the two noughts, the one they take).
pub fn most(a: f64, b: f64) -> f64 {
    if a > b || (a == b && a.is_sign_positive()) {
        a
    } else if b >= a {
        b
    } else {
        f64::NAN
    }
}
pub fn least(a: f64, b: f64) -> f64 {
    if a < b || (a == b && a.is_sign_negative()) {
        a
    } else if b <= a {
        b
    } else {
        f64::NAN
    }
}
/// Today's `Math.sign`.
pub fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}
/// Today's `Math.hypot` of two, three, four.
pub fn hypot2(a: f64, b: f64) -> f64 {
    base::sums::length([a, b])
}
pub fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    least(hi, most(lo, v))
}
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
/// 0 to 1, starting and ending gently.
pub fn ease(t: f64) -> f64 {
    let c = clamp(t, 0.0, 1.0);
    c * c * (3.0 - 2.0 * c)
}
/// 0 at `lo`, 1 at `hi`, gently.
pub fn between(lo: f64, hi: f64, v: f64) -> f64 {
    ease((v - lo) / (hi - lo))
}
/// How much of the way to a target something gets in `dt` s, catching up `rate` times a second.
pub fn toward(rate: f64, dt: f64) -> f64 {
    1.0 - exp(-rate * dt)
}
/// Something on its way to a target, with a speed of its own: it starts and stops gently, and never swings past.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Eased {
    pub v: f64,
    pub d: f64,
}
pub fn eased(v: f64) -> Eased {
    Eased { v, d: 0.0 }
}
/// It `dt` s later, going to `to`, `rate` times a second or so.
pub fn chase(s: Eased, to: f64, rate: f64, dt: f64) -> Eased {
    let off = s.v - to;
    let k = s.d + rate * off;
    let e = exp(-rate * dt);
    let v = to + (off + k * dt) * e;
    let d = (s.d - k * rate * dt) * e;
    if (v - to).abs() < 1e-5 && d.abs() < 1e-4 { Eased { v: to, d: 0.0 } } else { Eased { v, d } }
}

pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
/// `a` and `k` times `b`.
pub fn add_k(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn length(a: V3) -> f64 {
    base::sums::length(a)
}
pub fn unit(a: V3) -> V3 {
    let n = length(a);
    let n = if n == 0.0 || n.is_nan() { 1.0 } else { n };
    [a[0] / n, a[1] / n, a[2] / n]
}
pub fn mix3(a: V3, b: V3, t: f64) -> V3 {
    [mix(a[0], b[0], t), mix(a[1], b[1], t), mix(a[2], b[2], t)]
}
/// `a` less what of it goes along the unit `n`.
pub fn across(a: V3, n: V3) -> V3 {
    add_k(a, n, -dot(a, n))
}

pub const NO_TURN: Quat = [0.0, 0.0, 0.0, 1.0];
/// `a` after `b`: b's turn first, in a's frame (a parent's turn times its child's).
pub fn times(a: Quat, b: Quat) -> Quat {
    [
        a[3] * b[0] + a[0] * b[3] + a[1] * b[2] - a[2] * b[1],
        a[3] * b[1] - a[0] * b[2] + a[1] * b[3] + a[2] * b[0],
        a[3] * b[2] + a[0] * b[1] - a[1] * b[0] + a[2] * b[3],
        a[3] * b[3] - a[0] * b[0] - a[1] * b[1] - a[2] * b[2],
    ]
}
pub fn undo(q: Quat) -> Quat {
    [-q[0], -q[1], -q[2], q[3]]
}
pub fn turn(q: Quat, v: V3) -> V3 {
    let [x, y, z, w] = q;
    let tx = 2.0 * (y * v[2] - z * v[1]);
    let ty = 2.0 * (z * v[0] - x * v[2]);
    let tz = 2.0 * (x * v[1] - y * v[0]);
    [v[0] + w * tx + y * tz - z * ty, v[1] + w * ty + z * tx - x * tz, v[2] + w * tz + x * ty - y * tx]
}
pub fn about(axis: V3, angle: f64) -> Quat {
    let s = sin(angle / 2.0);
    [axis[0] * s, axis[1] * s, axis[2] * s, cos(angle / 2.0)]
}
pub fn turn_x(a: f64) -> Quat {
    [sin(a / 2.0), 0.0, 0.0, cos(a / 2.0)]
}
pub fn turn_y(a: f64) -> Quat {
    [0.0, sin(a / 2.0), 0.0, cos(a / 2.0)]
}
pub fn turn_z(a: f64) -> Quat {
    [0.0, 0.0, sin(a / 2.0), cos(a / 2.0)]
}
pub fn normal(q: Quat) -> Quat {
    let n = base::sums::length(q);
    let n = if n == 0.0 || n.is_nan() { 1.0 } else { n };
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}
/// From one turn to another, the short way round, as fast all the way.
pub fn blend(a: Quat, b: Quat, t: f64) -> Quat {
    if t <= 0.0 {
        return a;
    }
    if t >= 1.0 {
        return b;
    }
    let d = a[0] * b[0] + a[1] * b[1] + a[2] * b[2] + a[3] * b[3];
    let (mut p, mut q) = (1.0 - t, t);
    let angle = acos(least(1.0, d.abs()));
    if angle > 0.05 {
        (p, q) = (sin(p * angle) / sin(angle), sin(q * angle) / sin(angle));
    }
    if d < 0.0 {
        q = -q;
    }
    normal([a[0] * p + b[0] * q, a[1] * p + b[1] * q, a[2] * p + b[2] * q, a[3] * p + b[3] * q])
}
/// The shortest turn that takes one way to another.
pub fn arc(from: V3, to: V3) -> Quat {
    let d = dot(from, to);
    if d < -0.99999 {
        return about(unit(cross(if from[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }, from)), PI);
    }
    let c = cross(from, to);
    normal([c[0], c[1], c[2], 1.0 + d])
}
/// The turn whose x, y and z go these ways (at right angles).
pub fn facing(x: V3, y: V3, z: V3) -> Quat {
    let t = x[0] + y[1] + z[2];
    if t > 0.0 {
        let s = sqrt(t + 1.0) * 2.0;
        return normal([(y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s, s / 4.0]);
    }
    if x[0] > y[1] && x[0] > z[2] {
        let s = sqrt(1.0 + x[0] - y[1] - z[2]) * 2.0;
        return normal([s / 4.0, (y[0] + x[1]) / s, (z[0] + x[2]) / s, (y[2] - z[1]) / s]);
    }
    if y[1] > z[2] {
        let s = sqrt(1.0 + y[1] - x[0] - z[2]) * 2.0;
        return normal([(y[0] + x[1]) / s, s / 4.0, (z[1] + y[2]) / s, (z[0] - x[2]) / s]);
    }
    let s = sqrt(1.0 + z[2] - x[0] - y[1]) * 2.0;
    normal([(z[0] + x[2]) / s, (z[1] + y[2]) / s, s / 4.0, (x[1] - y[0]) / s])
}
/// Seen in a mirror: left for right.
pub fn mirrored(q: Quat) -> Quat {
    [q[0], -q[1], -q[2], q[3]]
}
/// The shortest way from one angle to another.
pub fn turn_to(from: f64, to: f64) -> f64 {
    atan2(sin(to - from), cos(to - from))
}

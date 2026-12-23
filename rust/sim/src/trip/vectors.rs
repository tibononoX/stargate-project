//! Sums the trip's parts share, as today's makes them: places of three numbers, the greater and the lesser, an eased step.
use base::sums::length;

pub type V3 = [f64; 3];

pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn scaled(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn less(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn unit(a: V3) -> V3 {
    scaled(a, 1.0 / or_one(length(a)))
}
/// Today's `v || 1`.
pub(super) fn or_one(v: f64) -> f64 {
    if v == 0.0 || v.is_nan() { 1.0 } else { v }
}
/// The greater and the lesser as today's `Math.max` and `Math.min` give them (of two zeros, the one above and the one below).
pub fn most(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if b > a || (a == b && a.is_sign_negative()) {
        b
    } else {
        a
    }
}
pub fn least(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if b < a || (a == b && b.is_sign_negative()) {
        b
    } else {
        a
    }
}
/// Today's own `smooth`: 0 to 1 between two, eased.
pub fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = least(1.0, most(0.0, (v - a) / (b - a)));
    t * t * (3.0 - 2.0 * t)
}

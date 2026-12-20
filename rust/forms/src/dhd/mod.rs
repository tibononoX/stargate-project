//! The DHD, the gate's dialling pedestal (today's `web/src/lib/dhd/`): its measures and where each key is (`layout`), it as triangles (`mesh`, made of
//! `shell`, `head` and `stand`), what is drawn on its keys (`symbols`), the light on it and what is lit (`look`), where it stands and how it is seen
//! (`place`, `pose`), how its panel comes up (`rise`). Nothing here draws. Held to today's to the last place: `tests/dhd.rs`.
pub mod head;
pub mod layout;
pub mod look;
pub mod mesh;
pub mod picture;
pub mod place;
pub mod pose;
pub mod rise;
pub mod shell;
pub mod stand;
pub mod symbols;
pub mod told;

use base::sums::length;

pub type V3 = [f64; 3];
pub type Quat = [f64; 4];

pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// (`x || 1`: what is nothing, or no number, is 1.)
pub(crate) fn or_one(n: f64) -> f64 {
    if n == 0.0 || n.is_nan() { 1.0 } else { n }
}
pub(crate) fn unit(a: V3) -> V3 {
    let n = or_one(length(a));
    [a[0] / n, a[1] / n, a[2] / n]
}
/// (Its own share kept, not `sums::smooth`'s: today's.)
pub(crate) fn smooth(t: f64) -> f64 {
    let k = least(1.0, most(0.0, t));
    k * k * (3.0 - 2.0 * k)
}
/// JavaScript's `Math.min`: no number if either is none, -0 under 0.
pub(crate) fn least(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b || (a == b && a.is_sign_negative()) {
        a
    } else {
        b
    }
}
/// JavaScript's `Math.max`.
pub(crate) fn most(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b || (a == b && a.is_sign_positive()) {
        a
    } else {
        b
    }
}
/// JavaScript's `Math.sign`: 0 and what is no number as they are.
pub(crate) fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// The turn whose x, y and z go these ways (today's `character/rig/math.ts` `facing`).
pub(crate) fn facing(x: V3, y: V3, z: V3) -> Quat {
    let t = x[0] + y[1] + z[2];
    if t > 0.0 {
        let s = f64::sqrt(t + 1.0) * 2.0;
        return normal([(y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s, s / 4.0]);
    }
    if x[0] > y[1] && x[0] > z[2] {
        let s = f64::sqrt(1.0 + x[0] - y[1] - z[2]) * 2.0;
        return normal([s / 4.0, (y[0] + x[1]) / s, (z[0] + x[2]) / s, (y[2] - z[1]) / s]);
    }
    if y[1] > z[2] {
        let s = f64::sqrt(1.0 + y[1] - x[0] - z[2]) * 2.0;
        return normal([(y[0] + x[1]) / s, s / 4.0, (z[1] + y[2]) / s, (z[0] - x[2]) / s]);
    }
    let s = f64::sqrt(1.0 + z[2] - x[0] - y[1]) * 2.0;
    normal([(z[0] + x[2]) / s, (z[1] + y[2]) / s, s / 4.0, (x[1] - y[0]) / s])
}
fn normal(q: Quat) -> Quat {
    let n = or_one(length(q));
    [q[0] / n, q[1] / n, q[2] / n, q[3] / n]
}
pub(crate) fn undo(q: Quat) -> Quat {
    [-q[0], -q[1], -q[2], q[3]]
}
pub(crate) fn turn(q: Quat, v: V3) -> V3 {
    let [x, y, z, w] = q;
    let tx = 2.0 * (y * v[2] - z * v[1]);
    let ty = 2.0 * (z * v[0] - x * v[2]);
    let tz = 2.0 * (x * v[1] - y * v[0]);
    [v[0] + w * tx + y * tz - z * ty, v[1] + w * ty + z * tx - x * tz, v[2] + w * tz + x * ty - y * tx]
}
/// JavaScript's `Math.round` whole: `sums::round`, and what is rounded to nothing from under it is -0, as there.
pub(crate) fn rounded(x: f64) -> f64 {
    let r = base::sums::round(x);
    if r == 0.0 && x.is_sign_negative() { -0.0 } else { r }
}

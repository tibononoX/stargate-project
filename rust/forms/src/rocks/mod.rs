//! The rocks and stones of a world, made by code as rocks are made: cracks cut a block out of its bedrock, flat sides nearly square to one another; its
//! corners and its edges break off; then weather, water, ice or wind rounds it. Each world has its own kinds of them, by its seed, its rocks and its
//! grounds (`kinds.rs`; docs/plant-maker-plan/06-stones.md), each kind a few forms.
pub mod arches;
pub mod breaks;
pub mod families;
pub mod grain;
pub mod kinds;
pub mod laws;
pub mod looks;
pub mod skin;
pub mod shape;
pub mod solid;
pub mod ways;
pub mod whole;

use base::sums::{cos, length, sin};

pub type V3 = [f64; 3];
pub(crate) fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub(crate) fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub(crate) fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub(crate) fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// (By one over its length, as today's: none, itself.)
pub(crate) fn unit(a: V3) -> V3 {
    let l = length(a);
    mul(a, 1.0 / if l == 0.0 { 1.0 } else { l })
}
pub(crate) fn mix(a: V3, b: V3, t: f64) -> V3 {
    add(a, mul(sub(b, a), t))
}
pub(crate) fn spun(v: V3, axis: V3, a: f64) -> V3 {
    let (c, s) = (cos(a), sin(a));
    add(add(mul(v, c), mul(cross(axis, v), s)), mul(axis, dot(axis, v) * (1.0 - c)))
}
pub(crate) fn smooth(a: f64, b: f64, v: f64) -> f64 {
    let t = ((v - a) / (b - a)).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How deep under its ground a rock goes on, of its model: what is lower is left out.
pub(crate) const SUNK: f64 = 0.22;

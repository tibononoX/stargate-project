//! The rocks of a world, made by code as rocks are made (today's `rocks/make.ts`): cracks cut a block out of its bedrock, flat sides nearly square to
//! one another; its corners and its edges break off; then weather rounds it. Each bedrock breaks its own way, and each world has its own of them, by
//! its seed: ten forms, four worn round, four as they broke, two of stones. Held to today's to the last place: `tests/rocks.rs`.
pub mod breaks;
pub mod grain;
pub mod skin;
pub mod shape;
pub mod solid;
pub mod whole;

use base::sums::{cos, length, sin};
use rules::environment::Rock;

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

/// The forms each world has of its own: worn round by weather, then as they broke (the last of these its bedrock showing); its stones, worn and broken.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Rock,
    Rock2,
    Rock3,
    Rock4,
    Rock5,
    Rock6,
    Rock7,
    Rock8,
    Stone,
    Stone2,
}
pub const FORMS: [Form; 10] = [Form::Rock, Form::Rock2, Form::Rock3, Form::Rock4, Form::Rock5, Form::Rock6, Form::Rock7, Form::Rock8, Form::Stone, Form::Stone2];
/// Those that are stones: the last of the forms.
pub const STONES: usize = 2;
/// The ball each form fills, over its ground, whatever its bedrock and its world: its middle's height, its radius (a model some metre big).
pub const BALLS: [(f64, f64); 10] = [(0.27, 0.62), (0.4, 0.6), (0.17, 0.72), (0.25, 0.7), (0.27, 0.6), (0.2, 0.68), (0.26, 0.72), (0.34, 0.74), (0.1, 0.62), (0.1, 0.62)];
/// How deep under its ground a rock goes on, of its model: what is lower is left out.
pub(crate) const SUNK: f64 = 0.22;

/// How a bedrock breaks and wears. `wide`, `thick`: its blocks' other two lengths for the longest; `askew`: how far off square its cracks run, radians;
/// `bed`: how thick its beds are, of its blocks' length (0: none to see); `rim`: how wide the soft rim of its broken edges is; `chips`, `corners`: how
/// many of its edges and corners broke off; `wear`: how round weather makes it; `rough`: how uneven it then is.
#[derive(Clone, Copy, Debug)]
pub struct Style {
    pub wide: f64,
    pub thick: f64,
    pub askew: f64,
    pub bed: f64,
    pub rim: f64,
    pub chips: u32,
    pub corners: u32,
    pub wear: u32,
    pub rough: f64,
}
pub fn style_of(rock: Rock) -> Style {
    let s = |wide, thick, askew, bed, rim, chips, corners, wear, rough| Style { wide, thick, askew, bed, rim, chips, corners, wear, rough };
    match rock {
        Rock::Granite => s(0.82, 0.68, 0.2, 0.0, 0.03, 8, 6, 6, 0.05),
        Rock::Basalt => s(0.86, 0.74, 0.14, 0.0, 0.026, 6, 4, 4, 0.035),
        Rock::Sandstone => s(0.76, 0.44, 0.14, 0.14, 0.034, 5, 4, 5, 0.04),
        Rock::Limestone => s(0.74, 0.52, 0.17, 0.24, 0.036, 8, 5, 5, 0.07),
        Rock::Slate => s(0.62, 0.2, 0.26, 0.085, 0.014, 5, 4, 1, 0.015),
        Rock::Quartz => s(0.74, 0.6, 0.36, 0.0, 0.02, 7, 6, 2, 0.025),
    }
}

//! A low's fronts as it winds them: its own steep line, some way off its middle, turned round it by a turn that dies off slowly outwards. The card's twin is
//! `world/rules/weather.wgsl` `frontOf_`; here only what places the next wave on the last one's front.
use base::sums::{cos, far, sin, smooth, sqrt};

/// How far it winds its warmth at its middle, whole: one comma, never a whorl.
pub const WOUND: f64 = 250.0 * std::f64::consts::PI / 180.0;
/// How far its steep line lies from its middle at the last, radii; how steeply its cold arm and its warm one fall away; over how much they bend.
pub const OFF: f64 = 0.75;
pub const FALLS: [f64; 2] = [0.5, 0.22];
pub const BENDS: f64 = 0.35;
/// How long its cold front and its warm one are, radii.
pub const COLD: f64 = 2.9;
pub const WARM: f64 = 1.7;

pub fn off(age: f64) -> f64 {
    OFF * smooth(0.05, 0.75, age)
}
/// How far under its middle its steep line lies before it is wound, so far along it (downstream), radii.
pub fn line(x: f64, off: f64) -> f64 {
    let s = sqrt(x * x + BENDS * BENDS);
    let falls = FALLS[0] + (FALLS[1] - FALLS[0]) * (0.5 + 0.5 * x / s);
    -off - falls * (s - BENDS)
}
/// Where a place of that line lies once wound: downstream and poleward of the middle, radii.
pub fn laid(x: f64, wound: f64, off: f64) -> [f64; 2] {
    let y = line(x, off);
    let u = far(x, y);
    let a = wound / (1.0 + u * u);
    let (s, c) = (sin(a), cos(a));
    [c * x - s * y, s * x + c * y]
}

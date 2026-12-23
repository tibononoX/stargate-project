//! A foot through the air (today's `feet.ts` `swings`, its measured curves).
use super::{Foot, Gait, Land, Spot, ankle_on, placed, rocker};
use base::sums::{cos, power, sin};
use forms::person::math::{PI, RAD, chase, clamp, ease, eased, hypot2, least, mix, most, toward, turn_to};
use forms::person::pose::FootAt;

/// A smooth curve through points (t, value), t rising.
pub fn curve(points: &[[f64; 2]], t: f64) -> f64 {
    let n = points.len();
    if t <= points[0][0] {
        return points[0][1];
    }
    if t >= points[n - 1][0] {
        return points[n - 1][1];
    }
    let mut i = 1;
    while points[i][0] < t {
        i += 1;
    }
    let ([t0, a], [t1, b]) = (points[i - 1], points[i]);
    let slope = |j: usize| {
        let (p, q) = (points[j.saturating_sub(1)], points[(j + 1).min(n - 1)]);
        (q[1] - p[1]) / (q[0] - p[0])
    };
    let h = t1 - t0;
    let s = (t - t0) / h;
    let s2 = s * s;
    let s3 = s2 * s;
    (2.0 * s3 - 3.0 * s2 + 1.0) * a + (s3 - 2.0 * s2 + s) * h * slope(i - 1) + (3.0 * s2 - 2.0 * s3) * b + (s3 - s2) * h * slope(i)
}
/// A foot's way forward through the air, from the toes leaving the ground (0) to the heel coming down (1): the ankle ahead of the hip and over the
/// ground (m), the sole's slope (degrees, toes up). A walk at 1.4 m/s; a run at 5.
const WALK_SWING: [[f64; 4]; 9] =
    [[0.0, -0.43, 0.222, -62.0], [0.1, -0.401, 0.258, -55.0], [0.23, -0.33, 0.256, -38.0], [0.36, -0.24, 0.224, -20.0], [0.49, -0.119, 0.166, -6.0], [0.615, 0.037, 0.121, 2.0], [0.745, 0.176, 0.106, 8.0], [0.87, 0.245, 0.11, 14.0], [1.0, 0.261, 0.111, 17.0]];
const RUN_SWING: [[f64; 4]; 13] = [
    [0.0, -0.467, 0.215, -72.0],
    [0.086, -0.543, 0.31, -80.0],
    [0.181, -0.557, 0.425, -92.0],
    [0.277, -0.47, 0.48, -96.0],
    [0.372, -0.35, 0.487, -93.0],
    [0.454, -0.234, 0.437, -82.0],
    [0.536, -0.106, 0.352, -61.0],
    [0.618, 0.056, 0.286, -37.0],
    [0.7, 0.228, 0.264, -14.0],
    [0.782, 0.366, 0.257, 4.0],
    [0.864, 0.43, 0.236, 13.0],
    [0.932, 0.41, 0.186, 14.0],
    [1.0, 0.33, 0.112, 12.0],
];
/// The sole's slope while the foot is on the ground, from the heel's strike (0) to the toes leaving (1), degrees.
const WALK_STANCE: [[f64; 2]; 10] = [[0.0, 17.0], [0.06, 9.0], [0.13, 0.0], [0.3, 0.0], [0.52, 0.0], [0.66, -6.0], [0.77, -19.0], [0.86, -34.0], [0.94, -50.0], [1.0, -62.0]];
const RUN_STANCE: [[f64; 2]; 9] = [[0.0, 12.0], [0.08, 5.0], [0.16, 0.0], [0.4, 0.0], [0.5, -4.0], [0.65, -18.0], [0.8, -40.0], [0.91, -58.0], [1.0, -72.0]];
/// One of a swing's three curves: 1 ahead, 2 up, 3 the sole's slope.
fn column(rows: &[[f64; 4]], k: usize) -> Vec<[f64; 2]> {
    rows.iter().map(|r| [r[0], r[k]]).collect()
}

/// What a stride asks of a foot in the air: its gait, how much the step goes the way the foot points (1 ahead, -1 back), how long it is against
/// the gait's own, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Manner {
    pub gait: Gait,
    pub ahead: f64,
    pub long: f64,
}
/// How far along the ground a foot is, `u` through the air: from the hips' and the ankle's measured ways.
fn along_at(gait: &Gait, u: f64) -> f64 {
    let one = |rows: &[[f64; 4]], run: bool| {
        let s = column(rows, 1);
        let (a, b) = (s[0][1], s[s.len() - 1][1]);
        let c = (curve(&s, u) - a) / (b - a);
        // (The hips' way meanwhile, against the foot's under them.)
        let hips = gait.stride * (1.0 - gait.duty);
        let own = if run { 0.75 } else { 0.62 * least(1.0, gait.full) };
        (hips * u + own * c) / (hips + own)
    };
    mix(one(&WALK_SWING, false), one(&RUN_SWING, true), gait.run)
}
/// How high it goes over a straight way, and how much its sole turns more, at `u`.
fn lift_at(gait: &Gait, u: f64) -> (f64, f64) {
    let one = |rows: &[[f64; 4]]| {
        let (up, pitch) = (column(rows, 2), column(rows, 3));
        (curve(&up, u) - mix(up[0][1], up[up.len() - 1][1], u), (curve(&pitch, u) - mix(pitch[0][1], pitch[pitch.len() - 1][1], u)) * RAD)
    };
    let (w, r) = (one(&WALK_SWING), one(&RUN_SWING));
    (mix(w.0, r.0, gait.run), mix(w.1, r.1, gait.run))
}
/// The sole's slope as it comes down, and through its time on the ground, `t` 0 to 1.
pub fn stance_slope(gait: &Gait, t: f64) -> f64 {
    mix(curve(&WALK_STANCE, t), curve(&RUN_STANCE, t), gait.run) * least(1.0, gait.full) * RAD
}
/// How fast a foot on its way can be steered elsewhere, m/s; he steps up no higher than this, m.
const STEERS: f64 = 4.0;

/// What is round a foot in the air: the one on the ground, which it goes round, and which way that is; the ground; him; no higher than `roof`,
/// if it can (his knees deep in a landing, it would be at his hip).
pub struct Round<'a> {
    pub other: Option<&'a Foot>,
    pub aside: [f64; 2],
    pub g: &'a Land<'a>,
    pub dt: f64,
    pub roof: f64,
}
/// In the air, `by` further along (0 to 1 in all), to come down on `to` pointing `heading` (today's `swings`). `how`: a stride's; none: a small
/// step.
pub fn swings(f: &Foot, by: f64, to: &Spot, heading: f64, how: Option<&Manner>, r: &Round) -> Foot {
    let Round { g, dt, .. } = *r;
    let Some(a) = f.from else { return *f };
    let u = least(1.0, f.u + by);
    // (Where it is going changes as he does: it follows, but for a step it is already over.)
    let (tx, tz) = (to.x - f.aim.x, to.z - f.aim.z);
    let aim = if f.u == 0.0 || u < 0.55 || (to.y - f.aim.y).abs() < 0.04 || hypot2(tx, tz) > 0.4 || (tx * cos(heading) - tz * sin(heading)).abs() > 0.15 { *to } else { f.aim };
    let off = hypot2(aim.x - f.on.x, aim.z - f.on.z);
    let s = how.map_or_else(|| ease(u), |how| along_at(&how.gait, u));
    // (No faster than a leg goes.)
    let k = if f.u == 0.0 { 1.0 } else { least(toward(22.0, dt), (STEERS * dt) / most(0.1, s) / most(1e-3, off)) };
    let mut on = Spot { x: mix(f.on.x, aim.x, k), y: mix(f.on.y, aim.y, k), z: mix(f.on.z, aim.z, k), grade: [mix(f.on.grade[0], aim.grade[0], k), mix(f.on.grade[1], aim.grade[1], k)] };
    // (It comes down on what is really there.)
    if u >= 1.0 {
        on = if off < 0.2 { aim } else { Spot { y: g.at(on.x, on.z), ..on } };
    }
    // (It turns as it goes, there before it comes down.)
    let point = f.at.heading + turn_to(f.at.heading, heading) * least(1.0, (2.4 * by) / most(by, 1.0 - f.u));
    let lands = how.map_or(0.0, |how| stance_slope(&how.gait, 0.0) * clamp(how.ahead, 0.0, 1.0) * how.long);
    if u >= 1.0 {
        return placed(&Foot { over: eased(0.0), ..*f }, on, point, lands);
    }
    let end = ankle_on(&on, heading, lands);
    let far = hypot2(end[0] - a.x, end[2] - a.z);
    let (mut x, mut z) = (mix(a.x, end[0], s), mix(a.z, end[2], s));
    // Round the leg he stands on, not through it.
    if let Some(other) = r.other {
        let near = hypot2(x - other.at.x, z - other.at.z);
        let apart = 0.155 * power(sin(PI * least(1.0, u * 1.15 + 0.05)), 0.5);
        if near < apart {
            x += r.aside[0] * (apart - near);
            z += r.aside[1] * (apart - near);
        }
    }
    let rise = on.y - a.ground.y;
    // Up a step it rises early, down one it comes late.
    let base = mix(a.y, end[1], if rise > 0.05 { mix(u, ease(u / 0.6), 0.8) } else if rise < -0.05 { mix(u, ease((u - 0.3) / 0.7), 0.85) } else { u });
    let lift = how.map_or_else(|| (sin(PI * u) * mix(0.022, 0.06, least(1.0, far / 0.3)), -sin(PI * u) * (1.0 - u) * mix(5.0, 16.0, least(1.0, far / 0.3)) * RAD), |how| lift_at(&how.gait, u));
    let full = how.map_or(1.0, |how| how.gait.full * mix(0.35, 1.0, how.long));
    let ahead = how.map_or(1.0, |how| clamp(how.ahead, 0.0, 1.0));
    let slope = mix(a.slope, lands, if how.is_some() { ease(u / 0.9) } else { ease(u * 1.6) }) + lift.1 * least(1.0, full) * mix(0.25, 1.0, ahead);
    let path = base + lift.0 * full * mix(0.6, 1.0, ahead);
    // Over whatever its sole is over.
    let need = g.at(x, z) + rocker(slope).1 * 0.97 + 0.012 * sin(PI * u);
    let over = chase(f.over, most(0.0, need - path), 45.0, dt);
    let y = most(least(path + over.v, r.roof), need - 0.02);
    Foot { at: FootAt { x, y, z, heading: point, slope, bend: mix(a.bend, 0.0, ease(u / 0.3)), grade: [mix(a.ground.grade[0], on.grade[0], u), mix(a.ground.grade[1], on.grade[1], u)], knee: f.at.knee }, planted: false, u, on, aim, over, ..*f }
}

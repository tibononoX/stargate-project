//! From one way of moving to another (today's `recorded.ts`, its `Ease`): what differs goes as a spring does that never swings, from the speed
//! it had.
use crate::person::motion::Legs;
use base::sums::{atan2, exp};
use forms::person::math::{NO_TURN, Quat, V3, about, add_k, least, length, scale, sub, times, turn, turn_y, undo};
use forms::person::pose::Posed;
use forms::person::skeleton::{BONES, Sided, sided};

pub(super) const ANKLES: [usize; 2] = [sided(Sided::Foot, 0), sided(Sided::Foot, 1)];

/// His legs as he is, facing `facing`, the ground at `level` (m): a foot near it is down.
pub fn legs_of(pose: &Posed, went: Option<&Going>, facing: f64, level: f64, size: f64) -> Legs {
    let back = turn_y(-facing);
    [0, 1].map(|side| {
        let ankle = pose.at[ANKLES[side]];
        let at = scale(turn(back, [ankle[0] - pose.at[0][0], ankle[1] - level, ankle[2] - pose.at[0][2]]), 1.0 / size);
        (at, match went {
            Some(went) if at[1] > 0.17 => scale(turn(back, went.ankles[side]), 1.0 / size),
            _ => [0.0; 3],
        })
    })
}

/// What differs, and how fast that changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fading {
    pub x: V3,
    pub v: V3,
}
/// What differs as he goes from one way of moving to another: each bone's turn (as an axis as long as its angle), his hips' place; for how
/// long, s. His feet go over by themselves (`footing`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ease {
    pub turns: [Fading; BONES],
    pub hips: Fading,
    pub gone: f64,
}
const FADES: f64 = 15.0;
/// An ease is over after this long, s.
const OVER: f64 = 0.6;
pub(super) fn fading(f: &Fading, t: f64) -> V3 {
    scale(add_k(f.x, add_k(f.v, f.x, FADES), t), exp(-FADES * t))
}
/// A turn as an axis as long as its angle, and back.
pub(super) fn axis_of([x, y, z, w]: Quat) -> V3 {
    let s = length([x, y, z]);
    let k = if s < 1e-6 { 2.0 } else { (2.0 * atan2(if w < 0.0 { -s } else { s }, w.abs())) / s };
    [x * k, y * k, z * k]
}
pub(super) fn of_axis(a: V3) -> Quat {
    let angle = length(a);
    if angle < 1e-6 { NO_TURN } else { about(scale(a, 1.0 / angle), angle) }
}
/// How a pose goes on: how fast each bone turns (none: not said), his hips and his ankles go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Going {
    pub turns: Option<[V3; BONES]>,
    pub hips: V3,
    pub ankles: [V3; 2],
}
pub fn going_from(was: &Posed, now: &Posed, dt: f64) -> Going {
    let ankle = |b: usize| scale(sub(now.at[b], was.at[b]), 1.0 / dt);
    Going { turns: Some(std::array::from_fn(|b| scale(axis_of(times(now.turns[b], undo(was.turns[b]))), 1.0 / dt))), hips: scale(sub(now.at[0], was.at[0]), 1.0 / dt), ankles: [ankle(ANKLES[0]), ankle(ANKLES[1])] }
}
/// One ease on from another `dt` s later; none once it is over.
pub fn eased_on(e: Option<&Ease>, dt: f64) -> Option<Ease> {
    e.filter(|e| e.gone + dt < OVER).map(|e| Ease { gone: e.gone + dt, ..*e })
}
fn capped(v: V3, most: f64) -> V3 {
    let long = length(v);
    scale(v, least(1.0, most / if long == 0.0 { 1.0 } else { long }))
}
/// From `was`, `dt` s ago, which went on as `went`, to `now`, which goes on as `goes`.
pub fn ease_from(was: &Posed, went: Option<&Going>, now: &Posed, goes: &Going, dt: f64) -> Ease {
    let turned = went.and_then(|w| w.turns);
    let turns = std::array::from_fn(|b| Fading {
        x: axis_of(times(turned.map_or(was.turns[b], |t| times(of_axis(scale(t[b], dt)), was.turns[b])), undo(now.turns[b]))),
        v: turned.map_or([0.0; 3], |t| capped(sub(t[b], goes.turns.map_or([0.0; 3], |g| g[b])), 14.0)),
    });
    let hips = match went {
        Some(went) => Fading { x: sub(add_k(was.at[0], went.hips, dt), now.at[0]), v: capped(sub(went.hips, goes.hips), 6.0) },
        None => Fading { x: sub(was.at[0], now.at[0]), v: [0.0; 3] },
    };
    Ease { turns, hips, gone: 0.0 }
}

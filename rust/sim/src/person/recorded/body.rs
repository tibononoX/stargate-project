//! His body as a recording has it, and his feet where they hold (today's `recorded.ts`: `jointed`, `footed`, `recordedBody`).
use super::eases::{ANKLES, Ease, Going, axis_of, fading, of_axis};
use super::{Recorded, on_from, style_of};
use crate::person::feet::Land;
use crate::person::footing::{FootTo, Footing, Leg, Stepped, ankled, slack_of, stepped};
use crate::person::motion::{KEPT, Motion, bone_kept, kept_of};
use crate::person::style::styled;
use forms::person::math::{NO_TURN, Quat, V3, add, add_k, blend, clamp, hypot2, least, length, scale, sub, times, toward, turn, turn_x, turn_y, turn_z, undo};
use forms::person::model::Model;
use forms::person::pose::{Grade, Posed, limb, tilt_of};
use forms::person::skeleton::{BONES, Sided, parent, sided};

/// The way a knee goes: as the thigh and the shin have it, never turned back.
fn knee_way(turns: &[Quat; BONES], thigh: usize, shin: usize) -> V3 {
    add_k(add_k(turn(turns[thigh], [0.0, 0.0, 1.0]), turn(turns[shin], [0.0, 0.0, 1.0]), 0.6), turn(turns[0], [0.0, 0.0, 1.0]), 0.5)
}
/// Every joint from the bones' turns and the hips' place; his legs to where his ankles are.
pub fn jointed(model: &Model, mut turns: [Quat; BONES], hips: V3, ankles: Option<[V3; 2]>) -> Posed {
    let offsets = &model.offsets;
    let mut at = [hips; BONES];
    for b in 1..BONES {
        if let Some(p) = parent(b) {
            at[b] = add(at[p], turn(turns[p], offsets[b]));
        }
    }
    for (side, ankle) in ankles.iter().flatten().enumerate() {
        let [thigh, shin, foot, toes] = [Sided::UpperLeg, Sided::LowerLeg, Sided::Foot, Sided::Toes].map(|b| sided(b, side));
        let pole = knee_way(&turns, thigh, shin);
        let (upper, lower, _) = limb(at[thigh], *ankle, length(offsets[shin]), length(offsets[foot]), pole, false);
        turns[thigh] = upper;
        turns[shin] = lower;
        for b in [shin, foot, toes] {
            if let Some(p) = parent(b) {
                at[b] = add(at[p], turn(turns[p], offsets[b]));
            }
        }
    }
    Posed { turns, at, points: [0.0; 2] }
}

/// What his feet are given to hold by: how each held (`was`), him as last drawn and how that went on (`shown`), whether each should be down, how
/// fast each ankle goes, how long until each is down; `cut`: where they should be comes from somewhere else than before; the ground's height
/// under a side's foot; `carries`: he has just gone over to another way of moving, one foot holds until the other is down; `boots`: his ankles
/// and toes as boots let them, else as they are; `still`: he stands; `ups`: the way up from the ground under each.
pub struct Feet<'a> {
    pub was: [Option<Footing>; 2],
    pub shown: (&'a Posed, Option<&'a Going>),
    pub down: [bool; 2],
    pub goes: [V3; 2],
    pub until: Option<[f64; 2]>,
    pub cut: bool,
    pub top: &'a dyn Fn(f64, f64, usize) -> f64,
    pub dt: f64,
    pub carries: bool,
    pub boots: bool,
    pub still: bool,
    pub ups: Option<[V3; 2]>,
}
/// One foot of `footed`.
fn foot_held(model: &Model, now: &Posed, turns: &mut [Quat; BONES], hips: V3, f: &Feet, side: usize, settles: Option<usize>) -> Stepped {
    let (foot, b) = (sided(Sided::Foot, side), ANKLES[side]);
    let hip = add(hips, turn(turns[0], model.offsets[sided(Sided::UpperLeg, side)]));
    let toes = sided(Sided::Toes, side);
    let up = f.ups.map(|u| u[side]);
    let mut slack = f64::INFINITY;
    if f.boots {
        // (His shin as it will be, his foot where it is, or where it goes.)
        let (thigh, shin) = (sided(Sided::UpperLeg, side), sided(Sided::LowerLeg, side));
        let end = if f.was[side].is_some_and(|w| w.down) { f.shown.0.at[b] } else { now.at[b] };
        let (_, lower, _) = limb(hip, end, length(model.offsets[shin]), length(model.offsets[foot]), knee_way(turns, thigh, shin), false);
        turns[foot] = ankled(lower, turns[foot], up);
        slack = slack_of(lower, turns[foot]);
    }
    let to = FootTo { ankle: now.at[b], foot: turns[foot], toes: turns[toes], bends: f.boots, slack, up, goes: f.goes[side], down: f.down[side], strict: if settles == Some(side) { Some(0.045) } else { None }, until: f.until.map(|u| u[side]) };
    let top = |x: f64, z: f64| (f.top)(x, z, side);
    let needed = f.carries && f.was[side].is_some_and(|w| w.down) && !f.was[1 - side].is_some_and(|w| w.down);
    let s = stepped(f.was[side].as_ref(), (f.shown.0.at[b], f.shown.1.map_or([0.0; 3], |g| g.ankles[side])), &to, f.cut, &Leg { hip, model, side, top: &top }, f.dt, needed);
    turns[foot] = s.foot;
    turns[toes] = s.toes;
    s
}
/// A pose with what is left of an ease, his feet where they hold (today's `footed`).
pub fn footed(model: &Model, now: &Posed, e: Option<&Ease>, f: &Feet) -> (Posed, [Footing; 2]) {
    let mut turns = now.turns;
    let mut hips = now.at[0];
    if let Some(e) = e {
        turns = std::array::from_fn(|b| times(of_axis(fading(&e.turns[b], e.gone)), now.turns[b]));
        hips = add(hips, fading(&e.hips, e.gone));
    }
    // (Standing, one that landed beside its place steps to it: one at a time, the furthest off.)
    let off = [0, 1].map(|side| hypot2(f.shown.0.at[ANKLES[side]][0] - now.at[ANKLES[side]][0], f.shown.0.at[ANKLES[side]][2] - now.at[ANKLES[side]][2]));
    let settles = match f.was {
        [Some(a), Some(b)] if f.still => {
            if !a.down {
                Some(0)
            } else if !b.down {
                Some(1)
            } else if least(a.since, b.since) > 0.22 {
                Some(usize::from(off[0] <= off[1]))
            } else {
                None
            }
        }
        _ => None,
    };
    let made = [0, 1].map(|side| foot_held(model, now, &mut turns, hips, f, side, settles));
    let mut pose = jointed(model, turns, hips, Some([made[0].ankle, made[1].ankle]));
    // (Off the ground, against his shin as it came out: soon after it left.)
    if f.boots {
        for side in 0..2 {
            let Footing { down, since, bend, .. } = made[side].footing;
            if down {
                continue;
            }
            let [shin, foot, toes] = [Sided::LowerLeg, Sided::Foot, Sided::Toes].map(|b| sided(b, side));
            pose.turns[foot] = blend(pose.turns[foot], ankled(pose.turns[shin], pose.turns[foot], f.ups.map(|u| u[side])), clamp((since + f.dt) / 0.05, 0.0, 1.0));
            pose.turns[toes] = times(pose.turns[foot], turn_x(-bend));
            pose.at[toes] = add(pose.at[foot], turn(pose.turns[foot], model.offsets[toes]));
        }
    }
    (pose, [made[0].footing, made[1].footing])
}

/// How far ahead a foot coming down counts, s.
const SOON: f64 = 0.12;
/// His body as the recording has it, in the world: the recording with the ground under his feet, whether each foot is down and how long until it
/// is, how it goes on, the way up from the ground under each foot.
pub struct Body {
    pub pose: Posed,
    pub r: Recorded,
    pub down: [bool; 2],
    pub until: [f64; 2],
    pub goes: Going,
    pub ups: [V3; 2],
}
/// The bone whose turn lays a side's sole along the ground, if it is one.
fn sole_of(b: usize) -> Option<usize> {
    (0..2).find(|side| b == sided(Sided::Foot, *side) || b == sided(Sided::Toes, *side))
}
/// Today's `recordedBody`; `g`: the ground in shares of his size; `dt` s since the last.
pub fn recorded_body(r: &Recorded, motion: &Motion, model: &Model, g: &Land, dt: f64) -> Body {
    let now = motion.moment_at(r.at);
    let (size, level) = (model.size, r.level);
    let way = turn_y(r.heading);
    let mut turns = [NO_TURN; BONES];
    let style = style_of(motion, r);
    let held = r.turned.over(styled(&now, style.as_ref(), r.styled));
    for i in 0..KEPT {
        turns[bone_kept(i)] = times(way, held.turns[i]);
    }
    for side in 0..2 {
        let s = if side == 1 { -1.0 } else { 1.0 };
        let hand = turns[sided(Sided::Hand, side)];
        let fist = 0.55;
        turns[sided(Sided::Fingers, side)] = times(hand, turn_z(-s * fist));
        turns[sided(Sided::Fingertips, side)] = times(turns[sided(Sided::Fingers, side)], turn_z(-s * fist * 1.2));
        turns[sided(Sided::Thumb, side)] = times(hand, times(turn_x(fist * 0.12), turn_z(-s * fist * 0.4)));
    }
    let root = [r.x, level, r.z];
    let hips = add(root, turn(way, held.hips));
    let mut under = r.under;
    let ankles = [0, 1].map(|side| {
        let ankle = add(root, turn(way, held.ankles[side]));
        under[side] += (g.at(ankle[0], ankle[2]) - level - under[side]) * toward(16.0, dt);
        add(ankle, [0.0, under[side], 0.0])
    });
    // His soles along the ground, as the steps worked out lay them: recorded on a floor, his toes stuck out of a slope.
    let tilts: [Grade; 2] = [0, 1].map(|side| {
        let (had, has) = (r.tilts[side], g.grade(ankles[side][0], ankles[side][2]));
        [had[0] + (has[0] - had[0]) * toward(14.0, dt), had[1] + (has[1] - had[1]) * toward(14.0, dt)]
    });
    let laid = tilts.map(tilt_of);
    for (b, q) in turns.iter_mut().enumerate() {
        if let Some(side) = sole_of(b) {
            *q = times(laid[side], *q);
        }
    }
    let pose = jointed(model, turns, scale(hips, size), Some([scale(ankles[0], size), scale(ankles[1], size)]));
    // (His legs' turns as they came out: how they go on is from there.)
    let turns = pose.turns;
    // How it goes on, a moment later.
    let soon = motion.moment_at(on_from(motion, r.at, 1.0, r.turned.back));
    let per = motion.rate * r.rate;
    let later = turn_y(r.heading + soon.heading - now.heading);
    let then = r.turned.over(styled(&soon, style.as_ref(), r.styled));
    let longer = style.map_or(1.0, |s| s.s.stride);
    let on = add(root, turn(turn_y(r.heading - now.heading), [(soon.x - now.x) * longer, 0.0, (soon.z - now.z) * longer]));
    let turned = std::array::from_fn(|b| kept_of(b).map_or([0.0; 3], |i| scale(axis_of(times(times(sole_of(b).map_or(NO_TURN, |side| laid[side]), times(later, then.turns[i])), undo(turns[b]))), per)));
    let foot = |side: usize| if now.down[side] { [0.0; 3] } else { scale(sub(add(on, turn(later, then.ankles[side])), add(root, turn(way, held.ankles[side]))), per * size) };
    let goes = Going { turns: Some(turned), hips: scale(sub(add(on, turn(later, then.hips)), hips), per * size), ankles: [foot(0), foot(1)] };
    let until = [0, 1].map(|side| {
        if now.down[side] {
            return 0.0;
        }
        let mut t = 0.02;
        while t < SOON {
            if motion.moment_at(on_from(motion, r.at, t * per, r.turned.back)).down[side] {
                return t;
            }
            t += 0.02;
        }
        SOON
    });
    Body { pose, r: Recorded { under, tilts, ..*r }, down: now.down, until, goes, ups: [turn(laid[0], [0.0, 1.0, 0.0]), turn(laid[1], [0.0, 1.0, 0.0])] }
}

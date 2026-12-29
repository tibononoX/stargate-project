//! The model in a pose (today's `rig/model.ts` `skinOf`, `carried`): every joint of it for the card, three rows of four each.
use super::math::{NO_TURN, Quat, V3, add, blend, dot, least, most, scale, sub, times, turn, undo, unit};
use super::model::{Extra, Model};
use super::skeleton;
use base::sums::{atan2, cos, sin, sqrt};

/// What the first finger's joints are named by.
const FIRST: &str = "Index";
/// Where a bent joint is widened, as a bent tube is across the bend.
fn widened(a: Quat, b: Quat) -> f64 {
    let d = (dot(turn(a, [0.0, 1.0, 0.0]), turn(b, [0.0, 1.0, 0.0])) + 1.0).abs() / 2.0;
    least(1.35, 1.0 / most(0.5, sqrt(d)))
}
/// Every joint of the model for the card, three rows each (12 numbers a joint): from the pose it was made in to where `turns` (each bone's, in the
/// world) and the hips take it. `swings`: how far each spring has swung, by its joint's number.
pub fn skin_of(model: &Model, turns: &[Quat], hips: V3, swings: &[(usize, Quat)]) -> Vec<f32> {
    let mut out = Vec::new();
    skin_into(model, (turns, hips, swings, [0.0; 2]), &mut out, &mut Skinning::default());
    out
}
/// What `skin_into` works with, kept from one time to the next so that it asks for no memory again: each joint's turn and place.
#[derive(Clone, Debug, Default)]
pub struct Skinning {
    t: Vec<Quat>,
    p: Vec<V3>,
}
/// Not part of what it belongs to: any two are alike.
impl PartialEq for Skinning {
    fn eq(&self, _: &Skinning) -> bool {
        true
    }
}
/// `skin_of` written into `out` (made as long as it needs), with `kept`'s room: the same numbers, no memory asked once both are as long.
/// `points`: how far each hand's first finger is held out of the others (`Posed::points`).
pub fn skin_into(model: &Model, (turns, hips, swings, points): (&[Quat], V3, &[(usize, Quat)], [f64; 2]), out: &mut Vec<f32>, kept: &mut Skinning) {
    let Model { nodes, made, .. } = model;
    let there = |b: usize| times(turns[b], undo(made[b]));
    let root = model.node_of(0).map_or([0.0; 3], |n| nodes[n].at);
    let Skinning { t, p } = kept;
    t.clear();
    p.clear();
    t.reserve(nodes.len());
    p.reserve(nodes.len());
    out.clear();
    out.resize(nodes.len() * 12, 0.0);
    for (i, n) in nodes.iter().enumerate() {
        let up = n.parent;
        let mut q = match (n.by, up) {
            (Some(b), _) => there(b),
            (None, Some(up)) => t[up],
            _ => NO_TURN,
        };
        let mut wide = 1.0;
        if let (Some(extra), Some(up)) = (n.extra, up) {
            match extra {
                Extra::Half(b) => {
                    q = blend(t[up], there(b), 0.5);
                    wide = widened(t[up], there(b));
                }
                Extra::Twist { bone, share } => {
                    let axis = unit(sub(model.node_of(bone).map_or([0.0; 3], |m| nodes[m].at), nodes[up].at));
                    let own = times(undo(t[up]), there(bone));
                    let d = own[0] * axis[0] + own[1] * axis[1] + own[2] * axis[2];
                    let angle = 2.0 * atan2(d, own[3]);
                    let a = (atan2(sin(angle), cos(angle)) * share) / 2.0;
                    q = times(t[up], [axis[0] * sin(a), axis[1] * sin(a), axis[2] * sin(a), cos(a)]);
                }
                Extra::Bends { bone, share } => {
                    let own = times(undo(skeleton::parent(bone).map_or(NO_TURN, there)), there(bone));
                    // (The finger that points is as straight as it is held out.)
                    let share = match points {
                        [0.0, 0.0] => share,
                        _ => share * (1.0 - n.name.contains(FIRST).then(|| points[usize::from(n.name.starts_with("right"))]).unwrap_or(0.0)),
                    };
                    // (Half of it and half again: more than the whole of a turn is asked of some.)
                    let half = blend(NO_TURN, own, share / 2.0);
                    q = times(t[up], times(half, half));
                }
                Extra::Spring(_) => {
                    if let Some((_, s)) = swings.iter().find(|(node, _)| *node == i) {
                        q = times(*s, t[up]);
                    }
                }
            }
        }
        t.push(q);
        p.push(match up {
            None if n.by == Some(0) => hips,
            None => add(hips, turn(q, sub(n.at, root))),
            Some(up) => add(p[up], turn(t[up], sub(n.at, nodes[up].at))),
        });
        let (x, y, z) = (turn(q, [1.0, 0.0, 0.0]), turn(q, [0.0, 1.0, 0.0]), scale(turn(q, [0.0, 0.0, 1.0]), wide));
        let at = n.at;
        for r in 0..3 {
            let o = i * 12 + r * 4;
            out[o] = x[r] as f32;
            out[o + 1] = y[r] as f32;
            out[o + 2] = z[r] as f32;
            out[o + 3] = (p[i][r] - x[r] * at[0] - y[r] * at[1] - z[r] * at[2]) as f32;
        }
    }
}
/// Where each corner of a model is with its joints so: as the card puts it, for what is reckoned of it here.
pub fn corners_at(model: &Model, skin: &[f32]) -> Vec<V3> {
    let place = |c: &[f64; 23]| (0..4).filter(|k| c[19 + k] > 0.0).fold([0.0; 3], |s, k| super::math::add_k(s, carried(skin, c[15 + k] as usize, [c[0], c[1], c[2]]), c[19 + k]));
    super::model::corners::read_back(&model.corners).iter().map(place).collect()
}
/// A point of the model, as it was made, where a joint of it takes it (today's `carried`).
pub fn carried(skin: &[f32], node: usize, p: V3) -> V3 {
    let o = node * 12;
    let row = |r: usize| f64::from(skin[o + r * 4]) * p[0] + f64::from(skin[o + r * 4 + 1]) * p[1] + f64::from(skin[o + r * 4 + 2]) * p[2] + f64::from(skin[o + r * 4 + 3]);
    [row(0), row(1), row(2)]
}

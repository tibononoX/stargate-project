//! What swings on him (today's `lib/character/anim/springs.ts`): his pack, her hair: each a weight at the end of a joint of the model's own,
//! pulled back to its place, slowed, held within an angle of it. In still air: Play in 3D tells his body nothing of the wind. Pure.
use base::sums::{acos, exp};
use forms::person::math::{NO_TURN, Quat, V3, add, add_k, arc, clamp, dot, length, mix3, scale, sub, times, turn, undo, unit};
use forms::person::model::{Extra, Model};
use forms::person::pose::Posed;

/// A spring's weight: where it is and how fast it goes, in the world; where its joint was.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct End {
    pub at: V3,
    pub v: V3,
    pub root: V3,
}
/// Every spring's weight; how far each has swung, by its joint's number; whether all are at rest.
#[derive(Clone, Debug, PartialEq)]
pub struct Swings {
    pub ends: Vec<End>,
    pub turns: Vec<(usize, Quat)>,
    pub calm: bool,
}
/// Further than this in one go, it was put somewhere else: it hangs.
const PUT: f64 = 0.7;

/// A joint where the pose has it: its turn, its place.
fn placed(model: &Model, pose: &Posed, own: &mut [Option<(Quat, V3)>], i: usize) -> (Quat, V3) {
    if let Some(had) = own[i] {
        return had;
    }
    let n = &model.nodes[i];
    let up = n.parent.map(|p| (p, placed(model, pose, own, p)));
    let made = match (n.by, up) {
        (Some(by), _) => (times(pose.turns[by], undo(model.made[by])), pose.at[by]),
        (None, Some((p, (q, at)))) => (q, add(at, turn(q, sub(n.at, model.nodes[p].at)))),
        _ => (NO_TURN, n.at),
    };
    own[i] = Some(made);
    made
}
/// Every spring of a model `dt` s later, its bones `pose` (today's `swung`).
pub fn swung(model: &Model, pose: &Posed, was: Option<&Swings>, dt: f64) -> Swings {
    let mut own = vec![None; model.nodes.len()];
    let mut out = Swings { ends: Vec::new(), turns: Vec::new(), calm: true };
    let springs = model.nodes.iter().enumerate().filter_map(|(i, n)| if let Some(Extra::Spring(look)) = n.extra { Some((i, look)) } else { None });
    for (i, (node, look)) in springs.enumerate() {
        let (q, at) = placed(model, pose, &mut own, node);
        let rest = turn(q, look.end);
        let long = length(rest);
        let last = was.and_then(|w| w.ends.get(i));
        let home = add(at, rest);
        let (mut p, mut v) = last.map_or((home, [0.0; 3]), |l| (l.at, l.v));
        match last {
            Some(last) if !(length(sub(p, home)) > PUT) => {
                if dt > 0.0 {
                    let steps = (dt * 120.0).ceil();
                    let h = dt / steps;
                    let blown = 0.5 * look.weight;
                    for s in 0..steps as usize {
                        let root = mix3(last.root, at, (s as f64 + 1.0) / steps);
                        let pull = scale(sub(add(root, rest), p), look.stiff);
                        let a = [pull[0] + (0.0 - v[0]) * blown, pull[1] - 4.0 * look.weight, pull[2] + (0.0 - v[2]) * blown];
                        v = scale(add_k(v, a, h), exp(-look.slow * h));
                        let next = add_k(p, v, h);
                        let mut way = unit(sub(next, root));
                        let to = unit(rest);
                        let angle = acos(clamp(dot(way, to), -1.0, 1.0));
                        if angle > look.most {
                            way = mix3(to, way, look.most / angle);
                        }
                        let held = add_k(root, unit(way), long);
                        v = scale(sub(held, p), 1.0 / h);
                        p = held;
                    }
                    if length(v) > 0.015 {
                        out.calm = false;
                    }
                }
            }
            _ => (p, v) = (home, [0.0; 3]),
        }
        let swing = arc(unit(rest), unit(sub(p, at)));
        out.turns.push((node, swing));
        own[node] = Some((times(swing, q), at));
        out.ends.push(End { at: p, v, root: at });
    }
    out
}

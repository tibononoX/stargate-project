//! The skeleton in a file (today's `skeletonOf`): where each of its joints is, which is whose, and the pose it was made in.
use super::{Extra, ModelNode, Place, SpringLook};
use crate::person::glb::Glb;
use crate::person::math::{NO_TURN, Quat, V3, add, arc, length, scale, sub, times, turn, undo, unit};
use crate::person::skeleton::{BONES, Sided, bone, bone_name, bone_of, parent, reference, sided};

/// What a node's `extras` say it does, if anything.
fn extra_of(extras: Option<&serde_json::Value>) -> Result<Option<Extra>, String> {
    let Some(e) = extras else { return Ok(None) };
    let named = |key: &str| e.get(key).and_then(|v| v.as_str()).and_then(bone_of).ok_or_else(|| format!("A joint's {key} is no bone"));
    let number = |v: &serde_json::Value, key: &str| v.get(key).and_then(serde_json::Value::as_f64).ok_or_else(|| format!("A joint's {key} is no number"));
    if e.get("half").is_some() {
        return Ok(Some(Extra::Half(named("half")?)));
    }
    if e.get("twist").is_some() {
        return Ok(Some(Extra::Twist { bone: named("twist")?, share: number(e, "share")? }));
    }
    let Some(s) = e.get("spring") else { return Ok(None) };
    let end: V3 = serde_json::from_value(s.get("end").cloned().unwrap_or_default()).map_err(|_| "A spring without its end")?;
    Ok(Some(Extra::Spring(SpringLook { stiff: number(s, "stiff")?, slow: number(s, "slow")?, most: number(s, "most")?, weight: number(s, "weight")?, end })))
}

/// The bone whose place says which way another goes, straight down from the shoulder or the hip (today's `TOWARD`).
fn toward(b: usize) -> Option<usize> {
    use Sided::{Fingers, Fingertips, Foot, Hand, LowerArm, LowerLeg, UpperArm, UpperLeg};
    (0..2).find_map(|s| [(UpperArm, LowerArm), (LowerArm, Hand), (Hand, Fingers), (Fingers, Fingertips), (UpperLeg, LowerLeg), (LowerLeg, Foot)].iter().find(|(a, _)| sided(*a, s) == b).map(|(_, to)| sided(*to, s)))
}
/// The bones a model cannot do without.
const NEED: [Sided; 6] = [Sided::UpperArm, Sided::LowerArm, Sided::Hand, Sided::UpperLeg, Sided::LowerLeg, Sided::Foot];

pub(super) fn skeleton_of(glb: &Glb, joints: &[usize], places: &[Place]) -> Result<([V3; BONES], [Quat; BONES], f64, Vec<ModelNode>), String> {
    let gl = &glb.json.nodes;
    let above = |i: usize| gl.iter().position(|n| n.children.contains(&i));
    let parent_of = |i: usize| {
        let mut p = above(i);
        while let Some(at) = p.filter(|at| !joints.contains(at)) {
            p = above(at);
        }
        p.and_then(|p| joints.iter().position(|j| *j == p))
    };
    let mut nodes = Vec::with_capacity(joints.len());
    for j in joints {
        let n = gl.get(*j).ok_or("glTF: a joint that is no node")?;
        let name = n.name.clone().unwrap_or_else(|| format!("joint {j}"));
        let extra = extra_of(n.extras.as_ref())?;
        let by = if extra.is_some() { None } else { bone_of(&name) };
        nodes.push(ModelNode { name, parent: parent_of(*j), at: places[*j].at, by, extra });
    }
    let (offsets, made, size) = stands(&nodes)?;
    Ok((offsets, made, size, nodes))
}
/// What the skeleton is of these joints: each bone's place from its parent's, standing straight, arms down; its turn from that to the pose they are in; how long his legs are, in the average man's.
pub(in crate::person) fn stands(nodes: &[ModelNode]) -> Result<([V3; BONES], [Quat; BONES], f64), String> {
    let found: Vec<Option<V3>> = (0..BONES).map(|b| nodes.iter().find(|n| n.by == Some(b)).map(|n| n.at)).collect();
    let need = [bone::HIPS, bone::HEAD].into_iter().chain((0..2).flat_map(|s| NEED.map(|b| sided(b, s))));
    let missing: Vec<String> = need.filter(|b| found[*b].is_none()).map(bone_name).collect();
    if !missing.is_empty() {
        return Err(format!("This model has no {}", missing.join(", ")));
    }
    let [thigh, shin, foot] = [Sided::UpperLeg, Sided::LowerLeg, Sided::Foot].map(|b| sided(b, 0));
    let leg = |p: &dyn Fn(usize) -> V3| length(sub(p(thigh), p(shin))) + length(sub(p(shin), p(foot)));
    let size = leg(&|b| found[b].unwrap_or_default()) / leg(&reference);
    // The pose it was made in: each limb's way there against straight down; the feet as they are, flat and ahead.
    let (mut made, mut at) = ([NO_TURN; BONES], [[0.0; 3]; BONES]);
    for b in 0..BONES {
        let up = parent(b);
        let carried = up.map_or(NO_TURN, |up| made[up]);
        // (One it hasn't: where the average man's is.)
        at[b] = found[b].unwrap_or_else(|| up.map_or(reference(b), |up| add(at[up], turn(carried, scale(sub(reference(b), reference(up)), size)))));
        let end = toward(b).and_then(|t| found[t].map(|end| (t, end)));
        let sole = b == sided(Sided::Foot, 0) || b == sided(Sided::Foot, 1) || b == sided(Sided::Toes, 0) || b == sided(Sided::Toes, 1);
        made[b] = match end {
            Some((t, end)) if found[b].is_some() => times(arc(turn(carried, unit(sub(reference(t), reference(b)))), unit(sub(end, at[b]))), carried),
            _ if sole => NO_TURN,
            _ => carried,
        };
    }
    let offsets = std::array::from_fn(|b| parent(b).map_or(at[b], |up| turn(undo(made[up]), sub(at[b], at[up]))));
    Ok((offsets, made, size))
}

//! Today's uniform on a person made of numbers: the parts of a figure of the game's own files (`man.pack`, `woman.pack`: jacket, trousers, boots, vest, belt, holster, pack, cap, hair) taken from
//! where its joints are to where this one's are, on the same skeleton, in the same pose, so that they bend and swing as they do on that figure. Under them only his head and his hands are drawn.
use super::super::math::{V3, add, add_k, dot, ease, length, mix, scale, sub, unit};
use super::super::model::corners::{Corner, packed, read_back, rounds_of};
use super::super::model::skeleton_of::stands;
use super::super::model::{Extra, Model, ModelNode, Part, Triangles};
use super::super::skeleton::{Sided, bone, bone_name, sided};
use super::super::skin::{carried, skin_of};
use super::{Looks, of};

/// What of the figure of the files is not worn: its own head and hands.
const NOT_WORN: [&str; 2] = ["head", "hands"];
/// What of the person made is still seen.
const SEEN: [&str; 3] = ["head", "eyes", "hands"];

/// How far up and back his head is held in the uniform from where MakeHuman has it, m, on the average man.
const HELD: V3 = [0.0, 0.014, -0.02];
/// The skull a cap sits on, in the average man's size: its crown, its eyes' height, half its breadth over the ears, its nape and its forehead (`web/src/tuner/people/person.ts`, `skull`).
struct Skull {
    crown: f64,
    eyes: f64,
    half: f64,
    back: f64,
    front: f64,
}
const SCULPTED: Skull = Skull { crown: 1.8, eyes: 1.6875, half: 0.0765, back: -0.1155, front: 0.078 };

/// Where a place of the uniform goes: with the trunk, with the skull (`loose`: her tied hair), or with a bone of a limb (from where it was, to where it is; which way it goes; how much longer it is).
enum Way {
    Trunk,
    Skull { loose: bool },
    Limb { from: V3, to: V3, along: V3, longer: f64 },
}
/// The two figures' measures: the uniform's own, then the person's.
struct Fit {
    size: f64,
    hips: [V3; 2],
    shoulders: [V3; 2],
    skulls: [Skull; 2],
}
/// How far `v` is from a to b.
fn part(a: f64, b: f64, v: f64) -> f64 {
    (v - a) / (b - a)
}
impl Fit {
    fn of(uniform: &Model, nodes: &[ModelNode], head: &[V3], size: f64) -> Result<Fit, String> {
        let at = |list: &[ModelNode], b: usize| list.iter().find(|n| n.by == Some(b)).map(|n| n.at).ok_or_else(|| format!("no {}", bone_name(b)));
        let both = |s: Sided| Ok::<_, String>([at(&uniform.nodes, sided(s, 0))?, at(nodes, sided(s, 0))?]);
        let eyes = nodes.iter().find(|n| n.name == "leftEye").ok_or("no eyes")?.at[1];
        let far = |f: &dyn Fn(&V3) -> Option<f64>| head.iter().filter_map(f).fold(f64::NEG_INFINITY, f64::max);
        let crown = far(&|p| Some(p[1]));
        // (Between the brow and the crown: over the ears, clear of the nose.)
        let over = |p: &V3| (p[1] > mix(eyes, crown, 0.3)).then_some(*p);
        let own = Skull { crown, eyes, half: far(&|p| over(p).map(|p| p[0].abs())), back: -far(&|p| over(p).map(|p| -p[2])), front: far(&|p| over(p).map(|p| p[2])) };
        let s = uniform.size;
        let theirs = Skull { crown: s * SCULPTED.crown, eyes: s * SCULPTED.eyes, half: s * SCULPTED.half, back: s * SCULPTED.back, front: s * SCULPTED.front };
        Ok(Fit { size: size / s, hips: both(Sided::UpperLeg)?, shoulders: both(Sided::UpperArm)?, skulls: [theirs, own] })
    }
    fn goes(&self, way: &Way, p: V3) -> V3 {
        match way {
            Way::Trunk => {
                let ([h, hip], [s, shoulder]) = (self.hips, self.shoulders);
                let up = part(h[1], s[1], p[1]);
                [p[0] * shoulder[0] / s[0], mix(hip[1], shoulder[1], up), mix(hip[2], shoulder[2], up) + (p[2] - mix(h[2], s[2], up)) * self.size]
            }
            Way::Skull { loose } => {
                let [a, b] = &self.skulls;
                // (A cap keeps its height, from the crown down to its edge; under it, as the two skulls have it down to the eyes.)
                let (down, edge) = (self.size * (a.crown - p[1]), 0.6 * self.size * (a.crown - a.eyes));
                let high = b.crown - if down <= edge { down } else { edge + (down - edge) * (b.crown - b.eyes - edge) / (self.size * (a.crown - a.eyes) - edge) };
                // (Behind his ears the hair ends higher than on the sculpted head, whose ears were shorter.)
                let nape = ease((-0.02 * self.size - p[2]) / (0.03 * self.size)) * f64::from(u8::from(!loose));
                let high = if high < b.eyes { mix(high, b.eyes + 0.72 * (high - b.eyes), nape) } else { high };
                // (Nor does any of it hang under his ears.)
                let lobe = b.eyes - 0.028 * self.size;
                let high = if !loose && high < lobe { lobe + 0.25 * (high - lobe) } else { high };
                [p[0] * b.half / a.half, high, mix(b.back, b.front, part(a.back, a.front, p[2]))]
            }
            Way::Limb { from, to, along, longer } => {
                let v = sub(p, *from);
                let on = dot(v, *along);
                add_k(add(*to, scale(v, self.size)), *along, on * (longer - self.size))
            }
        }
    }
    /// The ways a joint of the uniform goes, together: one; for one half way between two bones, both.
    fn ways(&self, uniform: &Model, node: usize, there: &dyn Fn(&str) -> Option<V3>) -> Result<Vec<Way>, String> {
        let n = &uniform.nodes[node];
        if n.name.starts_with("hair") {
            return Ok(vec![Way::Skull { loose: true }]);
        }
        let up = || n.parent.map_or(Ok(vec![Way::Trunk]), |p| self.ways(uniform, p, there));
        let b = match (n.by, n.extra) {
            (Some(b), _) => b,
            (None, Some(Extra::Half(b))) => {
                let mut both = up()?;
                both.extend(uniform.node_of(b).map_or(Ok(Vec::new()), |b| self.ways(uniform, b, there))?);
                return Ok(both);
            }
            _ => return up(),
        };
        if b == bone::HEAD {
            return Ok(vec![Way::Skull { loose: false }]);
        }
        use Sided::{Foot, Hand, LowerArm, LowerLeg, Toes, UpperArm, UpperLeg};
        let limb = (0..2).find_map(|s| [(UpperArm, Hand), (LowerArm, Hand), (UpperLeg, Foot), (LowerLeg, Foot), (Foot, Foot), (Toes, Foot)].iter().find(|(a, _)| sided(*a, s) == b).map(|(a, _)| (*a, s)));
        let Some((which, side)) = limb else { return Ok(vec![Way::Trunk]) };
        // (A boot goes whole, its toes with its foot.)
        let (from, next) = match which {
            UpperArm => (UpperArm, LowerArm),
            LowerArm => (LowerArm, Hand),
            UpperLeg => (UpperLeg, LowerLeg),
            LowerLeg => (LowerLeg, Foot),
            _ => (Foot, Foot),
        };
        let both = |s: Sided| {
            let name = bone_name(sided(s, side));
            let was = uniform.nodes.iter().find(|n| n.name == name).map(|n| n.at);
            was.zip(there(&name)).ok_or_else(|| format!("no {name}"))
        };
        let ((from, to), (end, now)) = (both(from)?, both(next)?);
        let (was, is) = (sub(end, from), sub(now, to));
        let longer = if next == Foot && which != LowerLeg { self.size } else { length(is) / length(was) };
        Ok(vec![Way::Limb { from, to, along: unit(was), longer }])
    }
}

/// Whoever these looks are, in the uniform of a figure of the game's files.
pub fn dressed(looks: &Looks, uniform: &Model) -> Result<Model, String> {
    let him = of(looks, true)?;
    // He stands as that figure was made: his arms and legs as far out, straight.
    let skin = skin_of(&him, &uniform.made, him.offsets[bone::HIPS], &[]);
    let mut nodes: Vec<ModelNode> = him.nodes.iter().enumerate().map(|(i, n)| ModelNode { at: carried(&skin, i, n.at), ..n.clone() }).collect();
    stepping(&mut nodes, uniform, him.size)?;
    let Triangles::Short(own) = &him.triangles else { return Err("too many corners".into()) };
    let (mut corners, mut triangles, mut parts): (Vec<Corner>, Vec<u16>, Vec<Part>) = Default::default();
    // What is still seen of him, each corner of it once.
    let bare = read_back(&him.corners);
    let mut kept = vec![None; bare.len()];
    for p in him.parts.iter().filter(|p| SEEN.contains(&p.name.as_str())) {
        parts.push(Part { from: triangles.len(), ..p.clone() });
        for t in &own[p.from..p.from + p.count] {
            let i = usize::from(*t);
            let at = *kept[i].get_or_insert_with(|| {
                corners.push(posed(&bare[i], &skin));
                corners.len() - 1
            });
            triangles.push(u16::try_from(at).map_err(|_| "too many corners")?);
        }
    }
    // (His head held up and back over the uniform's collar.)
    for p in parts.iter().filter(|p| ["head", "eyes"].contains(&p.name.as_str())) {
        let seen: std::collections::BTreeSet<u16> = triangles[p.from..p.from + p.count].iter().copied().collect();
        for i in seen {
            let c = &mut corners[usize::from(i)];
            let to = add_k(place(c), HELD, him.size);
            c[..3].copy_from_slice(&to);
        }
    }
    let above = |mut i: usize| loop {
        match him.nodes[i].by {
            Some(bone::NECK) => return true,
            _ => i = match him.nodes[i].parent {
                Some(up) => up,
                None => return false,
            },
        }
    };
    for (_, n) in nodes.iter_mut().enumerate().filter(|(i, _)| above(*i)) {
        n.at = add_k(n.at, HELD, him.size);
    }
    let head: Vec<V3> = parts.iter().filter(|p| p.name == "head").flat_map(|p| &triangles[p.from..p.from + p.count]).map(|t| place(&corners[usize::from(*t)])).collect();
    let fit = Fit::of(uniform, &nodes, &head, him.size)?;
    let places: Vec<(String, V3)> = nodes.iter().map(|n| (n.name.clone(), n.at)).collect();
    let there = |name: &str| places.iter().find(|p| p.0 == name).map(|p| p.1);
    let ways: Vec<Vec<Way>> = (0..uniform.nodes.len()).map(|n| fit.ways(uniform, n, &there)).collect::<Result<_, _>>()?;
    let goes = |node: usize, p: V3| scale(ways[node].iter().fold([0.0; 3], |s, w| add(s, fit.goes(w, p))), 1.0 / ways[node].len() as f64);
    let number = joined(&mut nodes, uniform, &goes)?;
    let from = corners.len();
    for mut c in read_back(&uniform.corners) {
        let (mut at, mut out) = ([0.0; 3], [0.0; 3]);
        let p = place(&c);
        // (Which way out it looks: by where a millimetre that way goes.)
        let past = add_k(p, [c[3], c[4], c[5]], 0.001);
        for k in 0..4 {
            let (node, share) = (c[15 + k] as usize, c[19 + k]);
            if share > 0.0 {
                at = add_k(at, goes(node, p), share);
                out = add_k(out, goes(node, past), share);
                c[15 + k] = number[node] as f64;
            }
        }
        c[..3].copy_from_slice(&at);
        c[3..6].copy_from_slice(&unit(sub(out, at)));
        corners.push(c);
    }
    let theirs: Vec<usize> = match &uniform.triangles {
        Triangles::Short(t) => t.iter().map(|i| usize::from(*i)).collect(),
        Triangles::Wide(t) => t.iter().map(|i| *i as usize).collect(),
    };
    for p in uniform.parts.iter().filter(|p| !NOT_WORN.contains(&p.name.as_str())) {
        parts.push(Part { from: triangles.len(), ..p.clone() });
        for t in &theirs[p.from..p.from + p.count] {
            triangles.push(u16::try_from(from + t).map_err(|_| "too many corners")?);
        }
    }
    let (offsets, made, size) = stands(&nodes)?;
    let tall = triangles.iter().fold(0.0, |y: f64, t| y.max(corners[usize::from(*t)][1]));
    Ok(Model { name: him.name.clone(), offsets, made, size, tall, rounds: rounds_of(&corners, nodes.len()), nodes, corners: packed(&corners), triangles: Triangles::Short(triangles), parts })
}
/// His hips, knees, ankles and toes put as far from each other as the uniform's figure has them, at his size: his steps were recorded on those legs (on MakeHuman's, a shorter
/// thigh over a longer shin, he takes more and smaller ones), and none of his own is seen in the trousers.
fn stepping(nodes: &mut [ModelNode], uniform: &Model, size: f64) -> Result<(), String> {
    use Sided::{Foot, LowerLeg, Toes, UpperLeg};
    let legs = (0..2).flat_map(|s| [UpperLeg, LowerLeg, Foot, Toes].map(|b| sided(b, s)));
    let mut moved = None;
    for b in std::iter::once(bone::HIPS).chain(legs) {
        let to = scale(uniform.node_of(b).map(|n| uniform.nodes[n].at).ok_or_else(|| format!("no {}", bone_name(b)))?, size / uniform.size);
        let n = nodes.iter_mut().find(|n| n.by == Some(b)).ok_or_else(|| format!("no {}", bone_name(b)))?;
        // (As far ahead as his own hips are.)
        let ahead = *moved.get_or_insert(n.at[2] - to[2]);
        n.at = [to[0], to[1], to[2] + ahead];
    }
    Ok(())
}
fn place(c: &Corner) -> V3 {
    [c[0], c[1], c[2]]
}
/// A corner where his joints take it.
fn posed(c: &Corner, skin: &[f32]) -> Corner {
    let (p, out) = (place(c), [c[3], c[4], c[5]]);
    let held = |p: V3| (0..4).filter(|k| c[19 + k] > 0.0).fold([0.0; 3], |s, k| add_k(s, carried(skin, c[15 + k] as usize, p), c[19 + k]));
    let (mut to, at) = (*c, held(p));
    to[..3].copy_from_slice(&at);
    to[3..6].copy_from_slice(&unit(sub(held(add_k(p, out, 0.001)), at)));
    to
}
/// The uniform's own joints (half ways round a shoulder, a knee; the pack, her hair) added to his, his toes put where the boots bend; which of his each of the uniform's is now.
fn joined(nodes: &mut Vec<ModelNode>, uniform: &Model, goes: &dyn Fn(usize, V3) -> V3) -> Result<Vec<usize>, String> {
    let mut number = Vec::with_capacity(uniform.nodes.len());
    for (i, n) in uniform.nodes.iter().enumerate() {
        let at = goes(i, n.at);
        if let Some(k) = nodes.iter().position(|o| o.name == n.name) {
            if n.name.ends_with("Toes") {
                nodes[k].at = at;
            }
            number.push(k);
            continue;
        }
        let parent = n.parent.map(|p| number.get(p).copied().ok_or_else(|| format!("{} comes before what carries it", n.name))).transpose()?;
        let extra = n.extra.map(|e| match e {
            Extra::Spring(s) => Extra::Spring(super::super::model::SpringLook { end: sub(goes(i, add(n.at, s.end)), at), ..s }),
            e => e,
        });
        nodes.push(ModelNode { name: n.name.clone(), parent, at, by: None, extra });
        number.push(nodes.len() - 1);
    }
    Ok(number)
}

#[cfg(test)]
mod tests {
    use super::super::{HER, HIM};
    use super::*;
    use crate::person::model::MOST_JOINTS;
    use crate::person::skeleton::{BONES, bone_of};

    fn uniform(who: usize) -> Model {
        let file = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/characters").join(["man.pack", "woman.pack"][who])).expect("the figure's file");
        super::super::super::model::read_model(&file).expect("the figure")
    }
    /// The uniform goes on both: whole, no joint more than the card holds, the boots on the ground, the cap round the head, the sleeves over the wrists, and of him his head and his hands alone.
    #[test]
    fn the_uniform_fits_him_and_her() {
        for (who, looks) in [HIM, HER].iter().enumerate() {
            let theirs = uniform(who);
            let m = dressed(looks, &theirs).expect("dressed");
            println!("{}: {:.3} m tall, {} joints, {} corners, {} triangles", m.name, m.tall, m.nodes.len(), m.corners.len() / crate::person::model::STRIDE, m.triangles.len() / 3);
            assert!(m.nodes.len() <= MOST_JOINTS && (0..BONES).all(|b| m.node_of(b).is_some()));
            let corners = read_back(&m.corners);
            let Triangles::Short(t) = &m.triangles else { panic!("short") };
            let of = |name: &str| {
                let p = m.parts.iter().find(|p| p.name == name).unwrap_or_else(|| panic!("no {name}"));
                t[p.from..p.from + p.count].iter().map(|i| place(&corners[usize::from(*i)])).collect::<Vec<_>>()
            };
            for p in theirs.parts.iter().filter(|p| !NOT_WORN.contains(&p.name.as_str())) {
                assert_eq!(m.parts.iter().find(|q| q.name == p.name).expect("worn").count, p.count);
            }
            assert!(m.parts.iter().all(|p| !["arms", "legs"].contains(&p.name.as_str())));
            let least = |l: &[V3], k: usize| l.iter().fold(f64::INFINITY, |a, p| a.min(p[k]));
            let most = |l: &[V3], k: usize| l.iter().fold(f64::NEG_INFINITY, |a, p| a.max(p[k]));
            // (As long a thigh, a shin and a foot as the recorded steps were put on.)
            for b in [Sided::UpperLeg, Sided::LowerLeg, Sided::Foot].map(|b| sided(b, 0)) {
                let long = |m: &Model| length(m.offsets[b + 1]) / m.size;
                assert!((long(&m) - long(&theirs)).abs() < 0.001, "a leg's bone {b}: {} for {}", long(&m), long(&theirs));
            }
            assert!(least(&of("boots"), 1).abs() < 0.012, "on the ground: {}", least(&of("boots"), 1));
            let (cap, head) = (of("cap"), of("head"));
            assert!(most(&cap, 1) > most(&head, 1) && least(&cap, 2) < least(&head, 2) && least(&head, 1) < least(&of("vest"), 1) + 0.6);
            let hand = m.nodes.iter().find(|n| n.by == bone_of("leftHand")).expect("a hand").at;
            assert!(of("jacket").iter().any(|p| length(sub(*p, hand)) < 0.09), "a sleeve down to the wrist");
        }
    }
}

//! A body standing as the garments were cut: his arms and legs as far out as the uniform's figure had them, on legs as long as his steps were recorded on. The same place of any two such bodies is the
//! same number of a corner, so what a garment does on one is told on another.
use super::super::made::{Looks, of};
use super::super::math::{Quat, V3, add, add_k, clamp, dot, scale, sub, unit};
use super::super::model::corners::{Corner, read_back};
use super::super::model::{Model, ModelNode, Part, Triangles};
use super::super::skeleton::{BONES, Sided, bone, bone_name, sided};
use super::super::skin::{carried, skin_of};

/// How far up and back his head is held from where MakeHuman has it, m, on the average man: over a jacket's collar.
pub const HELD: V3 = [0.0, 0.014, -0.02];

/// The figure the uniform was sculpted on, what is told of it on: the pose it was made in, how large it is, where its hips and its legs' joints are (hips, then each side's thigh, shin, foot, toes).
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Legs {
    pub made: Vec<Quat>,
    pub size: f64,
    pub at: Vec<V3>,
}
/// The bones `Legs::at` tells.
fn told() -> impl Iterator<Item = usize> {
    std::iter::once(bone::HIPS).chain((0..2).flat_map(|s| [Sided::UpperLeg, Sided::LowerLeg, Sided::Foot, Sided::Toes].map(|b| sided(b, s))))
}
impl Legs {
    pub fn of(uniform: &Model) -> Result<Legs, String> {
        let at = told().map(|b| uniform.node_of(b).map(|n| uniform.nodes[n].at).ok_or_else(|| format!("no {}", bone_name(b)))).collect::<Result<_, _>>()?;
        Ok(Legs { made: uniform.made.to_vec(), size: uniform.size, at })
    }
}

/// Somebody standing so: his joints, every corner of him and which way out each looks, his triangles and his parts.
pub struct Stood {
    pub name: String,
    pub size: f64,
    pub nodes: Vec<ModelNode>,
    pub corners: Vec<Corner>,
    pub triangles: Vec<u16>,
    pub parts: Vec<Part>,
}
pub fn place(c: &Corner) -> V3 {
    [c[0], c[1], c[2]]
}
pub fn way(c: &Corner) -> V3 {
    [c[3], c[4], c[5]]
}
impl Stood {
    pub fn new(looks: &Looks, gloved: bool, legs: &Legs) -> Result<Stood, String> {
        let him = of(looks, gloved)?;
        let turns: [Quat; BONES] = legs.made.as_slice().try_into().map_err(|_| "a garment's figure without its bones")?;
        let skin = skin_of(&him, &turns, him.offsets[bone::HIPS], &[]);
        let mut nodes: Vec<ModelNode> = him.nodes.iter().enumerate().map(|(i, n)| ModelNode { at: carried(&skin, i, n.at), ..n.clone() }).collect();
        let was: Vec<V3> = nodes.iter().map(|n| n.at).collect();
        stepping(&mut nodes, legs, him.size)?;
        let moves = Moves::new(&nodes, &was);
        let Triangles::Short(triangles) = him.triangles else { return Err("too many corners".into()) };
        let mut corners: Vec<Corner> = read_back(&him.corners).iter().map(|c| moves.on(posed(c, &skin))).collect();
        // (His head held up and back: whole, and what is held by his neck with it.)
        let mut head = vec![false; corners.len()];
        for p in him.parts.iter().filter(|p| ["head", "eyes"].contains(&p.name.as_str())) {
            triangles[p.from..p.from + p.count].iter().for_each(|i| head[usize::from(*i)] = true);
        }
        let above: Vec<bool> = (0..nodes.len()).map(|i| over_the_neck(&nodes, i)).collect();
        for (c, head) in corners.iter_mut().zip(head) {
            let by = if head { 1.0 } else { (0..4).filter(|k| above[c[15 + k] as usize]).map(|k| c[19 + k]).sum() };
            let to = add_k(place(c), HELD, him.size * by);
            c[..3].copy_from_slice(&to);
        }
        for (n, _) in nodes.iter_mut().zip(&above).filter(|(_, above)| **above) {
            n.at = add_k(n.at, HELD, him.size);
        }
        Ok(Stood { name: him.name, size: him.size, nodes, corners, triangles, parts: him.parts })
    }
    pub fn node(&self, name: &str) -> Option<usize> {
        self.nodes.iter().position(|n| n.name == name)
    }
    /// The corners of a part's triangles.
    pub fn part(&self, name: &str) -> &[u16] {
        self.parts.iter().find(|p| p.name == name).map_or(&[], |p| &self.triangles[p.from..p.from + p.count])
    }
}
/// Whether a joint is his neck or what it carries.
fn over_the_neck(nodes: &[ModelNode], mut i: usize) -> bool {
    loop {
        match (nodes[i].by, nodes[i].parent) {
            (Some(bone::NECK), _) => return true,
            (_, Some(up)) => i = up,
            _ => return false,
        }
    }
}
/// His hips, knees, ankles and toes put as far from each other as the uniform's figure has them, at his size: his steps were recorded on those legs (on MakeHuman's, a shorter
/// thigh over a longer shin, he takes more and smaller ones).
fn stepping(nodes: &mut [ModelNode], legs: &Legs, size: f64) -> Result<(), String> {
    let mut moved = None;
    for (b, at) in told().zip(&legs.at) {
        let to = scale(*at, size / legs.size);
        let n = nodes.iter_mut().find(|n| n.by == Some(b)).ok_or_else(|| format!("no {}", bone_name(b)))?;
        // (As far ahead as his own hips are.)
        let ahead = *moved.get_or_insert(n.at[2] - to[2]);
        n.at = [to[0], to[1], to[2] + ahead];
    }
    Ok(())
}
/// What `stepping` moved, told on what the joints hold: a thigh and a shin drawn out from one joint to the next, a foot whole, the rest with the hips.
struct Moves {
    /// Of each joint: where it was and how far it went, then the same of the next one down a leg.
    by: Vec<Option<[V3; 4]>>,
}
impl Moves {
    fn new(nodes: &[ModelNode], was: &[V3]) -> Moves {
        let of = |b: usize| nodes.iter().position(|n| n.by == Some(b)).map(|i| [was[i], sub(nodes[i].at, was[i])]);
        let moves = |b: usize| {
            use Sided::{Foot, LowerLeg, Toes, UpperLeg};
            let next = (0..2).find_map(|s| [(UpperLeg, LowerLeg), (LowerLeg, Foot), (Foot, Foot), (Toes, Foot)].iter().find(|(a, _)| sided(*a, s) == b).map(|(a, n)| (if *a == Toes { sided(Foot, s) } else { b }, sided(*n, s))));
            let (from, to) = next.or((b == bone::HIPS).then_some((b, b)))?;
            let ([a, by], [c, then]) = (of(from)?, of(to)?);
            Some([a, by, c, then])
        };
        // (A joint of nobody's goes with what carries it.)
        let bone = |mut i: usize| loop {
            match (nodes[i].by, nodes[i].parent) {
                (Some(b), _) => return Some(b),
                (_, Some(up)) => i = up,
                _ => return None,
            }
        };
        Moves { by: (0..nodes.len()).map(|i| bone(i).and_then(moves)).collect() }
    }
    fn on(&self, mut c: Corner) -> Corner {
        let p = place(&c);
        let to = (0..4).filter(|k| c[19 + k] > 0.0).fold(p, |to, k| {
            let Some([a, by, b, then]) = self.by[c[15 + k] as usize] else { return to };
            let along = sub(b, a);
            let t = clamp(dot(sub(p, a), along) / dot(along, along).max(1e-9), 0.0, 1.0);
            add_k(to, add(scale(by, 1.0 - t), scale(then, t)), c[19 + k])
        });
        c[..3].copy_from_slice(&to);
        c
    }
}
/// A corner where his joints take it.
fn posed(c: &Corner, skin: &[f32]) -> Corner {
    let (p, out) = (place(c), way(c));
    let held = |p: V3| (0..4).filter(|k| c[19 + k] > 0.0).fold([0.0; 3], |s, k| add_k(s, carried(skin, c[15 + k] as usize, p), c[19 + k]));
    let (mut to, at) = (*c, held(p));
    to[..3].copy_from_slice(&at);
    to[3..6].copy_from_slice(&unit(sub(held(add_k(p, out, 0.001)), at)));
    to
}

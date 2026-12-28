//! A character's model (today's `lib/character/rig/model.ts`), from a glTF binary file: the game's own (sculpted by `src/tuner/people`). Its
//! bones are found by their names; joints that are nobody's (a strap, a tail of hair) go with what carries them, or swing. Its colours are its
//! corners': everything is drawn flat. The game's own files add to each corner a second colour past a crisp edge (`_PAINT`), how dark its crease is
//! and how it shines (`_LOOK`). Pure.
//! Not read here (no figure of the game has any; today's reads them): bones named as other makers name them (Mixamo's, Blender's, Unreal's: a
//! joint whose name is none of the skeleton's is nobody's), a node's `matrix`, textures.
pub(super) mod corners;
pub(super) mod skeleton_of;

use super::glb::{Glb, numbers, read_glb};
use super::math::{Quat, V3, add, scale, times, turn};
use super::pack::unpacked;
use super::skeleton::BONES;
pub use corners::{Buffer, Kind, BUFFER, STRIDE};
use skeleton_of::skeleton_of;

/// What a joint of its own does (a node's `extras` in the file): `Half`: halfway round the joint of a bone, for what is bent there; `Twist`: its
/// share of how far a bone is twisted along the limb; `Bends`: turned from its parent joint so much of how far a bone is from its own (a finger with the hand's); `Spring`: swings (`sim::person::springs`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Extra {
    Half(usize),
    Twist { bone: usize, share: f64 },
    Bends { bone: usize, share: f64 },
    Spring(SpringLook),
}
/// How something swings: how hard it is pulled back to its place, what slows it (shares a second), how far it goes (radians), how much of gravity
/// it feels, and how far from its joint its weight is, m (`end`: the way to it, in the model).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringLook {
    pub stiff: f64,
    pub slow: f64,
    pub most: f64,
    pub weight: f64,
    pub end: V3,
}
/// A joint: its parent among the joints; where it is in the pose the model was made in; the bone that turns it (none: what carries it).
#[derive(Clone, Debug, PartialEq)]
pub struct ModelNode {
    pub name: String,
    pub parent: Option<usize>,
    pub at: V3,
    pub by: Option<usize>,
    pub extra: Option<Extra>,
}
/// A part of it (its jacket, its boots): so many corners of its triangles, from which.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    pub name: String,
    pub from: usize,
    pub count: usize,
}
/// A ball that holds what a joint carries, m, in the pose the model was made in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Round {
    pub node: usize,
    pub at: V3,
    pub r: f64,
}
/// Its triangles' corners, by number: 16 bits each, or 32 for more than 65,535 corners.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Triangles {
    Short(Vec<u16>),
    Wide(Vec<u32>),
}
impl Triangles {
    pub fn len(&self) -> usize {
        match self {
            Triangles::Short(t) => t.len(),
            Triangles::Wide(t) => t.len(),
        }
    }
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
    /// How many bytes each takes.
    pub fn bytes(&self) -> usize {
        if matches!(self, Triangles::Short(_)) { 2 } else { 4 }
    }
}
#[derive(Clone, Debug, PartialEq)]
pub struct Model {
    pub name: String,
    /// Its skeleton: each joint's place from its parent's, standing straight, arms down; and the turn from that to the pose the model was made in.
    pub offsets: [V3; BONES],
    pub made: [Quat; BONES],
    /// How long its legs are, in the average man's: its steps and its pace are as much longer.
    pub size: f64,
    /// How tall it is, m.
    pub tall: f64,
    pub nodes: Vec<ModelNode>,
    /// `STRIDE` bytes a corner (`BUFFER`).
    pub corners: Vec<u8>,
    pub triangles: Triangles,
    pub parts: Vec<Part>,
    pub rounds: Vec<Round>,
}
/// The graphics card holds no more joints than this of one model (three rows each, of the 256 every card has).
pub const MOST_JOINTS: usize = 72;

impl Model {
    /// The joint of a model a bone turns (today's `nodeOf`).
    pub fn node_of(&self, bone: usize) -> Option<usize> {
        self.nodes.iter().position(|n| n.by == Some(bone))
    }
    /// What of it is drawn, as few draws as it takes: where each begins among its triangles' corners and how many (today's `runsOf`, without
    /// nothing).
    pub fn runs(&self) -> Vec<[usize; 2]> {
        let mut list: Vec<[usize; 2]> = Vec::new();
        for p in &self.parts {
            match list.last_mut() {
                Some(last) if last[0] + last[1] == p.from => last[1] += p.count,
                _ => list.push([p.from, p.count]),
            }
        }
        list
    }
}

/// Where a node is, all its parents' moves counted (turns, moves, and one size for all its ways).
#[derive(Clone, Copy)]
struct Place {
    turn: Quat,
    at: V3,
    grow: f64,
}
const START: Place = Place { turn: super::math::NO_TURN, at: [0.0; 3], grow: 1.0 };
fn places_of(glb: &Glb) -> Result<Vec<Place>, String> {
    let nodes = &glb.json.nodes;
    let mut out = vec![START; nodes.len()];
    let mut child = vec![false; nodes.len()];
    for c in nodes.iter().flat_map(|n| &n.children) {
        *child.get_mut(*c).ok_or("glTF: a child that is no node")? = true;
    }
    let mut todo: Vec<(usize, Place)> = (0..nodes.len()).rev().filter(|i| !child[*i]).map(|i| (i, START)).collect();
    let mut left = nodes.len() + 1;
    while let Some((i, up)) = todo.pop() {
        let n = &nodes[i];
        if n.matrix.is_some() {
            return Err("glTF: a node placed by a matrix is not read".into());
        }
        left = left.checked_sub(1).ok_or("glTF: nodes that go round")?;
        let own = Place { turn: n.rotation.unwrap_or(START.turn), at: n.translation.unwrap_or([0.0; 3]), grow: n.scale.map_or(1.0, |s| s[0]) };
        out[i] = Place { turn: times(up.turn, own.turn), at: add(up.at, turn(up.turn, scale(own.at, up.grow))), grow: up.grow * own.grow };
        todo.extend(n.children.iter().rev().map(|c| (*c, out[i])));
    }
    Ok(out)
}

/// Reads a model (today's `modelOf`, with no pictures).
pub fn model_of(file: &[u8]) -> Result<Model, String> {
    let glb = read_glb(file)?;
    let json = &glb.json;
    let none = "This model has no skin: its mesh must be bound to its skeleton";
    let skinned = json.nodes.iter().find(|n| n.mesh.is_some() && n.skin.is_some()).ok_or(none)?;
    let skin = skinned.skin.and_then(|s| json.skins.get(s)).ok_or(none)?;
    if skin.joints.len() > MOST_JOINTS {
        return Err(format!("This model has {} joints: {MOST_JOINTS} at most", skin.joints.len()));
    }
    let places = places_of(&glb)?;
    let (offsets, made, size, nodes) = skeleton_of(&glb, &skin.joints, &places)?;
    let binds = skin.binds.map(|b| numbers(&glb, b)).transpose()?;
    let bound = corners::Bound { binds: binds.as_deref(), joints: &skin.joints, places: &places };
    let made_of = corners::gathered(&glb, skinned.skin, &bound)?;
    if made_of.corners.is_empty() {
        return Err("This model has no mesh bound to its skeleton".into());
    }
    let rounds = corners::rounds_of(&made_of.corners, nodes.len());
    let tall = made_of.corners.iter().fold(0.0, |y, c| super::math::most(y, c[1]));
    let name = json.asset.extras.as_ref().and_then(|e| e.get("name")).and_then(|n| n.as_str()).or(skinned.name.as_deref()).unwrap_or("").to_string();
    let triangles = if made_of.corners.len() > 65535 { Triangles::Wide(made_of.triangles) } else { Triangles::Short(made_of.triangles.iter().map(|t| *t as u16).collect()) };
    Ok(Model { name, offsets, made, size, tall, nodes, corners: corners::packed(&made_of.corners), triangles, parts: made_of.parts, rounds })
}
/// A model's file read whole, packed (`pack`) or not (today's `readModel`).
pub fn read_model(sent: &[u8]) -> Result<Model, String> {
    model_of(&unpacked(sent).ok_or("A character's file that cannot be opened")?)
}

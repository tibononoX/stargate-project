//! What lies and grows among the trees, by kind (today's `camera/things.ts`, `thingPlaces.ts`): 44 kinds, a number each as the land's rules write
//! it; which model each is drawn as (a world's rock, a plant of the flora, the grass tuft made here); how big each is, how much room the big ones
//! take, the ball each fills over its ground.
use base::stream::Stream;
use base::sums::{cos, length, log2, sin};

use crate::flora::kinds::{Kind as Plant, kinds as plants};
use crate::flora::{self, V3};
use crate::rocks::BALLS;

/// The kinds, in the order their numbers have: a bush; a world's rocks, worn then broken; a stump, a fern; its stones; the tuft; the flora's plants.
pub const KINDS: [&str; MANY] = [
    "bush", "rock", "rock2", "rock3", "rock4", "rock5", "rock6", "rock7", "rock8", "stump", "fern", "stone", "stone2", "tuft", "yellow", "orange", "white", "mushroom", "berry",
    "lichen", "cushion", "spike", "thorn", "mound", "greyShrub", "tussock", "paddle", "heart", "drift", "cotton", "feather", "hummock", "tipMound", "bracken", "heather", "gorse",
    "glasswort", "lily", "reed", "cattail", "papyrus", "iris", "pencils",
];
/// How many there are.
pub const MANY: usize = 43;
/// A kind's name; none for a number no rule writes.
pub fn name(kind: usize) -> &'static str {
    KINDS.get(kind).copied().unwrap_or("")
}
/// What a kind is drawn as: one of its world's rocks (which form), a plant (its place among the flora's), the tuft.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Model {
    Rock(usize),
    Plant(usize),
    Tuft,
}
pub fn model_of(kind: usize) -> Model {
    match name(kind) {
        "rock" | "rock2" | "rock3" | "rock4" | "rock5" | "rock6" | "rock7" | "rock8" => Model::Rock(kind - 1),
        "stone" | "stone2" => Model::Rock(kind - 11 + 8),
        "tuft" | "" => Model::Tuft,
        name => PLANT_NAMES.iter().position(|p| *p == name).map_or(Model::Tuft, Model::Plant),
    }
}
/// The plants, in the flora's own order (`flora::kinds`).
const PLANT_NAMES: [&str; 32] = [
    "bush", "stump", "fern", "yellow", "orange", "white", "mushroom", "berry", "lichen", "cushion", "spike", "thorn", "mound", "greyShrub", "tussock", "paddle", "heart", "drift",
    "cotton", "feather", "hummock", "tipMound", "bracken", "heather", "gorse", "glasswort", "lily", "reed", "cattail", "papyrus", "iris", "pencils",
];

/// How big each kind is, m (its model some metre big): its least, how much more at its most; kept in a byte.
pub fn sized(kind: usize) -> [f64; 2] {
    match name(kind) {
        "rock" | "rock2" | "rock3" | "rock4" | "rock5" | "rock6" | "rock7" | "rock8" => [0.25, 4.1],
        "stone" | "stone2" => [0.1, 0.4],
        "bush" => [0.3, 1.0],
        "stump" => [0.55, 0.8],
        "fern" => [0.35, 0.4],
        "tuft" => [0.24, 0.24],
        "yellow" | "orange" => [0.2, 0.14],
        "white" => [0.18, 0.12],
        "mushroom" => [0.08, 0.09],
        "berry" => [0.15, 0.25],
        "lichen" => [0.05, 0.08],
        "cushion" => [0.04, 0.1],
        "spike" => [0.4, 0.8],
        "thorn" => [0.9, 2.5],
        "mound" => [1.0, 2.5],
        "greyShrub" => [0.6, 1.4],
        "tussock" => [0.35, 0.5],
        "paddle" => [1.5, 3.9],
        "heart" => [0.6, 1.4],
        "drift" => [0.4, 0.8],
        "cotton" => [0.3, 0.3],
        "feather" => [0.3, 0.4],
        "hummock" => [0.15, 0.3],
        "tipMound" => [0.5, 0.7],
        "bracken" => [0.7, 0.8],
        "heather" => [0.2, 0.3],
        "gorse" => [0.75, 1.5],
        "glasswort" => [0.15, 0.2],
        "lily" => [0.05, 0.03],
        "reed" => [1.5, 1.5],
        "cattail" => [1.3, 1.0],
        "papyrus" => [2.4, 1.8],
        "iris" => [0.6, 0.5],
        "pencils" => [0.12, 0.1],
        _ => [0.0, 0.0],
    }
}
/// A thing's size, m, from the seven bits its maker writes: by the byte it is kept in.
pub fn size_of(kind: usize, written: u32) -> f64 {
    size_in(sized(kind), written)
}
/// The same by its kind's sizes, its least and how much more (a world's own kind's, as its block has them).
pub fn size_in([least, more]: [f64; 2], written: u32) -> f64 {
    let byte = base::sums::round(f64::from(written & 127) * 255.0 / 127.0);
    least + more * byte / 255.0
}
/// How far round its middle a big one takes room, m (times its size); none: a small one.
pub fn room(kind: usize) -> Option<f64> {
    Some(match name(kind) {
        "bush" => 0.62,
        "rock" => 0.6,
        "rock2" => 0.5,
        "rock3" => 0.72,
        "rock4" => 0.68,
        "rock5" => 0.56,
        "rock6" => 0.67,
        "rock7" => 0.69,
        "rock8" => 0.68,
        "stump" => 0.8,
        "thorn" => 0.6,
        "mound" => 0.45,
        "greyShrub" => 0.5,
        "paddle" => 0.45,
        "heart" => 0.7,
        "drift" => 0.5,
        "tipMound" => 1.6,
        "bracken" => 0.9,
        "gorse" => 0.85,
        _ => return None,
    })
}

/// The grass tuft, as the things have it (today's `thingMesh`): 26 blades of two faces round a foot, nine numbers a corner (its place, the way it is
/// lit from, the world's colour it takes by number and how light it is).
pub fn tuft() -> Vec<f32> {
    const GRASS: f64 = -4.0;
    let mut r = Stream::new(77, 11);
    let mut out: Vec<f32> = Vec::new();
    for i in 0..26 {
        let a = f64::from(i) * 2.4;
        let lean = 0.1 + 0.42 * r.share();
        let up = 0.45 + 0.6 * r.share();
        let (c, s) = (cos(a), sin(a));
        let at = |out: f64, aside: f64, h: f64| [c * out - s * aside, h, s * out + c * aside];
        let light = 0.64 + 0.22 * r.share();
        let root = 0.16 * r.share();
        let faces = [[at(root, -0.016, -0.05), at(root, 0.016, -0.05), at(root + lean * 0.4, 0.012, up * 0.7)], [at(root, -0.016, -0.05), at(root + lean * 0.4, 0.012, up * 0.7), at(root + lean, 0.0, up)]];
        for p in faces.iter().flatten() {
            out.extend([p[0], p[1], p[2], 0.0, 1.0, 0.0, GRASS, light, 0.0].map(|v| v as f32));
        }
    }
    out
}

/// The ball that holds what of a thing is over its ground: its middle, its radius, for a model a metre big (what it is seen as from afar is as wide).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    pub centre: V3,
    pub radius: f64,
}
/// A ball from corners (each `stride` numbers, its place first, times `scale`), what is under the ground taken at it.
fn ball_from(corners: &[f32], stride: usize, scale: f64) -> Ball {
    // (As today's keeps a plant's corners: in 32 bits, at its size.)
    let at = |c: &[f32]| -> V3 {
        let p: [f32; 3] = core::array::from_fn(|k| (f64::from(c[k]) * scale) as f32);
        [f64::from(p[0]), f64::from(p[1]).max(0.0), f64::from(p[2])]
    };
    let (mut low, mut high) = ([f64::INFINITY, 0.0, f64::INFINITY], [f64::NEG_INFINITY, 0.0, f64::NEG_INFINITY]);
    for c in corners.chunks_exact(stride) {
        let p = at(c);
        for k in 0..3 {
            (low[k], high[k]) = (low[k].min(p[k]), high[k].max(p[k]));
        }
    }
    let centre: V3 = core::array::from_fn(|k| low[k] + (high[k] - low[k]) * 0.5);
    let radius = corners.chunks_exact(stride).map(|c| length(core::array::from_fn::<f64, 3, _>(|k| at(c)[k] - centre[k]))).fold(0.0, f64::max);
    Ball { centre, radius }
}

/// Every kind's ball: a rock's is its form's, the same in every world; a plant's and the tuft's from their models.
pub fn balls() -> Vec<Ball> {
    let flora: Vec<Plant> = plants();
    (0..MANY)
        .map(|kind| match model_of(kind) {
            Model::Rock(form) => Ball { centre: [0.0, BALLS[form].0, 0.0], radius: BALLS[form].1 },
            Model::Plant(p) => ball_from(&flora[p].plant().full, flora::STRIDE, flora[p].scale),
            Model::Tuft => ball_from(&tuft(), 9, 1.0),
        })
        .collect()
}
/// Widths in so many classes, from 0.1 m on, each a fifth over the last: which a width is of.
pub const CLASSES: usize = 28;
pub fn class_of(wide: f64) -> usize {
    (4.0 * log2(wide / 0.1)).floor().max(0.0).min((CLASSES - 1) as f64) as usize
}

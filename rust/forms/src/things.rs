//! What lies and grows among the trees, by kind: 43 numbers the land's rules write for a thing (`world/rules/thingPlaces.wgsl`), named as the game this
//! one comes from named them; how big each is, how much room the big ones take. What each is drawn as is its world's own: its stones (`rocks::kinds`),
//! its plants and what is left on its ground (`flora`).
use crate::flora::V3;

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
/// The numbers a world's own stones have, sixteen at the most (`rocks::kinds`): today's ten and six more.
pub const STONES: [usize; crate::rocks::kinds::MOST] = [1, 2, 3, 4, 5, 6, 7, 8, 11, 12, 50, 51, 52, 53, 54, 55];
/// Which of a world's stones a kind is, if one.
pub fn stone_of(kind: usize) -> Option<usize> {
    STONES.iter().position(|k| *k == kind)
}
/// How big each kind is, m (its model some metre big): its least, how much more at its most; kept in a byte.
pub fn sized(kind: usize) -> [f64; 2] {
    match name(kind) {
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

/// The ball that holds what of a thing is over its ground: its middle, its radius, for a model a metre big (what it is seen as from afar is as wide).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    pub centre: V3,
    pub radius: f64,
}
impl Ball {
    /// None: of a kind its world has not.
    pub const NONE: Ball = Ball { centre: [0.0; 3], radius: 0.0 };
}

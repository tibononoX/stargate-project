//! How far a world being opened has come, for a loading screen (`ui::loading`; the owner, 2026-12-22: "make the viewport black with a loading
//! screen & progress bar until the scene is fully loaded", "I want that loading screen on the normal game too"): its steps, made aside then
//! round the eye, and where it is (`Flown::loading`, `opening.rs`; `Flown::new_told` at the game's start).
use world::worlds::Which;

/// The steps of a world opened, as a loading screen says them (the owner, 2026-12-22: "more explicit like "Generating maps", "Compiling its
/// shaders""): made aside (its map, its gate's place, its sky and land, its programs), then gone over to, round the eye (its land, its trees,
/// its light read back).
pub const STEPS: [&str; 7] =
    ["Generating its maps", "Placing its gate", "Building its sky and its land", "Compiling its shaders", "Loading the land in view", "Growing its trees", "Measuring its light"];
/// The first step round the eye.
pub const ROUND: usize = 4;
/// How far a world opened has come: which world; the step it is at (`STEPS`, those before it done) and how far into it, 0 to 1, where that is
/// counted (its land's pieces), else 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loading {
    pub which: Which,
    pub step: usize,
    pub within: f64,
}
/// As the loading screen says it (`ui::loading`): the world's name, as `--world` takes it.
pub fn shown(l: Loading) -> ui::loading::Opening {
    ui::loading::Opening { name: format!("World {}", crate::resume::named(l.which)), steps: &STEPS, step: l.step, within: l.within }
}

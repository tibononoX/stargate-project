//! The person one plays in Play in 3D (today's `lib/character/`): his model as its file has it and as the card is handed it, his skeleton, and
//! every bone's place from how he holds himself. His body in motion is `sim::person`. Held to today's: `tests/person_model.rs`.
//! The figures there are (today's `models.ts`): the man and the woman, each a packed glTF binary file and a packed file of recorded motion, in
//! `web/src/assets/characters/` (`FIGURES`).
pub mod glb;
mod inflate;
pub mod made;
pub mod math;
pub mod model;
pub mod pack;
pub mod pose;
pub mod skeleton;
pub mod skin;
pub mod worn;

/// A figure's files, in today's `web/src/assets/characters/`: its name, its model, its recorded motion.
pub const FIGURES: [(&str, &str, &str); 2] = [("man", "man.pack", "motion-man.pack"), ("woman", "woman.pack", "motion.pack")];

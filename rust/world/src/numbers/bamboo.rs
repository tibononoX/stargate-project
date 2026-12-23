//! A world's bamboo (the plant maker's slice 3, docs/plant-maker-plan/03-bamboo.md): one of five forms, in slot 18, where its monsoon forests stand it,
//! or a mountain's where its cloud forests do (`own_forms::CLOUDED`); made by its own maker (`forms::flora::culms`), a clump a tree.
use ::forms::flora::culms::{self, BambooForm};
use ::forms::place::{TreePlace, TreeWorld};
use ::forms::species::{Want, Whole};

use crate::saved::Saved;

/// A bamboo by its seed, where its kind's trees stand, a mountain's in cloud forests (`clouded`); its forms' ranges as the Ascended Editor saved them
/// (`saved`).
pub fn bamboo_whole(seed: u32, (place, world): (&TreePlace, &TreeWorld), want: Want, clouded: bool, saved: &Saved) -> Whole {
    culms::whole_in(seed, place, world, want, clouded.then_some(BambooForm::Mountain), &saved.bamboos)
}

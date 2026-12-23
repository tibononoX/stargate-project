//! A world's bamboo (the plant maker's slice 3, docs/plant-maker-plan/03-bamboo.md): one of five forms, in slot 18, where its monsoon forests stand it;
//! made by its own maker (`forms::flora::culms`), a clump a tree.
use ::forms::flora::culms;
use ::forms::place::{TreePlace, TreeWorld};
use ::forms::species::{Want, Whole};

use crate::saved::Saved;

/// A bamboo by its seed, where its kind's trees stand; its forms' ranges as the Ascended Editor saved them (`saved`).
pub fn bamboo_whole(seed: u32, (place, world): (&TreePlace, &TreeWorld), want: Want, saved: &Saved) -> Whole {
    culms::whole_in(seed, place, world, want, None, &saved.bamboos)
}

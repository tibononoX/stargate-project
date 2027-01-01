//! What one does by the gate of world 3000, each a page of its own: the world opened once for all of them, some 20 s (`common/shared.rs`).
//! One alone: `cargo test --profile live -p desk --test by_the_gate torch`.
#![allow(clippy::unwrap_used)]
mod burst;
#[path = "../common/mod.rs"]
mod common;
mod perches;
mod places;
mod ships;
mod torch;
mod windshield;

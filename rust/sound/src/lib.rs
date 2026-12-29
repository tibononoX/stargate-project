//! What is heard and how (docs/systems/the-sound-mixer.md, sounds-made.md, the-ways-to-the-ear.md, what-is-heard.md): the mixer, the ways to the ear, the place's echoes, the wide sounds, the table of sounds.
// (Sums over channels and samples read best by their index; a source is kept whole, no heap, to go to the sound thread as it is.)
#![allow(clippy::needless_range_loop, clippy::large_enum_variant)]
pub mod banks;
pub mod beasts;
pub mod beds;
pub mod beyond;
pub mod blown;
pub mod boots;
pub mod calls;
pub mod clips;
pub mod covers;
pub mod craft;
pub mod dsp;
pub mod ears;
pub mod echoes;
pub mod events;
pub mod flowing;
pub mod flock;
pub mod foley;
pub mod frame;
pub mod grains;
pub mod hides;
pub mod layers;
pub mod life;
pub mod living;
pub mod loudness;
pub mod made;
pub mod meter;
pub mod mend;
pub mod mixer;
pub mod nights;
pub mod songs;
pub mod own;
pub mod place;
pub mod rates;
pub mod render;
pub mod rapids;
pub mod rare;
pub mod ride;
pub mod score;
pub mod shore;
pub mod strange;
pub mod sung;
pub mod swarm;
pub mod spectrum;
pub mod table;
pub mod takes;
pub mod top;
pub mod treads;
pub mod turbulence;
pub mod voiced;
pub mod wind;
pub mod wings;
pub mod worn;

/// Samples a block.
pub const BLOCK: usize = 128;
/// Hz, where the device lets it be.
pub const RATE: f32 = 48_000.0;

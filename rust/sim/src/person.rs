//! The person one plays in Play in 3D, his body in motion (today's `lib/character/anim/`): from where the rules of walking put him (`foot`) to
//! where every bone of his model is (`forms::person`), and what the card is told as he is drawn (`told`).
pub mod body;
pub mod feet;
pub mod footing;
pub mod holds;
pub mod motion;
pub(crate) mod over;
pub use over::reaches;
pub mod recorded;
pub mod style;
pub mod told;

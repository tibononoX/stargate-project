//! The things of a world's own kinds as the processor reads them from its block, whichever maker's they are (its low cacti's, `super::cacti`; its
//! mushrooms', `super::fungi`), today's others by their tables (`forms::things`): how big, how much room each takes round it.
use ::forms::things;

use super::{cacti, fungi};
use crate::given::World_;

/// How big a thing of a kind is, least and how much more, m (`things::sized`).
pub fn sized_of(block: &World_, kind: usize) -> [f64; 2] {
    cacti::low(block, kind).map(|l| l.sized).or_else(|| fungi::sized(block, kind)).unwrap_or_else(|| things::sized(kind))
}
/// How much room it takes round it, times its size (`things::room`); none: a small one.
pub fn room_of(block: &World_, kind: usize) -> Option<f64> {
    cacti::low(block, kind).map_or_else(|| if fungi::KINDS.contains(&kind) { None } else { things::room(kind) }, |l| l.room)
}
/// Its size, m, from the seven bits its rule writes (`things::size_of`).
pub fn size_of(block: &World_, kind: usize, written: u32) -> f64 {
    things::size_in(sized_of(block, kind), written)
}

//! The things of a world's own kinds as the processor reads them from its block, whichever maker's they are (its low cacti's, `super::cacti`; its
//! mushrooms', `super::fungi`; its stones, `super::stones`; its bushes, `super::bushes`; its small plants, `super::herbs`; the small mounds, `super::remains`; what creeps, `super::creeping`), today's others by their tables (`forms::things`): how big, how much room each takes round it.
use ::forms::things;

use super::{bushes, cacti, creeping, fungi, herbs, remains, stones};
use crate::given::World_;

/// How big a thing of a kind is, least and how much more, m (`things::sized`); its stones by their own law (`stones::size_of`).
fn sized_of(block: &World_, kind: usize) -> [f64; 2] {
    cacti::low(block, kind).map(|l| l.sized).or_else(|| fungi::sized(block, kind)).or_else(|| bushes::sized(block, kind)).or_else(|| herbs::sized(block, kind)).or_else(|| remains::sized(kind)).or_else(|| creeping::sized(kind)).unwrap_or_else(|| things::sized(kind))
}
/// How much room it takes round it, times its size (`things::room`); none: a small one.
pub fn room_of(block: &World_, kind: usize) -> Option<f64> {
    if let Some(row) = stones::which(block, kind) {
        return Some(f64::from(block.stoneKinds_[5 * row + 4].w));
    }
    if let Some(room) = bushes::room(block, kind).or_else(|| herbs::room(block, kind)) {
        return Some(room).filter(|r| *r > 0.0);
    }
    cacti::low(block, kind).map_or_else(|| if fungi::KINDS.contains(&kind) { None } else { things::room(kind) }, |l| l.room)
}
/// Its size, m, from the seven bits its rule writes (`things::size_of`).
pub fn size_of(block: &World_, kind: usize, written: u32) -> f64 {
    stones::size_of(block, kind, written).unwrap_or_else(|| things::size_in(sized_of(block, kind), written))
}

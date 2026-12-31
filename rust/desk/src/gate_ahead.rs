//! A world's gate made ahead: worked out and put on the card, with its DHD, on a job's thread. No frame waits for it: 30 ms of the one that went over to
//! that world, through a gate or by ship (2026-12-25).
use base::jobs::{Asked, Need, Pool};

use crate::card::Card;
use crate::gated::Gated;

/// That of a seed's world; `with`: its dialling too, as it is so long ago, in the book of a player who began on that world.
pub(crate) fn made(card: &Card, pool: &Pool, seed: u32, with: Option<(Option<f64>, Option<u32>)>) -> Asked<Option<Gated>> {
    let (device, queue) = (card.device.clone(), card.queue.clone());
    crate::laying::beside(pool, Need::Ahead, move || {
        let mut g = Gated::of_seed(seed)?;
        g.dialled = with.map(|(ago, own)| crate::dialled::Dialled::of(crate::dialling::Dialling::with(seed, own), ago));
        g.kept_on((&device, &queue));
        Some(g)
    })
}

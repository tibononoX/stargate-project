//! A world's gate made ahead: worked out and put on the card, with its DHD, on a job's thread. No frame waits for it: 30 ms of the one that went over to
//! that world, through a gate or by ship (2026-12-25).
use base::jobs::{Asked, Need, Pool};

use crate::card::Card;
use crate::gated::Gated;

/// That of a seed's world; `ago`: with its dialling, as it is then (`Dialled::new`).
pub(crate) fn made(card: &Card, pool: &Pool, seed: u32, ago: Option<Option<f64>>) -> Asked<Option<Gated>> {
    let (device, queue) = (card.device.clone(), card.queue.clone());
    crate::laying::beside(pool, Need::Ahead, move || {
        let mut g = Gated::of_seed(seed)?;
        g.dialled = ago.map(|a| crate::dialled::Dialled::new(seed, a));
        g.kept_on((&device, &queue));
        Some(g)
    })
}

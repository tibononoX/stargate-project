//! The land baked for afar of a world made ahead or drawn beside one's own (`draw::afar`): what it is kept in, some 188 MB of the card's, made on a job's
//! thread, so that it is seen from another world as from its own orbit (the owner, 2026-12-24: "Yes, give it").
use base::jobs::{Asked, Need, Pool, State};
use draw::afar::Afar;

use crate::ahead::Ahead;
use crate::card::Card;

/// What a world's far land is kept in, being made.
#[derive(Default)]
pub struct FarLand(Option<Asked<Afar>>);

impl Ahead {
    /// Its far land's pages made as soon as one is wanted, then put in their place in its scene. Once a frame.
    pub fn far_land(&mut self, card: &Card, pool: &Pool) -> Result<(), String> {
        if self.scene.afar_there() || !self.scene.afar_able() || self.over.land.afar.asks.is_empty() {
            return Ok(());
        }
        let made = match self.far.0.as_mut().map(Asked::take) {
            None => {
                let (device, queue) = (card.device.clone(), card.queue.clone());
                self.far.0 = Some(crate::card::beside(pool, Need::Ahead, move || Afar::made(&device, &queue)));
                return Ok(());
            }
            Some(State::Waiting) => return Ok(()),
            Some(State::Done(made)) => made,
            // (Not made there: made here.)
            Some(State::Failed) => Afar::made(&card.device, &card.queue),
        };
        self.far.0 = None;
        self.scene.afar_given(&card.device, made)
    }
}

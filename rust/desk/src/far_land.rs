//! The land baked for afar of a world made ahead or drawn beside one's own (`draw::afar`): what it is kept in, some 210 MB of the card's, made on a job's
//! thread, so that it is seen from another world as from its own orbit (the owner, 2026-12-24: "Yes, give it").
use base::jobs::{Asked, Need, Pool, State};
use draw::afar::Afar;

use crate::ahead::Ahead;
use crate::card::Card;

/// What a world's far land is kept in, being made.
#[derive(Default)]
pub struct FarLand(Option<Asked<Afar>>);

impl Ahead {
    /// Whether it is to have its far land: a world with air from the first it is seen (half the card's time saved); one without only once its
    /// frame nears the ship or its relief is about to be wanted, so that it is there before one is over it: from afar it is drawn as quickly without.
    pub(crate) fn wants_far(&self) -> bool {
        self.wants_whole || !self.over.light.sky.airless()
    }
    /// Its far land's pages made as soon as one is wanted, or it is to be gone over to (made in the first frame over it, they took 40 ms of it), then
    /// put in their place in its scene; after what it lacks to be whole, if that is being made (`Ahead::whole`): not some 600 MB of the card's asked at
    /// once, the frame's own waiting with them. Once a frame.
    pub fn far_land(&mut self, card: &Card, pool: &Pool) -> Result<(), String> {
        let wanted = self.wants_whole || !self.over.land.afar.asks.is_empty();
        if !self.wants_far() || self.making_whole.is_some() || self.scene.afar_there() || !self.scene.afar_able() || !wanted {
            return Ok(());
        }
        let made = match self.far.0.as_mut().map(Asked::take) {
            None => {
                let (device, queue) = (card.device.clone(), card.queue.clone());
                // (Waited for by the switch: before every kind of tree its woods grow.)
                let need = if self.wants_whole { Need::UnderTheFeet } else { Need::Ahead };
                self.far.0 = Some(crate::laying::beside(pool, need, move || Afar::made_blank(&device, &queue, crate::laying::gives_way)));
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

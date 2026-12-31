//! The near ground's rings had ready as one comes down to a land (`draw::rings`): what they are kept in, some 270 MB of the card's, made on a job's thread
//! from 50 km up. Made in the frame that first asked for it, that one frame waited for the card's memory (60 ms, 2026-12-30).
use base::jobs::{Asked, Need, Pool, State};
use draw::rings::{Room, THERE_FROM};
use draw::scene::Scene;

use crate::card::Card;
use crate::flown::Flown;

/// What they are kept in, being made: of no world yet, so what one world asked for serves another gone to meanwhile.
#[derive(Default)]
pub(crate) struct Ringed(Option<Asked<Room>>);

/// Whether they are made in this very frame: begun so low (a world opened on its ground), or come down that far before a job had them ready.
fn at_once(high: f64) -> bool {
    high <= THERE_FROM
}

/// Whether, the eye so high, a small card lets go of all that is seen near the ground alone (ticket 293): twice as high as it is made from, so that one who stays by
/// that height has nothing made over and over. By a moon such a card held 0.6 GB of the trees, the stones and the ground of the world left, and ran out.
fn left_behind(small: bool, high: f64) -> bool {
    small && high > 2.0 * draw::rings::MADE_FROM
}

fn asked(card: &Card, pool: &Pool) -> Asked<Room> {
    let (device, queue) = (card.device.clone(), card.queue.clone());
    crate::laying::beside(pool, Need::Ahead, move || Room::blank(&device, &queue, crate::laying::gives_way))
}
impl Flown {
    /// The near ground's rings had ready, or, far off with a small card, let go of with the woods' tiles.
    pub(crate) fn near_ground(&mut self, (card, pool): (&Card, &Pool), scene: &mut Scene, pixel: f64) -> Result<(), String> {
        let high = self.high();
        if left_behind(self.small, high)
            && let Some(rings) = scene.rings_out(&card.device)?
        {
            self.others.leaving.let_go(crate::switching::Left::Rings(Box::new(rings)));
            self.forest.away();
        }
        self.ringed.beat((card, pool), scene, (high, pixel))
    }
}
impl Ringed {
    /// Once a beat, the eye so high (m); `pixel`: how wide one is at the least, a share of how far it is.
    pub fn beat(&mut self, (card, pool): (&Card, &Pool), scene: &mut Scene, (high, pixel): (f64, f64)) -> Result<(), String> {
        // (One asked for before a trip's end waits for the world there: this one has its own.)
        let room = match scene.lacks_rings(high) {
            true => self.room(card, pool, high),
            false if high > draw::rings::MADE_FROM => self.lost(),
            false => None,
        };
        scene.ground_rings(&card.device, (high, pixel), room)
    }
    fn room(&mut self, card: &Card, pool: &Pool, high: f64) -> Option<Room> {
        let made = match self.0.as_mut().map(Asked::take) {
            Some(State::Done(room)) => Some(room),
            Some(State::Failed) => Some(Room::of(&card.device)),
            _ if at_once(high) => Some(Room::of(&card.device)),
            Some(State::Waiting) => None,
            None => {
                self.0 = Some(asked(card, pool));
                None
            }
        };
        if made.is_some() {
            self.0 = None;
        }
        made
    }
    /// While a world is made to be opened, or gone to through a gate, the eye to be so high there: asked for, so that its first frame need not make them.
    pub fn ahead(&mut self, card: &Card, pool: &Pool, high: f64) {
        if self.0.is_none() && high <= draw::rings::MADE_FROM {
            self.0 = Some(asked(card, pool));
        }
    }
    /// Whether some asked for are still being made.
    pub fn waits(&self) -> bool {
        self.0.is_some() && !self.there()
    }
    /// Whether some are made, not taken yet.
    pub fn there(&self) -> bool {
        self.0.as_ref().is_some_and(Asked::is_there)
    }
    /// Asked for no more: gone up again, or the card lost it was made on.
    pub fn lost(&mut self) -> Option<Room> {
        self.0 = None;
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_card_far_off_lets_go_of_what_is_near_and_no_other_does() {
        let from = draw::rings::MADE_FROM;
        assert!(left_behind(true, 2.1 * from) && !left_behind(true, 1.9 * from) && !left_behind(false, 1e9));
    }
    /// A world opened on its ground has them from its first frame, as a picture of it needs; one come down to from space has time for the job.
    #[test]
    fn only_near_the_ground_does_a_frame_make_them() {
        assert!(at_once(1.7) && at_once(-20.0) && !at_once(draw::rings::MADE_FROM));
        assert!((draw::rings::MADE_FROM - THERE_FROM) / 11_000.0 > 3.0, "some seconds, falling at 11 km/s");
    }
}

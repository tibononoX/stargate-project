//! The near ground's rings had ready as one comes down to a land (`draw::rings`): what they are kept in, some 320 MB of the card's, made on a job's thread
//! from 50 km up. Made in the frame that first asked for it, that one frame waited for the card's memory (60 ms, 2026-12-30).
use base::jobs::{Asked, Need, Pool, State};
use draw::rings::{Room, THERE_FROM};
use draw::scene::Scene;

use crate::card::Card;

/// What they are kept in, being made: of no world yet, so what one world asked for serves another gone to meanwhile.
#[derive(Default)]
pub(crate) struct Ringed(Option<Asked<Room>>);

/// Whether they are made in this very frame: begun so low (a world opened on its ground), or come down that far before a job had them ready.
fn at_once(high: f64) -> bool {
    high <= THERE_FROM
}

impl Ringed {
    /// Once a beat, the eye so high (m); `pixel`: how wide one is at the least, a share of how far it is.
    pub fn beat(&mut self, (card, pool): (&Card, &Pool), scene: &mut Scene, (high, pixel): (f64, f64)) -> Result<(), String> {
        let room = if scene.lacks_rings(high) { self.room(card, pool, high) } else { self.lost() };
        scene.ground_rings(&card.device, (high, pixel), room)
    }
    fn room(&mut self, card: &Card, pool: &Pool, high: f64) -> Option<Room> {
        let made = match self.0.as_mut().map(Asked::take) {
            Some(State::Done(room)) => Some(room),
            Some(State::Failed) => Some(Room::of(&card.device)),
            _ if at_once(high) => Some(Room::of(&card.device)),
            Some(State::Waiting) => None,
            None => {
                let (device, queue) = (card.device.clone(), card.queue.clone());
                self.0 = Some(crate::laying::beside(pool, Need::Ahead, move || Room::blank(&device, &queue, crate::laying::gives_way)));
                None
            }
        };
        if made.is_some() {
            self.0 = None;
        }
        made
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

    /// A world opened on its ground has them from its first frame, as a picture of it needs; one come down to from space has time for the job.
    #[test]
    fn only_near_the_ground_does_a_frame_make_them() {
        assert!(at_once(1.7) && at_once(-20.0) && !at_once(draw::rings::MADE_FROM));
        assert!((draw::rings::MADE_FROM - THERE_FROM) / 11_000.0 > 3.0, "some seconds, falling at 11 km/s");
    }
}

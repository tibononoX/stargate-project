//! The near ground's rings had ready as one comes down to a land (`draw::rings`): what they are kept in, some 270 MB of the card's, made on a job's thread
//! from 50 km up. Made in the frame that first asked for it, that one frame waited for the card's memory (60 ms, 2026-12-30).
use base::jobs::{Asked, Need, Pool, State};
use draw::rings::{Room, THERE_FROM};
use draw::scene::Scene;
use world::moment::Chart;

use crate::card::Card;
use crate::flown::Flown;
use crate::forest::Forest;
use crate::laying::Leaving;
use crate::switching::Left;

/// What they are kept in, being made: of no world yet, so what one world asked for serves another gone to meanwhile.
#[derive(Default)]
pub(crate) struct Ringed(Option<Asked<Room>>);

/// The near ground kept (`draw::rings`) holds its colours as the season had them: painted again once its year has turned by so much (as life
/// goes, every half an hour on the shortest year, 20 days; its tiles four a frame, the land worked out at each pixel meanwhile).
const SEASON_STEP: f64 = 1e-3;

/// Whether the near ground kept is to be painted again: painted when its year stood at `was`, it stands at `now` (its share, 0 to 1).
fn season_turned(was: Option<f64>, now: f64) -> bool {
    was.is_some_and(|w| {
        let d = (now - w).rem_euclid(1.0);
        d.min(1.0 - d) > SEASON_STEP
    })
}
/// Whether the near ground kept lies on another chart than this one, `kept` the last it was told of: a jump lays it anew, and what is kept by its place on
/// it would be shown at the new place, the last one's (cobbles, sand and grass in squares round the eye, 2026-12-23).
pub(crate) fn chart_laid(kept: &mut Option<Chart>, chart: Chart) -> bool {
    kept.replace(chart).is_some_and(|c| c != chart)
}
/// As the season turns (`kept`, the season last kept), the near ground kept painted again (the owner, 2026-12-21, "Phase 4 leftover (repainted as
/// seasons), needs to be done"). Whether it turned: what else is made again with it.
pub(crate) fn season(kept: &mut Option<f64>, season: f64, scene: &mut Scene) -> bool {
    let turned = season_turned(*kept, season);
    if turned {
        scene.ground_anew();
        *kept = Some(season);
    }
    kept.get_or_insert(season);
    turned
}
/// Whether they are made in this very frame: begun so low (a world opened on its ground), or come down that far before a job had them ready.
fn at_once(high: f64) -> bool {
    high <= THERE_FROM
}

/// Whether, the eye so high, a small card lets go of all that is seen near the ground alone (ticket 293): twice as high as it is made from, so that one who stays by
/// that height has nothing made over and over; or nothing of it is seen, another world being made behind a loading screen or a wormhole (`Flown::unseen_beat`), with which the
/// two were 4.4 GB. By a moon such a card held 0.6 GB of the trees, the stones and the ground of the world left, and ran out.
fn left_behind((small, unseen): (bool, bool), high: f64) -> bool {
    small && (unseen || high > 2.0 * draw::rings::MADE_FROM)
}

fn asked(card: &Card, pool: &Pool) -> Asked<Room> {
    let (device, queue) = (card.device.clone(), card.queue.clone());
    crate::laying::beside(pool, Need::Ahead, move || Room::blank(&device, &queue, crate::laying::gives_way))
}
/// As from so far off, m, nothing near its ground is made nor asked for.
pub(crate) const FAR: f64 = 1e9;
/// What is seen near the ground alone, had ready as one comes down to it; far off, on a small card, let go of.
pub(crate) struct Near<'a> {
    pub ringed: &'a mut Ringed,
    pub forest: &'a mut Forest,
    pub leaving: &'a mut Leaving<Left>,
    pub small: bool,
    /// Nothing of that world is seen now.
    pub unseen: bool,
    /// One is come to it behind a wormhole or a loading screen still.
    pub covered: bool,
}
impl Near<'_> {
    /// Once a beat (`Ringed::beat`).
    pub fn beat(self, by: (&Card, &Pool), scene: &mut Scene, (high, pixel): (f64, f64)) -> Result<(), String> {
        // (Come to, its own are asked for once the world left is gone, and put there once made: the two at once were 240 MB for half a second.)
        if self.small && self.covered && !self.unseen && scene.lacks_rings(high) {
            if self.leaving.any() {
                return Ok(());
            }
            self.ringed.ahead(by.0, by.1, high);
            if self.ringed.waits() {
                return Ok(());
            }
        }
        let high = if self.unseen { FAR } else { high };
        if left_behind((self.small, self.unseen), high)
            && let Some(rings) = scene.rings_out(&by.0.device)?
        {
            self.leaving.let_go(Left::Rings(Box::new(rings)));
            self.forest.away();
        }
        self.ringed.beat(by, scene, (high, pixel))
    }
}
impl Flown {
    /// The near ground's rings made once its eye comes down near its land: a world's scene drawn beside never has them. `pixel`: as for `Ringed::beat`.
    pub(crate) fn near_beat(&mut self, by: (&Card, &Pool), scene: &mut Scene, pixel: f64) -> Result<(), String> {
        let (covered, high) = (self.trip.covers() || self.unwatched(), self.high());
        let near = Near { ringed: &mut self.ringed, forest: &mut self.forest, leaving: &mut self.others.leaving, small: self.small, unseen: self.unseen, covered };
        near.beat(by, scene, (high, pixel))
    }
    /// Whether nothing of the world one is on is seen, on a small card: another is made behind the loading screen, or the wormhole is all one sees. What is seen near
    /// its ground alone is let go of then (`Near`), and its land's pages, to leave room for the other (ticket 293); given back if it is seen again after all.
    pub(crate) fn unseen_beat(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        self.unseen = self.small && (self.opening().is_some() || self.trip.hides());
        if self.unseen {
            if let Some(pages) = scene.pages_out(&card.device)? {
                self.over.land.hold_pages(false);
                self.others.leaving.let_go(Left::Pages(Box::new(pages)));
            }
        } else if self.small && scene.lacks_pages() {
            scene.whole_land(&card.device, &card.queue)?;
            self.over.land.hold_pages(true);
        }
        Ok(())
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
    use world::moment::At;

    #[test]
    fn a_small_card_far_off_lets_go_of_what_is_near_and_no_other_does() {
        let from = draw::rings::MADE_FROM;
        assert!(left_behind((true, true), 2.0) && crate::spread::over_the_ground(8000.0, FAR).is_none(), "a world not seen, as one far off");
        assert!(left_behind((true, false), 2.1 * from) && !left_behind((true, false), 1.9 * from) && !left_behind((false, false), 1e9));
    }
    /// A world opened on its ground has them from its first frame, as a picture of it needs; one come down to from space has time for the job.
    #[test]
    fn only_near_the_ground_does_a_frame_make_them() {
        assert!(at_once(1.7) && at_once(-20.0) && !at_once(draw::rings::MADE_FROM));
        const { assert!((draw::rings::MADE_FROM - THERE_FROM) / 11_000.0 > 3.0, "some seconds, falling at 11 km/s") };
    }
    /// Painted again once its year has turned by a thousandth, either way, across the year's end too; not before.
    #[test]
    fn the_ground_kept_is_painted_again_as_the_season_turns() {
        assert!(!season_turned(None, 0.3));
        assert!(!season_turned(Some(0.3), 0.3005));
        assert!(season_turned(Some(0.3), 0.3015));
        assert!(season_turned(Some(0.3), 0.2985));
        assert!(!season_turned(Some(0.9998), 0.0003));
        assert!(season_turned(Some(0.9995), 0.0010));
    }
    /// Begun again on another chart, once; not on the same one, nor the first time.
    #[test]
    fn the_ground_kept_is_painted_again_on_another_chart() {
        let (gate, radius) = (Chart::default(), 6.0e6);
        let mut there = gate;
        assert!(there.follow(&mut At { up: [0.6, 0.8, 0.0], y: 2.0, yaw: 0.0, pitch: 0.0, roll: 0.0 }, radius));
        let mut kept = None;
        assert!(!chart_laid(&mut kept, gate) && !chart_laid(&mut kept, gate));
        assert!(chart_laid(&mut kept, there) && !chart_laid(&mut kept, there));
    }
}

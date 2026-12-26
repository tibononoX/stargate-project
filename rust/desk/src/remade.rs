//! The world one is on made again from what the Ascended Editor saved, read again by a running copy (docs/ascended-editor-plan/03-tabs.md §4): its
//! grass at once, in its place; where anything else of it grows otherwise by it (`Mapped::grows_the_same`), the whole world, made aside unseen as
//! one opened in place is (`opening.rs`), then gone over to: one stays where one is, on foot, flying or seated, its hour, its gate and its
//! jumper as they were, the loading screen over it till all is in round the eye.
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;

use crate::ahead::{Making, WorldId};
use crate::card::Card;
use crate::flown::Flown;
use crate::made::Saved;

/// The one made aside, among those its `Making` holds.
const ID: u32 = 0;

#[derive(Default)]
pub struct Remade {
    /// What was saved, as last read again; none: nothing was, since this copy began.
    saved: Option<Saved>,
    /// Which of the worlds gone over to (`Flown::switches`) was looked at for it.
    looked: Option<u32>,
    /// Whether that world grows otherwise by it, being worked out; then whether it is to be made again, and that one, being made.
    otherwise: Option<Asked<bool>>,
    wanted: bool,
    world: Option<WorldId>,
    pub(crate) ahead: Making,
    /// How many times a world was made again so.
    pub made: u32,
}
impl Remade {
    /// Whether it is being looked at, or made: what a driven copy waits for.
    pub fn waits(&self) -> bool {
        self.otherwise.is_some() || self.wanted
    }
}

impl Flown {
    /// What the Ascended Editor saved, read again by a running copy (`Watch`): every world made from now has it laid over the code's; the one one
    /// is on is looked at for it with the next beat.
    pub fn saved_anew(&mut self, saved: Saved) {
        self.made.saved_anew(saved.clone());
        (self.remade.saved, self.remade.looked) = (Some(saved), None);
    }
    /// The one being made aside let go of: another is asked for, or the card it was made on is lost.
    pub(crate) fn remade_anew(&mut self) {
        let a = &mut self.remade;
        a.ahead.let_go(ID);
        (a.otherwise, a.wanted, a.looked) = (None, false, None);
        if let Some(world) = a.world.take() {
            self.made.let_go(world);
        }
    }
    /// A beat of it.
    pub(crate) fn made_again(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        let Some(saved) = self.remade.saved.clone() else { return Ok(()) };
        // (A world gone over to since may have been made ahead before it was read.)
        if self.remade.looked != Some(self.others.gone) {
            self.remade_anew();
            self.remade.looked = Some(self.others.gone);
            let place = self.over.place().clone();
            if !Arc::ptr_eq(&place.mapped.facts.saved, &saved) && !self.made.as_today() {
                self.forest.regrow(&place, pool, Some(saved.grass));
                self.remade.otherwise = Some(pool.ask(Need::Ahead, move |_| !place.mapped.grows_the_same(&saved)));
            }
        }
        if let Some(asked) = &mut self.remade.otherwise {
            let otherwise = match asked.take() {
                State::Waiting => return Ok(()),
                State::Done(otherwise) => otherwise,
                State::Failed => true,
            };
            (self.remade.otherwise, self.remade.wanted) = (None, otherwise);
            println!("saved, read again: {}", if otherwise { "this world made again from it" } else { "nothing here but its grass may change by it" });
        }
        // (Not between two gates, nor while another world is opened.)
        if !self.remade.wanted || self.trip.going() || self.opening().is_some() {
            return Ok(());
        }
        // (No room for one more: asked again with the next beat.)
        let Some(world) = self.remade.world.or_else(|| self.made.again(pool)) else { return Ok(()) };
        self.remade.world = Some(world);
        if let Some(place) = self.made.placed(world) {
            let detail = self.detail();
            self.remade.ahead.ask((ID, world), place, (detail, Need::UnderTheFeet), pool);
        }
        self.remade.ahead.beat(card, pool, (scene.size(), self.screen), &self.trust, scene)?;
        let Some(ahead) = self.remade.ahead.take(ID) else { return Ok(()) };
        // (The same land under the same charts: whatever is told on them stays where it is.)
        let (at, charts, stands) = (self.at, (self.over.under.chart, self.over.under.grass), self.walking.stands());
        self.over_to(card, pool, scene, ahead, None)?;
        (self.over.under.chart, self.over.under.grass) = charts;
        self.at = at;
        self.walking.stands_so(stands);
        let a = &mut self.remade;
        (a.world, a.wanted, a.looked, a.made) = (None, false, Some(self.others.gone), a.made + 1);
        self.settle_anew(pool);
        Ok(())
    }
}

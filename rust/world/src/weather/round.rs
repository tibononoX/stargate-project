//! The showers round an eye: those alive within some 200 km of it, whatever slot they were born in, made on a thread as time goes on and as the eye does
//! (docs/systems/weather-and-ground.md). Where it looks from changes none of them: each was decided at its birth (`cells`).
use std::ops::RangeInclusive;
use std::sync::Arc;

use base::bytemuck::Zeroable;
use base::jobs::{Asked, Need, Pool, State};

use super::Grounds;
use super::cells::{Cells, SLOT, Shower};
use super::flashes::AHEAD;
use super::systems::{Lows, Made, Systems, Systems_, apart};
use crate::map::ways::V3;
use crate::worlds::Placed;

/// How far from its middle they are born, km: what is drawn of them (`draw::weather_map::SHOWERS`), as far as one goes in its life, and how far the eye may go from
/// there before they are made round it.
const REACH: f64 = 400.0;
const LEAVES: f64 = 60.0;

/// A world and its weather, as its threads share them.
pub type Of = Arc<(Arc<Placed>, Made)>;
type Slots = Vec<(i64, Vec<Shower>)>;

/// Those of so many slots round a way. (A slot's season is its own day's: whoever asks for it, whenever, has the same ones born.)
pub fn born(of: &Of, middle: V3, slots: &[i64]) -> Slots {
    let (p, made) = &**of;
    let table = &p.mapped.plan.weather;
    let cells = Cells::new(p.mapped.facts.seed, p.mapped.map.radius_km);
    let (mut room, mut systems, mut told) = (Lows::new(), Systems::new(), Box::new(Systems_::zeroed()));
    let mut grounds: Option<(f64, Grounds)> = None;
    let mut one = |slot: i64| {
        let hours = slot as f64 * SLOT;
        let day = (hours / 24.0).floor() * 24.0;
        if grounds.as_ref().is_none_or(|g| g.0 != day) {
            grounds = Some((day, Grounds::new(table, made.tracks.clock.season_at(day))));
        }
        made.at(table, hours, &mut room, &mut systems);
        systems.give(made, &mut told);
        let mut out = Vec::new();
        if let Some((_, grounds)) = &grounds {
            cells.born(&p.numbers, (&systems, &told), grounds, slot, (middle, REACH), &mut out);
        }
        (slot, out)
    };
    slots.iter().map(|s| one(*s)).collect()
}

/// Those round one eye, on one world.
#[derive(Default)]
pub struct Round {
    middle: Option<V3>,
    held: Slots,
    asked: Option<(V3, Asked<Slots>)>,
    /// All of them in one list, their slots' order kept.
    all: Vec<Shower>,
}
impl Round {
    /// The slots of those alive at a moment, and of those born next.
    fn wanted(hours: f64) -> RangeInclusive<i64> {
        *Cells::slots(hours).start()..=Cells::slot(hours + AHEAD)
    }
    /// A beat's: what a thread made is taken, what lacks is asked for. The old ones stand till those round a new middle are all there.
    pub fn beat(&mut self, pool: &Pool, of: &Of, (hours, eye): (f64, V3)) {
        let wanted = Round::wanted(hours);
        if let Some((middle, asked)) = &mut self.asked {
            match asked.take() {
                State::Waiting => return,
                State::Failed => {}
                State::Done(slots) => {
                    if self.middle != Some(*middle) {
                        (self.middle, self.held) = (Some(*middle), Slots::new());
                    }
                    self.held.extend(slots);
                    self.held.sort_by_key(|s| s.0);
                    self.told(&wanted);
                }
            }
            self.asked = None;
        }
        let radius = of.0.mapped.map.radius_km;
        let stays = self.middle.filter(|m| apart(*m, eye, radius) < LEAVES);
        let lacks: Vec<i64> = wanted.clone().filter(|s| stays.is_none() || !self.held.iter().any(|h| h.0 == *s)).collect();
        if lacks.is_empty() {
            return;
        }
        let (middle, of) = (stays.unwrap_or(eye), of.clone());
        self.asked = Some((middle, pool.ask(Need::Ahead, move |_| born(&of, middle, &lacks))));
    }
    fn told(&mut self, wanted: &RangeInclusive<i64>) {
        self.held.retain(|h| wanted.contains(&h.0));
        self.all.clear();
        self.all.extend(self.held.iter().flat_map(|h| &h.1));
    }
    /// Whether all those alive at a moment are there.
    pub fn whole(&self, hours: f64) -> bool {
        Cells::slots(hours).all(|s| self.held.iter().any(|h| h.0 == s))
    }
    pub fn showers(&self) -> &[Shower] {
        &self.all
    }
}

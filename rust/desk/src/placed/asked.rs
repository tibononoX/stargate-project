//! The player's own places in the game being played: their frame, what the jumper's displays and the screens ask of them, what those are told.
use std::fmt::Write;

use base::jobs::Pool;
use sim::places::store::Change;
use sim::places::{Place, Spot};

use super::looked::There;
use super::{land, lat_lon, way_at};
use crate::displays::go::{self, Marks as Asks};
use crate::flown::Flown;
use crate::hud_painter::Words;
use crate::resume::named;

impl Flown {
    /// Its frame, one's own places round the eye.
    pub(crate) fn placed_beat(&mut self, pool: &Pool) {
        self.placed.beat((!self.whole).then_some(pool), &self.over.under.place, self.at.up);
        self.marks_looked_at();
        self.sights_beat(pool);
        self.destined_beat(self.when.since);
    }
    /// A map open with nobody at the controls: the sights of its world asked for, as the ship's HUD asks for them while it is up.
    fn sights_beat(&mut self, pool: &Pool) {
        if !self.placed.mapped || self.hud.lit || self.seated {
            return;
        }
        let (places, system) = (&mut self.hud.modes.places, &self.over.light.sky.system);
        (places.since, places.me) = (self.when.since, system.me);
        places.of(self.over.place(), (!self.whole).then_some(pool), &system.map);
        places.caves_met(&self.caved, self.at.up);
    }
    /// The jumper's displays: what they asked of the marks done; those there are now told to them.
    pub(crate) fn marks_beat(&mut self) {
        let which = self.over.place().mapped.facts.which;
        for a in core::mem::take(&mut self.hud.displays.go.asks) {
            let place = &self.over.under.place;
            match a {
                Asks::Off(id) => self.placed.does(Change::Gone(id)),
                Asks::Go(of) => self.list_goes(of),
                Asks::Ahead => self.goes_ahead(),
                Asks::Came => self.come_there(),
                Asks::Made(at, fact) => {
                    let [lat, lon] = lat_lon(place, at);
                    if let Some(world) = Place::world(&named(which)) {
                        self.placed.make(world.on(lat, lon, 0.0), (fact.as_str(), &crate::whereabouts::named_of(place).2));
                    }
                }
            }
        }
        let (p, r) = (&mut self.placed, self.over.radius());
        let told = [p.marks.changes, p.told];
        // (The last made the last, as they are listed.)
        let go = &mut self.hud.displays.go;
        if go.lacks(told) {
            let order = &mut p.room.2;
            order.clear();
            order.extend(p.near.iter().enumerate().filter_map(|(i, n)| Some((p.marks.get(n.id)?.made, i))));
            order.sort_unstable_by(|a, b| a.0.total_cmp(&b.0).then(a.1.cmp(&b.1)));
            let mark = |i: usize| {
                let n = p.near[i];
                p.marks.get(n.id).map(|m| go::Mark { id: n.id, at: n.at(r), name: said(&m.name), fact: said(&m.fact) })
            };
            go.marks_are(told, order.iter().filter_map(|o| mark(o.1)), |id| p.marks.get(id).is_some());
        }
        self.list_told();
        self.ahead_told();
    }
    /// What the screens are lent of them for a frame: held longer, a change to them would copy them all.
    pub fn places_lent(&self) -> ui::Places {
        ui::Places { marks: Some(self.placed.marks.clone()), land: land(), made: self.placed.last, going: self.placed.going.told(self), said: self.placed.said }
    }
    /// What the screens asked of one's own places done; the systems bookmarked in the settings of before put in the store. Whether those settings changed.
    pub fn places_asked(&mut self, asked: Vec<ui::Placing>, stars: &mut Vec<u32>, size: [u32; 2]) -> bool {
        let moves = self.placed.stars_from(stars);
        for a in asked {
            match a {
                ui::Placing::Star(seed, name, on) => self.placed.star(seed, &name, on),
                ui::Placing::Put(m) => self.placed.does(Change::Put(m)),
                ui::Placing::Gone(id) => self.placed.does(Change::Gone(id)),
                ui::Placing::Go(to) => self.goes(to),
                ui::Placing::Under(px) => {
                    let ray = crate::whereabouts::looked_along(self, px, size);
                    let place = &self.over.under.place;
                    let body = crate::whereabouts::named_of(place).2;
                    self.placed.marks_at.extend(ray.map(|r| (place.clone(), There::Met(r), body)));
                }
                ui::Placing::At(at, body) => {
                    let place = &self.over.under.place;
                    match at.spot {
                        // (On the world one is on, what is there can be read; of another, nothing is known.)
                        Some(Spot::On { lat, lon, .. }) if at.named().is_some_and(|n| n == named(place.mapped.facts.which)) => {
                            self.placed.marks_at.push_back((place.clone(), There::Way(way_at(place, [lat, lon])), body));
                        }
                        _ => {
                            self.placed.make(at, ("", &body));
                        }
                    }
                }
            }
        }
        moves
    }
}
/// A name as the glass has it.
pub(super) fn said(name: &str) -> Words {
    let mut w = Words::default();
    let _ = w.write_str(name);
    w
}

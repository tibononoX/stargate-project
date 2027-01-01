//! Where one goes and a ship's own list of where to go (`displays::go`): what of it is picked, as the store has it; what is asked by it, put in the store.
use sim::places::{self, Place, V3, between};
use sim::way::{Goal, To, What};

use super::Destined;
use crate::displays::go::{self, Of};
use crate::flown::Flown;
use crate::placed::lat_lon;
use crate::resume::named;

impl Destined {
    /// What the ship's list has picked for it: the row of it, its body among the sky's, or a spot of its own; none, nothing of it is there to go to.
    pub(super) fn picked(&self, f: &Flown, to: &To) -> Option<(Of, Option<go::Spotted>)> {
        let go = &f.hud.displays.go;
        let map = &f.over.light.sky.system.map;
        let body = |name: &str| places::in_map(map, name).map(|i| (Of::Body(i as u32), None));
        match self.way.goal()? {
            Goal::Gate if f.placed.body.is_empty() => Some((Of::Gate, None)),
            // (The gate is on another world of this system: that world first.)
            Goal::Gate => body(""),
            Goal::Ship => None,
            Goal::There if to.place.body.as_deref() != Some(&*f.placed.body) || to.place.spot.is_none() && to.what == What::Spot => body(to.place.body.as_deref()?),
            Goal::There => {
                if to.what == What::Gate {
                    return Some((Of::Gate, None));
                }
                if let What::Mark(id) = to.what
                    && go.marks.iter().any(|m| m.id == id)
                {
                    return Some((Of::Mark(id), None));
                }
                let way = self.at.map(|a| a.at).or(self.spot.map(|s| s.way.map(|v| v * (f.over.radius() + s.high))))?;
                if let What::Sight(_) = to.what {
                    let far = way.iter().map(|v| v * v).sum::<f64>().sqrt();
                    let same = |p: &crate::hud_sights::Place| p.there && between(p.way, way.map(|v| v / far), 1.0) < 1e-7;
                    if let Some(k) = f.hud.modes.places.list.iter().position(same) {
                        return Some((Of::Place(k), None));
                    }
                }
                Some((Of::Spot, Some(go::Spotted { at: way, name: crate::placed::asked::said(&to.name) })))
            }
        }
    }
}

impl Flown {
    /// What the ship's list asked: that gone to, or nothing any more.
    pub(in crate::placed) fn list_goes(&mut self, of: Option<Of>) {
        let place = &self.over.under.place;
        let Some(world) = Place::world(&named(place.mapped.facts.which)) else { return };
        let on = |way: V3| {
            let [lat, lon] = lat_lon(place, way);
            world.clone().on(lat, lon, 0.0)
        };
        let to = match of {
            None => None,
            Some(Of::Gate) => Some(To::new(on([0.0, 1.0, 0.0]), What::Gate, "The Stargate")),
            Some(Of::Mark(id)) => self.placed.marks.get(id).map(|m| To::new(m.place.clone(), What::Mark(id), &m.name)),
            Some(Of::Place(k)) => self.hud.modes.places.list.get(k).map(|p| To::new(on(p.way), What::Sight(crate::whereabouts::standing::kind(p.kind) as u8), p.what)),
            Some(Of::Body(i)) => {
                let body = places::body_in(&self.over.light.sky.system.map, i as usize);
                body.map(|body| To::new(Place { body: Some(body), ..world.clone() }, What::Spot, self.hud.modes.places.name_of(i)))
            }
            Some(Of::Spot | Of::Option(_) | Of::Type(_)) => return,
        };
        self.goes(to);
    }
    /// The ship's list and its glass told what is gone to.
    pub(in crate::placed) fn list_told(&mut self) {
        let picked = self.placed.marks.to.as_ref().and_then(|to| self.placed.going.picked(self, to));
        self.hud.displays.go.goes_to(picked);
    }
}

//! The Tel'tak landed on the left of the gate of the world one is on (the owner, 2026-12-27; docs/TELTAK_PLAN.md, T5; its rules: `sim::teltak`): stood there once the ground
//! there is at hand, anew on each world; what whoever walks meets of it; its hatch and its hold's door sent by the use key; its lamps; drawn as the jumper is
//! (`shipped.rs`), beside it (`Scene::ship_turn`); what the flying jumper and the view of it from outside keep off. It is not flown, nothing of it is heard yet.
use std::sync::Arc;
use web_time::Instant;

use base::jobs::Pool;
use draw::scene::Scene;
use forms::jumper::told::{Look, Parked};
use forms::teltak::moves::stands_lower;
use forms::teltak::solid::{HullSolid, solid_of};
use sim::aboard::lamps::{InCabin, lamps_dim};
use sim::beat::{Asked, USE};
use sim::foot::Solid;
use sim::teltak::{Doors, LAMPS, Part, Stands, in_hatch, in_reach, near_in, room_seen, within};
use world::other_world::Which;

use crate::boarding::{HullMet, Readied};
use crate::card::Card;
use crate::flown::Flown;
use crate::personed::Aboard;
use crate::shipped::{Craft, Shipped};
use crate::walking::EYES;

/// So far round him what of it he may meet is gathered, m; none of it farther than this from its middle.
const NEAR: f64 = 1.2;
const FAR: f64 = 26.0;
/// Room from the start for so many of its boxes near him (2,755 at the most, walked all round it and through it, on its stair).
const MET: usize = 4096;

/// What one walks on in it and bumps into, made from its model: by a thread of the jobs as the run begins.
fn solid_made() -> Arc<HullSolid> {
    Arc::new(solid_of(&Craft::Teltak.made(1)))
}
pub struct Landed {
    ready: Readied<Arc<HullSolid>>,
    solid: Option<Arc<HullSolid>>,
    /// The world it stands on, and where there.
    on: Option<(Which, Stands)>,
    doors: Doors,
    /// What of it is near him, on the chart: filled anew each beat in the room it has.
    solids: Vec<Solid>,
    blocks: Vec<Solid>,
    pub(crate) shipped: Option<Shipped>,
}
impl From<&Pool> for Landed {
    fn from(pool: &Pool) -> Landed {
        Landed {
            ready: Readied::of(pool, solid_made),
            solid: None,
            on: None,
            doors: Doors::default(),
            solids: Vec::with_capacity(MET / 4),
            blocks: Vec::with_capacity(MET),
            shipped: None,
        }
    }
}
impl Landed {
    /// What it is made of for one who walks, its doors and where it stands, on this world: none there, or not made yet.
    pub fn here(&self, which: Which) -> Option<(&Arc<HullSolid>, &Doors, &Stands)> {
        let (on, stands) = self.on.as_ref()?;
        (*on == which).then_some((self.solid.as_ref()?, &self.doors, stands))
    }
    /// What of it is near one whose feet are there, on the chart; none: he is nowhere near.
    pub fn met(&mut self, which: Which, feet: [f64; 3]) -> Option<HullMet<'_>> {
        self.solids.clear();
        self.blocks.clear();
        let Landed { solid, on, doors, solids, blocks, .. } = self;
        let (solid, stands) = (solid.as_ref()?, on.as_ref().filter(|o| o.0 == which).map(|o| &o.1)?);
        if (feet[0] - stands.at[0]).hypot(feet[2] - stands.at[2]) > FAR {
            return None;
        }
        near_in((solids, blocks), solid, doors, stands, feet, NEAR);
        Some(HullMet { solids, blocks, by: (solid, doors, stands) })
    }
    /// Waited for, by whoever waits for all of a world.
    pub fn wait(&mut self) {
        self.ready.wait();
    }
}

impl Flown {
    /// The world one is on, where its gate stands and the chart is its own; none in a viewer.
    fn gate_here(&self) -> Option<Which> {
        self.by_gate().filter(|_| self.posed.is_none()).map(|_| self.over.place().mapped.facts.which)
    }
    /// It where it stands here: what it is made of, its doors, where.
    pub fn landed_here(&self) -> Option<(&Arc<HullSolid>, &Doors, &Stands)> {
        self.landed.here(self.gate_here()?)
    }
    /// A beat of it: stood by the gate one has come to, once the ground there is at hand; its doors on their way, and sent by the use key on foot.
    pub(crate) fn landed_beat(&mut self, a: &Asked, dt: f64) {
        let Some(which) = self.gate_here() else {
            self.over.under.landed = None;
            return;
        };
        if self.landed.solid.is_none() {
            self.landed.solid = self.landed.ready.take();
        }
        if self.landed.on.is_none_or(|o| o.0 != which) {
            let (Some(squares), chart, r) = (self.made.squares(), self.over.under.chart, self.over.radius()) else { return };
            let (under, mut whole) = (&mut self.over.under, true);
            let stands = Stands::on(&mut |x, z| {
                let ground = under.bed(chart.way([x, z], r), squares, f64::INFINITY);
                whole &= ground.is_some();
                ground.unwrap_or(f64::NEG_INFINITY)
            });
            if !whole {
                return;
            }
            (self.landed.on, self.landed.doors) = (Some((which, stands)), Doors::default());
        }
        self.over.under.landed = self.landed.on.map(|(_, s)| [s.at[0], s.at[2]]);
        let met = self.walks && !self.walking.is_aboard() && self.landed.on.is_some_and(|(_, s)| in_hatch(&self.landed.doors, &s, self.feet_by()));
        self.landed.doors.beat(dt, met);
        if a.does & USE != 0
            && let Some(part) = self.landed_used()
        {
            self.landed.doors.used(part);
        }
    }
    /// What of it the use key acts on now: on foot, within one's reach, in the middle of one's view.
    pub(crate) fn landed_used(&self) -> Option<Part> {
        let free = self.walks && !self.seated && !self.walking.is_aboard() && !self.trip.going() && self.boarding.as_ref().is_none_or(|b| b.sitting.is_none());
        let (solid, doors, stands) = self.landed_here().filter(|_| free)?;
        in_reach(solid, doors, stands, self.looks())
    }
    /// Whether his feet are in its rooms.
    pub(crate) fn within_landed(&self) -> bool {
        let feet = self.feet_by();
        !self.walking.is_aboard() && self.landed_here().is_some_and(|(_, doors, stands)| within(doors, stands, feet))
    }
    /// What he is in, for his light.
    pub(crate) fn aboard_what(&self) -> Aboard {
        if self.walking.is_aboard() {
            Aboard::Jumper
        } else if self.within_landed() {
            Aboard::Teltak
        } else {
            Aboard::None
        }
    }
    /// What the use key would do to it, as the key hints say it.
    pub fn landed_says(&self) -> Option<&'static str> {
        self.landed_used().map(|part| self.landed.doors.says(part))
    }
    /// What of it he meets, his eye where it is.
    pub(crate) fn feet_by(&self) -> [f64; 3] {
        let [x, y, z] = self.eye_there();
        self.walking.feet().unwrap_or([x, y - EYES, z])
    }
    /// Its rooms as one the eye is in, by its lamps as they are: the eye metered by them as much as it sees of it, as in the jumper's cabin.
    pub(crate) fn landed_seen(&self) -> Option<InCabin> {
        let (_, doors, stands) = self.landed_here()?;
        room_seen(doors, stands, LAMPS * lamps_dim(self.outside(), false), self.eye_there())
    }
    /// Drawn this frame where it stands, beside the jumper; nothing of it left of the last where it does not.
    pub(crate) fn landed_drawn(&mut self, by: (&Card, &Pool), scene: &mut Scene, focal: f64) -> Result<(), String> {
        // (Taken out while it is drawn, the rest of the world read meanwhile.)
        let (mut shipped, from) = (self.landed.shipped.take(), Instant::now());
        let drawn = self.landed_shown(&mut shipped, by, scene, focal);
        self.landed.shipped = shipped;
        self.parts.push((&"the Tel'tak", from, from.elapsed()));
        drawn
    }
    fn landed_shown(&self, shipped: &mut Option<Shipped>, by: (&Card, &Pool), scene: &mut Scene, focal: f64) -> Result<(), String> {
        let stands = self.gate_here().filter(|_| self.jumper_yet()).and_then(|which| self.landed.on.filter(|o| o.0 == which));
        scene.ship_turn();
        let drawn = match stands {
            Some((_, stands)) => {
                let low = stands_lower();
                let parked = Parked { at: [stands.at[0], stands.at[1] + low, stands.at[2]], turn: [-1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, -1.0] };
                let (([hatch, door], slid), power) = ((self.landed.doors.open(), self.landed.doors.slid()), LAMPS * lamps_dim(self.outside(), false));
                let look = Look { lift: -low, power: [power; 2], panels: None, dials: None, drive: 0.0, turn: hatch, pods: 0.0, door: hatch, head: 0.0, weapons: door, slid };
                let shipped = shipped.get_or_insert_with(Shipped::default);
                shipped.shows(Craft::Teltak);
                scene.ship_has_him(self.within_landed());
                let (f, map) = (&self.moment.frame, self.over.suns.cast());
                let (sun, eye) = ([f.u_sunTo.x, f.u_sunTo.y, f.u_sunTo.z].map(f64::from), self.eye_seen(scene, focal));
                // (Drawn into the view only where the eye sees it, as the jumper.)
                let seen = self.sight.shows(parked.at, Craft::Teltak.reach()).then_some(&eye);
                shipped.beat((by.0, by.1, self.whole), scene, (&parked, &look), sun, &self.land_lit(), map.as_ref().map(|(k, see)| (*k, see)), seen)
            }
            None => {
                scene.ship_begun();
                Ok(())
            }
        };
        scene.ship_turn();
        drawn
    }
}

#[cfg(test)]
mod tests {
    /// No tree nor stone is where it lands.
    #[test]
    fn its_place_is_kept_clear() {
        assert_eq!(world::woods::TELTAK.0, sim::teltak::SPOT);
    }
}

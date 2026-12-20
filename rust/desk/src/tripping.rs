//! From world to world through the gate: the world its open wormhole leads to is made ahead, unseen, as a ship's is (`switching.rs`); one on
//! foot who steps into its event horizon (`sim::passing`) is, once that world is ready, before the gate there, as far aside as one went in,
//! stepping out of it by oneself. The gates' machine goes with one: the gate there is the same wormhole's other end.
use base::jobs::Pool;
use draw::scene::Scene;
use rules::gate::{GateEvent, Outcome};
use sim::passing::{STEPS_OUT, aside, steps_in, steps_out};
use world::moment::At;
use world::worlds::Which;

use crate::ahead::{Making, WorldId};
use crate::card::Card;
use crate::flown::Flown;
use crate::gated::Gated;

/// The one made ahead, among those `Making` holds.
const ID: u32 = 0;

/// Gone in: how far aside; the planet there, in the machine's book.
struct Going {
    aside: f64,
    planet: u32,
}
#[derive(Default)]
pub struct Trip {
    /// The world the open gate leads to: its seed, and it, being made.
    aimed: Option<(u32, WorldId)>,
    ahead: Making,
    /// How far before the gate one was at the last frame, m.
    before: Option<f64>,
    going: Option<Going>,
    /// Coming out of the gate there: stepping out by oneself, since so long, s.
    comes: Option<f64>,
    /// How many trips were made.
    pub gone: u32,
}
impl Trip {
    /// Whether one is between two gates: nothing of one's own moves then.
    pub fn going(&self) -> bool {
        self.going.is_some()
    }
    /// Whether one still steps out of the gate by oneself, `s` seconds on: `out`, how far before it; `asks`: whether the player asks to go
    /// anywhere.
    pub fn steps_out(&mut self, out: f64, s: f64, asks: bool) -> bool {
        let Some(since) = self.comes.as_mut() else { return false };
        *since += s;
        if !steps_out(out, *since, asks) {
            self.comes = None;
        }
        self.comes.is_some()
    }
}

impl Flown {
    /// Where one is from the gate, in its own frame (to its side, before it, m): none away from its land.
    pub(crate) fn by_gate(&self) -> Option<[f64; 2]> {
        let chart = &self.over.under.chart;
        (self.over.place().mapped.facts.which == Which::gate(self.over.place().mapped.facts.which.seed) && chart.at_gate).then(|| chart.flat(self.at.up, self.over.radius()))
    }
    /// A beat of the trips: the world the open gate leads to made ahead; one who steps in taken there once it is ready.
    pub(crate) fn trip(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        let here = self.over.place().mapped.facts.which.seed;
        let leads = self.gated.as_ref().and_then(|g| g.dialled.as_ref()).and_then(|d| d.leads()).filter(|l| l.seed != here);
        let t = &mut self.trip;
        if t.going.is_none() && t.aimed.map(|a| a.0) != leads.map(|l| l.seed) {
            if let Some((_, world)) = t.aimed.take() {
                self.made.let_go(world);
                t.ahead.let_go(ID);
            }
            t.aimed = leads.and_then(|l| Some((l.seed, self.made.ahead(Which::gate(l.seed), pool)?)));
        }
        let Some((seed, world)) = t.aimed else { return Ok(()) };
        if let Some(place) = self.made.placed(world) {
            t.ahead.ask(ID, world, place, pool);
        }
        t.ahead.beat(card, pool, (scene.size(), self.screen), &self.trust)?;
        // Stepped in: on foot, into a wormhole that takes one.
        let at = self.by_gate().filter(|_| self.walks && !self.seated);
        let before = std::mem::replace(&mut self.trip.before, at.map(|a| a[1]));
        if let (None, Some([x, z]), Some(before), Some(l)) = (&self.trip.going, at, before, leads.filter(|l| l.ready))
            && steps_in(x, before, z, 1.0)
        {
            // (The gates' machine says what comes of it: a wormhole goes one way. Not yet: what it is to go in by the wrong end.)
            let now = self.when.time;
            let came = self.gated.as_mut().and_then(|g| g.dialled.as_mut()).map(|d| d.machine.act(&GateEvent::EnterWormhole { planet_id: d.here, behind: false, vortex: false }, now));
            if came == Some(Outcome::Travel { from: l.from, to: l.planet }) {
                self.trip.going = Some(Going { aside: aside(x), planet: l.planet });
                println!("into the gate, for the world of seed {seed}");
            }
        }
        // There: only once it is ready.
        let Some(going) = self.trip.going.as_ref().filter(|_| self.trip.ahead.has(ID)) else { return Ok(()) };
        let (aside, planet) = (going.aside, going.planet);
        let Some(ahead) = self.trip.ahead.take(ID) else { return Ok(()) };
        let old = self.gated.take();
        self.over_to(card, pool, scene, ahead, None)?;
        let mut gated = Gated::of_seed(seed);
        if let (Some(g), Some(d)) = (gated.as_mut(), old.and_then(|o| o.dialled)) {
            g.dialled = Some(d.there(planet));
        }
        self.gated = gated;
        // (Half in its event horizon, as far to one's right as one went in, one's back to it.)
        self.at = At::on_chart(&Default::default(), [-aside, STEPS_OUT.from], self.at.y, core::f64::consts::PI, 0.0, self.over.radius());
        self.walks = true;
        self.trip = Trip { comes: Some(0.0), gone: self.trip.gone + 1, ..Default::default() };
        Ok(())
    }
}

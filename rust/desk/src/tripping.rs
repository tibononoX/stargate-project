//! From world to world through the gate: the world its open wormhole leads to is made ahead, unseen, as a ship's is (`switching.rs`); one on
//! foot who steps into its event horizon (`sim::passing`) is, once that world is ready, before the gate there, as far aside as one went in,
//! stepping out of it by oneself. The gates' machine goes with one: the gate there is the same wormhole's other end.
use std::time::{Duration, Instant};

use base::jobs::Pool;
use draw::scene::Scene;
use rules::gate::{GateEvent, Outcome};
use sim::passing::{STEPS_OUT, aside, steps_in, steps_out};
use world::worlds::Which;

use crate::ahead::{Making, WorldId};
use crate::card::Card;
use crate::flown::Flown;
use crate::gated::Gated;
use crate::tunnelled::{Shows, Tunnelled};

/// The one made ahead, among those `Making` holds.
const ID: u32 = 0;

/// Gone in: how far aside; the planet there, in the machine's book; the tunnel seen meanwhile (none: no way was found between the two).
struct Going {
    aside: f64,
    planet: u32,
    tunnel: Option<Tunnelled>,
    /// When one stepped in; the world there, once it is gone over to, unseen.
    began: Instant,
    there: Option<There>,
}
/// Over the world there, under the tunnel: since when; how many beats in a row nothing it shows was waited for; how long till all of it was in; what was
/// waited for, how long.
struct There {
    since: Instant,
    quiet: u32,
    all: Option<Duration>,
    load: crate::loading::Load,
}
/// All that the world there shows is in once nothing has been waited for in so many beats; or, whatever still waits, after so long.
const QUIET: u32 = 12;
const LONGEST: Duration = Duration::from_secs(60);
impl Going {
    /// How long the ride took, and what for: the log's line.
    fn told(&self) -> String {
        let (whole, there) = (self.began.elapsed().as_secs_f64(), self.there.as_ref());
        let made = there.map_or(0.0, |t| (t.since - self.began).as_secs_f64());
        let all = there.and_then(|t| t.all).map_or(0.0, |a| a.as_secs_f64());
        format!("out of the gate after {whole:.1} s: its world made {made:.1} s after one stepped in, all it shows in {all:.1} s later")
    }
}
#[derive(Default)]
pub struct Trip {
    /// The world the open gate leads to: its seed, and it, being made.
    aimed: Option<(u32, WorldId)>,
    ahead: Making,
    /// How far before the gate one was at the last frame, m.
    pub(crate) before: Option<f64>,
    going: Option<Going>,
    /// Coming out of the gate there: stepping out by oneself, since so long, s.
    comes: Option<f64>,
    /// The white of a trip's end, going from over the world there.
    fades: Option<Tunnelled>,
    /// The world there held back by whoever tries the ride (a test): never all in till let go of.
    pub holds: bool,
    /// How many trips were made.
    pub gone: u32,
}
impl Trip {
    /// Whether one is between two gates: nothing of one's own moves then.
    pub fn going(&self) -> bool {
        self.going.is_some()
    }
    /// Whether one is over the world there already, unseen, the tunnel still all one sees.
    pub fn there(&self) -> bool {
        self.going.as_ref().is_some_and(|g| g.there.is_some())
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
    /// The white of the last trip's end, less and less of it over the world there, till none is left.
    fn whitens(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        let Some(t) = &mut self.trip.fades else { return Ok(()) };
        let white = match t.beat(card, scene, self.when.since)? {
            Shows::White(w) => Some(w),
            Shows::Tunnel => Some(1.0),
            Shows::Over => None,
        };
        scene.trip_white((&card.device, &card.queue), white)?;
        if white.is_none() {
            self.trip.fades = None;
        }
        Ok(())
    }
    /// A beat of the trips: the world the open gate leads to made ahead; one who steps in taken there once it is ready.
    pub(crate) fn trip(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        // (Whatever the gate here leads to: the one come out of leads nowhere.)
        self.whitens(card, scene)?;
        // (Over the world there already, under the tunnel: nothing to dial, to step into or to make.)
        if self.trip.there() {
            return self.rides(card, pool, scene);
        }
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
        let at = self.by_gate().filter(|_| self.walks && !self.seated);
        let before = std::mem::replace(&mut self.trip.before, at.map(|a| a[1]));
        let Some((seed, world)) = self.trip.aimed else { return self.ends(at, before) };
        if let Some(place) = self.made.placed(world) {
            let detail = self.detail();
            self.trip.ahead.ask((ID, world), place, (detail, base::jobs::Need::UnderTheFeet), pool);
        }
        self.trip.ahead.beat(card, pool, (scene.size(), self.screen), &self.trust)?;
        if let Some(a) = self.trip.ahead.get_mut(ID) {
            a.grow(pool);
        }
        // (Its land made whole aside as soon as it is made, as a ship's is: some 400 MB of the card's, or the tunnel stood still for them.)
        if let Some(a) = self.trip.ahead.ready(ID)
            && let Some((began, took)) = a.whole(card, pool)?
        {
            self.parts.push((&crate::ahead::WHOLE, began, took));
        }
        // Stepped in: on foot, into a wormhole that takes one.
        if let (None, Some([x, z]), Some(before), Some(l)) = (&self.trip.going, at, before, leads.filter(|l| l.ready))
            && steps_in(x, before, z, 1.0)
        {
            // (The gates' machine says what comes of it.)
            let now = self.when.time;
            self.touch(x);
            let came = self.gated.as_mut().and_then(|g| g.dialled.as_mut()).map(|d| d.machine.act(&GateEvent::EnterWormhole { planet_id: d.here, behind: false, vortex: false }, now));
            if came == Some(Outcome::Travel { from: l.from, to: l.planet }) {
                let mut tunnel = Tunnelled::between(here, seed);
                if let Some(t) = &mut tunnel {
                    t.begin(card, scene)?;
                }
                self.trip.going = Some(Going { aside: aside(x), planet: l.planet, tunnel, began: Instant::now(), there: None });
                println!("into the gate, for the world of seed {seed}");
            }
        }
        self.ends(at, before)?;
        self.rides(card, pool, scene)
    }
    /// A beat of the ride: the world there gone over to as soon as it is made, unseen, the tunnel drawn on over it; all that it shows then made round one, a
    /// little of it a beat, as in play; only once nothing of it is waited for does the tunnel's end come, and out of its white, that world (9c, v: the owner,
    /// "it should be able to stretch seamlessly as long as the loading isn't ready").
    fn rides(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        let Some(going) = &self.trip.going else { return Ok(()) };
        if going.there.is_none()
            && self.trip.ahead.get(ID).is_some_and(|a| a.whole)
            && let Some(ahead) = self.trip.ahead.take(ID)
        {
            self.arrives(card, pool, scene, ahead)?;
        }
        let (waits, holds) = (self.waited(), self.trip.holds);
        let Some(going) = &mut self.trip.going else { return Ok(()) };
        if let Some(there) = &mut going.there {
            waits.iter().filter(|w| w.0).for_each(|w| there.load.waits(w.1));
            there.quiet = if holds || waits.iter().any(|w| w.0) { 0 } else { there.quiet + 1 };
            if there.all.is_none() && (there.quiet >= QUIET || (there.since.elapsed() > LONGEST && !holds)) {
                there.all = Some(there.since.elapsed());
            }
        }
        let all = going.there.as_ref().is_some_and(|t| t.all.is_some());
        if let Some(t) = &mut going.tunnel {
            if all {
                t.ready();
            }
            if t.beat(card, scene, self.when.since)? == Shows::Tunnel {
                return Ok(());
            }
        }
        // (With no tunnel to hide it, as soon as it is there.)
        let Some(going) = self.trip.going.take_if(|g| g.there.is_some()) else { return Ok(()) };
        println!("{}", going.told());
        scene.trip_covers(false);
        scene.trip_white((&card.device, &card.queue), going.tunnel.as_ref().map(|_| 1.0))?;
        self.trip = Trip { comes: Some(0.0), gone: self.trip.gone + 1, fades: going.tunnel, ..Default::default() };
        Ok(())
    }
    /// Over to the world there, under the tunnel: one before its gate, half in its event horizon, as far to one's right as one went in, one's back to it.
    fn arrives(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, ahead: crate::ahead::Ahead) -> Result<(), String> {
        let Some((aside, planet)) = self.trip.going.as_ref().map(|g| (g.aside, g.planet)) else { return Ok(()) };
        let old = self.gated.take();
        self.over_to(card, pool, scene, ahead, None)?;
        let mut gated = Gated::of_seed(self.over.place().mapped.facts.which.seed);
        if let (Some(g), Some(d)) = (gated.as_mut(), old.and_then(|o| o.dialled)) {
            g.dialled = Some(d.there(planet));
        }
        self.gated = gated;
        self.put_by_gate([-aside, STEPS_OUT.from], core::f64::consts::PI);
        self.walks = true;
        (self.trip.aimed, self.trip.before) = (None, None);
        if let Some(g) = &mut self.trip.going {
            g.there = Some(There { since: Instant::now(), quiet: 0, all: None, load: Default::default() });
        }
        Ok(())
    }
}

//! From world to world through the gate: the world its open wormhole leads to is made ahead, unseen, as a ship's is (`switching.rs`); one on
//! foot who goes far enough into the place behind its event horizon (`crossing.rs`, `sim::passing`) is, once that world is ready, in that place behind the
//! gate there, as far aside as one went in, walking out of it by oneself. The gates' machine goes with one: the gate there is the same wormhole's other end.
//! A ship flown into it is taken once its tail is through (`sim::flown_through`, `watered.rs`), by the same ride, whoever is aboard with it, and comes out of the water there nose first, flying on.
use std::time::Duration;

use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use rules::gate::{GateEvent, Outcome};
use sim::flown_through;
use sim::passing::{STEPS_OUT, aside, close_by, steps_out, takes};
use web_time::Instant;
use world::worlds::Which;

use crate::ahead::{Making, WorldId};
use crate::card::Card;
use crate::flown::Flown;
use crate::gated::Gated;
use crate::tunnelled::{Shows, Tunnelled};
use crate::watered::ByGate;

/// The one made ahead, among those `Making` holds.
const ID: u32 = 0;

/// Gone in: how far aside; the planet there, in the machine's book; the tunnel seen meanwhile.
struct Going {
    aside: f64,
    planet: u32,
    tunnel: Tunnelled,
    /// When one stepped in; when what a long ride waits for was last told; the world there, once it is gone over to, unseen.
    began: Instant,
    said: Instant,
    there: Option<There>,
    /// Whether what it waits for is made by jobs that fall.
    hung: crate::fallen::Hung,
    /// The ship one flew in, as it was then, and how high the middle of the ring there was.
    ship: Option<ByGate>,
}
/// Over the world there, under the tunnel: since when, how many beats ago; how many beats in a row nothing it shows was waited for; how long till all of it was in; what was
/// waited for, how long.
struct There {
    since: Instant,
    beats: u32,
    quiet: u32,
    all: Option<Duration>,
    load: crate::loading::Load,
}
/// All that the world there shows is in once nothing has been waited for in so many beats, as a loading screen's (`opening.rs`); never before,
/// however long it takes (the owner, 2026-12-23: "only allow the animation to end with the end of tunnel flash when the game is sure the destination
/// world has fully loaded"): what a long ride waits for is told every so often.
const QUIET: u32 = 30;
/// Over to that world, what its scene makes in one go is made a part at a time, one every so many beats, each half a dozen pictures' time: no white hides
/// it since 2026-12-25, and all at once the lines one is drawn out into stood still for half a second.
const APART: u32 = 5;
/// The parts, in order: its land and its gate; the jumper; its trees; what lies among them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum Part {
    Land,
    Jumper,
    Trees,
    All,
}
fn part_of(beats: u32) -> Part {
    [Part::Land, Part::Jumper, Part::Trees].get((beats.max(1) - 1) as usize / APART as usize).copied().unwrap_or(Part::All)
}
/// Whether the beat before was one of those long ones.
fn after_long(beats: u32) -> bool {
    beats >= 2 && (beats - 2).is_multiple_of(APART) && beats <= 2 + 3 * APART
}
const SAYS: Duration = Duration::from_secs(10);
/// Two parts of a beat, timed.
const TUNNEL: &str = "the trip: its tunnel begun";
const OVER: &str = "the trip: over to the world there";
impl Going {
    /// How long the ride took, of that its world to be made, then all it shows, s.
    fn took(&self) -> [f64; 3] {
        let there = self.there.as_ref();
        let made = there.map_or(0.0, |t| (t.since - self.began).as_secs_f64());
        [self.began.elapsed().as_secs_f64(), made, there.and_then(|t| t.all).map_or(0.0, |a| a.as_secs_f64())]
    }
    /// The same, and what for: the log's line.
    fn told(&self) -> String {
        let [whole, made, all] = self.took();
        format!("out of the gate after {whole:.1} s: its world made {made:.1} s after one stepped in, all it shows in {all:.1} s later")
    }
}
#[derive(Default)]
pub struct Trip {
    /// The world the open gate leads to: its seed, and it, being made.
    aimed: Option<(u32, WorldId)>,
    pub(crate) ahead: Making,
    /// The tunnel to it, worked out meanwhile.
    tunnel: Option<Asked<Tunnelled>>,
    /// The gate there, worked out and put on the card meanwhile (`gate_ahead.rs`).
    gate: Option<Asked<Option<Gated>>>,
    /// How far before the gate one was at the last frame, m.
    pub(crate) before: Option<f64>,
    /// How far before it the first end of the ship one is in was (`flown_through::ends`), m.
    flew: Option<f64>,
    going: Option<Going>,
    /// Coming out of the gate there: stepping out by oneself, since so long, s.
    comes: Option<f64>,
    /// The white of a trip's end, going from over the world there.
    fades: Option<Tunnelled>,
    /// The world there held back by whoever tries the ride (a test): never all in till let go of.
    pub holds: bool,
    /// How many trips were made.
    pub gone: u32,
    /// The last of them: how long the ride took, of that its world to be made, then all it shows, s.
    pub rode: Option<[f64; 3]>,
}
impl Trip {
    /// Whether one is between two gates: nothing of one's own moves then.
    pub fn going(&self) -> bool {
        self.going.is_some()
    }
    /// Whether the wormhole is all one sees, the world left still the one drawn under it.
    pub(crate) fn hides(&self) -> bool {
        self.going.as_ref().is_some_and(|g| g.there.is_none() && g.tunnel.shown())
    }
    /// Whether one went in aboard a ship, which goes with one.
    pub(crate) fn flown(&self) -> bool {
        self.going.as_ref().is_some_and(|g| g.ship.is_some())
    }
    /// Whether the wormhole is all one sees, from the step into it to the end of its flash: nothing is shown over it nor taken from the player then, but
    /// Esc's menu and its pages (`ui::Here::tunnel`).
    pub fn covers(&self) -> bool {
        self.going.is_some() || self.fades.is_some()
    }
    /// The tunnel one is in, or whose white is still over the world there: what is heard of it.
    pub fn ridden(&self) -> Option<&Tunnelled> {
        self.going.as_ref().map(|g| &g.tunnel).or(self.fades.as_ref())
    }
    /// The card lost: the world there made ready on it, to be made ready again on the next.
    pub(crate) fn lost(&mut self) {
        self.ahead.let_go(ID);
        self.gate = None;
    }
    /// For the developer's panel: how long since one stepped into the wormhole, s, and since the world there is, unseen.
    pub fn told(&self) -> Option<(f64, Option<f64>)> {
        self.going.as_ref().map(|g| (g.began.elapsed().as_secs_f64(), g.there.as_ref().map(|t| t.since.elapsed().as_secs_f64())))
    }
    /// Whether one is over the world there already, unseen, the tunnel still all one sees.
    pub fn there(&self) -> bool {
        self.going.as_ref().is_some_and(|g| g.there.is_some())
    }
    /// Whether one still steps out of the gate by oneself, `s` seconds on: `out`, how far before it.
    pub fn steps_out(&mut self, out: f64, s: f64) -> bool {
        let Some(since) = self.comes.as_mut() else { return false };
        *since += s;
        if !steps_out(out, *since) {
            self.comes = None;
        }
        self.comes.is_some()
    }
    /// Whether one is coming out of it by oneself.
    pub(crate) fn comes_out(&self) -> bool {
        self.comes.is_some()
    }
    /// One is put elsewhere, or no longer on foot: stepping out by oneself is over.
    pub(crate) fn stands(&mut self) {
        self.comes = None;
    }
}

impl Flown {
    /// Where one is from the gate, in its own frame (to its side, before it, m): none away from its land.
    pub(crate) fn by_gate(&self) -> Option<[f64; 2]> {
        let chart = &self.over.under.chart;
        (self.over.place().mapped.facts.which == Which::gate(self.over.place().mapped.facts.which.seed) && chart.at_gate).then(|| chart.flat(self.at.up, self.over.radius()))
    }
    /// How much of the world gone over to is drawn yet, under the tunnel: all of it but for the first beats there.
    fn drawn_yet(&self) -> Part {
        self.trip.going.as_ref().and_then(|g| g.there.as_ref()).map_or(Part::All, |t| part_of(t.beats))
    }
    /// Whether its jumper is; whether its woods are, and then whether its trees alone.
    pub(crate) fn jumper_yet(&self) -> bool {
        self.drawn_yet() >= Part::Jumper
    }
    pub(crate) fn trees_yet(&self) -> Option<bool> {
        let yet = self.drawn_yet();
        (yet >= Part::Trees).then_some(yet == Part::Trees)
    }
    /// The same, for whoever tries it from outside.
    pub fn by_the_gate(&self) -> Option<[f64; 2]> {
        self.by_gate()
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
    /// Given up wherever it is, as if one had never stepped in, the world made ahead for it let go (a list's pictures: `views.rs`).
    pub(crate) fn no_trip(&mut self, scene: &mut Scene) {
        if self.trip.covers() {
            scene.trip_covers(false);
        }
        if self.trip.going() {
            self.ringed.lost();
        }
        if let Some((_, world)) = std::mem::take(&mut self.trip).aimed {
            self.made.let_go(world);
        }
    }
    /// Out of the gate, and done stepping away from it: it shuts behind one by and by, once one is not close to it (`Dialled::shuts_behind`).
    fn shuts_behind(&mut self) {
        if self.trip.covers() || self.trip.comes.is_some() {
            return;
        }
        // (In the place behind its water too, further in than that.)
        let close = self.crossing.within || self.crossing.aboard || self.by_gate().is_some_and(|[x, z]| close_by(x, z, self.at.y));
        let now = self.when.played;
        if let Some(d) = self.gated.as_mut().and_then(|g| g.dialled.as_mut()) {
            d.shuts_behind(close, now);
        }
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
            t.tunnel = t.aimed.map(|(there, _)| pool.ask(Need::UnderTheFeet, move |_| Tunnelled::worked_out(here, there)));
            t.gate = t.aimed.map(|(there, _)| crate::gate_ahead::made(card, pool, there, None));
        }
        let at = self.by_gate().filter(|_| self.walks && !self.seated);
        let before = std::mem::replace(&mut self.trip.before, at.map(|a| a[1]));
        self.crosses(at, before, leads.is_some_and(|l| l.ready));
        let ship = self.ship_by_gate();
        let flew = std::mem::replace(&mut self.trip.flew, ship.map(|(b, _)| flown_through::ends(&b)[0]));
        let through = self.wets(ship, flew, leads.is_some_and(|l| l.ready));
        self.shuts_behind();
        let Some((_, world)) = self.trip.aimed else { return self.ends(at, before) };
        // (On a small card, once nothing of the world one leaves is seen: the two are never whole on it at once.)
        if let Some(place) = self.made.placed(world).filter(|_| !self.small || self.trip.hides()) {
            let detail = self.detail();
            self.trip.ahead.ask((ID, world), place, (detail, base::jobs::Need::UnderTheFeet), pool);
        }
        self.crossing.leads_on(at);
        self.trip.ahead.beat(card, pool, (scene.size(), self.screen), &scene.trust, scene)?;
        if let Some(a) = self.trip.ahead.get_mut(ID) {
            a.grow(pool);
        }
        // (Its land made whole aside as soon as it is made, as a ship's is: some 400 MB of the card's, or the tunnel stood still for them.)
        if let Some(a) = self.trip.ahead.ready(ID)
            && let Some((began, took)) = a.whole(card, pool, scene)?
        {
            self.parts.push((&crate::ahead::WHOLE, began, took));
        }
        // (And the pages of its land seen from afar: else made in the first frame over it.)
        if let Some(a) = self.trip.ahead.ready(ID) {
            a.wants_whole = true;
            a.far_land(card, pool)?;
            a.jumper(card)?;
        }
        // Far enough in: the wormhole takes one.
        if let (None, Some([x, z]), true, Some(l)) = (&self.trip.going, at, self.crossing.within, leads.filter(|l| l.ready))
            && takes(self.eye_before().unwrap_or(z), z)
            && !self.goes_in((card, &mut *scene, pool.fell()), (here, [l.from, l.planet, l.seed]), aside(x), None)?
        {
            // (It does not: out of it again.)
            self.crossing.within = false;
            self.put_by_gate([x, STEPS_OUT.stops], core::f64::consts::PI);
            self.trip.before = None;
        }
        // All of the ship through the water.
        if let (None, Some(ship), true, Some(l)) = (&self.trip.going, ship, through, leads.filter(|l| l.ready)) {
            self.goes_in((card, &mut *scene, pool.fell()), (here, [l.from, l.planet, l.seed]), 0.0, Some(ship))?;
        }
        self.ends(at, before)?;
        self.rides(card, pool, scene)
    }
    /// One goes into the wormhole, `aside` of its middle on foot, or aboard that ship: whether it takes one, as the gates' machine says.
    fn goes_in(&mut self, (card, scene, fell): (&Card, &mut Scene, usize), (here, [from, planet, seed]): (u32, [u32; 3]), aside: f64, ship: Option<ByGate>) -> Result<bool, String> {
        let now = self.when.played;
        let came = self.gated.as_mut().and_then(|g| g.dialled.as_mut()).map(|d| d.machine.act(&GateEvent::EnterWormhole { planet_id: d.here, behind: false, vortex: false }, now));
        if came != Some(Outcome::Travel { from, to: planet }) {
            return Ok(false);
        }
        let now = Instant::now();
        let mut tunnel = match self.trip.tunnel.take().map(|mut t| t.take()) {
            Some(State::Done(t)) => t,
            _ => Tunnelled::worked_out(here, seed),
        };
        tunnel.begin(card, scene)?;
        self.parts.push((&TUNNEL, now, now.elapsed()));
        self.trip.going = Some(Going { aside, planet, tunnel, began: now, said: now, there: None, hung: fell.into(), ship });
        let by = self.ship.as_ref().filter(|_| ship.is_some()).map_or(String::new(), |p| format!(", aboard {}", p.id));
        println!("into the gate, for the world of seed {seed}{by}");
        Ok(true)
    }
    /// A beat of the ride: the world there gone over to as soon as it is made, unseen, the tunnel drawn on over it; all that it shows then made round one, a
    /// little of it a beat, as in play; only once nothing of it is waited for does the tunnel's end come, and out of its white, that world (9c, v: the owner,
    /// "it should be able to stretch seamlessly as long as the loading isn't ready").
    fn rides(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        let Some(going) = &self.trip.going else { return Ok(()) };
        // (What the near ground's rings there are kept in, made in the first frame over it else; not on a card short of memory, that has two worlds now.)
        if going.there.is_none() && !self.others.ahead.thrift && !self.small {
            self.ringed.ahead(card, pool, 0.0);
        }
        // (Behind the white of the first frame of it: what is left to do at once is done unseen.)
        if going.there.is_none()
            && going.tunnel.shown()
            && self.trip.ahead.get(ID).is_some_and(|a| a.laid())
            && let Some(ahead) = self.trip.ahead.take(ID)
        {
            let from = Instant::now();
            self.arrives(card, pool, scene, ahead)?;
            self.parts.push((&OVER, from, from.elapsed()));
        }
        // (What a loading screen waits for, and the grounds of the moons and planets in that world's sky.)
        let (waits, sky, holds) = (crate::opening::held(self.waited(), self.opening.far_after), self.others.grounds_owed, self.trip.holds);
        let Some(going) = &mut self.trip.going else { return Ok(()) };
        let hung = going.hung.is(pool.fell(), Instant::now());
        // (There is no such world to come out on: back out of the gate one went into, which may be tried again.)
        if going.there.is_none() && (hung || self.trip.aimed.is_some_and(|(_, w)| self.made.fell(w))) {
            println!("back out of the gate one went into: the world it leads to cannot be made, its job having fallen");
            let (aside, on_foot) = (going.aside, going.ship.is_none());
            self.no_trip(scene);
            self.crossing.within = false;
            if on_foot {
                self.put_by_gate([aside, STEPS_OUT.stops], core::f64::consts::PI);
            }
            return Ok(());
        }
        let waits = || waits.iter().filter(|w| w.0).map(|w| w.1).chain(sky.then_some("the grounds of its sky's worlds"));
        let Some(going) = &mut self.trip.going else { return Ok(()) };
        if let Some(there) = &mut going.there {
            waits().for_each(|w| there.load.waits(w));
            // (What its jobs fall at never comes: out on that world without it.)
            there.quiet = if holds || !hung && waits().next().is_some() { 0 } else { there.quiet + 1 };
            if there.all.is_none() && there.quiet >= QUIET {
                there.all = Some(there.since.elapsed());
                if hung {
                    println!("out of the wormhole without all of that world, its jobs having fallen: {}", waits().collect::<Vec<_>>().join("; "));
                }
            }
        }
        let all = going.there.as_ref().is_some_and(|t| t.all.is_some());
        if !all && going.said.elapsed() > SAYS {
            going.said = Instant::now();
            let what = if going.there.is_some() { waits().collect::<Vec<_>>().join("; ") } else { "that world, being made".into() };
            println!("still in the wormhole after {:.0} s: {what}", going.began.elapsed().as_secs_f64());
        }
        if all {
            going.tunnel.ready();
        }
        // (The frame after one that made much is told as a long one: the tunnel goes on from where it was, none of it skipped.)
        let long = going.there.as_mut().is_some_and(|t| {
            t.beats += 1;
            after_long(t.beats)
        });
        let since = if long { self.when.since.min(1.0 / 60.0) } else { self.when.since };
        if going.tunnel.beat(card, scene, since)? == Shows::Tunnel {
            // (Said each time: a card lost meanwhile has another scene.)
            scene.trip_covers(true);
            return Ok(());
        }
        let Some(going) = self.trip.going.take_if(|g| g.there.is_some()) else { return Ok(()) };
        println!("{}{}", going.told(), self.forest.afield.later());
        scene.trip_covers(false);
        scene.trip_white((&card.device, &card.queue), Some(1.0))?;
        self.trip = Trip { comes: going.ship.is_none().then_some(0.0), gone: self.trip.gone + 1, rode: Some(going.took()), fades: Some(going.tunnel), ..Default::default() };
        Ok(())
    }
    /// Over to the world there, under the tunnel: one in the place behind its gate's water, as far to one's right as one went in, facing out of it.
    fn arrives(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, ahead: crate::ahead::Ahead) -> Result<(), String> {
        let Some((aside, planet, ship)) = self.trip.going.as_ref().map(|g| (g.aside, g.planet, g.ship)) else { return Ok(()) };
        let looked = self.at;
        // (Seen as one saw oneself on the way in: one's own eyes, or from behind.)
        let (old, view) = (self.gated.take(), self.walking.view);
        let gate = self.trip.gate.take().map(|mut g| g.take());
        self.over_to(card, pool, scene, ahead, None)?;
        let mut gated = match gate {
            Some(State::Done(g)) => g,
            _ => Gated::of_seed(self.over.place().mapped.facts.which.seed),
        };
        if let (Some(g), Some(d)) = (gated.as_mut(), old.and_then(|o| o.dialled)) {
            g.dialled = Some(d.there(planet));
        }
        self.gated = gated;
        if let Some((b, centre)) = ship {
            self.flown_out(&b, centre, &looked);
        } else {
            self.put_by_gate([-aside, STEPS_OUT.from], core::f64::consts::PI);
            self.crossing.arrives();
        }
        self.walking.view = view;
        self.walks = true;
        (self.trip.aimed, self.trip.before) = (None, None);
        if let Some(g) = &mut self.trip.going {
            g.there = Some(There { since: Instant::now(), beats: 0, quiet: 0, all: None, load: Default::default() });
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A long beat, then as long as it takes to be forgotten: never two parts in one, none left out, each told as long to the tunnel's clock.
    #[test]
    fn what_the_switch_makes_comes_a_part_at_a_time() {
        let parts: Vec<Part> = (1..=60).map(part_of).collect();
        assert!(parts.windows(2).all(|p| p[1] as i32 - p[0] as i32 <= 1 && p[1] >= p[0]));
        assert_eq!((parts[0], parts[59]), (Part::Land, Part::All));
        let first: Vec<u32> = (1..=60).filter(|b| *b == 1 || part_of(*b) != part_of(*b - 1)).collect();
        assert_eq!(first.iter().map(|b| b + 1).collect::<Vec<_>>(), (1..=61).filter(|b| after_long(*b)).collect::<Vec<_>>());
        assert!(first.last().is_some_and(|b| *b < QUIET), "all of it is waited for before the ride may end");
    }
}

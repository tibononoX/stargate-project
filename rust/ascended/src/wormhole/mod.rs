//! The Wormhole Viewer (docs/ascended-editor-plan/11-the-wormhole-viewer.md): a trip from one world's gate to another's as the game draws it
//! (`desk::tunnelled`), in the place of the World's picture, on a bar: played, held, slower, looped, taken to any moment; the world it leads to there after as
//! long as is asked; its numbers tried as they are moved. Before it and after it, one goes in through the water and comes out of it at the gate of the world the
//! World's view shows, by the game's own walk (`desk::wading`).
pub mod asked;
pub mod bar;
pub mod clock;
pub mod map;
pub mod numbers;
pub mod sheet;
pub mod water;

use std::path::Path;
use std::time::Instant;

use desk::card::Card;
use desk::saved::{Way as Goes, way, way_on_disk};
use desk::tunnelled::{EXPECTED, Shows, Tunnelled};
use desk::wading::{self, Long, Waded, Way};
use rules::canon::{CANON, Canon};
use rules::galaxy::Galaxy;
use sim::trip::{Ends, Trip, WormholeParams, seed_of};

use crate::view::{Rides, View};
use asked::When;
use clock::{Clock, Moments, PACES, Span, stepped};
use water::Water;

type V3 = [f64; 3];

/// The longest a world may be made to take, s.
pub const TAKES: f64 = 60.0;
/// A clock gone on by more than this in a frame is gone to, s: the tunnel's own frames are no longer.
const GOES: f64 = 0.2;
/// Frames of a moment held before it is told to be seen, or kept as the last view left: its edges are smoothed over some.
const STILL: u32 = 8;
/// Played on into the tunnel, the last view of the water is no further than this from the moment one is taken, s.
const NEAR: f64 = 0.12;

/// What trip is asked: between which of `Wormhole::worlds`; how long the world there takes, s; for who asks for less motion; by which numbers.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Asked {
    pub from: usize,
    pub to: usize,
    pub takes: f64,
    pub calm: bool,
    pub numbers: WormholeParams,
}

/// That trip: the way its address draws through the galaxy, light years, how long it is, how far apart its ends are; as it begins; its moments.
pub struct Trail {
    of: Asked,
    pub points: Vec<V3>,
    pub long: f64,
    pub apart: f64,
    begins: Trip,
    pub moments: Moments,
}

/// What the last Saved did, of which thing: well or not, in words.
pub type Note = (&'static str, bool, String);

pub struct Wormhole {
    /// What the game goes by, read from its files as it is first shown; what of them could not be, and what the last Saved did.
    pub game: Goes,
    read: bool,
    pub refused: Vec<String>,
    pub note: Option<Note>,
    pub asked: Asked,
    pub clock: Clock,
    /// The worlds a trip may be between: the canon ones with a place in the galaxy, by their names.
    pub worlds: Vec<(&'static Canon, V3)>,
    galaxy: Galaxy,
    way: Option<Trail>,
    /// In through the water and out of it: how one is seen there, its numbers; how long each takes in the world shown, if it has a gate.
    pub water: Water,
    pub ways: [Long; 2],
    pub gate: bool,
    /// The moment an order asked for, till those are known.
    wanted: Option<When>,
    /// The hour at the gate shown, as last seen, if it has any; one asked for.
    pub hour: Option<f64>,
    pub to_hour: Option<f64>,
    /// Where one stands at the water, and the eye, while they are what is shown.
    pub stood: Option<Waded>,
    tunnel: Option<Tunnelled>,
    /// Which scene a last view left was given of: its world's seed, how many worlds its view has gone over to. Which view of the water that was.
    begun: Option<(u32, u32)>,
    left: Option<((u32, u32), wading::Asked)>,
    /// Frames the world has shown the same moment at its gate.
    still: u32,
    beaten: Option<Instant>,
    /// The moment last drawn, by what was asked then.
    drawn: Option<(f64, Asked, Water)>,
    /// Whether the picture it was drawn in is the one seen.
    seen: bool,
    /// The moment last heard.
    heard: Option<f64>,
    pub rect: Option<[u32; 4]>,
}

impl Default for Wormhole {
    fn default() -> Wormhole {
        let galaxy = Galaxy::new();
        let mut worlds: Vec<_> = CANON.iter().filter_map(|c| Some((c, galaxy.place_of_seed(c.seed)?))).collect();
        worlds.sort_by_key(|w| w.0.name);
        let game = way();
        Wormhole {
            game,
            read: false,
            refused: Vec::new(),
            note: None,
            asked: first(&worlds, &game),
            clock: Clock::default(),
            worlds,
            galaxy,
            way: None,
            water: Water::of(&game),
            ways: Default::default(),
            gate: false,
            wanted: None,
            hour: None,
            to_hour: None,
            stood: None,
            tunnel: None,
            begun: None,
            left: None,
            still: 0,
            beaten: None,
            drawn: None,
            seen: false,
            heard: None,
            rect: None,
        }
    }
}

/// The trip it opens on, as the game makes it.
fn first(worlds: &[(&'static Canon, V3)], game: &Goes) -> Asked {
    let at = |name: &str, or: usize| worlds.iter().position(|w| w.0.name == name).unwrap_or(or);
    Asked { from: at("Earth", 0), to: at("Chulak", 1), takes: EXPECTED, calm: false, numbers: game.numbers }
}
fn between(a: V3, b: V3) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

impl Wormhole {
    /// The game's files read, the first time it is shown: what was as the game had it is as it has it now.
    pub fn begins(&mut self, root: &Path) {
        if !std::mem::replace(&mut self.read, true) {
            self.reads(root);
        }
    }
    fn reads(&mut self, root: &Path) {
        let (was, tried) = (self.game, self.tries());
        (self.game, self.refused) = way_on_disk(root);
        let now = desk::saved::OF_THE_WAY.iter().fold(self.game, |now, t| if [was.of(t), now.of(t)].contains(&tried.of(t)) { now } else { now.with(t, &tried) });
        self.goes_by(now);
    }
    /// The numbers as they are tried; to be gone by from now on.
    pub fn tries(&self) -> Goes {
        Goes { numbers: self.asked.numbers, lines: self.water.lines, look: self.water.look }
    }
    pub fn goes_by(&mut self, by: Goes) {
        (self.asked.numbers, self.water.lines, self.water.look) = (by.numbers, by.lines, by.look);
    }
    /// A group of them as tried, written for the game to be built with: its owner's hand alone.
    pub fn saves(&mut self, root: &Path, thing: &'static str) {
        let went = crate::saved::write_way(root, &self.tries(), thing);
        if went.is_ok() {
            self.reads(root);
        }
        self.note = Some((thing, went.is_ok(), went.err().unwrap_or("in the game once it is built again".into())));
    }
    /// The trip asked, worked out anew where something of it is another.
    pub fn way(&mut self) -> &Trail {
        if self.way.as_ref().is_none_or(|w| w.of != self.asked) {
            let a = self.asked;
            let [from, to] = [a.from, a.to].map(|k| self.worlds[k]);
            let points = self.galaxy.wormhole_way(from.1, to.0.address).filter(|w| w.len() > 1).unwrap_or_else(|| vec![from.1, to.1]);
            let begins = Trip::new(&points, seed_of(from.0.address, to.0.address), a.takes, &a.numbers, a.calm);
            let moments = Moments::of(&begins, a.takes);
            // (Its own ends': where the game has the worlds, not where the map's dots are.)
            let (long, apart) = (points.windows(2).map(|p| between(p[0], p[1])).sum(), between(points[0], points[points.len() - 1]));
            let [from, to] = moments.span(self.ways[0].all, self.ways[1].all);
            self.clock.at = self.clock.at.clamp(from, to);
            self.way = Some(Trail { of: a, points, long, apart, begins, moments });
        }
        self.way.as_ref().expect("just made")
    }
    /// From when to when its bar goes: going in through the water before the tunnel takes one, coming out after, where the world shown has a gate.
    pub fn span(&mut self) -> Span {
        let [into, out] = self.ways.map(|w| w.all);
        self.way().moments.span(into, out)
    }
    /// Whether the world by its gate is what is shown: going in or coming out, not the tunnel.
    pub fn is_wet(&self) -> bool {
        self.gate && (self.clock.at < 0.0 || self.way.as_ref().is_some_and(|w| self.clock.at >= w.moments.white))
    }
    /// The trip as it stands.
    pub fn trip(&self) -> Option<&Trip> {
        self.tunnel.as_ref().map(Tunnelled::trip)
    }
    /// The trip as it is `at` seconds in, made again.
    pub fn trip_at(&mut self, at: f64) -> Trip {
        let takes = self.asked.takes;
        let mut trip = self.way().begins.clone();
        stepped(&mut trip, takes, at);
        trip
    }
    /// Whether the moment asked for is the one drawn, and seen.
    pub fn settled(&self) -> bool {
        let lit = self.to_hour.is_none() || !self.is_wet() && self.clock.at >= self.water.lines.gone;
        self.wanted.is_none() && lit && self.seen && self.drawn.is_some_and(|(at, of, water)| (of, water) == (self.asked, self.water) && (self.clock.plays || at == self.clock.at))
    }
    /// Another card: all of it drawn anew.
    pub fn again(&mut self) {
        (self.tunnel, self.begun, self.left, self.drawn) = (None, None, None, None);
    }

    /// A frame of the editor's: while it is `shown`, gone on and drawn in the World's picture; else that picture the world's again, one where one was in it.
    pub fn frame(&mut self, world: &mut View, card: &Card, encoder: &mut wgpu::CommandEncoder, shown: bool) -> Result<(), String> {
        let there = self.goes(world, card, encoder, shown)?;
        if !shown {
            self.heard = None;
            world.hears_no_ride();
            return Ok(());
        }
        // (At the game's own pace alone: no sound is slowed; held or taken elsewhere, it is silent.)
        let (at, on) = (self.clock.at, there && self.clock.plays && PACES[self.clock.pace].1 == 1.0);
        let anew = on && self.heard.is_none_or(|was| !(-1e-6..GOES).contains(&(at - was)));
        if on {
            self.heard = Some(at);
        }
        let white = self.way().moments.white;
        let ride = self.tunnel.as_ref().filter(|t| at >= 0.0 && !t.trip().over());
        world.hears_ride((on, anew), |h, f, s| _ = h.beat_by(f, s, ride.map(|t| (t, at < white))));
        Ok(())
    }
    /// Gone on and drawn; whether the clock's moment is what is there.
    fn goes(&mut self, world: &mut View, card: &Card, encoder: &mut wgpu::CommandEncoder, shown: bool) -> Result<bool, String> {
        self.seen = false;
        self.hour = if shown { world.here().hour } else { None };
        if let (Some(to), true) = (self.to_hour, shown) {
            // (What was left before it is lit anew: that world is shown again, and beaten, first; in the tunnel, once out of it. That day's hour: gone to and back, it is no other day.)
            (self.left, self.still) = (None, 0);
            if world.rides != Rides::Covers {
                self.hour.iter().for_each(|now| world.flown.later(to - now));
                self.to_hour = None;
            }
        }
        if !shown || self.rect.is_none() || world.flown.loading().is_some() {
            (self.beaten, self.left) = (None, None);
            world.flown.ashore();
            return world.rides_as(card, Rides::Not).map(|()| false);
        }
        let s = self.beaten.replace(Instant::now()).map_or(0.0, |b| b.elapsed().as_secs_f64()).min(0.1);
        if !self.measured(world) {
            // (How long each way takes is known once its ground is there and it has been gone through.)
            let now = self.at_the_water();
            world.flown.wade(now);
            return world.rides_as(card, Rides::Not).map(|()| false);
        }
        let (was, span) = (self.clock.at, self.span());
        self.clock.on(s, span);
        self.stood = world.flown.waded().copied().filter(|_| self.is_wet());
        if self.clock.at < 0.0 {
            // (The tunnel over: another view to be left.)
            self.left = None;
            let now = self.at_the_water();
            let there = self.wades(world, now);
            self.shows(world, there, false);
            return world.rides_as(card, Rides::Not).map(|()| true);
        }
        let on = self.goes_on();
        if !self.leaves(world, card, was < 0.0)? {
            self.clock.at = was.max(0.0);
            return Ok(false);
        }
        let Some(tunnel) = &mut self.tunnel else { return Ok(false) };
        tunnel.lines = self.water.lines;
        let rides = match tunnel.beat(card, &mut world.scene, on)? {
            Shows::Tunnel => Rides::Covers,
            Shows::White(w) => Rides::White(w),
            Shows::Over => Rides::Not,
        };
        world.rides_as(card, rides)?;
        // (In the tunnel or all white, none of that world is seen.)
        let hidden = match rides {
            Rides::Covers => true,
            Rides::White(w) => w >= 1.0,
            Rides::Not => false,
        };
        let mut there = true;
        if rides == Rides::Covers {
            // (Its picture is the tunnel's now: whatever is asked of that world is to be drawn again.)
            self.still = 0;
            world.ridden(card, encoder)?;
        } else if self.gate {
            let now = self.at_the_water();
            there = self.wades(world, now) || hidden;
        }
        self.shows(world, there, hidden);
        Ok(true)
    }
    /// Whether it is known how long going in and coming out take in this world, seen as they are; the clock at its start stays there, one held at a moment asked
    /// for is taken to it.
    fn measured(&mut self, world: &View) -> bool {
        self.gate = world.flown.has_gate();
        let ways = if self.gate { world.flown.wade_long(self.water.asked(Way::In, 0.0).view) } else { Some([Long::default(); 2]) };
        let Some(ways) = ways else { return false };
        let starts = self.clock.at <= -self.ways[0].all;
        if std::mem::replace(&mut self.ways, ways) != ways && starts {
            self.clock.at = -ways[0].all;
        }
        if let Some(when) = self.wanted.take() {
            let _ = self.taken_to(when);
        }
        true
    }
    /// Where one is at the water at the clock's moment: on one's way in till one is taken, on one's way out from all white on.
    fn at_the_water(&mut self) -> wading::Asked {
        let (at, white, into) = (self.clock.at, self.way().moments.white, self.ways[0].all);
        if at < white { self.water.asked(Way::In, (into + at).min(into)) } else { self.water.asked(Way::Out, at - white) }
    }
    /// The world with one in its gate's water, as asked, from the next frame on; whether this one shows it so already.
    fn wades(&mut self, world: &mut View, asked: wading::Asked) -> bool {
        let there = world.flown.waded().is_some_and(|w| w.asked == asked);
        world.flown.wade(asked);
        self.still = if there { self.still + 1 } else { 0 };
        there
    }
    /// What the world's picture shows now is the clock's moment (`there`): told so once it is seen, all of that world in, its edges smoothed over some frames; at
    /// once where none of it is seen (`hidden`).
    fn shows(&mut self, world: &View, there: bool, hidden: bool) {
        let whole = || self.still >= STILL && world.flown.waited().iter().all(|w| !w.0);
        let wet = self.is_wet() && !hidden;
        self.seen = world.seen() && (self.clock.plays || !wet || there && whole());
        self.drawn = Some((self.clock.at, self.asked, self.water));
    }
    /// The last view left kept, that is drawn out into lines: the place behind the water as the wormhole takes one (`goes`: one goes on in, this frame); on a world
    /// with no gate, the World's as it was. False: still to be drawn.
    fn leaves(&mut self, world: &mut View, card: &Card, goes: bool) -> Result<bool, String> {
        let of = (world.flown.which().seed, world.flown.switches());
        let left = (of, self.water.asked(Way::In, self.ways[0].all));
        if self.left == Some(left) {
            return Ok(true);
        }
        // (None of it is seen any more: whatever view there is will do.)
        let gone = self.clock.at >= self.water.lines.gone;
        if gone && self.begun == Some(of) {
            return Ok(true);
        }
        if self.gate && !gone {
            let drawn = world.flown.waded().map(|w| w.asked);
            let near = drawn.is_some_and(|d| d.same(&left.1) && d.look == left.1.look && left.1.s - d.s < NEAR);
            if !(near && goes && self.clock.plays) && !(self.wades(world, left.1) && self.still >= STILL) {
                world.rides_as(card, Rides::Not)?;
                return Ok(false);
            }
        }
        let Some(tunnel) = &mut self.tunnel else { return Ok(false) };
        tunnel.begin(card, &mut world.scene)?;
        (self.begun, self.left) = (Some(of), (!gone || !self.gate).then_some(left));
        Ok(true)
    }
    /// The tunnel's trip brought to the clock's moment, all but the frame it is still to go on by, s: made again where what is asked is another, or where that
    /// moment is behind it or far ahead.
    fn goes_on(&mut self) -> f64 {
        let (at, asked) = (self.clock.at, self.asked);
        let same = self.drawn.is_some_and(|d| d.1 == asked);
        let left = self.trip().map_or(f64::INFINITY, |t| at - t.time);
        // (Over, its time stands still.)
        let over = self.trip().is_some_and(|t| t.over() && at >= t.time);
        if same && over {
            return 0.0;
        }
        if !same || !(-1e-6..GOES).contains(&left) {
            let trip = self.trip_at(at);
            let way = self.way.as_ref().expect("made by its trip");
            let tunnel = self.tunnel.get_or_insert_with(|| Tunnelled::with(&way.points, trip.seed(), asked.numbers, asked.takes, asked.calm));
            tunnel.numbers = asked.numbers;
            tunnel.goes_to(trip);
            return 0.0;
        }
        if let Some(t) = self.tunnel.as_mut().filter(|t| t.trip().time >= asked.takes) {
            t.ready();
        }
        left.max(0.0)
    }
    /// How it stands, for whom it is told: in the tunnel, all white, out of it.
    pub fn stands(&self) -> &'static str {
        match self.trip() {
            _ if self.gate && self.clock.at < 0.0 => match self.stood {
                Some(w) if w.eye.at[2] < 0.0 => "in the place behind the water",
                _ => "before the water",
            },
            None => "nothing drawn yet",
            Some(t) if t.over() => "over the world there",
            Some(t) => match t.state() {
                Ends::Going => "in the tunnel",
                Ends::White => "all white",
                Ends::Out => "out of the white",
            },
        }
    }
    /// The two worlds' names.
    pub fn names(&self) -> [&'static str; 2] {
        [self.asked.from, self.asked.to].map(|k| self.worlds[k].0.name)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The trip shown is the one the game makes between the same two worlds, to every number of it, at its start and at any moment.
    #[test]
    fn it_is_the_games_own_trip() {
        let mut w = Wormhole::default();
        for (from, to) in [("Earth", "Chulak"), ("Chulak", "Earth"), ("Abydos", "Earth")] {
            w.ask(&[from.into(), to.into()]).expect("two worlds");
            let [here, there] = [w.asked.from, w.asked.to].map(|k| w.worlds[k].0.seed);
            let mut game = Tunnelled::between(here, there).trip().clone();
            assert_eq!(format!("{:?}", w.way().begins), format!("{game:?}"), "{from} to {to}, as it begins");
            assert!(w.way().apart <= w.way().long, "{from} to {to}: no way is shorter than how far apart its ends are");
            stepped(&mut game, EXPECTED, 5.0);
            assert_eq!(format!("{:?}", w.trip_at(5.0)), format!("{game:?}"), "{from} to {to}, 5 s in");
        }
    }
    /// Its bar's marks come in their order, whatever the world there takes; what is told of it names them.
    #[test]
    fn its_moments_come_in_order() {
        let mut w = Wormhole::default();
        for takes in ["takes 0 s", "takes 8 s", "takes 30 s"] {
            w.ask(&["Earth".into(), "Chulak".into(), takes.into(), "all white".into()]).expect("a trip");
            let m = w.way().moments;
            assert!(0.0 < m.within && m.within < m.white && m.there <= m.white && m.white < m.over && m.over < m.span(0.0, 0.0)[1], "{takes}: {m:?}");
            assert_eq!((m.span(1.5, 0.0)[0], m.span(1.5, 9.0)[1]), (-1.5, m.white + 9.0 + clock::REST), "going in comes before it, coming out from the white on");
            assert_eq!((w.clock.at, w.clock.plays), (m.white, false));
            assert!(w.said().contains("Earth to Chulak"), "{}", w.said());
        }
        assert!(w.ask(&["Earth".into(), "Chulak".into(), "50 s".into()]).is_err(), "past its end");
    }
}

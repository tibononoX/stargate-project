//! The Wormhole Viewer (docs/ascended-editor-plan/11-the-wormhole-viewer.md): a trip from one world's gate to another's as the game draws it
//! (`desk::tunnelled`), in the place of the World's picture, on a bar: played, held, slower, looped, taken to any moment; the world it leads to there after as
//! long as is asked; its numbers tried as they are moved. What is drawn out into lines as one steps in is the World's view as it was left (in the game, the
//! place behind the water: AW2), and what one comes out on, its world too.
pub mod asked;
pub mod bar;
pub mod clock;
pub mod map;
pub mod numbers;

use std::time::Instant;

use desk::card::Card;
use desk::tunnelled::{EXPECTED, Shows, Tunnelled};
use rules::canon::{CANON, Canon};
use rules::galaxy::Galaxy;
use sim::trip::{Ends, Trip, WORMHOLE, WormholeParams, seed_of};

use crate::view::{Rides, View};
use clock::{Clock, Moments, stepped};

type V3 = [f64; 3];

/// The longest a world may be made to take, s.
pub const TAKES: f64 = 60.0;
/// A clock gone on by more than this in a frame is gone to, s: the tunnel's own frames are no longer.
const GOES: f64 = 0.2;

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
pub struct Way {
    of: Asked,
    pub points: Vec<V3>,
    pub long: f64,
    pub apart: f64,
    begins: Trip,
    pub moments: Moments,
}

pub struct Wormhole {
    pub asked: Asked,
    pub clock: Clock,
    /// The worlds a trip may be between: the canon ones with a place in the galaxy, by their names.
    pub worlds: Vec<(&'static Canon, V3)>,
    galaxy: Galaxy,
    way: Option<Way>,
    tunnel: Option<Tunnelled>,
    /// Which scene's picture was kept as the last view left: its world's seed, how many worlds its view has gone over to.
    left: Option<(u32, u32)>,
    beaten: Option<Instant>,
    /// The moment last drawn, by what was asked then.
    drawn: Option<(f64, Asked)>,
    /// Whether the picture it was drawn in is the one seen.
    seen: bool,
    pub rect: Option<[u32; 4]>,
}

impl Default for Wormhole {
    fn default() -> Wormhole {
        let galaxy = Galaxy::new();
        let mut worlds: Vec<_> = CANON.iter().filter_map(|c| Some((c, galaxy.place_of_seed(c.seed)?))).collect();
        worlds.sort_by_key(|w| w.0.name);
        Wormhole { asked: first(&worlds), clock: Clock::default(), worlds, galaxy, way: None, tunnel: None, left: None, beaten: None, drawn: None, seen: false, rect: None }
    }
}

/// The trip it opens on, as the game makes it.
fn first(worlds: &[(&'static Canon, V3)]) -> Asked {
    let at = |name: &str, or: usize| worlds.iter().position(|w| w.0.name == name).unwrap_or(or);
    Asked { from: at("Earth", 0), to: at("Chulak", 1), takes: EXPECTED, calm: false, numbers: WORMHOLE }
}
fn between(a: V3, b: V3) -> f64 {
    (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt()
}

impl Wormhole {
    /// The trip asked, worked out anew where something of it is another.
    pub fn way(&mut self) -> &Way {
        if self.way.as_ref().is_none_or(|w| w.of != self.asked) {
            let a = self.asked;
            let [from, to] = [a.from, a.to].map(|k| self.worlds[k]);
            let points = self.galaxy.wormhole_way(from.1, to.0.address).filter(|w| w.len() > 1).unwrap_or_else(|| vec![from.1, to.1]);
            let begins = Trip::new(&points, seed_of(from.0.address, to.0.address), a.takes, &a.numbers, a.calm);
            let moments = Moments::of(&begins, a.takes);
            // (Its own ends': where the game has the worlds, not where the map's dots are.)
            let (long, apart) = (points.windows(2).map(|p| between(p[0], p[1])).sum(), between(points[0], points[points.len() - 1]));
            self.clock.at = self.clock.at.min(moments.span());
            self.way = Some(Way { of: a, points, long, apart, begins, moments });
        }
        self.way.as_ref().expect("just made")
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
        self.seen && self.drawn.is_some_and(|(at, of)| of == self.asked && (self.clock.plays || at == self.clock.at))
    }
    /// Another card: all of it drawn anew.
    pub fn again(&mut self) {
        (self.tunnel, self.left, self.drawn) = (None, None, None);
    }

    /// A frame of the editor's: while it is `shown`, gone on and drawn in the World's picture, whose world waits meanwhile; else that picture the world's again.
    pub fn frame(&mut self, world: &mut View, card: &Card, encoder: &mut wgpu::CommandEncoder, shown: bool) -> Result<(), String> {
        self.seen = false;
        if !shown || self.rect.is_none() || world.flown.loading().is_some() {
            self.beaten = None;
            self.left = None;
            return world.rides_as(card, Rides::Not);
        }
        let s = self.beaten.replace(Instant::now()).map_or(0.0, |b| b.elapsed().as_secs_f64()).min(0.1);
        let span = self.way().moments.span();
        self.clock.on(s, span);
        let on = self.goes_on();
        let Some(tunnel) = &mut self.tunnel else { return Ok(()) };
        // (The last view left: the World's as it was when this view was come to.)
        let of = (world.flown.which().seed, world.flown.switches());
        if self.left.replace(of) != Some(of) {
            tunnel.begin(card, &mut world.scene)?;
        }
        let shows = tunnel.beat(card, &mut world.scene, on)?;
        let rides = match shows {
            Shows::Tunnel => Rides::Covers,
            Shows::White(w) => Rides::White(w),
            Shows::Over => Rides::Not,
        };
        world.rides_as(card, rides)?;
        if rides == Rides::Covers {
            world.ridden(card, encoder)?;
        }
        (self.drawn, self.seen) = (Some((self.clock.at, self.asked)), world.seen());
        Ok(())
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
            assert!(0.0 < m.within && m.within < m.white && m.there <= m.white && m.white < m.over && m.over < m.span(), "{takes}: {m:?}");
            assert_eq!((w.clock.at, w.clock.plays), (m.white, false));
            assert!(w.said().contains("Earth to Chulak"), "{}", w.said());
        }
        assert!(w.ask(&["Earth".into(), "Chulak".into(), "50 s".into()]).is_err(), "past its end");
    }
}

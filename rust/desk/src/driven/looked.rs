//! A look's eye put where it is asked (`look.rs`), in the order things come: its world open, its place, its ground read, the thing it looks at there and in
//! sight, the hour; then, all of it in, how high it stands over the ground put right by the ground as it is by then.
use std::task::Poll;

use base::jobs::Pool;
use world::moment::At;

use super::by_gate::toward;
use super::finds::{NOTHING, Finder, Found, Sought, What, from_there, to_there};
use super::look::{Eye, Side, Where};
use super::meets::Meets;
use super::over::Over;
use super::sides::{by_gate, of_one_ship, thing};
use crate::clocked::Pace;
use crate::commands::be::up;
use crate::flown::Flown;

/// So high over the ground, m, where nothing is said: a man's eyes.
const EYES: f64 = 1.7;
/// A thing is waited for so many frames once its world is open (a ship is parked as the land comes).
const COMES: u32 = 1800;
/// Degrees more round a thing, tried in turn where something stands between.
const ASIDE: [f64; 9] = [0.0, 25.0, -25.0, 50.0, -50.0, 80.0, -80.0, 120.0, 180.0];
/// Off by less than this once all its ground is read, it stands, m.
const LEVEL: f64 = 0.05;
/// So high over the ground, m, one that is no longer on it is looked at from its own height.
const ALOFT: f64 = 12.0;

/// How far it has come.
#[derive(Default)]
pub struct Put {
    /// How the eye was before: its way by the compass, up.
    was: [f64; 2],
    placed: Option<Placed>,
    /// Which of `ASIDE` it is.
    tries: usize,
    waited: u32,
    high: Option<f64>,
    /// What it looks at, by its name, and how far up it was told to; it, where it was found by what it is.
    at: Option<(String, Option<f64>)>,
    found: Option<Found>,
    /// Seen from no farther than this, m, for the water behind.
    wet: Option<f64>,
    /// The way and the height of the look it was told, if it was.
    looks: [Option<f64>; 2],
    finder: Finder,
    /// Gone to the gate of its world first, for what stands by it.
    home: bool,
    /// How its clocks went; whether its weather was held clear.
    pace: Option<(Pace, bool, Option<f64>)>,
    clear: Option<bool>,
}
#[derive(Clone, Copy, PartialEq)]
enum Placed {
    Lands,
    /// There, for so many frames.
    There(u32),
}

impl Over {
    /// A frame of it.
    pub(super) fn looks(&mut self, f: &mut Flown, pool: &Pool, e: &Eye, first: bool) -> Poll<Result<String, String>> {
        if first {
            self.looked(f);
            let mut finder = std::mem::take(&mut self.eye.finder);
            finder.begins();
            self.eye = Put { was: super::over::way(f), finder, ..Put::default() };
            if let Some(which) = e.which().filter(|w| *w != f.over.place().mapped.facts.which) {
                up(f);
                if !f.open(which, None, pool) {
                    return Poll::Ready(Err("no such world, or no room for it now".into()));
                }
                return Poll::Pending;
            }
        }
        if f.loading().is_some() {
            return Poll::Pending;
        }
        match self.eye.placed {
            None => match self.puts(f, pool, e) {
                // (Its ground waited for from here on: its world's loading counted with it, a slow one left none of the wait, and it was "never read".)
                Ok(true) => (self.eye.placed, self.frames) = (Some(Placed::Lands), 0),
                Ok(false) => {}
                Err(why) => return Poll::Ready(Err(why)),
            },
            Some(Placed::Lands) => match self.lands(f, e.high.unwrap_or(EYES)) {
                Poll::Pending => {}
                Poll::Ready(Err(why)) => return Poll::Ready(Err(why)),
                Poll::Ready(Ok(_)) => self.eye.placed = Some(Placed::There(0)),
            },
            // (Its ground under it, its hour told by the next frame.)
            Some(Placed::There(k)) if k < 2 => self.eye.placed = Some(Placed::There(k + 1)),
            Some(Placed::There(_)) => {
                let note = match self.sees(f, e) {
                    None => return Poll::Pending,
                    Some(note) => note,
                };
                if let (Some(h), Some(now)) = (e.hour, self.here.hour) {
                    f.later((h - now + 12.0).rem_euclid(24.0) - 12.0);
                }
                if !e.weather {
                    self.eye.clear = Some(f.held_clear());
                    f.hold_clear(true);
                }
                // (The wind as it is each time, but for a gate at work, whose rings go by the same clock; for a film it blows.)
                let idle = super::round::gate(f).is_none_or(|g| g.starts_with("idle"));
                let was = f.stops(!e.moves && idle);
                if e.moves {
                    f.paced(Pace::Times(0.0));
                }
                self.eye.pace = Some(was);
                return Poll::Ready(Ok(note));
            }
        }
        Poll::Pending
    }

    /// The eye put there; false: what it is to look at is not there yet.
    fn puts(&mut self, f: &mut Flown, pool: &Pool, e: &Eye) -> Result<bool, String> {
        let Some(place) = &e.place else {
            if f.seated && (e.way.is_some() || e.up.is_some() || e.high.is_some()) {
                return Err("in a seat one looks where it does: turn, face; or name a place".into());
            }
            self.eye.high = e.high;
            if e.high.is_some() {
                if f.walks {
                    f.walk();
                }
                f.landing = e.high;
            }
            if !f.seated {
                turned(f, e.way.unwrap_or(self.eye.was[0]), e.up.unwrap_or(self.eye.was[1]));
            }
            return Ok(true);
        };
        let high = e.high.unwrap_or(EYES);
        let to = match place {
            Where::On(_, on) => {
                let place = f.over.place();
                place.globe.from_map(world::other_world::way_on_planet(place.mapped.facts.seed, on[0], on[1]))
            }
            Where::By(name) | Where::In(_, name) if self.eye.found.is_some() || matches!(place, Where::In(..)) || is_land(name) => match self.finds(f, pool, name)? {
                Some(found) => return Ok(self.before(f, e, &found)),
                None => return Ok(false),
            },
            Where::By(name) | Where::In(_, name) => {
                self.eye.waited += 1;
                let of = match thing(f, name) {
                    Ok(of) => of,
                    Err(_) if self.eye.waited < COMES && f.ships_wait() => return Ok(false),
                    Err(_) if !self.eye.home && by_gate(f, name) => {
                        up(f);
                        if f.walks {
                            f.walk();
                        }
                        (f.at.up, self.eye.home) = (world::moment::Chart::default().turn[1], true);
                        f.over.follow(&mut f.at);
                        return Ok(false);
                    }
                    // (No thing that stands there: what grows on the land, by its name.)
                    Err(why) => match self.finds(f, pool, name).map_err(|e| if e.starts_with(NOTHING) { format!("{e}; {why}") } else { e })? {
                        Some(found) => return Ok(self.before(f, e, &found)),
                        None => return Ok(false),
                    },
                };
                self.eye.at = Some((name.clone(), e.up));
                f.over.under.chart.way(of.from(e.far.unwrap_or(1.2 * of.size + 1.0), e.side, e.round + ASIDE[self.eye.tries]), f.over.radius())
            }
        };
        up(f);
        if f.walks {
            f.walk();
        }
        f.at = At { up: to, y: high, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        (f.landing, self.eye.high) = (Some(high), Some(high));
        f.over.follow(&mut f.at);
        turned(f, e.way.unwrap_or(0.0), e.up.unwrap_or(0.0));
        Ok(true)
    }

    /// Turned to what it looks at, if it is in sight, or put on another side of it (none); what is to be told of it.
    fn sees(&mut self, f: &mut Flown, e: &Eye) -> Option<String> {
        let Some(Where::By(name) | Where::In(_, name)) = &e.place else { return Some(String::new()) };
        if let Some(found) = self.eye.found.clone() {
            return self.sees_found(f, e, &found);
        }
        let Ok(of) = thing(f, name) else { return Some(format!("\"{name}\" is gone")) };
        // (One in the air is looked at from its own height.)
        if e.high.is_none() && of.at[1] - f.at.y > ALOFT {
            f.at.y = of.at[1];
            self.eye.high = None;
        }
        self.aims(f);
        let feet = [f.over.under.chart.flat(f.at.up, f.over.radius()), [f.at.y, 0.0]];
        let ([x, z], y) = (feet[0], feet[1][0] - EYES);
        let far = (of.at[0] - x).hypot(of.at[2] - z).max(1e-6);
        let share = ((far - 0.6 * of.size) / far).max(0.0);
        let to = [x + (of.at[0] - x) * share, z + (of.at[2] - z) * share];
        let between = Meets::of(f).between(f, [x, y.max(f.over.under.high), z], to);
        match between.filter(|w| !of_one_ship(f, w, name)) {
            Some(_) if e.side.is_none() && self.eye.tries + 1 < ASIDE.len() => {
                (self.eye.tries, self.eye.placed) = (self.eye.tries + 1, None);
                None
            }
            Some(w) => Some(format!("{w} stands between")),
            None => Some(String::new()),
        }
    }
    /// A place by its name: a thing that stands here, or by the gate of this world, or what is so called on it, sought till it is found: its way from the planet's
    /// middle (of a water, its bank), what is to be said of it.
    pub(super) fn named(&mut self, f: &Flown, pool: &Pool, name: &str, first: bool) -> Result<Option<(world::map::ways::V3, String)>, String> {
        if first {
            self.eye.finder.begins();
            self.eye.found = None;
        }
        let stands = if is_land(name) { Err(String::new()) } else { thing(f, name) };
        match stands {
            Ok(of) => Ok(Some((f.over.under.chart.way([of.at[0], of.at[2]], f.over.radius()), String::new()))),
            Err(_) if by_gate(f, name) => Ok(Some((world::moment::Chart::default().turn[1], String::new()))),
            Err(why) => {
                let found = self.finds(f, pool, name).map_err(|e| if e.starts_with(NOTHING) && !why.is_empty() { format!("{e}; {why}") } else { e })?;
                Ok(found.map(|q| (q.stand.unwrap_or(q.at), q.says)))
            }
        }
    }
    /// Sought by what it is: once it is found.
    fn finds(&mut self, f: &Flown, pool: &Pool, name: &str) -> Result<Option<Found>, String> {
        if self.eye.found.is_none() {
            let from = (f.at.up, f.kept_season.unwrap_or(0.0));
            self.eye.found = self.eye.finder.beat(pool, f.over.place(), &Sought::read(name)?, from).transpose()?;
        }
        Ok(self.eye.found.clone())
    }
    /// The eye put where it is seen from: its own place to stand, or so far off it on the side asked, the south if none is.
    fn before(&mut self, f: &mut Flown, e: &Eye, found: &Found) -> bool {
        let asked = e.far.is_some() || e.side.is_some() || e.round != 0.0;
        let side = match e.side {
            Some(Side::Left) => 90.0,
            Some(Side::Right) => 270.0,
            Some(Side::Behind) => 0.0,
            _ => found.back.0,
        };
        // (No farther back than it is dry: a thing in the water is seen from over it.)
        let mut far = e.far.unwrap_or(found.far);
        self.eye.wet = None;
        if e.far.is_some_and(|m| m > found.back.1) && e.side.is_none() && e.round == 0.0 && e.high.is_none() {
            (far, self.eye.wet) = (found.back.1, Some(found.back.1));
        }
        let place = f.over.place().clone();
        let stands = found.stand.filter(|_| !asked || far <= 0.0);
        let to = stands.unwrap_or_else(|| match found.stand.filter(|_| e.side.is_none() && found.far > 0.0) {
            // (Off a water's edge: its middle may be a kilometre out.)
            Some(bank) => from_there(&place, bank, if e.far.is_some() { far } else { 0.0 }, side - e.round),
            None => from_there(&place, found.at, far, side - e.round - ASIDE[self.eye.tries]),
        });
        up(f);
        if f.walks {
            f.walk();
        }
        let high = e.high.unwrap_or(if found.up > 0.0 && e.far.is_none() { found.up } else { EYES });
        f.at = At { up: to, y: high, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        (f.landing, self.eye.high) = (Some(high), Some(high));
        f.over.follow(&mut f.at);
        turned(f, e.way.unwrap_or(0.0), e.up.unwrap_or(0.0));
        true
    }
    /// Turned to it; what is to be told, or none: put on another side of it, something stands between.
    fn sees_found(&mut self, f: &mut Flown, e: &Eye, found: &Found) -> Option<String> {
        self.eye.looks = [e.way, e.up];
        self.aims(f);
        let small = (0.05..30.0).contains(&found.size) && found.stand.is_none();
        let mut said = found.says.clone();
        if let Some(m) = self.eye.wet {
            said += &format!("; seen from {m:.0} m, water behind");
        }
        if small {
            let (chart, r) = (f.over.under.chart, f.over.radius());
            let ([x, z], to) = (chart.flat(f.at.up, r), chart.flat(found.at, r));
            let far = (to[0] - x).hypot(to[1] - z).max(1e-6);
            // (Short of it: it stands there itself.)
            let share = ((far - 0.3 * found.size - 0.8) / far).max(0.0);
            let short = [x + (to[0] - x) * share, z + (to[1] - z) * share];
            let feet = f.at.y - self.eye.high.unwrap_or(EYES);
            if let Some(between) = Meets::of(f).between(f, [x, feet, z], short) {
                if e.side.is_none() && self.eye.tries + 1 < ASIDE.len() {
                    (self.eye.tries, self.eye.placed) = (self.eye.tries + 1, None);
                    return None;
                }
                said += &format!("; {between} stands between");
            }
        }
        if e.told {
            said += &format!("\nseen from  spot \"{}\"", crate::spot::Spot::of(f).told().join(" "));
        }
        Some(said)
    }
    fn aims(&self, f: &mut Flown) {
        if let Some(found) = &self.eye.found {
            let (far, way) = to_there(f.over.place(), f.at.up, found.at);
            // (Where one stands on it, level.)
            let up = found.high + 0.5 * found.size - far * far / (2.0 * f.over.radius()) - f.at.y;
            let [way, up] = if far < 0.5 { [0.0; 2] } else { [way, up.atan2(far).to_degrees()] };
            return turned(f, self.eye.looks[0].unwrap_or(way), self.eye.looks[1].unwrap_or(up));
        }
        let Some((name, told)) = &self.eye.at else { return };
        if let Ok([right, up]) = toward(f, name) {
            f.at.yaw -= right.to_radians();
            f.at.pitch = told.map_or(f.at.pitch - up.to_radians(), |up| -up.to_radians());
        }
    }

    /// All in round it: so high over its ground still, or put so again, and told by how much it was off.
    pub(super) fn levels(&mut self, f: &mut Flown) -> String {
        f.paced.begins = true;
        let Some(high) = self.eye.high.filter(|_| !f.walks && !f.seated) else { return String::new() };
        let off = f.high() - high;
        if off.abs() < LEVEL {
            return String::new();
        }
        f.at.y -= off;
        self.aims(f);
        format!("its ground came in {:.1} m {}: put over it again", off.abs(), if off > 0.0 { "lower" } else { "higher" })
    }
    /// The worlds' clock goes on as it did.
    pub(super) fn looked(&mut self, f: &mut Flown) {
        if let Some(was) = self.eye.pace.take() {
            f.goes_again(was);
        }
        if let Some(clear) = self.eye.clear.take() {
            f.hold_clear(clear);
        }
    }
}
/// Looking that way by the compass, so far up, degrees.
fn turned(f: &mut Flown, way: f64, up: f64) {
    f.at.yaw = 0.0;
    f.at.yaw = (crate::whereabouts::heading(f, &f.at) - way).to_radians();
    f.at.pitch = -up.to_radians();
}
/// Whether a name is of the land itself, and of nothing that stands on it.
fn is_land(name: &str) -> bool {
    Sought::read(name).is_ok_and(|s| !matches!(s.what, What::Grown(_)))
}

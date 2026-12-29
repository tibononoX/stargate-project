//! A look's eye put where it is asked (`look.rs`), in the order things come: its world open, its place, its ground read, the thing it looks at there and in
//! sight, the hour; then, all of it in, how high it stands over the ground put right by the ground as it is by then.
use std::task::Poll;

use base::jobs::Pool;
use world::moment::At;

use super::be::up;
use super::by_gate::toward;
use super::look::{Eye, Where};
use super::meets::Meets;
use super::over::Over;
use super::sides::{by_gate, thing};
use super::things::Thing;
use crate::clocked::Pace;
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
    /// What it looks at, by its name, and how far up it was told to.
    at: Option<(String, Option<f64>)>,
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
            self.eye = Put { was: super::over::way(f), ..Put::default() };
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
            None => match self.puts(f, e) {
                Ok(true) => self.eye.placed = Some(Placed::Lands),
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
    fn puts(&mut self, f: &mut Flown, e: &Eye) -> Result<bool, String> {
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
            Where::By(name) => {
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
                    Err(why) => return Err(why),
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
        let Some(Where::By(name)) = &e.place else { return Some(String::new()) };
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
        let own = |w: &str| ALL.iter().any(|c| c.spec().name == w) && named_thing(f, w).ok().zip(named_thing(f, name).ok()).is_some_and(|(a, b)| ship_of(a) == ship_of(b));
        match between.filter(|w| !own(w)) {
            Some(_) if e.side.is_none() && self.eye.tries + 1 < ASIDE.len() => {
                (self.eye.tries, self.eye.placed) = (self.eye.tries + 1, None);
                None
            }
            Some(w) => Some(format!("{w} stands between")),
            None => Some(String::new()),
        }
    }
    fn aims(&self, f: &mut Flown) {
        let Some((name, told)) = &self.eye.at else { return };
        if let Ok([right, up]) = toward(f, name) {
            f.at.yaw -= right.to_radians();
            f.at.pitch = told.map_or(f.at.pitch - up.to_radians(), |up| -up.to_radians());
        }
    }

    /// All in round it: so high over its ground still, or put so again, and told by how much it was off.
    pub(super) fn levels(&mut self, f: &mut Flown) -> String {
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
fn ship_of(t: Thing) -> Option<sim::craft::Craft> {
    if let Thing::Part(craft, _) = t { Some(craft) } else { None }
}
/// Looking that way by the compass, so far up, degrees.
fn turned(f: &mut Flown, way: f64, up: f64) {
    f.at.yaw = 0.0;
    f.at.yaw = (crate::whereabouts::heading(f, &f.at) - way).to_radians();
    f.at.pitch = -up.to_radians();
}

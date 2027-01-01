//! A command done to the world one is on, from one frame to the next till it is.
use std::task::Poll;

use base::jobs::Pool;

use super::{Command, TOLD, be, dial, skies};
use crate::flown::Flown;
use crate::views::put_flown;

type Went = Poll<Result<String, String>>;

/// An eye put somewhere waits so many frames at the most for its ground to be read there. From so high, m, no ground is read: a few frames, then it is
/// there all the same.
const LANDS: u32 = 3600;
pub const NO_GROUND: (f64, u32) = (60_000.0, 90);
/// The gate dialling by itself: a symbol each so long, ms; given up after so long, ms.
const EACH: f64 = 700.0;
const DIALS: f64 = 120_000.0;
/// A ship waits so high, m, for the ground it is to stand on.
const WAITS: f64 = 60.0;

/// What is kept of the one in hand.
#[derive(Default)]
pub struct Doer {
    /// Frames it has waited.
    pub(crate) frames: u32,
    /// Since when it dials, and its last symbol, by the gate's clock, ms; to which planet of the book.
    dials: Option<[f64; 2]>,
    to: Option<u32>,
}
fn done() -> Went {
    Poll::Ready(Ok(String::new()))
}
fn wrong(why: &str) -> Went {
    Poll::Ready(Err(why.into()))
}
impl Doer {
    /// Asked each frame till it is done, `first` the first time. None: no world has a part in it (`Dev`).
    pub fn does(&mut self, f: &mut Flown, pool: &Pool, command: &Command, first: bool) -> Option<Went> {
        *self = if first { Doer::default() } else { Doer { frames: self.frames + 1, ..*self } };
        if first && f.trip.covers() && !matches!(command, Command::Help | Command::Dev(_)) {
            return Some(wrong("one is in the wormhole"));
        }
        Some(match command {
            Command::Dev(_) => return None,
            Command::Help => Poll::Ready(Ok(told())),
            Command::World(which) if first && !f.open(*which, None, pool) => wrong("no such world, or no room for it now"),
            Command::World(_) if f.loading().is_some() => Poll::Pending,
            Command::World(which) => if f.which() == *which { done() } else { wrong("that world cannot be made: still on the one it was on") },
            Command::Respawn => {
                if first {
                    f.respawn();
                }
                if first || f.loading().is_some() { Poll::Pending } else { done() }
            }
            Command::Go(on, high) if f.seated => {
                let place = f.over.place();
                let up = place.globe.from_map(world::other_world::way_on_planet(place.mapped.facts.seed, on[0], on[1]));
                put_flown(f, up, *high);
                done()
            }
            Command::Go(on, high) => {
                if first {
                    put(f, *on, *high);
                }
                lands(f, *high, self.frames)
            }
            Command::NearBody(name, radii) => Poll::Ready(skies::near(f, name, *radii)),
            Command::Be(what) => be::be(f, what, self.frames),
            Command::Hour(h) => {
                let now = crate::whereabouts::hour(f);
                f.later((h - now + 12.0).rem_euclid(24.0) - 12.0);
                done()
            }
            Command::Weather(on) => {
                f.clouded.on = *on;
                done()
            }
            Command::Dial(what) => self.dialled(f, what).map_or_else(|e| Poll::Ready(Err(e)), |p| p.map(Ok)),
            Command::Land => self.stood(f),
        })
    }

    /// The gate here opened to that world with nobody at its DHD: what `dial::next` says is next, pressed as soon as it may be.
    fn dialled(&mut self, f: &mut Flown, what: &str) -> Result<Poll<String>, String> {
        if f.still {
            return Err("the clock is held (--now), and the gate with it: it takes no symbol".into());
        }
        let now = f.when.played;
        let g = f.gated.as_mut().ok_or("no gate here")?;
        let (Some(d), Some(dhd)) = (&mut g.dialled, &g.dhd) else { return if self.frames > LANDS { Err("the gate never came".into()) } else { Ok(Poll::Pending) } };
        let to = match self.to {
            Some(to) => to,
            None => dial::named(&d.machine, d.here, what)?,
        };
        self.to = Some(to);
        let [began, last] = *self.dials.get_or_insert([now, f64::NEG_INFINITY]);
        match dial::next(d, &dhd.keys, to)? {
            dial::Next::Open => return Ok(Poll::Ready(format!("its wormhole is open to {}", dial::name(&d.machine, to)))),
            _ if now - began > DIALS => return Err("the gate did not open".into()),
            dial::Next::Press(part) if now - last >= EACH => {
                d.press_part(part, &dhd.keys, now);
                self.dials = Some([began, now]);
            }
            _ => {}
        }
        Ok(Poll::Pending)
    }

    /// The ship one sits in on the ground under it, at rest; flying freely, one on foot there.
    fn stood(&self, f: &mut Flown) -> Went {
        if !f.seated {
            if f.walks {
                return Poll::Ready(Ok("on foot already".into()));
            }
            f.walk();
            return if f.walks { done() } else { wrong("no ground under you here: near \"a planet\" first, or go") };
        }
        let up = f.at.up;
        // (The ground is read once it is near: over it first, where it is not.)
        let bed = f.made.squares().and_then(|s| f.over.under.bed(up, s, f64::INFINITY));
        let Some(bed) = bed else {
            if self.frames == 0 {
                put_flown(f, up, WAITS);
                f.ship.iter_mut().for_each(|p| p.flying.ship.v = [0.0; 3]);
            }
            return if self.frames > LANDS { wrong("its ground there was never read") } else { Poll::Pending };
        };
        if f.over.under.sea().is_some_and(|sea| sea > bed) {
            return wrong("there is water under you, and nothing to stand on");
        }
        put_flown(f, up, 0.0);
        if let Some(p) = f.ship.as_mut() {
            let b = &mut p.flying.ship;
            (b.v, b.flies, b.touching) = ([0.0; 3], false, true);
        }
        done()
    }
}
/// The commands, a line each.
fn told() -> String {
    TOLD.iter().map(|t| [t.word, t.after].join(" ").trim_end().to_string() + ": " + t.does).collect::<Vec<_>>().join("\n")
}
/// The eye put somewhere, so high, m, so many frames ago: whether its ground is read there and it stands so high over it.
pub fn lands(f: &mut Flown, high: f64, frames: u32) -> Went {
    match f.landing {
        None => done(),
        Some(_) if high >= NO_GROUND.0 && frames > NO_GROUND.1 => {
            f.landing = None;
            Poll::Ready(Ok("so high over the sea: no ground is read from there".into()))
        }
        Some(_) if frames > LANDS => wrong("its ground there was never read"),
        Some(_) => Poll::Pending,
    }
}
/// The eye put over a latitude and longitude, so high over its ground, flying, as `--at` puts it.
fn put(f: &mut Flown, on: [f64; 2], high: f64) {
    if f.walks {
        f.walk();
    }
    let asked = crate::start::From { on: Some(on), place: [0.0, 0.0, high, 0.0, 5.0], ..Default::default() };
    if let Some((way, [y, yaw, pitch])) = asked.on_map(f.over.place().mapped.facts.seed) {
        f.at = world::moment::At { up: f.over.place().globe.from_map(way), y, yaw, pitch, roll: 0.0 };
        f.landing = Some(y);
        f.over.follow(&mut f.at);
    }
}

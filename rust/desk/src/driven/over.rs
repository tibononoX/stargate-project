//! What a world flown over is told of to who drives it, and what an order does to it: the same for the game's window and for a view of the Ascended
//! Editor (each its own `Drives`).
use std::task::Poll;

use base::jobs::Pool;
use ui::told::Screen;
use world::other_world::Which;

use super::{Facing, Order};
use crate::flown::Flown;

/// An eye put somewhere waits so many frames at the most for its ground to be read there. From so high, m, no ground is read: a few frames, then it is
/// there all the same.
const LANDS: u32 = 3600;
const NO_GROUND: (f64, u32) = (60_000.0, 90);

/// What it is asked from one frame to the next.
#[derive(Default)]
pub struct Over {
    here: ui::Here,
    galaxy: Option<(Which, Option<String>)>,
    watch: crate::watched::Watch,
    /// Frames an order of the world's own has waited.
    frames: u32,
    /// The eye is at the spot asked, its world open.
    placed: bool,
    /// The worlds' clock is held, by a sun (`near`).
    holds: bool,
}
impl Over {
    /// Where one is, as the last frame had it; the DHD's keys as they are on the view, `size` px, laid into the screen from `at` on.
    pub fn look(&mut self, f: &Flown, size: [u32; 2], (screen, at): (&mut Screen, [f32; 2])) {
        crate::whereabouts::here_of(&mut self.here, &mut self.galaxy, f, (Some(&mut self.watch), size));
        Screen { controls: super::by_gate::dhd_keys(f, size), ..Screen::default() }.laid_into(screen, at);
    }

    /// An order done to the world: another opened, the eye put somewhere, one put in a seat, the hour set. None: not one of them.
    pub fn does(&mut self, f: &mut Flown, pool: &Pool, order: &Order, first: bool) -> Option<Poll<Result<String, String>>> {
        self.frames = if first { 0 } else { self.frames + 1 };
        let done = || Poll::Ready(Ok(String::new()));
        let wrong = |why: &str| Poll::Ready(Err(why.to_string()));
        if self.holds && matches!(order, Order::World(_) | Order::Go(..) | Order::Hour(_)) {
            (self.holds, _) = (false, f.paced(crate::clocked::Pace::Times(1.0)));
        }
        Some(match order {
            Order::World(which) if first && !f.open(*which, None, pool) => wrong("no such world, or no room for it now"),
            Order::World(_) if f.loading().is_some() => Poll::Pending,
            Order::World(_) => done(),
            Order::Go(on, high) if f.seated => {
                let place = f.over.place();
                let up = place.globe.from_map(world::other_world::way_on_planet(place.mapped.facts.seed, on[0], on[1]));
                put_flown(f, up, *high);
                done()
            }
            Order::Spot(_) if f.seated => wrong("out of the jumper first: its own flight takes it"),
            Order::Go(on, high) => {
                if first {
                    put(f, *on, *high);
                }
                self.lands(f, *high)
            }
            Order::Spot(s) => {
                self.placed &= !first;
                if first && f.over.place().mapped.facts.which != s.which && !f.open(s.which, None, pool) {
                    return Some(wrong("no such world, or no room for it now"));
                }
                if f.loading().is_some() {
                    return Some(Poll::Pending);
                }
                if !self.placed {
                    (self.placed, self.frames) = (true, 0);
                    s.put(f);
                }
                let landed = self.lands(f, s.high);
                if landed.is_ready() {
                    s.stands(f);
                }
                landed
            }
            Order::Near(radii) => {
                // (The worlds' clock held first: a sun goes round its world's sky by hundreds of thousands of km a second.)
                f.paced(crate::clocked::Pace::Times(0.0));
                if self.frames < 2 {
                    return Some(Poll::Pending);
                }
                let put = f.near_its_sun(*radii);
                self.holds = true;
                Poll::Ready(put.map(|()| "its worlds' clock held, till another world, a place or an hour is asked".into()))
            }
            Order::Be(what) => super::be::be(f, what, self.frames),
            Order::Hour(h) => match self.here.hour {
                Some(now) => {
                    f.later((h - now + 12.0).rem_euclid(24.0) - 12.0);
                    done()
                }
                None => wrong("no hour here"),
            },
            Order::Flare(adds, soon) => {
                f.over.light.sky.ordered = (*adds > 0.0).then_some(world::sky::faces::Ordered { adds: *adds, at: f.over.light.hour.time + soon * 1000.0 });
                done()
            }
            _ => return None,
        })
    }

    /// The eye put somewhere, so high, m: whether its ground is read there and it stands so high over it.
    fn lands(&self, f: &mut Flown, high: f64) -> Poll<Result<String, String>> {
        match f.landing {
            None => Poll::Ready(Ok(String::new())),
            Some(_) if high >= NO_GROUND.0 && self.frames > NO_GROUND.1 => {
                f.landing = None;
                Poll::Ready(Ok("so high over the sea: no ground is read from there".into()))
            }
            Some(_) if self.frames > LANDS => Poll::Ready(Err("its ground there was never read".into())),
            Some(_) => Poll::Pending,
        }
    }

    /// Where one is, what one does there, what stands round one (`round.rs`); `all`: the developer's panel's own lines after them. `caught`: the mouse
    /// turns the view.
    pub fn told(&self, f: &Flown, caught: bool, all: bool) -> String {
        use ui::DevLine::{Head, Row};
        let here = &self.here;
        let mut out = format!("{}, hour {:.2}", here.world, here.hour.unwrap_or(0.0));
        if let Some([lat, lon, high]) = here.on {
            out += &format!(", at {lat:.4},{lon:.4}, {high:.1} m over the ground");
        }
        out += &super::round::told(f, caught);
        for line in here.dev.iter().flatten().filter(|_| all) {
            match line {
                Row(name, _) if matches!(*name, "The gate" | "Height" | "Key") => {}
                Row("", value) => out += &format!(" {value}"),
                Row(name, value) => out += &format!("\n{name}: {value}"),
                Head(_) | ui::DevLine::Graph(..) => {}
            }
        }
        out
    }
}

/// What a world waits for round the eye, its loading screen first; none: all of it is in.
pub fn waits(f: &Flown) -> Option<String> {
    if let Some(l) = f.loading() {
        return Some(loads(&l));
    }
    if f.trip.going() {
        return Some("the trip through the gate".into());
    }
    if f.remade.waits() {
        return Some("this world, made again from what was saved".into());
    }
    let all: Vec<&str> = f.waited().iter().filter(|w| w.0).map(|w| w.1).collect();
    (!all.is_empty()).then(|| all.join("; "))
}
/// A loading screen's step.
pub fn loads(l: &crate::loading::Loading) -> String {
    format!("its loading screen: {}, {:.0} %", crate::loading::STEPS.get(l.step).copied().unwrap_or("ready"), 100.0 * l.within)
}

/// Where the eye looks, and how much a pixel of the mouse turns it in a view so wide, px, while the mouse is caught (`Controls::read`).
pub fn facing(f: &Flown, wide: u32) -> Facing {
    let each = 2.0 * f64::from(f.wide()) / f64::from(wide.max(1)) * f.controls.speed;
    let up = if f.controls.looks.invert { 1.0 } else { -1.0 };
    Facing { way: way(f), each: [each, up * each].map(f64::to_degrees), by: None }
}
/// Where the eye looks, degrees from the north round by the east, as the compass tells it (ticket 113: it was by the chart's own axes), and up.
pub fn way(f: &Flown) -> [f64; 2] {
    [crate::whereabouts::heading(f, &f.at), -f.at.pitch.to_degrees()]
}
impl Flown {
    /// The eye, flying, on the way from the world's middle to its sun, so many of that sun's radii from its middle. Refused where that is no nearer than the world: past it the
    /// height is under its ground, whose sky has no stars.
    pub(crate) fn near_its_sun(&mut self, radii: f64) -> Result<(), String> {
        let f = self;
        let h = &f.over.light.hour.heavens;
        let across = f.over.light.sky.sun_across(h);
        let (up, y) = (h.sun, h.sun_far - radii * across - f.over.radius());
        if y <= 0.0 {
            return Err(format!("this world is {:.0} of its sun's radii from it: ask for less", h.sun_far / across));
        }
        if f.seated {
            put_flown(f, up, y);
            // (Its nose to the sun, which is over that place.)
            if let Some(p) = f.ship.as_mut() {
                p.flying.ship.q = sim::aloft::quat_of([[1.0, 0.0, 0.0], [0.0, 0.0, -1.0], [0.0, 1.0, 0.0]]);
            }
            return Ok(());
        }
        if f.walks {
            f.walk();
        }
        f.at = world::moment::At { up, y, yaw: f.at.yaw, pitch: f.at.pitch, roll: 0.0 };
        f.over.follow(&mut f.at);
        Ok(())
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
/// The jumper one sits in put over a place, the way there from the planet's middle, so high over its ground as its map has it, m: level, its nose and its
/// speed as they were by the chart laid there.
fn put_flown(f: &mut Flown, up: [f64; 3], high: f64) {
    let r = f.over.radius();
    let mut at = world::moment::At { up, y: high, yaw: 0.0, pitch: 0.0, roll: 0.0 };
    f.over.follow(&mut at);
    let under = &f.over.under;
    let ground = under.coarse(up).max(under.sea().unwrap_or(f64::NEG_INFINITY));
    let Some(p) = f.ship.as_mut() else { return };
    let was = p.flying.ship;
    let ([x, z], nose) = (under.chart.flat(up, r), sim::drive::nose_of(was.q));
    let mut b = sim::ship::Body::parked([x, ground + high, z], nose[0].atan2(nose[2]));
    (b.on, b.flies, b.drive, b.touching, b.asleep) = (was.on, was.flies, was.drive, false, false);
    b.v = sim::drive::nose_of(b.q).map(|n| n * was.v[0].hypot(was.v[1]).hypot(was.v[2]));
    // (Its flight begun anew: out in space it is kept from the planet's middle, not by its chart.)
    (p.up, p.chart, p.flying) = (up, under.chart, sim::flying::Flying::new(b));
}

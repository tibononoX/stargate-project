//! What a world flown over is told of to who drives it, and what an order does to it: the same for the game's window and for a view of the Ascended
//! Editor (each its own `Drives`).
use std::task::Poll;

use base::jobs::Pool;
use ui::told::Screen;

use super::{Facing, Order};
use crate::flown::Flown;
use crate::views::put_flown;

/// An eye put somewhere waits so many frames at the most for its ground to be read there. From so high, m, no ground is read: a few frames, then it is
/// there all the same.
const LANDS: u32 = 3600;
const NO_GROUND: (f64, u32) = (60_000.0, 90);

/// What it is asked from one frame to the next.
#[derive(Default)]
pub struct Over {
    pub(super) here: ui::Here,
    galaxy: Option<crate::whereabouts::Named>,
    watch: crate::watched::Watch,
    /// Frames an order of the world's own has waited.
    pub(super) frames: u32,
    /// The eye is at the spot asked, its world open.
    placed: bool,
    /// Up from a seat for it.
    up: bool,
    /// A look's eye, as it is put there (`looked.rs`).
    pub(super) eye: super::looked::Put,
    /// The view's size and where it begins, px, as the last frame had it.
    seen: ([u32; 2], [f32; 2]),
    /// The worlds' clock is held, by a sun (`near`).
    holds: bool,
    /// The moments kept.
    kept: super::kept::Moments,
}
impl Over {
    /// Where one is, as the last frame had it; the DHD's keys as they are on the view, `size` px, laid into the screen from `at` on.
    pub fn look(&mut self, f: &Flown, size: [u32; 2], (screen, at): (&mut Screen, [f32; 2])) {
        self.seen = (size, at);
        crate::whereabouts::here_of(&mut self.here, &mut self.galaxy, f, (Some(&mut self.watch), size));
        Screen { controls: super::by_gate::dhd_keys(f, size), ..Screen::default() }.laid_into(screen, at);
    }

    /// An order done to the world: another opened, the eye put somewhere, one put in a seat, the hour set. None: not one of them.
    pub fn does(&mut self, f: &mut Flown, pool: &Pool, order: &Order, first: bool) -> Option<Poll<Result<String, String>>> {
        self.frames = if first { 0 } else { self.frames + 1 };
        let done = || Poll::Ready(Ok(String::new()));
        let wrong = |why: &str| Poll::Ready(Err(why.to_string()));
        if self.holds && matches!(order, Order::World(_) | Order::Go(..) | Order::Hour(_) | Order::NearBody(..)) {
            (self.holds, _) = (false, f.paced(crate::clocked::Pace::Times(1.0)));
        }
        Some(match order {
            Order::World(which) if first && !f.open(*which, None, pool) => wrong("no such world, or no room for it now"),
            Order::World(_) if f.loading().is_some() => Poll::Pending,
            Order::World(which) if f.which() != *which => wrong("that world cannot be made: still on the one it was on"),
            Order::World(_) => done(),
            Order::Respawn => {
                if first {
                    f.respawn();
                }
                if first || f.loading().is_some() { Poll::Pending } else { done() }
            }
            Order::Keep(name) => Poll::Ready(self.kept.keeps(f, name)),
            Order::Back(name) => {
                self.holds = false;
                self.kept.back(f, pool, name, first)
            }
            Order::Fly(super::flies::Fly::To(to, _)) => self.picks(f, pool, to, first),
            Order::Go(on, high) if f.seated => {
                let place = f.over.place();
                let up = place.globe.from_map(world::other_world::way_on_planet(place.mapped.facts.seed, on[0], on[1]));
                put_flown(f, up, *high);
                done()
            }
            Order::Go(on, high) => {
                if first {
                    put(f, *on, *high);
                }
                self.lands(f, *high)
            }
            Order::Spot(s) => {
                self.placed &= !first;
                if first {
                    self.up = super::be::up(f);
                }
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
                let up = |said: String| if self.up { ["up from the seat first", &said].join(if said.is_empty() { "" } else { "; " }) } else { said };
                landed.map_ok(up)
            }
            Order::Near(radii, later) => {
                // (The worlds' clock held first: a sun goes round its world's sky by hundreds of thousands of km a second.)
                f.paced(crate::clocked::Pace::Times(0.0));
                if first {
                    f.seconds_on(*later);
                }
                if self.frames < 2 {
                    return Some(Poll::Pending);
                }
                let put = f.near_its_sun(*radii);
                self.holds = true;
                Poll::Ready(put.map(|()| "its worlds' clock held, till another world, a place or an hour is asked".into()))
            }
            Order::NearBody(name, radii) => Poll::Ready(super::skies::near(f, name, *radii)),
            Order::Eye(e) => self.looks(f, pool, e, first),
            Order::What(at) => Poll::Ready(Ok(super::what::what(f, *at, self.seen))),
            Order::Level => Poll::Ready(Ok(self.levels(f))),
            Order::Looked => {
                self.looked(f);
                done()
            }
            Order::Be(what) => super::be::be(f, what, self.frames),
            Order::Hour(h) => match self.here.hour {
                Some(now) => {
                    f.later((h - now + 12.0).rem_euclid(24.0) - 12.0);
                    done()
                }
                None => wrong("no hour here"),
            },
            Order::Worn(minutes) => Poll::Ready(Ok(f.ships_later(*minutes))),
            Order::Bears(on) => Poll::Ready(Ok(f.bears_shown(*on))),
            Order::Weather(on) => {
                f.clouded.on = *on;
                done()
            }
            Order::Person(words) => Poll::Ready(super::person::made(f, words)),
            Order::Flare(adds, soon) => {
                f.over.light.sky.ordered = (*adds > 0.0).then_some(world::sky::faces::Ordered { adds: *adds, at: f.over.light.hour.time + soon * 1000.0 });
                done()
            }
            _ => return None,
        })
    }

    /// The eye put somewhere, so high, m: whether its ground is read there and it stands so high over it.
    pub(super) fn lands(&self, f: &mut Flown, high: f64) -> Poll<Result<String, String>> {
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

    /// The world one is on, as it was last seen, and all that `round.rs` tells.
    pub fn states(&self, f: &Flown) -> Vec<super::State> {
        let mut all = super::round::states(f);
        all.push(("the world".into(), self.here.world.clone()));
        all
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
        if f.is_out() || super::skies::flown(f) {
            out += &super::skies::told(f);
        }
        if all {
            let room = f.over.light.room.filter(|r| r.share > 0.0).map_or(String::new(), |r| format!("; under a roof, {:.0} % of what it sees, open for its dark by {:.0} %", 100.0 * r.share, 100.0 * r.opens));
            out += &format!("\nthe eye: open {:.2} times as by day, {:.2} its light{room}", f.over.light.open()[0], f.over.light.open()[1]);
        }
        // (Seen nowhere else till the ground is painted with them: rust-plan/26, T3.)
        if let Some(t) = f.tracks.on(&f.over.place().mapped.facts.which).filter(|_| all) {
            let r = f.over.radius();
            let near = |far: f64| t.near(f.at.up, far, r).count();
            out += &format!("\nprints left on this world: {}, {} of them within 1 m of here, {} within 10", t.len(), near(1.0), near(10.0));
        }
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
    let mut all: Vec<&str> = f.waited().iter().filter(|w| w.0).map(|w| w.1).collect();
    if f.ships_wait() && !all.contains(&"its ships") {
        all.push("its ships");
    }
    if f.clouded.waits() {
        all.push("its clouds");
    }
    // (After an hour jumped to: a night was pictured nearly black, 2026-12-31.)
    if f.over.light.eye_settles() {
        all.push("its eye, to the light");
    }
    (!all.is_empty()).then(|| all.join("; "))
}
/// A loading screen's step.
pub fn loads(l: &crate::loading::Loading) -> String {
    format!("its loading screen: {}, {:.0} %", crate::loading::STEPS.get(l.step).copied().unwrap_or("ready"), 100.0 * l.within)
}

/// Where the eye looks, and how much a pixel of the mouse turns it in a view so wide, px, while the mouse is caught (`Controls::read`).
pub fn facing(f: &Flown, wide: u32) -> Facing {
    if f.seated {
        return super::sat::sat(f);
    }
    let each = 2.0 * f64::from(f.wide()) / f64::from(wide.max(1)) * f.controls.speed;
    let up = if f.controls.looks.invert { 1.0 } else { -1.0 };
    Facing { way: way(f), each: [each, up * each].map(f64::to_degrees), open: f.is_out(), ..Facing::default() }
}
/// Where the eye looks, degrees from the north round by the east, as the compass tells it (ticket 113: it was by the chart's own axes), and up.
pub fn way(f: &Flown) -> [f64; 2] {
    way_of(f, &f.at)
}
pub fn way_of(f: &Flown, eye: &world::moment::At) -> [f64; 2] {
    [crate::whereabouts::heading(f, eye), -eye.pitch.to_degrees()]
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

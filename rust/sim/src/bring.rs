//! The hand that brings the jumper in to the target kept (docs/rust-plan/16-flying-better/05-speed-read-and-the-arrival.md): along the way there
//! (`arrive`), slowing as it nears, to a stop over it, level, in hover: beside a place of the ground, or over a body. It gives only what a pilot's hand
//! gives, its ways, the throttle, the change of mode: every guard of the flight holds as under any other hand. Pure.
use base::sums::{atan2, cos, length, sin};

use crate::arrive::{BESIDE, EASES, HOVERS, LEVELS, NEARS_OUT, OVER_PLACE, Route, Rules, To};
use crate::flying::Flying;
use crate::ship::{Ask, V3, add, cross, dot, limits_of, matrix_of};

/// It begins with the nose within so much of the way (`heads`), radians, the stick left alone for so long, s, and at least so long to go, s.
pub const NOSE: f64 = 10.0 / 180.0 * core::f64::consts::PI;
pub const ALONE: f64 = 2.0;
pub const LEAST: f64 = 6.0;
/// So many seconds at its speed from a place of the ground, it goes on in hover (or so near it: `HOVERS`), so far from it at the most, m.
const HOVERS_IN: f64 = 2.5;
const HOVERS_FROM: f64 = 1_600.0;
/// Over a body, near where it stops (`LEVELS`), it turns level; hovering once so near level, radians.
const LEVEL: f64 = 0.06;
/// Hovering, it passes so high over what stands on the way, m; it is there no farther than so far off, m, aside or up, no faster than so much, m/s.
const CLEARS: f64 = 45.0;
const OFF: f64 = 2.0;
const STILL: f64 = 1.0;
/// Near the ground it looks at the land so many places ahead, as far as it goes in so long, s, at least so far, m, so often, s: it passes so high over
/// it, m, but for the last of the way.
const PLACES: usize = 8;
const AHEAD: [f64; 2] = [10.0, 1500.0];
const OFTEN: f64 = 0.1;
const OVER: f64 = 200.0;
const STEEPEST: f64 = 6.0;
/// Not so much nearer than it has been, m, in so long, s: it does not know the way. (A heavier ship is given as much longer: over a body each goes by its place once and comes back.)
const NEARER: f64 = 1.0;
const LOST: f64 = 20.0;

/// What it sees this beat: the jumper; where it is from its planet's middle and how it goes there, its drive with it; the chart's right, up and back
/// there; how high over what is under it, m; what the way is gone down by, and where to.
pub struct Sees<'a> {
    pub flying: &'a Flying,
    pub at: V3,
    pub v: V3,
    pub frame: [V3; 3],
    pub high: f64,
    /// How high the ground, or the sea, is on a way from the planet's middle, m over its radius.
    pub ground: &'a dyn Fn(V3) -> f64,
    pub rules: &'a Rules<'a>,
    pub to: &'a To,
}
/// What it gives: the ways, the throttle's setting, whether it changes the mode.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gives {
    pub ask: Ask,
    pub throttle: f64,
    pub mode: bool,
}
/// How it stands: on its way; there; not knowing the way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stands {
    Goes,
    There,
    Lost,
}
/// What it keeps from beat to beat: the throttle the pilot had set, never passed; the nearest it has been; for how long no nearer, s.
#[derive(Clone, Copy, Debug)]
pub struct Bring {
    set: f64,
    nearest: f64,
    stuck: f64,
    /// How steeply it must rise at least to pass over the land ahead (up for one ahead); when that is looked at again, s.
    rise: f64,
    wait: f64,
}

fn unit(a: V3) -> V3 {
    let n = length(a);
    if n > 0.0 { a.map(|c| c / n) } else { [0.0, 1.0, 0.0] }
}
fn minus(a: V3, b: V3) -> V3 {
    add(a, b, -1.0)
}
/// A way of the planet's frame in the jumper's own: to port, up, ahead.
fn own(s: &Sees, d: V3) -> V3 {
    let (q, d) = match s.flying.aloft {
        Some(a) => (a.q, d),
        None => (s.flying.ship.q, s.frame.map(|w| dot(w, d))),
    };
    let r = matrix_of(q);
    [r[0] * d[0] + r[1] * d[1] + r[2] * d[2], r[3] * d[0] + r[4] * d[1] + r[5] * d[2], r[6] * d[0] + r[7] * d[1] + r[8] * d[2]]
}
/// Its nose turned that way, its own up kept the planet's by its roll.
fn turned(s: &Sees, way: V3, levels: bool) -> Ask {
    let (d, up) = (own(s, unit(way)), own(s, s.up()));
    let clamp = |v: f64| v.clamp(-1.0, 1.0);
    Ask { yaw: clamp(-2.0 * atan2(d[0], d[2])), pitch: clamp(2.0 * atan2(d[1], length([d[0], d[2]]))), roll: if levels { clamp(-2.0 * up[0]) } else { 0.0 }, ..Ask::default() }
}
/// The way ahead of its nose along the ground (the body's it goes to), or where its nose is straight up or down, its belly's.
fn along(s: &Sees) -> V3 {
    let up = s.up();
    let row = |k: usize| own(s, [f64::from(u8::from(k == 0)), f64::from(u8::from(k == 1)), f64::from(u8::from(k == 2))]);
    let of = |j: usize| [row(0)[j], row(1)[j], row(2)[j]];
    let flat = |v: V3| add(v, up, -dot(v, up));
    let nose = flat(of(2));
    if length(nose) > 0.05 { unit(nose) } else { unit(flat(of(1).map(|c| c * -dot(of(2), up).signum()))) }
}

/// Whether the nose is near enough the way there for it to begin: near how the way starts, near the place itself, or, to a place of the ground, near what lies
/// between the two. (Far round a world the way starts steeply up and the place is far under the horizon: a nose level and straight towards it is near neither, ticket 279.)
pub fn heads(s: &Sees) -> bool {
    let (way, place) = (own(s, Route::of(s.at, s.to, s.rules).at(0.0).1), own(s, unit(minus(s.to.at, s.at))));
    way[2] > cos(NOSE) || place[2] > cos(NOSE) || s.to.ground && lies_between(way, place)
}
/// Whether straight ahead lies between two ways of the ship's own, no farther than `NOSE` aside.
fn lies_between(a: V3, b: V3) -> bool {
    let ahead = [0.0, 0.0, 1.0];
    let across = cross(a, b);
    let wide = length(across);
    // (Ahead brought into the plane of the two: past the one, not yet at the other.)
    let on = add(ahead, across, -across[2] / (wide * wide).max(1e-12));
    wide > 1e-6 && (across[2] / wide).abs() < sin(NOSE) && dot(cross(a, on), across) > 0.0 && dot(cross(on, b), across) > 0.0
}

impl Bring {
    /// Taken over from a pilot whose throttle was set so.
    pub fn new(set: f64) -> Bring {
        Bring { set, nearest: f64::INFINITY, stuck: 0.0, rise: f64::NEG_INFINITY, wait: 0.0 }
    }
    /// The throttle the pilot had set, 0 to 1: what it goes by.
    pub fn set(&self) -> f64 {
        self.set
    }
    /// A beat of it.
    pub fn beat(&mut self, s: &Sees, dt: f64) -> (Gives, Stands) {
        let route = Route::of(s.at, s.to, s.rules);
        let left = route.long;
        if left < self.nearest - NEARER {
            (self.nearest, self.stuck) = (left, 0.0);
        }
        self.stuck += dt / s.rules.flight().grows;
        if !s.flying.ship.flies {
            let (gives, there) = if s.to.ground { over_place(s) } else { (level(s), length(s.v) < STILL) };
            return (
                gives,
                if there {
                    Stands::There
                } else if self.stuck > LOST {
                    Stands::Lost
                } else {
                    Stands::Goes
                },
            );
        }
        if self.stuck > LOST {
            return (Gives { mode: true, ..Gives::default() }, Stands::Lost);
        }
        let speed = length(s.v);
        let in_air = s.flying.aloft.is_none();
        if s.to.ground && in_air && left < HOVERS.max(HOVERS_IN * speed) && left < HOVERS_FROM {
            return (Gives { mode: true, ..Gives::default() }, Stands::Goes);
        }
        if !s.to.ground && left < LEVELS {
            // (Stopped over it: its nose brought down to the horizon, then hovering.)
            let up = own(s, s.up());
            let ask = turned(s, along(s), true);
            return (Gives { ask, throttle: 0.0, mode: up[1] > cos(LEVEL) }, Stands::Goes);
        }
        let look = (1.5 * speed).clamp(50.0, (0.5 * left).max(50.0));
        self.wait -= dt;
        if self.wait <= 0.0 {
            (self.rise, self.wait) = (if in_air { rises(s, &route, speed) } else { f64::NEG_INFINITY }, OFTEN);
        }
        // (No lower than takes it over the land ahead.)
        let up = s.up();
        let to = minus(route.at(look).0, s.at);
        let flat = add(to, up, -dot(to, up));
        let ask = turned(s, add(flat, up, dot(to, up).max(self.rise * length(flat))), in_air);
        // (As fast as brings it there in so long, at the pilot's throttle at the most. Its engines come to a speed some time after it is asked for: it is
        // asked for where it will be by then, or it came in too fast, hovered too far off and crept the rest.)
        let high = if in_air { s.high } else { length(s.at) - s.rules.sea() };
        let nears = if s.to.ground && in_air { s.rules.nears(left - s.rules.flight().settles * speed, high) } else { left / NEARS_OUT };
        let [least, most] = s.flying.space.map_or_else(|| s.rules.level(high), |m| [0.0, m.0]);
        // (Its drive helping it, its throttle is a share of the most with it as well.)
        let driven = s.flying.helped.map_or(1.0, |m| nears / m.max(1.0));
        let throttle = ((nears - least) / (most - least).max(1.0)).min(driven).clamp(0.0, self.set);
        (Gives { ask: Ask { throttle, ..ask }, throttle, mode: false }, Stands::Goes)
    }
}
/// How steeply it must rise to pass over the land on its way ahead, up for one along.
fn rises(s: &Sees, route: &Route, speed: f64) -> f64 {
    let (is, up) = (length(s.at), s.up());
    let far = (AHEAD[0] * speed).max(AHEAD[1]).min(route.long);
    let mut most = f64::NEG_INFINITY;
    for k in 1..=PLACES {
        let gone = far * k as f64 / PLACES as f64;
        let at = route.at(gone).0;
        let to = minus(at, s.at);
        let along = length(add(to, up, -dot(to, up))).max(1.0);
        let over = OVER.min(0.5 * OVER_PLACE + 0.08 * (route.long - gone));
        // (Nearer than it can turn, it is past already.)
        if along > 0.5 * speed {
            most = most.max(((s.ground)(unit(at)) + s.rules.radius() + over - is) / along);
        }
    }
    most.min(STEEPEST)
}
impl Sees<'_> {
    /// The way up from the body it goes to.
    fn up(&self) -> V3 {
        unit(minus(self.at, self.rules.bodies.iter().find(|b| b.key == self.to.on).map_or([0.0; 3], |b| b.at)))
    }
}
/// Hovering, level where it is.
fn level(s: &Sees) -> Gives {
    Gives { ask: turned(s, along(s), true), ..Gives::default() }
}
/// Hovering, to over the place, `from_middle` high, level, facing it; whether it is there. Never under so high over the ground really there: a place far off is told by its world's whole
/// map, which was so much lower than the slope it was on that it went down onto the ground and stood, till it knew no way (ticket 235).
fn over_place(s: &Sees) -> (Gives, bool) {
    let up = unit(s.at);
    let high = s.to.from_middle.max(s.rules.radius() + (s.ground)(unit(s.to.at)) + OVER_PLACE);
    let (rises, to) = (high - length(s.at), minus(s.to.at, s.at));
    let flat = add(to, up, -dot(to, up));
    let far = length(flat);
    let on = (far - BESIDE).max(0.0);
    let way = if far > 1.0 { flat.map(|c| c / far) } else { along(s) };
    let ask = turned(s, if far > 2.0 { way } else { along(s) }, true);
    // (Its pods still on their way in, it goes as much faster for the same asked.)
    let (l, _) = limits_of(s.rules.flight(), s.high, s.flying.ship.pods.at.clamp(0.0, 1.0));
    // (Till it is nearly there, no lower than takes it over what stands on the way.)
    let sinks = if on > 60.0 { rises.max(CLEARS - s.high) } else { rises };
    let wants = own(s, add(way.map(|c| c * on / EASES), up, sinks / EASES));
    let of = |v: f64, plus: f64, less: f64| (v / if v >= 0.0 { plus } else { less }.max(0.1)).clamp(-1.0, 1.0);
    let ask = Ask { throttle: of(wants[2], l.forward, l.back), strafe: of(-wants[0], l.side, l.side), lift: of(wants[1], l.up, l.down), ..ask };
    (Gives { ask, ..Gives::default() }, on < OFF && rises.abs() < OFF && length(s.v) < STILL)
}

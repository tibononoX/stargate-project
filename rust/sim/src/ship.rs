//! The puddle jumper as a body (today's `camera/jumperFly.ts` `flown`): where it is and how it is turned, its speed and its turning, its power; each
//! beat it meets the world where it is, its pull and the land under it. Its mass and how it turns (a box of its size); its belly's six points on
//! the ground, pressed into it as springs with their friction; its drive, while it is powered and not resting, a flight computer: what is asked is a
//! speed along each of its ways and a turning about each of its axes, reached as fast as its drive can, the pull met. Powered off anywhere, it
//! falls as it was going. At rest and unpowered it sleeps. Pure.
use base::sums::{cos, length, power, sin};

use crate::craft::{Craft, Numbers, Shape};
use crate::low::{Floor, Over, Standing};

pub type V3 = [f64; 3];
/// A turn as a quaternion (w, x, y, z).
pub type Q = [f64; 4];

/// Its numbers: its mass, kg; pods in, how fast it goes each way, m/s, and turns, degrees a second; its speeds grown with its height over the land
/// (`high`: from so high, once more every so many metres, so many times at the most); pods out (`open`: its least speed ahead, how hard it
/// goes for a speed (its most in so long), its ease; how soon it comes to the speed asked, evenly, as it nears it); grown with its height over the land (`well`:
/// a metre a second for each so many metres, coming in gently over so many; the owner, 2026-12-26: "500m/s speed when low, that goes up gradually as you
/// climb"); how soon it undoes a drift, reaches
/// a speed, eases its push, reaches a turning, s; how long its power takes to come up; the most its drive pushes, g; in space mode, how long straight at a
/// body takes at the most it allows, s (`space::WELL_TIME`); its inertia (the owner, 2026-12-24): how fast it goes as half of what it may lose of its turning
/// is lost, m/s, and what is left of it at the fastest; how long its path trails its nose, s of its turning; while its pods move, how much its push ahead
/// changes a second at the most, m/s³; in flight mode, how hard it is pushed on ahead and slowed at the most, m/s² (what keeps it off a body is not held to it); whether in flight mode it keeps itself off the ground, or goes into it if it is flown there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flight {
    pub mass: f64,
    pub closed: Limits,
    pub high: [f64; 3],
    pub open: Limits,
    pub least: f64,
    pub open_reach: f64,
    pub open_ease: f64,
    pub settles: f64,
    pub well: [f64; 2],
    pub grip: f64,
    pub reach: f64,
    pub ease: f64,
    pub turn_reach: f64,
    pub power_up: f64,
    pub bear: f64,
    pub nears: f64,
    /// How many times as long as the jumper's its drive takes to come to a speed.
    pub grows: f64,
    /// How hard it speeds up ahead at the most, m/s²: from rest; so much more for each so many m/s it goes, s; never more than so much low down (as its speeds
    /// grow with its height, so does that); and how hard it slows. What keeps it off a thing is not held to it, nor how it slows as it brings itself in (`brought`).
    pub builds: [f64; 4],
    pub turns: [f64; 2],
    pub trails: f64,
    pub shifts: f64,
    pub gently: [f64; 2],
    pub avoids: bool,
    /// Its wings kept out though it does not fly by them: in orbit mode, for a ship that keeps them so (`Spec::orbits_open`).
    pub wings_out: bool,
}
impl Flight {
    /// The same bringing itself in: kept off the ground, slowed as hard as it can.
    pub const fn brought(self) -> Flight {
        let [from, over, on, _] = self.builds;
        Flight { avoids: true, builds: [from, over, on, f64::INFINITY], ..self }
    }
    /// The same without its inertia nor its gentle change of mode: as the web game's flies.
    pub const fn stiff(self) -> Flight {
        Flight { turns: [1.0, 1.0], trails: 0.0, shifts: f64::INFINITY, settles: FIRM, ..self }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Limits {
    pub up: f64,
    pub down: f64,
    pub forward: f64,
    pub back: f64,
    pub side: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
}
pub const FLIGHT: Flight = Flight {
    mass: 10000.0,
    closed: Limits { up: 3.0, down: 2.0, forward: 12.0, back: 4.0, side: 3.0, yaw: 30.0, pitch: 20.0, roll: 40.0 },
    high: [7.0, 20.0, 6.0],
    open: Limits { up: 15.0, down: 15.0, forward: 500.0, back: 0.0, side: 15.0, yaw: 60.0, pitch: 45.0, roll: 90.0 },
    least: 30.0,
    open_reach: 5.0,
    open_ease: 0.6,
    settles: 1.6,
    well: [8.0, 2_000.0],
    grip: 0.35,
    reach: 1.5,
    ease: 0.4,
    turn_reach: 0.8,
    power_up: 1.5,
    bear: 12.0,
    nears: crate::space::WELL_TIME,
    grows: 1.0,
    builds: [f64::INFINITY; 4],
    turns: [600.0, 0.5],
    trails: 0.14,
    shifts: 40.0,
    gently: [f64::INFINITY; 2],
    avoids: true,
    wings_out: false,
};
/// How big it is, its pods in: long, wide; how far its belly hangs under its floor, m (today's `ships/shape.ts` `JUMPER`).
pub const LONG: f64 = 9.11;
pub const WIDE: f64 = 3.61;
pub const HANG: f64 = 0.37;
/// How high its own frame's middle is over the ground parked: its belly just off it.
pub const STANDS: f64 = HANG + 0.03;
const SINKS: f64 = 0.01;
pub const GEAR_LEAST: f64 = 1.62;
const FRICTION: f64 = 0.8;
const STEP: f64 = 1.0 / 240.0;
pub(crate) const FIRM: f64 = 0.25;
pub(crate) const G0: f64 = 9.80665;
pub const GUARD: f64 = 0.4;
const LOOKS_AHEAD: [f64; 5] = [0.25, 0.5, 1.0, 2.0, 3.0];
/// Going to hover, its push comes so many times as fast as going to flight (`Flight::shifts`): it slows down from the moment it is asked.
const SLOWS: f64 = 2.5;

/// On its way: how much of it is done (0 in, 1 out), how fast it goes.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Way {
    pub at: f64,
    pub speed: f64,
}
/// The same so long after, going to a place: gently away, gently to rest (today's `ships/ramp.ts` `rampOn`).
pub fn way_on(Way { at, speed }: Way, to: f64, after: f64, [seconds, ease]: [f64; 2]) -> Way {
    let sign = |v: f64| {
        if v > 0.0 {
            1.0
        } else if v < 0.0 {
            -1.0
        } else {
            v
        }
    };
    let top = 1.0 / (seconds - ease);
    let (left, pull) = (to - at, top / ease);
    let ahead = (left.abs() - (speed * sign(left)).max(0.0) * after).max(0.0);
    let most = sign(left) * top.min((2.0 * pull * ahead).sqrt());
    let next = speed + (most - speed).min(pull * after).max(-pull * after);
    let on = at + ((speed + next) / 2.0) * after;
    if (to - on) * left <= 0.0 || (to - on).abs() < 1e-9 {
        return Way { at: to, speed: 0.0 };
    }
    if on <= 0.0 || on >= 1.0 { Way { at: on.min(1.0).max(0.0), speed: 0.0 } } else { Way { at: on, speed: next } }
}

/// It: which ship it is (`craft`), and the numbers it goes by, the game's for that ship but for one being tried; its own frame's middle on the chart; its speed there, m/s; how it is turned (its own frame to the chart's); its turning about its own axes
/// (across to its left, up, along to its nose), radians a second; powered, and how far its power has come up; asleep (nothing moving it, nothing
/// asked); some of its belly on the ground; its push ahead now; in flight mode, and how far its pods are out; what it felt over the last beat, all
/// that pushed it but the pull, and of that its drive's alone, m/s²; how far its nose is turned ahead of its path, radians about its own axes (`Flight::trails`); whether its push
/// is eased still, its mode just changed; in flight mode, the floor it keeps over the land (`low`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub craft: Craft,
    pub numbers: &'static Numbers,
    pub at: V3,
    pub v: V3,
    pub q: Q,
    pub w: V3,
    pub on: bool,
    pub drive: f64,
    pub asleep: bool,
    pub touching: bool,
    pub ahead: f64,
    pub flies: bool,
    pub pods: Way,
    /// (None till it has been flown a beat.)
    pub felt: Option<V3>,
    pub drove: V3,
    pub lags: V3,
    pub eases: bool,
    pub floor: Option<Floor>,
    /// Its pods kept in whatever it is asked: a door of its is in their way yet.
    pub held: bool,
}
/// What is asked of it, each from -1 to 1: ahead, aside, up; turned round, nose up or down, rolled.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Ask {
    pub throttle: f64,
    pub strafe: f64,
    pub lift: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
}
/// Another body about it, out of the air: the way out from its middle where the ship is, how high the ship is over it, m, how fast the body
/// itself goes that way.
#[derive(Clone, Copy, Debug)]
pub struct Near {
    pub way: V3,
    pub height: f64,
    pub goes: f64,
}
/// Where it is in the world: its pull, m/s²; the land's height on the chart, and what its radio altimeter meets there (the land's unless given); the
/// tops of what stands on it, which flight mode keeps over (none unless given); the fastest it goes there; its sea's height; the fastest its air lets
/// it go so high; what pulls it as it falls freely (straight down unless given); the top of its air; other bodies about it; what else carries it; how
/// fast it may close on its world's ground while that carries it; what its flight computer holds its speed against.
pub struct World<'a> {
    pub gravity: f64,
    pub ground: &'a dyn Fn(f64, f64) -> f64,
    pub radio: Option<&'a dyn Fn(f64, f64) -> f64>,
    pub stands: Option<Standing<'a>>,
    pub fastest: Option<f64>,
    pub sea: Option<f64>,
    pub air: Option<&'a dyn Fn(f64) -> f64>,
    pub field: Option<&'a dyn Fn(V3, V3) -> V3>,
    pub top: Option<f64>,
    pub bodies: &'a [Near],
    pub drift: Option<V3>,
    pub closes: Option<f64>,
    pub still: Option<V3>,
    /// In orbit mode: it goes for no speed, it is only pushed.
    pub coasts: bool,
}
impl<'a> World<'a> {
    /// A world of nothing but its pull and its land.
    pub fn plain(gravity: f64, ground: &'a dyn Fn(f64, f64) -> f64) -> World<'a> {
        World { gravity, ground, radio: None, stands: None, fastest: None, sea: None, air: None, field: None, top: None, bodies: &[], drift: None, closes: None, still: None, coasts: false }
    }
}

pub(crate) fn add(a: V3, b: V3, k: f64) -> V3 {
    [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k]
}
pub(crate) fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub(crate) fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// Its turn as a matrix, column by column (its x, y, z on the chart).
pub fn matrix_of([w, x, y, z]: Q) -> [f64; 9] {
    [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y + w * z),
        2.0 * (x * z - w * y),
        2.0 * (x * y - w * z),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z + w * x),
        2.0 * (x * z + w * y),
        2.0 * (y * z - w * x),
        1.0 - 2.0 * (x * x + y * y),
    ]
}
pub fn out_of(r: &[f64; 9], p: V3) -> V3 {
    [r[0] * p[0] + r[3] * p[1] + r[6] * p[2], r[1] * p[0] + r[4] * p[1] + r[7] * p[2], r[2] * p[0] + r[5] * p[1] + r[8] * p[2]]
}
pub fn into(r: &[f64; 9], p: V3) -> V3 {
    [r[0] * p[0] + r[1] * p[1] + r[2] * p[2], r[3] * p[0] + r[4] * p[1] + r[5] * p[2], r[6] * p[0] + r[7] * p[1] + r[8] * p[2]]
}
/// Turned round the chart's up, so far, radians.
pub fn round_up(yaw: f64) -> Q {
    [cos(yaw / 2.0), 0.0, sin(yaw / 2.0), 0.0]
}
pub fn times(a: Q, b: Q) -> Q {
    [
        a[0] * b[0] - a[1] * b[1] - a[2] * b[2] - a[3] * b[3],
        a[0] * b[1] + a[1] * b[0] + a[2] * b[3] - a[3] * b[2],
        a[0] * b[2] - a[1] * b[3] + a[2] * b[0] + a[3] * b[1],
        a[0] * b[3] + a[1] * b[2] - a[2] * b[1] + a[3] * b[0],
    ]
}
pub fn unit(q: Q) -> Q {
    let n = match length(q) {
        0.0 => 1.0,
        n => n,
    };
    q.map(|c| c / n)
}

impl Body {
    /// Asleep where it is parked: level, its floor so high over the ground there (`at`: its foot), turned so far round.
    pub fn parked(at: V3, yaw: f64) -> Body {
        Body::parked_as(Craft::Jumper, at, yaw)
    }
    pub fn parked_as(craft: Craft, at: V3, yaw: f64) -> Body {
        Body {
            craft,
            numbers: craft.numbers(),
            at: [at[0], at[1] + craft.shape().stands, at[2]],
            v: [0.0; 3],
            q: round_up(yaw),
            w: [0.0; 3],
            on: false,
            drive: 0.0,
            asleep: true,
            touching: true,
            ahead: 0.0,
            flies: false,
            pods: Way::default(),
            felt: None,
            drove: [0.0; 3],
            lags: [0.0; 3],
            eases: false,
            floor: None,
            held: false,
        }
    }
    /// Its engine on or off: on, it comes up and takes hold where it is, in the mode it had (the owner, 2026-12-25: "the jumper should remember its state");
    /// off, at once, anywhere. Come to rest on the ground with it off, it is in hover again (`flown`).
    pub fn running(&self, on: bool) -> Body {
        Body { on, drive: if on { self.drive } else { 0.0 }, asleep: self.asleep && !(on && self.flies), ..*self }
    }
    /// Its flight mode, its pods out, or hover, pods in: flight only powered, at any height, set down too (the owner, 2026-12-24: "remove the minimum height
    /// limitation too to enter flight mode"): nearer the land than flight keeps (`Flight::high`), it climbs there by itself.
    pub fn flight_mode(&self, flies: bool) -> Body {
        let flies = flies && self.on;
        Body { flies, asleep: self.asleep && !flies, ..*self }
    }
    /// How high its belly is over the height it keeps over the land ahead, its floor's, m; none where it keeps none: hovering, its engine off, high up.
    pub fn over_floor(&self) -> Option<f64> {
        self.floor.filter(|_| self.on).map(|l| self.at[1] - self.shape().stands - self.flight().high[0] - l.high)
    }
    /// How high its belly is over the ground under it, m (0 resting).
    pub fn height_over(&self, ground: &dyn Fn(f64, f64) -> f64) -> f64 {
        let r = matrix_of(self.q);
        self.shape().feet.iter().map(|foot| add(self.at, out_of(&r, *foot), 1.0)).map(|p| p[1] - ground(p[0], p[2])).fold(f64::INFINITY, f64::min)
    }
}
/// How hard it brakes for what it closes on, m/s²; the most it closes on what is so far under it, braking so.
pub fn guard_of(f: &Flight) -> f64 {
    GUARD * f.bear * G0
}
pub fn closing_at(height: f64, brake: f64) -> f64 {
    (2.0 * brake.max(0.0) * height.max(0.0)).sqrt()
}
/// How hard it speeds up ahead at such a speed and slows, m/s², so high over the land (`Flight::builds`).
pub fn builds_at(speed: f64, height: f64, f: &Flight) -> [f64; 2] {
    let ([from, over, on, back], k) = (f.builds, well_at(height, f));
    [(from + speed.abs() / over).min(on * k), back * k]
}
/// How many times its speeds near the ground it goes so high over the land; and, pods out, far higher.
pub fn speeds_at(height: f64, f: &Flight) -> f64 {
    f.high[2].max(1.0).min(1.0 + (height - f.high[0]).max(0.0) / f.high[1].max(0.1))
}
pub fn well_at(height: f64, f: &Flight) -> f64 {
    let [each, over] = f.well;
    1.0 + crate::drive::counted(height, [f.high[0], over]) / each / f.open.forward
}
/// What is left of its turning right, left, up and down so fast, m/s: the faster it goes, the less.
pub fn turns_at(speed: f64, f: &Flight) -> f64 {
    let [half, least] = f.turns;
    least + (1.0 - least) / (1.0 + speed / half)
}
/// Its ways' and turns' limits now (m/s, radians a second), its least speed ahead, how hard it goes for a speed, its ease, how soon it comes to it.
struct Now {
    l: Limits,
    least: f64,
    reach: f64,
    ease: f64,
    settles: f64,
}
/// Its ways' and turns' limits so high over the land, its pods so far out, with nothing else limiting it; and its least speed ahead there.
pub fn limits_of(f: &Flight, height: f64, open: f64) -> (Limits, f64) {
    let now = limits_at(f, height, height, open, f64::INFINITY, f64::INFINITY);
    (now.l, now.least)
}
/// (`high`: the same height, no more than where space begins.)
fn limits_at(f: &Flight, height: f64, high: f64, open: f64, fastest: f64, air: f64) -> Now {
    let (c, o) = (&f.closed, &f.open);
    let rad = core::f64::consts::PI / 180.0;
    let (k, kw, most) = (speeds_at(height, f), well_at(high, f), fastest.min(air));
    let mix = |a: f64, b: f64| most.min(a + (b - a) * open);
    Now {
        l: Limits {
            up: mix(c.up * k, o.up * kw),
            down: mix(c.down * k, o.down * kw),
            forward: mix(c.forward * k, o.forward * kw),
            back: c.back * k * (1.0 - open),
            side: mix(c.side * k, o.side * kw),
            yaw: (c.yaw + (o.yaw - c.yaw) * open) * rad,
            pitch: (c.pitch + (o.pitch - c.pitch) * open) * rad,
            roll: (c.roll + (o.roll - c.roll) * open) * rad,
        },
        least: most.min(f.least * kw) * open,
        reach: f.reach + (f.open_reach - f.reach) * open,
        ease: f.ease + (f.open_ease - f.ease) * open,
        settles: FIRM + (f.settles - FIRM) * open,
    }
}

/// What a beat's steps share: its numbers, the world, what is asked; its limits there, how fast it must rise to clear the land, its power, its
/// height over what it closes on, how fast that rises, its height over the land (no more than where space begins), where it began, whether it keeps to a floor laid ahead of it;
/// its mass, its legs' spring and damping; how long its path trails its nose, s; whether its push is eased.
struct Beat<'a> {
    f: &'a Flight,
    shape: &'a Shape,
    world: &'a World<'a>,
    ask: &'a Ask,
    lim: Now,
    rise: f64,
    drive: f64,
    over: f64,
    lifts: f64,
    high: f64,
    from: V3,
    flies: bool,
    laid: bool,
    m: f64,
    k: f64,
    c: f64,
    trails: f64,
    shifts: bool,
}
/// It as a step leaves it.
#[derive(Clone, Copy)]
struct Moving {
    at: V3,
    v: V3,
    q: Q,
    w: V3,
    lags: V3,
}
impl Beat<'_> {
    /// The ground under each of its belly's points: pressed into it, a spring and its damping; along it, friction, no more than so much of its
    /// weight. Its push added to what pushes it already, its twist, and whether any of it touches.
    fn pressed(&self, r: &[f64; 9], b: &Moving, mut force: V3) -> (V3, V3, bool) {
        let (mut torque, mut touching) = ([0.0; 3], false);
        for foot in self.shape.feet {
            let arm = out_of(r, foot);
            let p = add(b.at, arm, 1.0);
            let sunk = (self.world.ground)(p[0], p[2]) - p[1];
            touching |= sunk > -0.03;
            if sunk <= 0.0 {
                continue;
            }
            let pv = add(b.v, out_of(r, cross(b.w, foot)), 1.0);
            let up = (self.k * sunk.min(0.5) - self.c * pv[1]).max(0.0);
            let side = [-pv[0] * self.c, 0.0, -pv[2] * self.c];
            let (most, s) = (FRICTION * up, length([side[0], side[2]]));
            let kept = if s > most && s > 0.0 { [(side[0] * most) / s, 0.0, (side[2] * most) / s] } else { side };
            let push = [kept[0], up, kept[2]];
            force = add(force, push, 1.0);
            torque = add(torque, cross(add(arm, out_of(r, self.shape.heavy), -1.0), push), 1.0);
        }
        (force, torque, touching)
    }
    /// What is asked, as speeds along its own ways (its path trailing its nose, `nose` how fast it goes that way): never closing on the ground, nor on another
    /// body, faster than it could stop from in time; whether that held it.
    fn wanted(&self, r: &[f64; 9], b: &Moving, nose: f64, i: f64, h: f64) -> (V3, bool) {
        let (ask, lim) = (self.ask, &self.lim);
        let ahead = if self.flies {
            lim.least + ask.throttle.max(0.0).min(1.0) * (lim.l.forward - lim.least).max(0.0)
        } else if ask.throttle >= 0.0 {
            ask.throttle * lim.l.forward
        } else {
            ask.throttle * lim.l.back
        };
        // (What it has of that in a moment: it comes to it evenly, never to stop dead there. What holds it back below is met all the same.)
        let ahead = nose + (ahead - nose) * (FIRM / lim.settles);
        let mut want = [-ask.strafe * lim.l.side, if ask.lift >= 0.0 { ask.lift * lim.l.up } else { ask.lift * lim.l.down }, ahead];
        if self.trails > 0.0 {
            want = add(want, [-b.lags[1], b.lags[0], 0.0], nose);
        }
        let mut held = false;
        if self.rise > f64::NEG_INFINITY {
            let out = out_of(r, want);
            if out[1] < self.rise {
                want = into(r, [out[0], self.rise, out[2]]);
            }
        }
        for (near, closes) in self.near() {
            let out = out_of(r, want);
            let most = self.closing(b, &near, closes, i * h);
            let toward = dot(out, near.way) - near.goes;
            if toward < most {
                want = into(r, add(out, near.way, most - toward));
                held = true;
            }
        }
        (want, held)
    }
    /// All it may close on: what is under it, the other bodies about; how fast it may on each at the most, if that is told.
    fn near(&self) -> impl Iterator<Item = (Near, Option<f64>)> + '_ {
        let others = self.world.bodies.iter().map(|o| (Near { height: o.height - self.f.high[0], ..*o }, None));
        core::iter::once((self.ground(), self.world.closes)).chain(others)
    }
    /// In orbit mode (the owner, 2026-12-26: "maintain its velocity, with the current hover mode acceleration for fine tuning"): pushed each way asked as hard as
    /// hover pushes, and no more: what speed it has is kept, the pull is not met. (What it goes straight at too fast, `drive::coasts_on` sees to: held off here
    /// whatever it closed on, it was braked by worlds it only went by.)
    fn coasting(&self, r: &[f64; 9], h: f64, ahead: f64) -> (V3, f64) {
        let (ask, lim, l) = (self.ask, &self.lim, &self.lim.l);
        let ways = [-ask.strafe * l.side, ask.lift * if ask.lift >= 0.0 { l.up } else { l.down }, ask.throttle * if ask.throttle >= 0.0 { l.forward } else { l.back }];
        let mut a = ways.map(|v| v / lim.reach);
        // (Eased from what it was pushed ahead, but no harder than hover pushes: as its drive let go of it that was thousands of m/s², and went on.)
        let most = l.forward / lim.reach;
        let (step, was) = (most / lim.ease.max(h) * h, ahead.min(most).max(-most));
        a[2] = was + (a[2] - was).min(step).max(-step);
        (out_of(r, a), a[2])
    }
    /// How its turning changes, as asked.
    fn turned(&self, b: &Moving) -> V3 {
        let (ask, l, reach) = (self.ask, &self.lim.l, self.f.turn_reach);
        let turn = [-ask.pitch * l.pitch, -ask.yaw * l.yaw, ask.roll * l.roll];
        let fast = [l.pitch / reach, l.yaw / reach, l.roll / reach];
        [0, 1, 2].map(|j| self.drive * ((turn[j] - b.w[j]) / FIRM).min(fast[j]).max(-fast[j]))
    }
    /// What it closes on under it: the ground, or in flight its floor and the height it keeps over that.
    fn ground(&self) -> Near {
        Near { way: [0.0, 1.0, 0.0], height: self.over, goes: self.lifts }
    }
    /// How fast it may go from a body (less than nothing: towards it), so far into its beat: no faster than it could stop from in time.
    fn closing(&self, b: &Moving, near: &Near, closes: Option<f64>, into: f64) -> f64 {
        let carried = self.world.drift.map_or(0.0, |d| dot(d, near.way));
        let height = near.height + dot(add(b.at, self.from, -1.0), near.way) - near.goes * into;
        let stops = closing_at(height + (dot(b.v, near.way) + carried - near.goes).min(0.0) * FIRM, guard_of(self.f));
        closes.map_or_else(|| (-stops - carried.min(0.0)).min(0.0), |c| -stops.min(c))
    }
    /// Its drive: what is asked reached as fast as it can, the pull met. Its push, m/s², its turning's change, its push ahead from now on, and whether that
    /// was eased.
    fn driven(&self, r: &[f64; 9], b: &Moving, fall: V3, (i, h): (f64, f64), ahead: f64) -> (V3, V3, f64, bool) {
        if self.world.coasts {
            let (push, on) = self.coasting(r, h, ahead);
            return (push, self.turned(b), on, false);
        }
        let (ask, lim, f) = (self.ask, &self.lim, self.f);
        let held = self.world.still.map_or(b.v, |s| add(b.v, s, -1.0));
        let own = into(r, held);
        let (want, guarded) = self.wanted(r, b, own[2], i, h);
        let drifts = |j: usize| want[j].abs() < own[j].abs() || want[j] * own[j] < 0.0;
        let grip = |j: usize| if drifts(j) { lim.reach.min(f.grip) } else { lim.reach };
        let mut most = [
            lim.l.side.max(own[0].abs()) / grip(0),
            (if ask.lift >= 0.0 { lim.l.up } else { lim.l.down }).max(own[1].abs()) / grip(1),
            (if ask.throttle >= 0.0 || self.flies { lim.l.forward } else { lim.l.back }).max(own[2].abs()) / lim.reach,
        ];
        if !guarded {
            let [on, back] = builds_at(own[2], self.high, f);
            most[2] = most[2].min(if (want[2] - own[2]) * own[2] < 0.0 && own[2].abs() > 1.0 { back } else { on });
        }
        let clears = self.rise > f64::NEG_INFINITY && !self.laid;
        if clears {
            let upward = into(r, [0.0, 1.0, 0.0]);
            (0..3).filter(|&j| upward[j].abs() > 0.2).for_each(|j| most[j] = f64::INFINITY);
        }
        let mut a = [0, 1, 2].map(|j| ((want[j] - own[j]) / FIRM).min(most[j]).max(-most[j]));
        if self.flies && !guarded {
            a[2] = a[2].min(f.gently[0]).max(-f.gently[1]);
        }
        if a[2] * ahead >= 0.0 && a[2].abs() > ahead.abs() && lim.ease > 0.0 {
            let sign = if a[2] > 0.0 {
                1.0
            } else if a[2] < 0.0 {
                -1.0
            } else {
                a[2]
            };
            a[2] = ahead + sign * (a[2].abs() - ahead.abs()).min((most[2] / lim.ease) * h);
        }
        // (As its mode changes, its push comes gently, and goes in time to be gone as it has the speed it goes for; but where the ground holds it.)
        let mut eased = false;
        if self.shifts && !guarded {
            let shifts = if self.flies { f.shifts } else { f.shifts * SLOWS };
            let left = (want[2] - own[2]) * lim.settles / FIRM;
            let most = (2.0 * shifts * left.abs()).sqrt().min(f.bear * G0);
            let soft = ahead + (a[2].min(most).max(-most) - ahead).min(shifts * h).max(-shifts * h);
            // (Slowing for hover, till it is there: its last metres a second went with a jolt.)
            eased = (soft - a[2]).abs() > 0.01 || !self.flies && left.abs() > 0.5;
            a[2] = soft;
        }
        // (Its path turned with its nose, or trailing it: as fast as it catches it up.)
        let bends = if self.trails > 0.0 { b.lags.map(|l| l / self.trails) } else { b.w };
        let carry = cross(out_of(r, bends), held);
        let mut asked = out_of(r, a);
        let strong = length(asked);
        if !clears && strong > f.bear * G0 {
            asked = add([0.0; 3], asked, (f.bear * G0) / strong);
        }
        if self.laid {
            // (By its floor it is held up, and up alone, as hard as that takes: by all its ways that point up at all, as today's, it was thrown forward too
            // with its nose down.)
            let near = self.ground();
            let aim = self.rise.max(near.goes + self.closing(b, &near, self.world.closes, i * h));
            let most = if self.rise > f64::NEG_INFINITY { f64::INFINITY } else { f.bear * G0 };
            asked[1] = asked[1].max(((aim - held[1]) / FIRM - carry[1]).min(most));
        }
        let push = add(add(asked, carry, 1.0), fall, -1.0);
        (push, self.turned(b), a[2], eased)
    }
}

/// What it may do now, its pods so far out: kept out in orbit mode, it goes and turns as with them in; going to hover, its speeds are hover's at once, its pods still on their
/// way in, and its turning goes with them.
fn limits_with(b: &Body, f: &Flight, pods: f64, limits: &dyn Fn(f64) -> Now) -> Now {
    let lim = limits(if f.wings_out && !b.flies { 0.0 } else { pods.max(0.0).min(1.0) });
    if b.flies || f.shifts == f64::INFINITY || pods <= 0.0 {
        return lim;
    }
    let (now, Limits { yaw, pitch, roll, .. }) = (limits(0.0), lim.l);
    Now { l: Limits { yaw, pitch, roll, ..now.l }, ..now }
}
/// It, `dt` s on, asked so much of each way and turn, where it is in the world (today's `flown`).
pub fn flown(b: &Body, ask: &Ask, world: &World, dt: f64, f: &Flight) -> Body {
    let shape = b.shape();
    const INF: f64 = f64::INFINITY;
    let drive = if b.on { (b.drive + dt / f.power_up.max(0.05)).min(1.0) } else { 0.0 };
    let pods = if drive > 0.0 { way_on(b.pods, if (b.flies || f.wings_out) && !b.held { 1.0 } else { 0.0 }, dt, shape.pods) } else { b.pods };
    // (At rest, all but its pods: its engine stopped with them half out, they go in once it is on again.)
    if b.asleep && !(b.on && ask.lift > 0.02) {
        return Body { drive, pods, ..*b };
    }
    let radio = world.radio.unwrap_or(world.ground);
    let clear = b.height_over(radio);
    let high = clear.max(0.0);
    let altitude = world.sea.map_or(high, |sea| (b.at[1] - shape.stands - sea).max(0.0));
    let limits = |open: f64| limits_at(f, high, high.min(world.top.unwrap_or(INF)), open, world.fastest.unwrap_or(INF), world.air.map_or(INF, |a| a(altitude)));
    let mut lim = limits_with(b, f, pods.at, &limits);
    // (The faster it goes, its drive's part with it, the less it turns and the longer its path trails.)
    let goes = add(add(b.v, world.still.unwrap_or([0.0; 3]), -1.0), world.drift.unwrap_or([0.0; 3]), 1.0);
    let turns = turns_at(length(goes), f);
    (lim.l.yaw, lim.l.pitch) = (lim.l.yaw * turns, lim.l.pitch * turns);
    // (Its pods still moving, or its push not yet all it would be.)
    let moves = f.shifts < INF && drive > 0.0 && (pods.at - if b.flies || f.wings_out { 1.0 } else { 0.0 }).abs() > 0.0;
    let mut eases = moves || b.eases && drive > 0.0;
    // (The height flight keeps comes with its pods: no jump from the ground.)
    let keeps = if f.shifts < INF { f.high[0] * pods.at } else { f.high[0] };
    let belly = b.at[1] - shape.stands;
    let over = Over { land: radio, under: belly - clear, stands: world.stands, belly, keeps };
    let mut floor = if b.on && b.flies && f.avoids && f.shifts < INF { Floor::beat(b.floor, b.at, b.v, &over, dt) } else { None };
    // (What it closes on: the ground; in flight, its floor and the height it keeps over that, and it climbs back over it; nothing, let go into it.)
    let (mut rise, mut lifts, mut over) = (-INF, 0.0, if !b.flies { high } else if f.avoids { high - keeps } else { INF });
    if let Some(l) = floor {
        (lifts, over) = (l.climbs_in(FIRM), belly - keeps - l.high);
        rise = if over < 0.0 { lifts - over / 0.6 } else { -INF };
    } else if b.flies && f.shifts == INF {
        rise = clears_as_today(b, radio, keeps, high);
    }
    let (m, g, feet) = (f.mass.max(100.0), world.gravity, shape.feet.len() as f64);
    let k = (m * g.max(GEAR_LEAST)) / feet / SINKS;
    let (c, trails, laid) = (2.0 * 0.7 * (k * (m / feet)).sqrt(), f.trails / turns, floor.is_some());
    let beat = Beat { f, shape, world, ask, lim, rise, drive, over, lifts, high: high.min(world.top.unwrap_or(INF)), from: b.at, flies: b.flies, laid, m, k, c, trails, shifts: eases };
    let (sq, [wide, tall, long]) = (|x: f64| power(x, 2.0), shape.size);
    let inertia = [(m / 12.0) * (sq(tall) + sq(long)), (m / 12.0) * (sq(wide) + sq(long)), (m / 12.0) * (sq(wide) + sq(tall))];
    let mut now = Moving { at: b.at, v: b.v, q: b.q, w: b.w, lags: b.lags };
    let (mut touching, mut ahead, mut felt, mut drove) = (false, b.ahead, [0.0; 3], [0.0; 3]);
    let n = (dt / STEP).ceil().max(1.0).min(40.0);
    let h = dt / n;
    for i in 0..n as u32 {
        let r = matrix_of(now.q);
        let fall = world.field.map_or([0.0, -g, 0.0], |field| field(now.at, now.v));
        let (mut force, torque, touches) = beat.pressed(&r, &now, [fall[0] * m, fall[1] * m, fall[2] * m]);
        touching = touches;
        let mut spin = [0.0; 3];
        if drive > 0.0 && !(touching && ask.lift <= 0.02 && !b.flies) {
            let (push, turned, on, soft) = beat.driven(&r, &now, fall, (f64::from(i), h), ahead);
            (spin, ahead, eases) = (turned, on, moves || soft);
            force = add(force, push, beat.m * drive);
            drove = add(drove, push, (drive * h) / dt);
            if beat.trails > 0.0 {
                now.lags = [0, 1, 2].map(|j| now.lags[j] + (now.w[j] - now.lags[j] / beat.trails) * h);
            }
        } else {
            (ahead, now.lags) = (0.0, [0.0; 3]);
        }
        let t = into(&r, torque);
        let gyro = cross(now.w, [inertia[0] * now.w[0], inertia[1] * now.w[1], inertia[2] * now.w[2]]);
        now.w = [0, 1, 2].map(|j| now.w[j] + ((t[j] - gyro[j]) / inertia[j] + spin[j]) * h);
        felt = add(felt, add(force, fall, -m), h / dt / m);
        now.v = add(now.v, force, h / m);
        now.at = add(now.at, now.v, h);
        let turning = times(now.q, [0.0, now.w[0], now.w[1], now.w[2]]);
        now.q = unit([0, 1, 2, 3].map(|j| now.q[j] + turning[j] * (h / 2.0)));
    }
    if let Some(l) = &mut floor {
        l.gone(b.v, now.v, dt);
    }
    let still = touching && length(now.v) < 0.05 && length(now.w) < 0.02 && !(drive > 0.0 && (ask.lift > 0.02 || b.flies));
    let rest = |v: V3| if still { [0.0; 3] } else { v };
    Body {
        craft: b.craft,
        numbers: b.numbers,
        held: b.held,
        at: now.at,
        v: rest(now.v),
        q: now.q,
        w: rest(now.w),
        on: b.on,
        drive,
        // (Set down in hover with its engine on too: awake, a jolt of its ground threw it up, and its hover held it there, tilted, nobody in it: ticket 261.)
        asleep: still && (!b.on || b.asleep || !b.flies),
        touching,
        felt: Some(felt),
        drove,
        // (Set down for good with its engine off, it is to be lifted off again, not to fly off along the ground.)
        flies: b.flies && (b.on || !still),
        pods,
        ahead: if drive > 0.0 && !still { ahead } else { 0.0 },
        lags: rest(now.lags),
        eases,
        floor,
    }
}
/// How fast it must climb to clear the land ahead as the web game's does (`Flight::stiff`): by the highest of five places on its way.
fn clears_as_today(b: &Body, radio: &dyn Fn(f64, f64) -> f64, keeps: f64, high: f64) -> f64 {
    let near = if high < keeps { (keeps - high) / 0.6 } else { f64::NEG_INFINITY };
    let rise = LOOKS_AHEAD.iter().fold(near, |rise, s| rise.max((keeps + b.shape().stands + radio(b.at[0] + b.v[0] * s, b.at[2] + b.v[2] * s) - b.at[1]) / s));
    if rise <= 0.0 && high >= keeps { f64::NEG_INFINITY } else { rise }
}

/// Newton's on the chart (today's `chartField`): its planet's pull towards its middle, as the square of how far it is (`gravity` at its `radius`);
/// what the chart's curving takes from a way that goes straight, the chart being the planet's sphere laid out; and the planet turning under it
/// (`spin`, its turning on the chart there, radians a second).
pub fn chart_field(gravity: f64, radius: f64, spin: V3) -> impl Fn(V3, V3) -> V3 {
    move |at, v| {
        let r = radius + at[1];
        let k = r / radius;
        let turned = spun(spin, [v[0] * k, v[1], v[2] * k], [0.0, r, 0.0]);
        [(-2.0 * v[1] * v[0]) / r + turned[0] / k, (k * k * (v[0] * v[0] + v[2] * v[2])) / r - gravity / (k * k) + turned[1], (-2.0 * v[1] * v[2]) / r + turned[2] / k]
    }
}
/// A turning frame's own pull on what moves in it (`v` its speed in it, `p` where it is from its axis's point): Coriolis's and the centrifugal's.
pub fn spun(spin: V3, v: V3, p: V3) -> V3 {
    let (c, cc) = (cross(spin, v), cross(spin, cross(spin, p)));
    [-2.0 * c[0] - cc[0], -2.0 * c[1] - cc[1], -2.0 * c[2] - cc[2]]
}

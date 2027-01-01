//! The way to a place, and how long it still is (docs/rust-plan/16-flying-better/05-speed-read-and-the-arrival.md): round what stands between, then down
//! to it; gone down in thought by the same rules as the flight's (`drive`, `space`, `air`). It reads the flight and changes nothing in it. Pure.
use base::sums::{acos, cos, length, sin};

use crate::drive::{Meets, counted, from_rest, grows_in, level_at, space_most_of};
use crate::flying::{BODIES, Here, meets, tops};
use crate::ship::{Flight, V3, add, builds_at, closing_at, dot, guard_of};
use crate::space::{Body, FALL, Which, held_for};

/// A place gone to: where it is from its world's middle in the land's frame, m; the body it is, or that it is on; how far from that body's middle it is
/// come to, m (a place on it: its ground and so much over it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct To {
    pub on: Which,
    pub at: V3,
    pub from_middle: f64,
    /// A place of its ground, come down to; else a body, come over.
    pub ground: bool,
}
/// Over a body with no place picked it stops so high, m, and no lower than so many times as high as space begins over it; over a place of the ground, so
/// high.
const OVER_BODY: f64 = 100_000.0;
const OVER_TOP: f64 = 1.25;
pub const OVER_PLACE: f64 = 30.0;

/// A body gone round is passed so many times as high as space begins over it: where space mode has wholly come in, so that a long way round goes fast.
const CLEAR: f64 = 2.0;
/// To a place of its ground no farther than so far, m, it goes as high as it is; past that, up to a share of what is more, at `CLEAR` at the most.
const LEVEL: f64 = 5_000.0;
const G: f64 = 9.806_65;
const RISES: f64 = 0.25;
/// So many pieces at the most.
const PIECES: usize = 8;
/// Down to a place of the ground it comes in low the last so far, m, so high over it, m.
const LAST: f64 = 700.0;
const LOW: f64 = 30.0;
/// It slows for such a place by so much of what flight mode can, down to so fast, m/s, so far from it, m: from there it goes on in hover, to a stop so far
/// from it, m, taking what is left in so long, s, no slower than so much till it is there.
/// Farther than its engines alone take to slow, its drive's part more: from so far, m, wholly over so much more.
const SLOWS: f64 = 0.3;
const DRIVEN: [f64; 2] = [16_000.0, 8_000.0];
const COMES: f64 = 45.0;
pub const HOVERS: f64 = 220.0;
pub const BESIDE: f64 = 25.0;
pub const EASES: f64 = 2.0;
const CREEPS: f64 = 1.0;
/// Hovering in, it is there as if it took what is left in so long, s: what it asks for, and its engines after it.
const SETTLES: f64 = 3.0;
/// Out of the air it goes no faster than would take it to where it stops in so long, s. Over a body, so near where it stops, m, it turns level and comes to a
/// stop: from so fast, m/s, in so long, s; from less, by the root of it.
pub const NEARS_OUT: f64 = 2.5;
pub const LEVELS: f64 = 4_000.0;
const STOPS: [f64; 2] = [1_800.0, 14.5];

fn minus(a: V3, b: V3) -> V3 {
    add(a, b, -1.0)
}
fn times(a: V3, k: f64) -> V3 {
    a.map(|c| c * k)
}
fn unit(a: V3) -> V3 {
    let n = length(a);
    if n > 0.0 { a.map(|c| c / n) } else { [0.0, 1.0, 0.0] }
}
/// A way turned towards another (both a unit long, `apart` radians between them) by `by` radians.
fn towards(a: V3, b: V3, apart: f64, by: f64) -> V3 {
    if apart < 1e-9 {
        return a;
    }
    let s = sin(apart);
    // (Straight across: any way round is as short; one is taken.)
    if s.abs() < 1e-6 {
        let aside = unit(if a[1].abs() < 0.9 { [a[2], 0.0, -a[0]] } else { [0.0, -a[2], a[1]] });
        return [0, 1, 2].map(|k| a[k] * cos(by) + aside[k] * sin(by));
    }
    [0, 1, 2].map(|k| (a[k] * sin(apart - by) + b[k] * sin(by)) / s)
}

/// A piece of the way: straight from a place to another, or round a body's middle, from a way out of it to another (each a unit long, so many radians
/// apart), so far from it.
#[derive(Clone, Copy, Debug)]
enum Piece {
    Straight(V3, V3),
    Round { middle: V3, from: V3, to: V3, apart: f64, far: f64 },
}
impl Piece {
    fn long(&self) -> f64 {
        match self {
            Piece::Straight(a, b) => length(minus(*b, *a)),
            Piece::Round { apart, far, .. } => apart * far,
        }
    }
    /// Where it is so far along it, and which way it goes there.
    fn at(&self, gone: f64) -> (V3, V3) {
        match *self {
            Piece::Straight(a, b) => {
                let way = unit(minus(b, a));
                (add(a, way, gone), way)
            }
            Piece::Round { middle, from, to, apart, far } => {
                let by = gone / far.max(1.0);
                let out = towards(from, to, apart, by);
                // (Its way on, square to its way out: towards where it is a hair later.)
                let next = towards(from, to, apart, by + 1e-4);
                (add(middle, out, far), unit(minus(next, out)))
            }
        }
    }
}
/// The way there: straight from where one is to the place, and round what stands between: up to where it is clear of it, as steep as it is long, round,
/// and as steep down.
#[derive(Clone, Copy, Debug)]
pub struct Route {
    pieces: [Piece; PIECES],
    count: usize,
    end: V3,
    ground: bool,
    pub long: f64,
}
impl Route {
    /// From a place to another, by what the trip is gone down by: the way it is flown by.
    pub fn of(from: V3, to: &To, rules: &Rules) -> Route {
        Route::by(from, to, rules, 0.0)
    }
    /// The way it goes as it flies that one, for how long it takes: too fast to turn down where that does, it goes straight on for so long, and comes down steeper.
    pub fn told(from: V3, to: &To, rules: &Rules) -> Route {
        Route::by(from, to, rules, LAGS)
    }
    fn by(from: V3, to: &To, rules: &Rules, lags: f64) -> Route {
        let mut r = Route { pieces: [Piece::Straight(from, from); PIECES], count: 0, end: from, ground: to.ground, long: 0.0 };
        let home = rules.met().find(|(b, _)| b.key == to.on);
        let middle = home.map_or([0.0; 3], |(b, _)| b.at);
        if to.ground {
            // (Over it first, back along the way it comes by, then down to it.)
            let (up, here) = (unit(minus(to.at, middle)), minus(from, middle));
            let (radius, is) = (to.from_middle, length(here));
            let apart = acos(dot(up, unit(here)).clamp(-1.0, 1.0));
            let clear = home.map_or(0.0, |(_, m)| CLEAR * m.top);
            let high = (RISES * (apart * radius - LEVEL)).max(is - radius).clamp(0.0, clear);
            let back = |far: f64, high: f64| add(middle, towards(up, unit(here), apart, (far / radius).min(apart)), radius + high);
            let low = home.map(|(b, _)| (b.key, radius + high - 1.0));
            if radius + high > is + 1.0 {
                r.climb(middle, unit(here), (up, apart), [is, radius + high]);
            }
            let down = back(LAST + (high - LOW).max(0.0), high);
            // (As fast as it may go there, level.)
            let on = if lags > 0.0 { lags * rules.may(down, unit(minus(up, times(unit(down), dot(up, unit(down)))))).most } else { 0.0 };
            r.round(r.end, back(LAST + (high - LOW - on).max(0.0), high), rules, low);
            if high > LOW && apart * radius > LAST {
                r.put(back(LAST, LOW));
            }
            r.put(add(middle, up, to.from_middle));
        } else {
            let end = add(middle, unit(minus(from, middle)), to.from_middle);
            r.round(from, end, rules, None);
        }
        r
    }
    /// Straight on to a place.
    fn put(&mut self, p: V3) {
        self.add(Piece::Straight(self.end, p), p);
    }
    fn add(&mut self, piece: Piece, end: V3) {
        if piece.long() > 0.0 && self.count < PIECES {
            self.pieces[self.count] = piece;
            (self.count, self.end, self.long) = (self.count + 1, end, self.long + piece.long());
        }
    }
    /// Up from so far from a middle to so far, along a way out of it (`is`) towards another, so far apart: how far round it then is, radians.
    fn climb(&mut self, middle: V3, is: V3, (to, apart): (V3, f64), [from, up]: [f64; 2]) -> f64 {
        let by = ((up - from) / from.max(1.0)).min(0.5 * apart);
        self.put(add(middle, towards(is, to, apart, by), up));
        by
    }
    /// On to `b`, round the first body met that stands between (`low`: one, and how near its middle it may be passed).
    fn round(&mut self, a: V3, b: V3, rules: &Rules, low: Option<(Which, f64)>) {
        let way = minus(b, a);
        let far = length(way);
        let mut met: Option<(f64, V3, f64)> = None;
        for (o, m) in rules.met() {
            let clear = low.filter(|l| l.0 == o.key).map_or(o.radius + CLEAR * m.top, |l| l.1);
            let (oa, ob) = (minus(a, o.at), minus(b, o.at));
            // (Never up only to come down to an end that is lower; lower than that where it begins, no lower than it is till it has climbed.)
            let clear = clear.min(length(ob));
            let least = clear.min(length(oa));
            let along = if far > 0.0 { -dot(oa, way) / (far * far) } else { 0.0 };
            if !(0.0..=1.0).contains(&along) || clear <= 0.0 {
                continue;
            }
            if length(add(oa, way, along)) < least * 0.999 && met.is_none_or(|was| along < was.0) {
                met = Some((along, o.at, clear));
            }
        }
        if let Some((_, middle, clear)) = met {
            let (oa, ob) = (minus(a, middle), minus(b, middle));
            let (ua, ub) = (unit(oa), unit(ob));
            let apart = acos(dot(ua, ub).clamp(-1.0, 1.0));
            // (Off the straight way where it touches the round, or up to it from under; back on to it where it leaves it.)
            let off = if length(oa) < clear { self.climb(middle, ua, (ub, apart), [length(oa), clear]) } else { acos((clear / length(oa)).min(1.0)) };
            let turns = (apart - off - acos((clear / length(ob)).min(1.0))).max(0.0);
            let (from, to) = (towards(ua, ub, apart, off), towards(ua, ub, apart, off + turns));
            self.put(add(middle, from, clear));
            self.add(Piece::Round { middle, from, to, apart: turns, far: clear }, add(middle, to, clear));
        }
        self.put(b);
    }
    /// Where it is so far along it, and which way it goes there.
    pub fn at(&self, gone: f64) -> (V3, V3) {
        let mut left = gone.max(0.0);
        for (k, piece) in self.pieces[..self.count].iter().enumerate() {
            let long = piece.long();
            if left <= long || k + 1 == self.count {
                return piece.at(left.min(long));
            }
            left -= long;
        }
        (self.end, [0.0, 1.0, 0.0])
    }
}

/// What the trip is gone down by: the bodies, the world it is by (its sea's radius, how space mode meets it, how fast flight mode hands over
/// there), the throttle, the jumper's numbers.
pub struct Rules<'a> {
    pub bodies: &'a [Body],
    pub throttle: f64,
    radius: f64,
    sea: f64,
    home: Meets,
    hands: f64,
    flight: &'a Flight,
    /// Where one is and where one goes, and how high the land is there over the sea, m: flight mode's speeds go by how high one is over it.
    lands: [(V3, f64); 2],
    /// How space mode meets each body, in their order.
    met: [Meets; BODIES],
}
/// What may be gone at a place, m/s; where its drive helps, how soon its speed grows and what it grows from (`grows_in`, `from_rest`); how soon it comes down
/// to it, s.
#[derive(Clone, Copy)]
struct May {
    most: f64,
    drives: Option<[f64; 2]>,
    falls: f64,
    /// Under where space begins, how hard its own engines speed it up and slow it down, m/s²; so high over the land.
    hard: f64,
    high: f64,
}
impl<'a> Rules<'a> {
    pub fn of(here: &'a Here, bodies: &'a [Body], throttle: f64, flight: &'a Flight) -> Rules<'a> {
        let (home, hands) = tops(here, flight);
        let mut met = [home; BODIES];
        for (m, b) in met.iter_mut().zip(bodies) {
            *m = meets(b, home, flight);
        }
        Rules { bodies, throttle, radius: here.radius, sea: here.radius + here.sea, home, hands, flight, lands: [([0.0; 3], 0.0); 2], met }
    }
    /// The same, the land so high over the sea where one is and where one goes.
    pub fn over_land(self, here: (V3, f64), there: (V3, f64)) -> Rules<'a> {
        Rules { lands: [here, there], ..self }
    }
    /// How high the land is taken to be at a place of the way, m over the sea.
    fn lies(&self, at: V3) -> f64 {
        let [(here, low), (there, high)] = self.lands;
        let (gone, left) = (length(minus(at, here)), length(minus(there, at)));
        low + (high - low) * gone / (gone + left).max(1.0)
    }
    /// The bodies, each with how space mode meets it.
    fn met(&self) -> impl Iterator<Item = (&'a Body, Meets)> {
        self.bodies.iter().zip(self.met.iter().copied())
    }
    /// How far from a body's middle it stops over it, with no place picked there, m.
    pub fn over(&self, of: Which) -> f64 {
        // (A star: at its edge.)
        self.met().find(|(b, _)| b.key == of).map_or(OVER_BODY, |(b, m)| if matches!(of, Which::Sun | Which::Star(_)) { crate::space::edge_of(b) } else { b.radius + m.ground + OVER_BODY.max(OVER_TOP * m.top) })
    }
    /// Its sea's radius, m; its own; the jumper's numbers.
    pub fn sea(&self) -> f64 {
        self.sea
    }
    pub fn radius(&self) -> f64 {
        self.radius
    }
    pub fn flight(&self) -> &Flight {
        self.flight
    }
    /// How fast flight mode goes level so high over the land, m/s: at no throttle, and at all of it.
    pub fn level(&self, height: f64) -> [f64; 2] {
        level_at(height, self.hands, self.flight)
    }
    fn may(&self, at: V3, ahead: V3) -> May {
        let high = length(at) - self.sea;
        let throttle = self.throttle.clamp(0.0, 1.0);
        // (By its own engines: what its height and what it closes on let it go; as hard as they push at the most.)
        let engines = (high < self.home.top).then(|| {
            let [least, level] = self.level(high - self.lies(at));
            let down = -dot(at, ahead) / length(at).max(1.0);
            let closes = if down > 0.0 { closing_at(high, guard_of(self.flight)) / down } else { f64::INFINITY };
            let most = level.min(closes);
            (least.min(most) + throttle * (most - least).max(0.0), (level / self.flight.open_reach).min(self.flight.bear * G))
        });
        let (own, hard) = engines.unwrap_or_default();
        if high < self.home.helps[0] {
            return May { most: own, drives: None, falls: self.flight.open_reach, hard, high };
        }
        let (most, by) = space_most_of(self.met(), at, ahead, self.flight);
        let drives = Some([grows_in(self.bodies, at, self.flight), from_rest(most)]);
        May { most: own.max(throttle * most), drives, falls: FALL * by.map_or(1.0, held_for).min(1.0), hard, high }
    }
    /// The fastest it nears a place of the ground it is to stop at, so far from it, so high over the land, m/s.
    pub fn nears(&self, left: f64, height: f64) -> f64 {
        if left <= HOVERS {
            return COMES.min(((left - BESIDE) / SETTLES).max(CREEPS));
        }
        let slows = (SLOWS * self.level(height)[1] / self.flight.open_reach).min(guard_of(self.flight));
        (COMES * COMES + 2.0 * slows * (left - HOVERS)).sqrt() + counted(left, DRIVEN) / self.flight.nears
    }
    /// Its speed after `ds` m from `v`, going for `to`.
    fn on(&self, v: f64, to: f64, m: &May, ds: f64) -> f64 {
        // (Slowed as hard as it can: it brings itself in so.)
        let (on, back) = (builds_at(v, m.high.min(self.home.top).max(0.0), self.flight)[0].min(m.hard), m.hard);
        let Some([time, rest]) = m.drives else {
            return if v <= to { (v * v + 2.0 * on * ds).sqrt().min(to) } else { (v * v - 2.0 * back * ds).max(0.0).sqrt().max(to) };
        };
        // (As fast as it nears what it goes for in so long: the same formula up and down, never past it.)
        let nears = |time: f64| {
            let b = ds / time - v;
            0.5 * (-b + (b * b + 4.0 * ds * to / time).sqrt())
        };
        if v <= to {
            // (Its drive's part by a share of its speed a second, its engines' beside it.)
            let drive = (v * v + 2.0 * rest / time * ds).sqrt().max(v + ds / time);
            (drive + (v * v + 2.0 * on * ds).sqrt() - v).min(to)
        } else {
            nears(m.falls).max(to)
        }
    }
}
/// So many places looked at on the way at the most; between two of them, so many smaller steps.
const LOOKS: usize = 96;
const STEPS: usize = 4;
/// A look farther than where it must be far slower is halved so many times at the most.
const HALVES: usize = 6;
/// It turns down after its way does by some so long, s.
const LAGS: f64 = 1.2;
/// Longer than this, s, it is not said: none.
const LONGEST: f64 = 6.0 * 3600.0;

/// How long a stop over a body takes from so fast, s.
fn stops(speed: f64) -> f64 {
    STOPS[1] * (speed / STOPS[0]).min(1.0).sqrt()
}
/// How long the way still is (`Route::told`), to a stop, s, at the throttle there is, from how one goes (m/s): none where one would not come there.
pub fn time_left(route: &Route, goes: V3, rules: &Rules) -> Option<f64> {
    // (Beside a place of the ground it is there; over a body, the last of it is its stop.)
    let long = route.long - if route.ground { BESIDE } else { LEVELS };
    if long <= 0.0 {
        return Some(if route.ground { 0.0 } else { stops(length(goes)) });
    }
    // (Its speed the way it is to go in a second: a last little climb before it is not where it goes.)
    let ahead = route.at(length(goes)).1;
    let (mut gone, mut v, mut time) = (0.0, dot(goes, ahead).max(1.0), 0.0);
    let see = |gone: f64| {
        let (at, ahead) = route.at(gone);
        let may = rules.may(at, ahead);
        let left = route.long - gone;
        // (Out of the air, nothing slows it for a place of the ground yet.)
        let slows = if !route.ground {
            left / NEARS_OUT
        } else if may.hard <= 0.0 {
            f64::INFINITY
        } else {
            rules.nears(left, length(at) - rules.sea - rules.lies(at))
        };
        May { most: may.most.min(slows), ..may }
    };
    let mut here = see(0.0);
    for k in 0..LOOKS {
        let left = long - gone;
        if left <= 0.0 || time > LONGEST {
            break;
        }
        // (A share of what is left, and no farther than some seconds at what may be gone: what holds it back is as far as that.)
        let mut far = if k + 1 == LOOKS { left } else { (0.4 * left).min(4.0 * here.most.max(v)).max(0.6 * here.most).max(1.0).min(left) };
        let mut there = see(gone + far);
        // (Far slower there, as down into the air: looked at nearer by halves, or all the slow way down would be reckoned gone as fast as here.)
        for _ in 0..HALVES {
            if there.most > 0.3 * here.most || k + 1 == LOOKS {
                break;
            }
            far *= 0.5;
            there = see(gone + far);
        }
        let ds = far / STEPS as f64;
        for i in 0..STEPS {
            let to = here.most + (there.most - here.most) * (i as f64 + 1.0) / STEPS as f64;
            let next = rules.on(v, to, if i < STEPS / 2 { &here } else { &there }, ds).max(0.5);
            time += 2.0 * ds / (v + next);
            v = next;
        }
        (gone, here) = (gone + far, there);
    }
    (time <= LONGEST).then_some(if route.ground { time } else { time + stops(v) })
}

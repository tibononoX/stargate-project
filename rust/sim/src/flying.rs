//! The puddle jumper's whole beat, as today's game orders it (the jumper's part of `camera/CameraTrial.tsx`'s step): near the ground on the
//! chart; from where space begins up, kept from its planet's middle; past thirty radii, from the body whose pull holds it, still among the
//! stars; near a moon carried with it and with its ground's turning, half carried flown by the moon as by its world; in flight mode out of the
//! air, in space mode by itself. All it is and all that is kept from beat to beat is in `Flying`: the same asks give the same flight. Pure.
use base::sums::length;

use crate::air::{Air, space_from};
use crate::aloft::{Aloft, Other, Pull, Space, aloft_of, chart_of, flown_aloft};
use crate::drive::{
    Ball, Carry, Far, GM_EARTH, GroundFrame, LOW, Meets, Moon, aloft_of_far, carried_by, carried_v, carry_of, closes_at, coasts_on, drive_to, driven_on, far_of, ground_turn, finely, gently, grows_in, handed_over, hands_at, helping,
    helps_from, kept_out, let_go, level_at, level_frame, may_go, moon_reach, moved_by, own_most, path_of, pull_of, rebased, space_most, space_share, spin_share, squared, star_share, stars_way, stops_over, sun_shown, taken_over,
    turned_with,
};
use crate::ship::{Ask, Body, Flight, V3, World, add, chart_field, closing_at, cross, dot, flown, guard_of};
use crate::space::{self, FAR_FROM, FAR_TO, Kind, Which, frame_of, within_reach};

/// Coming down out of space, the jumper is on the chart again so much lower, a share of where space begins.
pub const ALOFT_BACK: f64 = 0.1;
/// The most bodies a sky is taken to hold.
pub const BODIES: usize = 96;

/// The world it is by: its pull at its ground, m/s², its radius, m; its sea over the gate's ground, m; its air; its highest land over its
/// sea, m; the land's frame's turning with the planet, radians a second, in that frame.
#[derive(Clone, Copy, Debug)]
pub struct Here {
    pub gravity: f64,
    pub radius: f64,
    pub sea: f64,
    pub air: Option<Air>,
    pub highest: f64,
    pub spin: V3,
}
/// The land under it, on the chart: its height and what its radio altimeter meets there (the land, or the sea's top over it), the tops of what stands on it if
/// told; the way from the
/// planet's middle to a place of the chart, and back; the chart's right, up and back over a way.
pub struct Land<'a> {
    pub ground: &'a dyn Fn(f64, f64) -> f64,
    pub radio: &'a dyn Fn(f64, f64) -> f64,
    pub stands: Option<crate::low::Standing<'a>>,
    pub way_to: &'a dyn Fn([f64; 2]) -> V3,
    pub flat_at: &'a dyn Fn(V3) -> [f64; 2],
    pub frame_at: &'a dyn Fn(V3) -> [V3; 3],
}
/// The sky at this beat: every body, the planet first (`space::Body`, in the land's frame); the system's axes in the land's frame; each moon's
/// ground as it lies now, in the land's frame.
pub struct Sky<'a> {
    pub bodies: &'a [space::Body],
    pub axes: [V3; 3],
    pub grounds: &'a [(Which, GroundFrame)],
}
/// A moon's ground's turning as it carries the jumper: how much, the way it turns about, how fast, radians a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spun {
    pub share: f64,
    pub way: V3,
    pub rate: f64,
}
/// A body about it in the frame it is kept in: where, its radius, how fast it goes there, how far it moved this beat.
#[derive(Clone, Copy, Debug)]
struct Moved {
    key: Which,
    at: V3,
    radius: f64,
    v: V3,
    moved: V3,
}
/// The jumper and all that is kept of its flight from beat to beat: it on the chart; kept from its planet's middle, high up; out in space; its
/// drive's part past its own speed, m/s; the most space mode may go there and what holds it back; the moon that carries it and its ground's
/// turning; how much of its sun it sees.
#[derive(Clone)]
pub struct Flying {
    pub ship: Body,
    pub aloft: Option<Aloft>,
    pub far: Option<Far>,
    far_pull: Option<[f64; 2]>,
    pub drive: f64,
    pub space: Option<(f64, Option<Which>)>,
    /// In flight mode under where space begins, where its drive helps it: the most it may go there, m/s.
    pub helped: Option<f64>,
    /// In orbit mode: its pods in, in space, it keeps the speed it had and is only pushed.
    pub orbits: bool,
    /// Precision mode, in space: a fine hand on its throttle (`drive::gently`), as whoever flies it has it, told before each beat.
    pub fine: bool,
    pub carry: Option<Carry>,
    pub spun: Option<Spun>,
    pub sun: f64,
    flown_for: f64,
    /// Each body where it last was in the frame it was told in (none: the land's), how fast it went, since when.
    was: (Option<Which>, Vec<(Which, V3, V3, f64)>),
    grounds: (Option<Which>, Vec<(Which, GroundFrame)>),
    moved: Vec<Moved>,
    next: Vec<(Which, V3, V3, f64)>,
}
impl Flying {
    pub fn new(ship: Body) -> Flying {
        let room = || Vec::with_capacity(BODIES);
        Flying { ship, aloft: None, far: None, far_pull: None, drive: 0.0, space: None, helped: None, orbits: false, fine: false, carry: None, spun: None, sun: 1.0, flown_for: 0.0, was: (None, room()), grounds: (None, Vec::with_capacity(BODIES)), moved: Vec::with_capacity(BODIES), next: room() }
    }
    /// Its mode changed: into flight; out of it to hover, or, in space and asked by its pilot (`by_hand`), to orbit mode.
    pub fn other_mode(&mut self, by_hand: bool) {
        let flies = !self.ship.flies;
        self.ship = self.ship.flight_mode(flies);
        self.orbits = by_hand && !flies && self.space.is_some();
    }
    /// The bodies of a list where they are in a frame (`at`: each one's place there), each with how fast it goes there since it was last told:
    /// none but when the sky is worked out again. Left in `moved`.
    fn moving(&mut self, frame: Option<Which>, list: impl Iterator<Item = (Which, V3, f64)>) {
        self.moved.clear();
        self.next.clear();
        let same = self.was.0 == frame;
        for (key, at, radius) in list.take(BODIES) {
            let was = self.was.1.iter().find(|w| same && w.0 == key);
            let moved = was.map_or([0.0; 3], |w| [at[0] - w.1[0], at[1] - w.1[1], at[2] - w.1[2]]);
            let (mut v, mut since) = was.map_or(([0.0; 3], self.flown_for), |w| (w.2, w.3));
            if let Some(w) = was.filter(|_| moved != [0.0; 3]) {
                // (Weighed by how long it measures: two workings of the sky close together, or one at a new place, do not throw it.)
                let span = self.flown_for - w.3;
                let k = (span / 0.3).min(1.0);
                if span > 0.0 {
                    v = [0, 1, 2].map(|i| v[i] + (moved[i] / span - v[i]) * k);
                }
                since = self.flown_for;
            }
            self.next.push((key, at, v, since));
            self.moved.push(Moved { key, at, radius, v, moved });
        }
        core::mem::swap(&mut self.was.1, &mut self.next);
        self.was.0 = frame;
    }
    /// Near a moon, carried with its ground's turning as with its motion, about its middle, the more the nearer its ground. Each moon's ground
    /// kept as it lies, in the frame the jumper is kept in (`into`: from the land's ways to that frame's).
    fn spun_with(&mut self, a: Aloft, frame: Option<Which>, sky: &Sky, into: impl Fn(V3) -> V3, step: f64) -> Aloft {
        // (Or low over the star it is kept from, with that one's.)
        let star = || frame.filter(|k| matches!(k, Which::Sun | Which::Star(_))).and_then(|k| sky.bodies.iter().find(|b| b.key == k)).map(|b| (b.key, [0.0; 3], b.radius));
        let carried = self.carry.map(|c| (c.key, c.at, c.radius)).or_else(star).and_then(|c| {
            let was = self.grounds.1.iter().find(|g| self.grounds.0 == frame && g.0 == c.0).map(|g| g.1)?;
            let now = sky.grounds.iter().find(|g| g.0 == c.0).map(|g| g.1.map(&into))?;
            Some((c, was, now))
        });
        self.grounds.0 = frame;
        self.grounds.1.clear();
        self.grounds.1.extend(sky.grounds.iter().take(BODIES).map(|g| (g.0, g.1.map(&into))));
        let Some(((_, at, radius), was, now)) = carried else { return a };
        let (far, (way, angle)) = (length(add(a.p, at, -1.0)), ground_turn(&was, &now, 1.0));
        let share = if self.carry.is_some() { spin_share(far, radius) } else { star_share(far, radius) };
        if self.carry.is_some() {
            self.spun = Some(Spun { share, way, rate: if step > 0.0 { angle / step } else { 0.0 } });
        }
        if share > 0.0 { turned_with(&a, at, (way, angle * share)) } else { a }
    }
    /// The moons among the bodies about it, as `moved` has them, with how near each carries it: the one that does.
    fn carried(&self, p: V3, bodies: &[space::Body]) -> Option<Carry> {
        let mut best: Option<Carry> = None;
        for m in &self.moved {
            let Some(b) = bodies.iter().find(|b| b.key == m.key) else { continue };
            let Some(planet) = m.key.round().and_then(|r| bodies.iter().find(|o| o.key == r)) else { continue };
            let from = length([b.at[0] - planet.at[0], b.at[1] - planet.at[1], b.at[2] - planet.at[2]]);
            let moon = Moon { key: m.key, at: m.at, v: m.v, moved: m.moved, radius: b.radius, mass: b.mass, reach: moon_reach(b.radius, b.mass, from, planet.mass) };
            // (The first of those that carry it most, as today's list has them.)
            if let Some(c) = carry_of(p, &[moon]).filter(|c| best.is_none_or(|b| c.share > b.share)) {
                best = Some(c);
            }
        }
        best
    }
}
/// Carried by a moon at least half, the moon is the world it flies by.
fn moon_world(c: Option<Carry>) -> Option<Carry> {
    c.filter(|c| c.share >= 0.5)
}
/// A moon as space mode meets it: its space from its ground, by its size, no air.
fn meets_moon(c: &Carry, f: &Flight) -> Meets {
    let top = space_from(None, (c.mu / c.radius).sqrt(), 0.0);
    Meets { top, helps: helps_from(0.0, c.radius), ground: 0.0, own: own_most(top, f), held: 1.0 }
}

/// What a beat is told: what is asked of it (none unless one pilots it), its throttle's setting in flight mode; where it is; the beat, s; its
/// numbers.
pub struct Beat<'a> {
    pub ask: Ask,
    pub throttle: f64,
    pub here: &'a Here,
    pub land: &'a Land<'a>,
    pub sky: &'a Sky<'a>,
    pub step: f64,
    pub flight: &'a Flight,
}
/// What a beat works out once: where space begins over its world's sea and over the gate's ground, m; where flight mode gives way to space
/// mode, m/s.
struct Tops {
    home: Meets,
    top: f64,
    space: f64,
    hands: f64,
}
/// How space mode meets the world it is by, and where flight mode gives way to it, m/s.
pub fn tops(h: &Here, f: &Flight) -> (Meets, f64) {
    let top = space_from(h.air.as_ref(), crate::air::orbit_of(h.gravity, h.radius), h.highest);
    let own = own_most(top, f);
    (Meets { top, helps: helps_from(h.highest, h.radius), ground: h.sea, own, held: 1.0 }, hands_at(top, own, f))
}
/// How it meets any body (`home`: the world it is by, as `tops` has it): the others by their mass, no air told of them.
pub fn meets(b: &space::Body, home: Meets, f: &Flight) -> Meets {
    let held = space::held_for(b);
    if b.key == Which::Home {
        return Meets { held, ..home };
    }
    let top = space_from(None, ((GM_EARTH * b.mass) / b.radius).sqrt(), 0.0);
    Meets { top, helps: helps_from(0.0, b.radius), ground: 0.0, own: own_most(top, f), held }
}
impl Beat<'_> {
    fn tops(&self) -> Tops {
        let (home, hands) = tops(self.here, self.flight);
        Tops { home, top: home.top, space: self.here.sea + home.top, hands }
    }
    /// How fast its own speed closes on the world it comes in to while its drive carries it, in flight mode.
    fn closing(&self, flies: bool, c: Option<&Carry>, t: &Tops) -> Option<f64> {
        if !flies {
            return None;
        }
        let Some(c) = c else { return Some(closes_at(self.throttle, t.top, t.hands, self.flight)) };
        let moon = meets_moon(c, self.flight);
        Some(closes_at(self.throttle, moon.top, hands_at(moon.top, moon.own, self.flight), self.flight))
    }
    /// How fast its engines go for ahead so high over the land, at its throttle, m/s.
    fn goes_at(&self, height: f64, hands: f64) -> f64 {
        let [least, most] = level_at(height, hands, self.flight);
        least + self.throttle.min(1.0).max(0.0) * (most - least)
    }
    fn meets(&self, b: &space::Body, t: &Tops) -> Meets {
        meets(b, t.home, self.flight)
    }
}

/// A beat of it.
pub fn beat(f: &mut Flying, b: &Beat) {
    let t = b.tops();
    f.flown_for += b.step;
    let gently = f.gently(b);
    (f.carry, f.spun) = (None, None);
    if f.far.is_none() && f.aloft.is_none() {
        return on_chart(f, b, &t);
    }
    f.helped = None;
    // (Its engines' part held to it as its drive's is, in `after`.)
    let b = &Beat { flight: &Flight { gently, ..*b.flight }, ..*b };
    let next = if f.far.is_some() { far_out(f, b, &t) } else { high_up(f, b, &t) };
    let Some(aloft) = f.aloft else { return };
    let h = b.here;
    let up = aloft.p.map(|c| c / length(aloft.p));
    f.ship = chart_of(&next, &aloft, (b.land.flat_at)(up), &(b.land.frame_at)(up), h.radius);
    after(f, b, &t);
}
/// Near the ground, on the chart: Newton's there, no air holding it back (the owner, 2026-12-25: "the jumper should ignore air resistance"), its drive
/// helping it from a little over the highest land; over where space begins, kept from the planet's middle from then on.
fn on_chart(f: &mut Flying, b: &Beat, t: &Tops) {
    let (h, ship) = (b.here, f.ship);
    f.orbits = false;
    let up = (b.land.way_to)([ship.at[0], ship.at[2]]);
    let frame = (b.land.frame_at)(up);
    let field = chart_field(h.gravity, h.radius, [dot(frame[0], h.spin), dot(frame[1], h.spin), dot(frame[2], h.spin)]);
    let drift = path_of(ship.q, ship.lags).map(|c| c * f.drive);
    // (What its drive carries it is held back by its own rule: its engines close on the ground by theirs.)
    let closes = (f.drive > 0.0).then_some(f64::INFINITY);
    let world = World { radio: Some(b.land.radio), stands: b.land.stands, sea: Some(h.sea), top: Some(t.top), fastest: Some(t.hands), closes, drift: Some(drift), field: Some(&field), ..World::plain(h.gravity, b.land.ground) };
    f.ship = flown(&ship, &b.ask, &world, b.step, b.flight);
    helped(f, b, t);
    if f.ship.at[1] > t.space && !f.ship.touching {
        let there = (b.land.way_to)([f.ship.at[0], f.ship.at[2]]);
        f.aloft = Some(aloft_of(&f.ship, there, &(b.land.frame_at)(there), h.radius));
    }
}
/// Its drive on the chart: it carried on by it along its path; what it goes for there next, none low down, hovering; its engine off, what it carried is its
/// own from then on.
fn helped(f: &mut Flying, b: &Beat, t: &Tops) {
    let (h, flies) = (b.here, f.ship.on && f.ship.flies);
    f.helped = None;
    if f.drive <= 0.0 && !(flies && f.ship.at[1] - h.sea > t.home.helps[0]) {
        return;
    }
    let path = path_of(f.ship.q, f.ship.lags);
    let across = |high: f64| (h.radius + high) / h.radius;
    let (k, by) = (across(f.ship.at[1]), f.drive * b.step);
    f.ship.at = add(f.ship.at, [path[0] / k, path[1], path[2] / k], by);
    let (r, k) = (h.radius + f.ship.at[1], across(f.ship.at[1]));
    let up = (b.land.way_to)([f.ship.at[0], f.ship.at[2]]);
    let frame = (b.land.frame_at)(up);
    let goes = [f.ship.v[0] * k, f.ship.v[1], f.ship.v[2] * k];
    if !f.ship.on {
        let turns = cross([0, 1, 2].map(|i| dot(frame[i], h.spin)), [0.0, r, 0.0]);
        let was = add(goes, turns, 1.0);
        let more = add(let_go(was, path.map(|c| c * f.drive), h.gravity * h.radius * h.radius, r), was, -1.0);
        f.ship.v = add(f.ship.v, [more[0] / k, more[1], more[2] / k], 1.0);
        f.drive = 0.0;
        return;
    }
    let (at, ahead) = (up.map(|c| c * r), [0, 1, 2].map(|i| (0..3).map(|j| frame[j][i] * path[j]).sum()));
    // (Its engines' part of the most there counts from the land under it, as theirs does: from the sea, over high land its drive went on where it should let go.)
    let clear = f.ship.at[1] - (b.land.radio)(f.ship.at[0], f.ship.at[2]);
    let rests = t.home.own.min(closing_at(clear, guard_of(b.flight)));
    let meets = |o: &space::Body| if o.key == Which::Home { Meets { own: rests, ..b.meets(o, t) } } else { b.meets(o, t) };
    let (most, by) = space_most(b.sky.bodies, at, ahead, &meets, b.flight);
    // (Coming down, its engines keep what they can stop from over the ground there, and no more; the rest is its drive's, which lets go of it far sooner.)
    let (mut own, down) = (dot(goes, path), -path[1]);
    let stops = stops_over(clear, own + f.drive, down, b.flight);
    let sheds = if f.drive > 0.0 && clear > LOW { (own - stops).max(0.0) } else { 0.0 };
    f.ship.v = add(f.ship.v, [path[0] / k, path[1], path[2] / k], -sheds);
    (f.drive, own) = (f.drive + sheds, own - sheds);
    if flies {
        let given = taken_over(own, b.goes_at(clear.min(t.top), t.hands), helping(f.ship.at[1] - h.sea, t.home.helps), b.step);
        f.ship.v = add(f.ship.v, [path[0] / k, path[1], path[2] / k], -given);
        (f.drive, own) = (f.drive + given, own - given);
    }
    // (Hovering, it lets go of all it carries as soon as it can.)
    let may = if flies { may_go(most, rests, stops) } else { 0.0 };
    let to = if flies { drive_to(b.throttle, most, own, 0.0).min((may - own).max(0.0)) } else { 0.0 };
    f.drive = driven_on(f.drive, to, own, [may, grows_in(b.sky.bodies, at, b.flight)], by, b.step);
    // (Its last few cm/s let go of.)
    if to <= 0.0 && f.drive < 0.05 {
        f.drive = 0.0;
    }
    f.helped = flies.then_some(most);
}
/// What `others` is to its guard and what it is kept out of, as the frame carried with a moon sees them.
fn seen(moved: &[Moved], c: Option<&Carry>, but: Option<Which>, from: V3, others: &mut [Other; BODIES], balls: &mut [Ball; BODIES]) -> (usize, usize) {
    let k = carried_v(c);
    let (mut n, mut m) = (0, 0);
    for o in moved {
        let v = add(o.v, k, -1.0);
        balls[m] = Ball { at: o.at, radius: o.radius, v: Some(v) };
        m += 1;
        if Some(o.key) != but {
            others[n] = Other { at: add(o.at, from, -1.0), radius: o.radius, v: Some(v) };
            n += 1;
        }
    }
    (n, m)
}
/// Flown where it is kept from (`a`), by the moon that half carries it as by its world, else by the body it is kept from (`pull`: its
/// gravity at its radius; `space`: what else that one's world gives; `path`: the way it went as the beat began, along which its drive carries
/// it). The body as `flown` leaves it, and it from the same middle.
fn flown_from(f: &Flying, b: &Beat, t: &Tops, (a, path): (Aloft, V3), pull: [f64; 2], space: Option<&Space>) -> (Body, Aloft, usize, [Ball; BODIES]) {
    let by_moon = moon_world(f.carry);
    let (mut others, mut balls) = ([Other { at: [0.0; 3], radius: 0.0, v: None }; BODIES], [Ball { at: [0.0; 3], radius: 0.0, v: None }; BODIES]);
    let (n, m) = seen(&f.moved, f.carry.as_ref(), by_moon.map(|c| c.key), by_moon.map_or([0.0; 3], |c| c.at), &mut others, &mut balls);
    let drift = path.map(|c| c * f.drive);
    let (fastest, coasts) = (f.space.map(|s| s.0), f.orbits && f.ship.on);
    let (body, aloft) = if let Some(c) = by_moon {
        // (From the moon's middle, level over its ground, no air; its pull as much as it carries it, its planet's the rest.)
        let pulls = [Pull { at: c.at.map(|v| -v), mu: pull[0] * (pull[1] * pull[1]) * (1.0 - c.share) }];
        let world = Space { top: Some(meets_moon(&c, b.flight).top), fastest, closes: b.closing(f.ship.flies, Some(&c), t), bodies: &others[..n], drift: Some(drift), own: Some(c.share), pulls: &pulls, coasts, ..Space::plain(c.mu / (c.radius * c.radius), c.radius, [0.0; 3]) };
        let (body, next) = flown_aloft(&f.ship, &Aloft { p: add(a.p, c.at, -1.0), ..a }, &b.ask, &world, &level_frame, b.step, b.flight);
        (body, Aloft { p: add(next.p, c.at, 1.0), ..next })
    } else {
        let pulls = f.carry.map(|c| [Pull { at: c.at, mu: c.mu * c.share }]);
        let carried = Space { own: f.carry.map(|c| 1.0 - c.share), pulls: pulls.as_ref().map_or(&[], |p| &p[..]), bodies: &others[..n], drift: Some(drift), top: Some(t.top), fastest, coasts, ..Space::plain(pull[0], pull[1], [0.0; 3]) };
        match space {
            Some(s) => flown_aloft(&f.ship, &a, &b.ask, &Space { own: carried.own, pulls: carried.pulls, bodies: carried.bodies, drift: carried.drift, coasts, ..*s }, b.land.frame_at, b.step, b.flight),
            None => flown_aloft(&f.ship, &a, &b.ask, &carried, &level_frame, b.step, b.flight),
        }
    };
    (body, aloft, m, balls)
}
/// Out in space: from the body whose pull holds it, as the stars see it; then on by what its drive adds along its nose; a sphere crossed, kept
/// from the next body; never past the system's reach. Where that has it from the planet's middle: `aloft`.
fn far_out(f: &mut Flying, b: &Beat, t: &Tops) -> Body {
    let (h, sky) = (b.here, b.sky);
    let Some(far) = f.far else { return f.ship };
    let by = *sky.bodies.iter().find(|o| o.key == far.of).or(sky.bodies.first()).unwrap_or(&space::Body { key: Which::Home, id: None, at: [0.0; 3], radius: h.radius, mass: 1.0, sphere: 0.0 });
    let pull = pull_of(&by, h.gravity, h.radius);
    f.far_pull = Some(pull);
    let out = |v: V3| add(add(sky.axes[0].map(|c| c * v[0]), sky.axes[1], v[1]), sky.axes[2], v[2]);
    let into = |v: V3| [dot(v, sky.axes[0]), dot(v, sky.axes[1]), dot(v, sky.axes[2])];
    f.moving(Some(by.key), sky.bodies.iter().filter(|o| o.key != by.key).map(|o| (o.key, out(add(o.at, by.at, -1.0)), o.radius)));
    f.carry = f.carried(far.a.p, sky.bodies);
    let from = f.spun_with(Aloft { p: add(far.a.p, carried_by(f.carry.as_ref()), 1.0), ..far.a }, Some(by.key), sky, out, b.step);
    let (body, next, m, balls) = flown_from(f, b, t, (from, path_of(far.a.q, f.ship.lags)), pull, None);
    let mut now = Far { of: by.key, a: Aloft { p: add(next.p, path_of(next.q, body.lags), f.drive * b.step), ..next } };
    let (p, v, hit) = kept_out(now.a.p, now.a.v, &balls[..m]);
    if hit {
        (now.a.p, now.a.v, f.drive) = (p, v, 0.0);
    }
    let mut at = add(by.at, into(now.a.p), 1.0);
    let kept = within_reach(sky.bodies, at);
    if kept != at {
        (now.a.p, at) = (out(add(kept, by.at, -1.0)), kept);
    }
    let holds = frame_of(sky.bodies, at).copied().unwrap_or(by);
    if holds.key != now.of {
        now = rebased(&now, holds.key, by.at, holds.at, &sky.axes);
    }
    let home = if now.of == Which::Home { now } else { rebased(&now, Which::Home, holds.at, [0.0; 3], &sky.axes) };
    f.aloft = Some(aloft_of_far(&home.a, &sky.axes, h.spin));
    // (Carried with a moon, kept as it is: its speeds are the moon's way of seeing it, in this frame.)
    let back = now.of == Which::Home && length(now.a.p) < FAR_TO * h.radius && f.carry.is_none();
    (f.far, f.far_pull) = if back { (None, None) } else { (Some(now), f.far_pull) };
    body
}
/// High up, kept from its planet's middle in its land's frame.
fn high_up(f: &mut Flying, b: &Beat, t: &Tops) -> Body {
    let (h, sky) = (b.here, b.sky);
    let Some(aloft) = f.aloft else { return f.ship };
    f.moving(None, sky.bodies.iter().filter(|o| o.key.kind() != Kind::Home).map(|o| (o.key, o.at, o.radius)));
    f.carry = f.carried(aloft.p, sky.bodies);
    let by_moon = moon_world(f.carry);
    let from = f.spun_with(Aloft { p: add(aloft.p, carried_by(f.carry.as_ref()), 1.0), ..aloft }, None, sky, |v| v, b.step);
    let fastest = f.space.map_or(t.hands, |s| s.0);
    let world = Space { sea: Some(h.sea), top: Some(t.top), fastest: Some(fastest), closes: b.closing(f.ship.flies, None, t), still: Some(stars_way(aloft.p, h.spin, h.radius)), ..Space::plain(h.gravity, h.radius, h.spin) };
    let (body, next, m, balls) = flown_from(f, b, t, (from, path_of(aloft.q, f.ship.lags)), [h.gravity, h.radius], Some(&world));
    // (Its own speed kept as the stars see it as its drive moves it; by a moon, as that has it.)
    let mut now = moved_by(&next, path_of(next.q, body.lags).map(|c| c * (f.drive * b.step)), if by_moon.is_some() { [0.0; 3] } else { h.spin });
    let (p, v, hit) = kept_out(now.p, now.v, &balls[..m]);
    if hit {
        (now.p, now.v, f.drive) = (p, v, 0.0);
    }
    now.p = within_reach(sky.bodies, now.p);
    if length(now.p) > FAR_FROM * h.radius && f.carry.is_none() {
        (f.far, f.far_pull) = (Some(far_of(&now, &sky.axes, h.spin)), Some([h.gravity, h.radius]));
    }
    f.aloft = Some(now);
    body
}
/// Space mode, by itself in flight mode out of the air: its drive going for its throttle's share of the most the bodies allow there, its own
/// speed brought round to its nose, handed back to its own engines as it comes in; low enough again, back on the chart, its drive with it.
fn after(f: &mut Flying, b: &Beat, t: &Tops) {
    let (h, sky, ship) = (b.here, b.sky, f.ship);
    let Some(mut aloft) = f.aloft else { return };
    let r = length(aloft.p);
    let moon = moon_world(f.carry);
    let held = f.far.map_or(aloft, |far| far.a);
    let over = moon.map_or(held.p, |c| add(held.p, c.at, -1.0));
    let share = match &moon {
        Some(c) => space_share(length(over) - c.radius, meets_moon(c, b.flight).top),
        None => space_share(r - t.space + t.top - h.radius, t.top),
    };
    let meets = |o: &space::Body| b.meets(o, t);
    let (most, by) = space_most(sky.bodies, aloft.p, path_of(aloft.q, ship.lags), &meets, b.flight);
    f.space = (share > 0.0).then_some((most, by.map(|o| o.key)));
    // (Out of space, its pods in, it hovers: slowed gently at first, as when its mode changes.)
    f.ship.eases |= f.orbits && share <= 0.0;
    f.orbits &= share > 0.0 && !ship.flies;
    let coasts = f.orbits && ship.on;
    if let Some(sun) = sky.bodies.iter().find(|o| o.key == Which::Sun) {
        let mut hides = [([0.0; 3], 0.0); BODIES];
        let mut n = 0;
        for o in sky.bodies.iter().filter(|o| !matches!(o.key.kind(), Kind::Sun | Kind::Star)).take(BODIES) {
            hides[n] = (o.at, o.radius);
            n += 1;
        }
        f.sun = sun_shown(aloft.p, (sun.at, sun.radius), &hides[..n]);
    }
    // (In space mode its drive brings its own speed round to its nose, the ground's turning matched with it. Not while he asks it aside.)
    if ship.on && ship.flies && share > 0.0 && b.ask.strafe.abs() < 0.02 && b.ask.lift.abs() < 0.02 {
        aloft.v = squared(aloft.v, path_of(aloft.q, ship.lags), if moon.is_some() { [0.0; 3] } else { stars_way(aloft.p, h.spin, h.radius) }, b.step);
        if let Some(far) = &mut f.far {
            far.a.v = squared(far.a.v, path_of(far.a.q, ship.lags), [0.0; 3], b.step);
        }
    }
    // (Its engine off, it goes on as fast as its drive carried it, on the orbit that is; in orbit mode, all of that speed kept as its own.)
    let mu = moon.map_or_else(|| f.far_pull.filter(|_| f.far.is_some()).map_or(h.gravity * h.radius * h.radius, |[g, r]| g * r * r), |c| c.mu);
    if (!ship.on || coasts) && f.drive > 0.0 {
        let (path, turns) = (path_of(held.q, ship.lags), if f.far.is_some() || moon.is_some() { [0.0; 3] } else { cross(h.spin, held.p) });
        let was = add(held.v, turns, 1.0);
        let drove = path.map(|c| c * f.drive);
        let more = if coasts { drove } else { add(let_go(was, drove, mu, length(over)), was, -1.0) };
        if let Some(far) = &mut f.far {
            far.a.v = add(far.a.v, more, 1.0);
            aloft.v = add(aloft.v, sky.axes.map(|a| dot(a, more)), 1.0);
        } else {
            aloft.v = add(aloft.v, more, 1.0);
        }
        f.drive = 0.0;
    }
    // (Going straight at a body faster than it could stop from: in orbit mode, and backward in flight mode, turned round in the other: its drive could not.)
    // (All of its speed told, its drive's with it: its engines' own part alone goes a little backward on any trip, and it was slowed there for nothing.)
    let turns = if moon.is_some() && f.far.is_none() { [0.0; 3] } else { cross(h.spin, aloft.p) };
    let (ahead, own) = (path_of(aloft.q, ship.lags), add(aloft.v, turns, 1.0));
    let goes = add(own, ahead, f.drive);
    if coasts || ship.on && ship.flies && share > 0.0 && dot(goes, ahead) < 0.0 {
        let less = goes.map(|c| c * (coasts_on(sky.bodies, aloft.p, goes, &meets, b.flight, b.step) - 1.0));
        aloft.v = add(aloft.v, less, 1.0);
        if let Some(far) = &mut f.far {
            far.a.v = [0, 1, 2].map(|i| far.a.v[i] + (0..3).map(|k| sky.axes[k][i] * less[k]).sum::<f64>());
        }
    }
    // (Coming in, its drive hands its speed on to its own engines, the two together as they were.)
    let own = dot(held.v, path_of(held.q, ship.lags));
    let down = -dot(over.map(|c| c / length(over)), path_of(held.q, ship.lags));
    // (No faster than they stop from over it, by a moon flown down to from its planet's own frame too; low over it, none of theirs handed to its drive.)
    let met = moon.as_ref().map_or(t.home, |c| meets_moon(c, b.flight));
    let high = length(over) - met.ground - moon.map_or(h.radius, |c| c.radius);
    let by_it = moon.is_some() || f.far.is_none_or(|far| far.of == Which::Home);
    let stops = if by_it { stops_over(high, own + f.drive, down, b.flight) } else { f64::INFINITY };
    let given = match b.closing(ship.flies, moon.as_ref(), t) {
        Some(closes) if ship.on => handed_over(own, f.drive, share, down, closes.min(stops)).max(if by_it && high < LOW { 0.0 } else { f64::NEG_INFINITY }),
        _ => 0.0,
    };
    // (Asked for less, its drive takes over what its engines are too slow to shed.)
    let taken = if ship.on && ship.flies {
        let still = if f.far.is_some() || moon.is_some() { 0.0 } else { dot(stars_way(held.p, h.spin, h.radius), path_of(held.q, ship.lags)) };
        taken_over(own + given - still, b.goes_at(high.min(met.top), most), helping(high, met.helps), b.step)
    } else {
        0.0
    };
    let given = given - taken;
    if given != 0.0 {
        aloft.v = add(aloft.v, path_of(aloft.q, ship.lags), given);
        if let Some(far) = &mut f.far {
            far.a.v = add(far.a.v, path_of(far.a.q, ship.lags), given);
        }
    }
    let may = if ship.flies { may_go(most, met.own.min(closing_at(high, guard_of(b.flight))), stops) } else { 0.0 };
    let to = if ship.flies { drive_to(b.throttle, most, own + given, share).min((may - own - given).max(0.0)) } else { 0.0 };
    let was = f.drive - given;
    f.drive = if ship.on { driven_on(was, to, own + given, [may, grows_in(sky.bodies, aloft.p, b.flight)], by, b.step) } else { 0.0 };
    if f.fine && ship.on && ship.flies && share > 0.0 {
        f.drive = finely(was, f.drive, [own + given, may, (mu / length(over)).sqrt()], b.flight.gently, b.step);
    }
    f.aloft = Some(aloft);
    if f.far.is_none() && r - h.radius < t.space * (1.0 - ALOFT_BACK) {
        (f.aloft, f.space) = (None, None);
    }
}

impl Flying {
    /// How hard its engines push it on and slow it now, m/s², its throttle as it is (`Flight::gently`): in space mode, with a fine hand.
    fn gently(&self, b: &Beat) -> [f64; 2] {
        let (Some(a), true) = (self.aloft, self.fine && self.space.is_some() && self.ship.flies) else { return b.flight.gently };
        let [g, r] = self.far_pull.filter(|_| self.far.is_some()).unwrap_or([b.here.gravity, b.here.radius]);
        let (mu, from) = moon_world(self.carry).map_or_else(|| (g * r * r, self.far.map_or(a.p, |far| far.a.p)), |c| (c.mu, add(self.far.map_or(a.p, |far| far.a.p), c.at, -1.0)));
        gently((mu / length(from).max(1.0)).sqrt(), b.throttle)
    }
    /// How it goes, kept from its planet's middle, its drive's part with it, m/s, in the land's ways: as the land sees it, but out in space as the
    /// stars do, from the body whose pull holds it (`spin`: its planet's turning; so far out that turning alone is thousands of km a second). None on
    /// the chart.
    pub fn goes(&self, spin: V3) -> Option<V3> {
        let a = self.aloft?;
        let own = if self.far.is_some() { add(a.v, crate::ship::cross(spin, a.p), 1.0) } else { a.v };
        Some(add(own, path_of(a.q, self.ship.lags), self.drive))
    }
    /// It as another world's frame would have it (`to`, among the sky's bodies): from that one's middle, in the system's axes, as fast as whoever
    /// carries it sees it. None on the chart: only from space is one taken by another world.
    pub fn seen_from(&self, to: &space::Body, sky: &Sky, here: &Here) -> Option<Aloft> {
        let own = self.aloft?;
        let home = match self.far {
            Some(far) if far.of == Which::Home => far,
            Some(far) => rebased(&far, Which::Home, sky.bodies.iter().find(|b| b.key == far.of)?.at, [0.0; 3], &sky.axes),
            // (Carried by a moon, its speed is that moon's way of seeing it: the land's turning is added over the way from there alone. Over all the way from
            // the planet, a ship by a near moon went 1,300 m/s faster as that moon took it: ticket 240.)
            None => {
                let with = self.carry.map_or([0.0; 3], |c| c.at.map(|v| -c.share * v));
                far_of(&Aloft { v: add(own.v, crate::ship::cross(here.spin, with), 1.0), ..own }, &sky.axes, here.spin)
            }
        };
        Some(rebased(&home, to.key, [0.0; 3], to.at, &sky.axes).a)
    }
    /// Over to another world, its frame one's own from this beat on (`jumper`: `seen_from` it; `here`, `axes`, `land`: that world's, its sky's
    /// and its chart's): all as it was, where it is from its middle. What was kept of the sky left is let go.
    pub fn gone_over(&mut self, jumper: Aloft, here: &Here, axes: &[V3; 3], land: &Land) {
        let aloft = aloft_of_far(&jumper, axes, here.spin);
        // (Among the stars, however near that world: a moon may carry it still, its speed that one's way of seeing it. With none, it is back in its land's
        // frame the next beat, `far_out`.)
        self.far = Some(Far { of: Which::Home, a: jumper });
        self.far_pull = Some([here.gravity, here.radius]);
        let up = aloft.p.map(|c| c / length(aloft.p));
        self.ship = chart_of(&self.ship, &aloft, (land.flat_at)(up), &(land.frame_at)(up), here.radius);
        self.aloft = Some(aloft);
        (self.carry, self.spun) = (None, None);
        self.was.1.clear();
        self.grounds.1.clear();
    }
}

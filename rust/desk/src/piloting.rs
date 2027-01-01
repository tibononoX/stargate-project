//! A ship over a world flown over: parked by its gate, sat in and flown by `sim::flying`, which is told each beat the world it is by
//! (its pull, its air, its sea, its turning), the land under it as it is drawn, and the sky's bodies where they are. The eye from its
//! seats.
use std::cell::RefCell;

use rules::heavens::Round;
use sim::craft::{Craft, Numbers, ShipId};
use sim::drive::{GroundFrame, ground_frame_of};
use sim::felt::{self, Feeling, Going, Mode, Moves, Seat};
use sim::flying::{Beat, Flying, Here, Land, Sky, beat};
use sim::ship::{Ask, Body, Flight, out_of, times};
use sim::space::{self, Which};
use sim::views::{eye_turn, foot_of, ways_in};
use world::moment::{At, Chart, Over};
use world::worlds::Squares;

use crate::crests::Crests;

/// Less air outside than that is none told, hPa.
pub(crate) const NO_AIR: f64 = 0.05;

/// The earth's pull, m/s².
const G: f64 = 9.806_65;
/// Looking so far down from a seat whose view ahead was settled, radians, it begins to be from one's own eyes, and is.
const DOWN_AT: [f64; 2] = [0.25, 0.9];

pub struct Piloting {
    /// Which ship it is, wherever it goes.
    pub id: ShipId,
    /// Put where it stood, the ground under it not read yet: set on it once it is.
    pub(crate) lies: bool,
    pub flying: Flying,
    /// What its player has set of its lights and its power (`switched.rs`): it stays with it.
    pub switches: sim::aboard::groups::Switches,
    /// The way from the planet's middle to where it is, and the chart it was last told on: laid anew, its turn and its speed are told on the
    /// new one.
    pub(crate) up: [f64; 3],
    pub(crate) chart: Chart,
    /// How one is carried in its seats.
    seat: Option<Seat>,
    /// The world it was last by.
    here: Option<Here>,
    /// How high its belly is over what its radio altimeter meets, m, on the chart; kept from the planet's middle, none.
    pub high: Option<f64>,
    bodies: Vec<space::Body>,
    grounds: Vec<(Which, GroundFrame)>,
    /// How much the view from the cockpit moves with it, the player's comfort: 1 as the game has it, 0 rigid.
    pub motion: f64,
    /// What its speed feels like now (`sim::felt`).
    pub feeling: Feeling,
    /// What it may strike.
    pub stops: crate::stops::Stops,
    /// Whether it keeps itself off the ground in flight mode, this beat.
    pub avoids: bool,
    /// Whether it brings itself in (`Flight::brought`).
    pub brings: bool,
    /// What its pilot asked of its turning this beat, its engine on: its nose up, to the right, its roll, each -1 to 1.
    pub steers: [f64; 3],
    /// Where it last left its mark on the ground, the way there; none since it rose from it (`tracked.rs`).
    pub(crate) lain: Option<[f64; 3]>,
    /// In the water of the open gate, partly at least (`watered.rs`): what lies behind the gate is not met there. Coming out of it: carried so, m/s, whatever is asked of it.
    pub(crate) in_water: bool,
    pub(crate) carried: Option<[f64; 3]>,
}
/// Whether it keeps itself off the ground in flight mode, as the player has it; its key pressed since the screens last looked, which keep the choice.
/// Each ship's its own, at first as its numbers have it (`Flight::avoids`); `of`: the ship at hand.
pub struct Avoids {
    pub each: [bool; sim::craft::ALL.len()],
    pub of: sim::craft::Craft,
    pub turned: core::cell::Cell<bool>,
}
impl Default for Avoids {
    fn default() -> Avoids {
        Avoids { each: sim::craft::ALL.map(|c| c.flight().avoids), of: Default::default(), turned: core::cell::Cell::new(false) }
    }
}
impl Avoids {
    /// Whether the ship at hand does; that choice, to be changed.
    pub fn on(&self) -> bool {
        self.each[self.of as usize]
    }
    pub fn one(&mut self) -> &mut bool {
        &mut self.each[self.of as usize]
    }
    /// Turned off for one that does at first: what the HUD warns of.
    pub fn loose(&self) -> bool {
        !self.on() && self.of.flight().avoids
    }
}
impl Piloting {
    /// One of them parked by the gate, going by the game's numbers for it (`Fleet::by`), (`Body::by_gate`; `ground`: the land's height on the chart).
    pub fn parked((id, by): (ShipId, &'static Numbers), chart: &Chart, radius: f64, ground: &mut dyn FnMut(f64, f64) -> f64) -> Piloting {
        let ([x, z], _) = by.spot;
        let flying = Flying::new(Body { numbers: by, ..Body::by_gate(id.craft, ground) });
        Piloting { id, lies: false, flying, switches: Default::default(), up: chart.way([x, z], radius), chart: *chart, seat: None, here: None, high: Some(0.0), bodies: Vec::with_capacity(sim::flying::BODIES), grounds: Vec::with_capacity(sim::flying::BODIES), motion: 1.0, feeling: Feeling::default(), stops: Default::default(), avoids: true, brings: false, steers: [0.0; 3], lain: None, in_water: false, carried: None }
    }
    /// The same, all that is set of it as it was kept.
    pub(crate) fn set(self, set: sim::aboard::groups::Set) -> Piloting {
        Piloting { switches: set.into(), ..self }
    }
    /// How its world turns, as the stars see it (radians a second about its axis, in its land's frame): none while its clock is held.
    pub(crate) fn spin(&self) -> [f64; 3] {
        self.here.as_ref().map_or([0.0; 3], |h| h.spin)
    }
    /// The world it was last by, as play was told it.
    pub(crate) fn here(&self) -> Option<&Here> {
        self.here.as_ref()
    }
    /// The pull where it is, m/s².
    pub fn gravity(&self) -> f64 {
        self.here.as_ref().map_or(G, |h| h.gravity)
    }
    /// The air of the world it was last by (none: none).
    pub fn air(&self) -> Option<&sim::air::Air> {
        self.here.as_ref().and_then(|h| h.air.as_ref())
    }
    /// How much air there is outside it, hPa, its world's sea so high; none: next to none.
    pub fn air_outside(&self, sea: Option<f64>) -> Option<f64> {
        self.air().map(|a| sim::air::pressure_at(Some(a), self.flying.ship.at[1] - sea.unwrap_or(0.0))).filter(|a| *a > NO_AIR)
    }
    /// The sky's bodies as it was last told them, the planet first.
    pub fn bodies(&self) -> &[space::Body] {
        &self.bodies
    }
    /// How far a place of the chart is from its middle, m, level.
    pub fn off(&self, [x, z]: [f64; 2]) -> f64 {
        let at = self.flying.ship.at;
        (x - at[0]).hypot(z - at[2])
    }
    /// A beat of it: `ask`, what is asked of it (none unless one pilots it), its throttle's setting; `crests`: how high its world's woods stand; `still`: its
    /// world's clock held.
    pub fn beat(&mut self, over: &mut Over, (squares, crests): (&Squares, &Crests), (ask, throttle): (Ask, f64), still: bool, step: f64) {
        let (place, chart) = (over.place().clone(), over.under.chart);
        let r = place.globe.radius;
        self.rechart(&chart, r);
        // (Put where it stood: on the ground there, once that is read.)
        if self.lies {
            if over.under.bed(self.up, squares, f64::INFINITY).is_none() {
                return;
            }
            (self.lies, self.flying.ship.asleep) = (false, false);
        }
        told(&over.light.sky.system, (&over.light.hour.heavens, over.light.hour.time), r, &mut self.bodies, &mut self.grounds);
        let here = here_of(over, still);
        let sea = over.under.sea();
        self.here = Some(here);
        // (Where its squares are not at hand, from high up or not there yet, the land as its whole map has it.)
        let under = RefCell::new(&mut over.under);
        let (from, wet) = (self.flying.ship.at[1], self.in_water);
        let ground = |x: f64, z: f64| {
            let z = if wet { z.max(0.0) } else { z };
            let (way, mut under) = (chart.way([x, z], r), under.borrow_mut());
            under.bed(way, squares, from).unwrap_or_else(|| under.coarse(way))
        };
        let radio = |x: f64, z: f64| sea.map_or_else(|| ground(x, z), |s| ground(x, z).max(s));
        let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way(p, r), |w: [f64; 3]| chart.flat(w, r), |w: [f64; 3]| chart.frame(w));
        let stands = |from: [f64; 2], to: [f64; 2]| crests.along(place.lattice, |at| place.globe.to_map(chart.way(at, r)), from, to);
        let land = Land { ground: &ground, radio: &radio, stands: Some(&stands), way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
        let sky = Sky { bodies: &self.bodies, axes: over.light.hour.heavens.axes, grounds: &self.grounds };
        let was = self.flying.ship;
        let flight = Flight { avoids: self.avoids, wings_out: self.flying.orbits && !self.flying.ship.flies && self.flying.ship.craft.spec().orbits_open, ..if self.brings { self.flying.ship.flight().brought() } else { *self.flying.ship.flight() } };
        beat(&mut self.flying, &Beat { ask, throttle, here: &here, land: &land, sky: &sky, step, flight: &flight });
        // (What is hard near it stops it: trunks, rocks, the gate's ring and its DHD.)
        if let Some(v) = self.carried {
            let at = core::array::from_fn(|k| was.at[k] + v[k] * step);
            self.flying.ship = sim::ship::Body { at, v, q: was.q, w: [0.0; 3], touching: false, asleep: false, ..self.flying.ship };
        } else if self.flying.aloft.is_none() {
            let hit;
            (self.flying.ship, hit) = sim::struck::struck(was.at, &self.flying.ship, self.stops.on(&chart, wet));
            if hit > 0.0 {
                self.stops.strikes(hit);
            }
        }
        let was = self.high;
        self.high = self.flying.aloft.is_none().then(|| self.flying.ship.height_over(&radio));
        // (Gone into the ground: a sea too, for one that flies and was over it.)
        if self.high.is_some_and(|h| h < 0.0) && self.carried.is_none() {
            let sea = self.flying.ship.on && was.is_some_and(|w| w > -0.1);
            let (ship, hit) = sim::struck::grounded(&self.flying.ship, if sea { &radio } else { &ground });
            if hit > 0.0 {
                self.flying.ship = ship;
                self.stops.strikes(hit);
                self.high = Some(self.flying.ship.height_over(&radio));
            }
        }
        let at = self.flying.ship.at;
        self.up = chart.way([at[0], at[2]], r);
        self.steers = if self.flying.ship.on { [ask.pitch, ask.yaw, ask.roll] } else { [0.0; 3] };
        self.feels(r, sea, &ask, step);
    }
    /// The same behind a loading screen: in the air or out in space it stays where it is till its world is all in, or it flew on over land asked for
    /// again and again, and the screen stayed its two minutes (0.1.0's first try, from an orbit at 750 m/s); on the ground it is as ever.
    pub fn beat_hidden(&mut self, over: &mut Over, lands: (&Squares, &Crests), asked: (Ask, f64), still: bool, step: f64) {
        let was = (!self.lies && self.carried.is_none() && !self.flying.ship.touching).then(|| (self.flying.clone(), self.up, self.chart));
        self.beat(over, lands, asked, still, step);
        if let Some(was) = was {
            (self.flying, self.up, self.chart) = was;
        }
    }
    /// What its speed feels like, a beat on, and its seat with it; `ask`: one's hand, all that moves the view in space mode.
    fn feels(&mut self, r: f64, sea: Option<f64>, ask: &Ask, step: f64) {
        let (Some(here), b) = (self.here, self.flying.ship) else { return };
        let down = r / (r + b.at[1]).max(1.0);
        let pull = here.gravity * down * down;
        let [felt, pushed] = felt::own_ways(&self.flying, pull);
        // (The air is heard as it was before its drive helped it there: by its own speed, no faster than flight mode went so high.)
        let (altitude, (home, hands)) = (b.at[1] - sea.unwrap_or(0.0), sim::flying::tops(&here, b.flight()));
        let air = b.v[0].hypot(b.v[1]).hypot(b.v[2]).min(sim::drive::climb_most(altitude, home.top, hands));
        let going = Going { speed: self.speed(r), push: pushed[2], hard: pushed.iter().map(|v| v * v).sum::<f64>().sqrt(), grows: 0.0, altitude, air, star: self.star_presses() };
        self.feeling = self.feeling.step(&going, self.mode(), here.air.as_ref(), step);
        let hand = self.mode().out().then_some([[-ask.pitch, -ask.yaw, ask.roll], [-ask.strafe, ask.lift, ask.throttle]]);
        let moves = Moves { turns: b.w, felt, ahead: felt::seat_push(&self.feeling), hand };
        self.seat.get_or_insert(Seat::with(b.w)).step(&moves, self.motion, step);
    }
    /// How hard the air of the star it is lowest over presses on it: of those that shine, whose ground it may be carried with (`told`).
    fn star_presses(&self) -> f64 {
        let Some(a) = &self.flying.aloft else { return 0.0 };
        let shines = |k: Which| matches!(k, Which::Sun | Which::Star(_)) && self.grounds.iter().any(|g| g.0 == k);
        let over = |b: &space::Body| [0, 1, 2].map(|i| a.p[i] - b.at[i]).iter().map(|c| c * c).sum::<f64>().sqrt() / b.radius - 1.0;
        self.bodies.iter().filter(|b| shines(b.key)).map(|b| felt::star_presses(over(b))).fold(0.0, f64::max)
    }
    /// The mode it flies in.
    pub fn mode(&self) -> Mode {
        match (self.flying.ship.flies, self.flying.space) {
            (false, _) if self.flying.orbits => Mode::Orbit,
            (false, _) => Mode::Hover,
            (true, None) => Mode::Flight,
            (true, Some(_)) => Mode::Space,
        }
    }
    /// What its space drive adds along its path, m/s: none low down.
    pub fn driven(&self) -> f64 {
        self.flying.drive
    }
    /// The same, and from so high over the sea, over so much, it helps.
    pub fn drives(&self) -> [f64; 3] {
        let [from, over] = self.here.as_ref().map_or([0.0, 1.0], |h| sim::flying::tops(h, self.flying.ship.flight()).0.helps);
        [self.driven(), from, over]
    }
    /// How it goes as the land sees it, on the chart, m/s: its own speed, across stretched to its height (as today's `seenOf`), and its drive's part.
    pub fn goes(&self, radius: f64) -> [f64; 3] {
        let b = &self.flying.ship;
        if let Some(v) = self.flying.far.and_then(|_| self.flying.goes(self.spin())) {
            return self.chart.frame(self.up).map(|w| w[0] * v[0] + w[1] * v[1] + w[2] * v[2]);
        }
        let (path, k, drive) = (sim::drive::path_of(b.q, b.lags), (radius + b.at[1]) / radius, self.driven());
        [b.v[0] * k + path[0] * drive, b.v[1] + path[1] * drive, b.v[2] * k + path[2] * drive]
    }
    /// How fast that is, m/s.
    pub fn speed(&self, radius: f64) -> f64 {
        let long = |v: [f64; 3]| (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        long(self.flying.goes(self.spin()).unwrap_or_else(|| self.goes(radius)))
    }
    /// How it goes as another world sees it (`to`, among the bodies it was last told; `axes`: its sky's), from that one's middle; none on the chart.
    pub(crate) fn seen_from(&self, to: &space::Body, axes: [[f64; 3]; 3]) -> Option<sim::aloft::Aloft> {
        self.here.and_then(|here| self.flying.seen_from(to, &Sky { bodies: &self.bodies, axes, grounds: &[] }, &here))
    }
    /// The sky's bodies told again as they are from its world now, over to another: what held it back holds it still, by its place in that sky. (Under
    /// its old one the display had no name for it, that one frame.)
    fn told_again(&mut self, over: &Over) {
        let of = |bodies: &[space::Body], is: &dyn Fn(&space::Body) -> bool| bodies.iter().find(|b| is(b)).map(|b| (b.key, b.id));
        let held = self.flying.space.and_then(|(_, by)| of(&self.bodies, &|b| Some(b.key) == by)).and_then(|(_, id)| id);
        told(&over.light.sky.system, (&over.light.hour.heavens, over.light.hour.time), over.radius(), &mut self.bodies, &mut self.grounds);
        if let (Some((_, by)), Some(id)) = (&mut self.flying.space, held) {
            *by = of(&self.bodies, &|b| b.id == Some(id)).map(|(key, _)| key);
        }
    }
    /// Over to another world of its system (`to`, among the bodies it was last told; `axes`: the sky's it leaves), whose frame is its own from
    /// now on: `over`, that world's, its hour told already. False: it is not in space, where alone another world takes it.
    pub fn over_to(&mut self, to: &space::Body, axes: [[f64; 3]; 3], over: &mut Over, squares: &Squares, still: bool) -> bool {
        let Some(jumper) = self.seen_from(to, axes) else { return false };
        let (chart, r, here) = (over.under.chart, over.radius(), here_of(over, still));
        let under = RefCell::new(&mut over.under);
        let ground = |x: f64, z: f64| {
            let (way, mut under) = (chart.way([x, z], r), under.borrow_mut());
            under.bed(way, squares, f64::INFINITY).unwrap_or_else(|| under.coarse(way))
        };
        let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way(p, r), |w: [f64; 3]| chart.flat(w, r), |w: [f64; 3]| chart.frame(w));
        let land = Land { ground: &ground, radio: &ground, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
        self.flying.gone_over(jumper, &here, &over.light.hour.heavens.axes, &land);
        let at = self.flying.ship.at;
        // (How one is carried in its seats is in its own frame: as it was.)
        (self.chart, self.up, self.here) = (chart, chart.way([at[0], at[2]], r), Some(here));
        self.told_again(over);
        true
    }
    /// The chart laid anew under it: where it is on the new one, its turn and its speed told there. At once as the eye's is (`Flown::step`): asked of between the two,
    /// it was where it had been on the chart before, and nothing in it was in reach.
    pub(crate) fn rechart(&mut self, chart: &Chart, r: f64) {
        if self.chart == *chart {
            return;
        }
        let (was, now) = (self.chart.frame(self.up), chart.frame(self.up));
        let dot = |a: [f64; 3], b: [f64; 3]| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let turned = (-dot(now[2], was[0])).atan2(dot(now[0], was[0]));
        self.flying.ship = sim::aloft::carried(&self.flying.ship, chart.flat(self.up, r), -turned);
        self.chart = *chart;
    }
    /// The eye from its pilot's seat, his head turned so far from ahead (round, down): where it is and how it looks, the jumper's turn and
    /// its speeding up felt very faintly.
    pub fn eye(&self, chart: &Chart, r: f64, head: [f64; 2]) -> At {
        self.eye_from(chart, r, head, (sim::seated::pilot_of(self.flying.ship.craft), None))
    }
    /// The same from any of its places (`Craft::seats`), his head turned from the way it faces; from his eyes as he sits there, in its own
    /// frame, once his body is set down (`boarding::Sitting::eye`).
    pub fn eye_from(&self, chart: &Chart, r: f64, [yaw, pitch]: [f64; 2], (place, eye): (usize, Option<[f64; 3]>)) -> At {
        let b = &self.flying.ship;
        let [port, up, nose] = ways_in(self.seat.map_or(b.q, |s| times(b.q, s.turned())));
        let faces = b.craft.seats().get(place).copied();
        let along = |v: [f64; 3]| {
            let [x, y, z] = faces.map_or(v, |p| sim::seated::turned_to(&p, v));
            [0, 1, 2].map(|k| port[k] * x + up[k] * y + nose[k] * z)
        };
        let (foot, shove) = (foot_of(b), self.seat.map_or([0.0; 3], |s| out_of(&sim::ship::matrix_of(b.q), s.pushed())));
        let from = eyes_in(b.craft, (place, eye), pitch);
        let ([bends, lowers], faced) = (sim::bob::bent(pitch), faces.map_or([0.0, 0.0, 1.0], |p| sim::seated::turned_to(&p, [-yaw.sin(), 0.0, yaw.cos()])));
        let seat = out_of(&sim::ship::matrix_of(b.q), [from[0] + faced[0] * bends, from[1] - lowers, from[2] + faced[2] * bends]);
        // (His seat trembles as the air presses on it: himself in it, his head with him.)
        let ([dips, rounds, rolls], [aside, lifts]) = felt::trembles(&self.feeling, self.motion);
        let at = [0, 1, 2].map(|k| foot[k] + seat[k] + shove[k] + port[k] * aside + up[k] * lifts);
        let (yaw, pitch) = (yaw + rounds, pitch + dips);
        let [yaw, pitch, roll] = eye_turn(along([-yaw.sin() * pitch.cos(), -pitch.sin(), yaw.cos() * pitch.cos()]), along([-yaw.cos(), 0.0, -yaw.sin()]));
        let roll = roll + rolls;
        At { up: chart.way([at[0], at[2]], r), y: at[1], yaw, pitch, roll }
    }
}
/// Where the eyes of who sits in one of a craft's places are, in its own frame, looking so far down: by his body, set down there (none: not yet), or as the view ahead was settled for it.
/// (Looking down at himself he bends his neck, as on foot; and it is from his own eyes, wherever the view ahead was settled.)
pub(crate) fn eyes_in(craft: Craft, (place, eye): (usize, Option<[f64; 3]>), pitch: f64) -> [f64; 3] {
    let settled = sim::seated::eyes_of(craft, place);
    let his = if craft.spec().own_eyes { 1.0 } else { sim::rig::smooth(DOWN_AT[0], DOWN_AT[1], pitch) };
    eye.map_or(settled, |eye| [0, 1, 2].map(|k| settled[k] + (eye[k] - settled[k]) * his))
}
/// A world's pull at its ground, m/s².
pub(crate) fn pull_of(over: &Over) -> f64 {
    over.place().mapped.facts.body.gravity * G
}
/// The world it is by, as play is told it: its pull, its radius, its sea, its air, its highest land, its turning (none while its clock is held).
fn here_of(over: &Over, still: bool) -> Here {
    let place = over.place();
    let (facts, env) = (&place.mapped.facts, &place.gate.env);
    let day = env.day.locked.map_or(env.day.minutes, |_| rules::calendar::year_of(env, facts.seed).hours * 60.0) * 60.0 * rules::ephemeris::EARTH_PACE;
    let way = if facts.body.retrograde { -1.0 } else { 1.0 };
    let turns = if still { 0.0 } else { way * core::f64::consts::TAU / day };
    let axis = rules::heavens::gate_basis(place.gate.place.latitude, place.gate.place.facing)[2];
    let air = sim::air::air_of(&env.atmosphere, rules::environment::surface_temperature(env), facts.body.scale_height);
    Here { gravity: pull_of(over), radius: place.globe.radius, sea: place.globe.land[0], air, highest: over.land.bounds.highest.max(0.0), spin: axis.map(|c| c * turns) }
}
/// The sky's bodies as play meets them (today's `bodiesOf`), the planet first, and each moon's ground as it lies (`moonGroundsOf`): its axis
/// and its face to what it goes round; and each star's that shines, as it turns, for a jumper low over it.
pub(crate) fn told(system: &rules::heavens::SkySystem, (h, time): (&rules::heavens::Heavens, f64), radius: f64, bodies: &mut Vec<space::Body>, grounds: &mut Vec<(Which, GroundFrame)>) {
    bodies.clear();
    grounds.clear();
    let id = |body: usize| Some(body as u32);
    let scaled = |way: [f64; 3], far: f64| way.map(|c| c * far);
    bodies.push(space::Body { key: Which::Home, id: id(system.me), at: [0.0; 3], radius, mass: system.mass, sphere: system.sphere });
    // (A dead star as wide as the rules have it, not its twelve kilometres: a ship is stopped where its beams end, and kept off it.)
    bodies.push(space::Body { key: Which::Sun, id: id(system.stars().0), at: scaled(h.sun, h.sun_far), radius: h.sun_radius * h.sun_far, mass: h.sun_mass, sphere: f64::INFINITY });
    bodies.extend(h.suns.iter().enumerate().map(|(i, s)| space::Body { key: Which::Star(i as u8), id: system.stars().1.get(i).and_then(|b| id(*b)), at: scaled(s.way, s.far), radius: s.radius * s.far, mass: s.mass, sphere: 0.0 }));
    let stars = core::iter::once((Which::Sun, system.stars().0)).chain(h.suns.iter().enumerate().filter_map(|(i, _)| Some((Which::Star(i as u8), *system.stars().1.get(i)?))));
    for (key, body) in stars {
        if let Some([axis, face]) = system.star_lies(body, h, time) {
            grounds.push((key, ground_frame_of(axis, face)));
        }
    }
    if let (Some(g), Some(now)) = (&system.giant, &h.giant) {
        bodies.push(space::Body { key: Which::Giant, id: id(g.body), at: now.at, radius: g.radius, mass: g.mass, sphere: g.sphere });
    }
    bodies.extend(h.planets.iter().map(|p| space::Body { key: Which::Planet(p.index as u8), id: id(p.body), at: scaled(p.way, p.far), radius: p.radius, mass: p.mass, sphere: p.sphere }));
    let mut counts = [0u8; 64];
    for m in &h.moons {
        let (slot, round) = match m.of {
            Round::Home => (0, [0.0; 3]),
            Round::Planet(p) => (1 + h.planets[p].index.min(61), scaled(h.planets[p].way, h.planets[p].far)),
            Round::Giant => (63, h.giant.map_or([0.0; 3], |g| g.at)),
        };
        let key = match m.of {
            Round::Home => Which::Moon(counts[slot]),
            Round::Planet(p) => Which::PlanetMoon(h.planets[p].index as u8, counts[slot]),
            Round::Giant => Which::GiantMoon(counts[slot]),
        };
        counts[slot] += 1;
        if bodies.len() < sim::flying::BODIES {
            bodies.push(space::Body { key, id: id(m.body), at: m.at, radius: m.radius, mass: m.mass, sphere: 0.0 });
            // (Its face to what it goes round: the way there, square to its axis.)
            let to = [round[0] - m.at[0], round[1] - m.at[1], round[2] - m.at[2]];
            let k = m.axis[0] * to[0] + m.axis[1] * to[1] + m.axis[2] * to[2];
            let face = [0, 1, 2].map(|i| to[i] - m.axis[i] * k);
            let l = match (face[0] * face[0] + face[1] * face[1] + face[2] * face[2]).sqrt() {
                0.0 => 1.0,
                l => l,
            };
            grounds.push((key, ground_frame_of(m.axis, face.map(|c| c / l))));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Looking level, a HUD laid for one's eyes and the view agree on where those are (the Tel'tak's screen stood far aside, 2026-12-29): as settled for a craft that has it so, one's own in
    /// another; looking down, one's own in all.
    #[test]
    fn ones_eyes_are_where_the_view_has_them() {
        for craft in sim::craft::ALL {
            let place = sim::seated::pilot_of(craft);
            let settled = sim::seated::eyes_of(craft, place);
            let his = [settled[0] + 0.1, settled[1] - 0.2, settled[2] + 0.3];
            assert_eq!(eyes_in(craft, (place, None), 1.2), settled, "{craft:?}: not set down yet");
            assert_eq!(eyes_in(craft, (place, Some(his)), 0.0), if craft.spec().own_eyes { his } else { settled }, "{craft:?}: level");
            let down = eyes_in(craft, (place, Some(his)), 1.2);
            assert!((0..3).all(|k| (down[k] - his[k]).abs() < 1e-9), "{craft:?}: down: {down:?}");
        }
    }
}

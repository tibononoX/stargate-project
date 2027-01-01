//! The free camera out in space, over the world whose frame it is in (`sim::freed`, which has its place among the stars): when it is untied from
//! its world and tied to it again, its eye told as every eye is (`At`), and carried over as another world's frame takes it. Its ship, if there is
//! one, stays where it was left.
use base::sums::length;
use sim::beat::{Asked, BEAT};
use sim::drive::grows_in;
use sim::freed::{self, Camera, Goes, Push, Skies};
use sim::ship::FLIGHT;
use sim::space::{Body, Which};
use sim::views::eye_turn;
use world::moment::{At, Chart};

use web_time::Instant;

use crate::controls::{Held, Seen};
use crate::flown::{Flown, Hands};

/// Its place, and the eye as it was last told from it: put elsewhere by anything else, it is taken from there anew; the sky's bodies, as the
/// world there had them at that moment.
#[derive(Default)]
pub struct Freed {
    out: Option<(freed::Freed, At)>,
    bodies: Vec<Body>,
    grounds: Vec<(Which, sim::drive::GroundFrame)>,
    told: Option<(world::worlds::Which, f64)>,
    /// The body it was last sent towards: its world is made ahead from afar.
    pub(crate) aims: Option<u32>,
    /// Tied to the world there however far off it is, whatever it nears.
    stays: bool,
    /// Asked to stand where there is no ground, when.
    refused: Option<Instant>,
    /// Which camera it is, and when it was last changed.
    camera: Camera,
    changed: Option<Instant>,
    /// How fast it goes, tied or not; how the wheel was set at the last beat, and when it last changed that.
    pace: freed::Pace,
    share: f64,
    wheeled: Option<Instant>,
}
/// A body looked at out there: its place on the system's map, how far its ground is, m, how far right and up of the middle of the view it is (1 at
/// the view's side) and how large.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pointed {
    pub id: u32,
    pub far: f64,
    pub on: [f64; 2],
    pub large: f64,
}
/// So long it is told that there is no ground to stand on, s; and its speed, once the wheel is turned.
const TOLD: f64 = 4.0;
const WHEELED: f64 = 1.5;
/// The wheel not touched (`Fly::over`): as fast as a ship.
const SHARE: f64 = 0.5;
/// Shift: so many times as fast.
const FAST: f64 = 5.0;
impl Freed {
    /// The sky's bodies as it was last told them; none before.
    pub(crate) fn bodies(&self) -> Option<&[Body]> {
        self.told.map(|_| &self.bodies[..])
    }
    /// On foot, in a seat, or as a run starts again: flying once more, it sets off from rest, where it looks.
    pub(crate) fn rests(&mut self) {
        self.pace.rests();
        (self.camera, self.changed) = (Camera::Fly, None);
    }
    /// What the wheel asks, told as it changes.
    fn asked(&mut self, share: f64) {
        if self.share != 0.0 && share != self.share {
            self.wheeled = Some(Instant::now());
        }
        self.share = share;
    }
}

/// An eye over a world as its place from its middle and its right, up and back, in its land's ways; and back.
fn place_of(at: &At, chart: &Chart, r: f64) -> ([f64; 3], [[f64; 3]; 3]) {
    let frame = chart.frame(at.up);
    let looks = crate::dhd_hand::view_axes(at).map(|v| [0, 1, 2].map(|i| frame[0][i] * v[0] + frame[1][i] * v[1] + frame[2][i] * v[2]));
    (at.up.map(|c| c * (r + at.y)), looks)
}
pub(crate) fn eye_of(p: [f64; 3], [right, _, back]: [[f64; 3]; 3], chart: &Chart, r: f64) -> At {
    let far = length(p);
    let up = p.map(|c| c / far);
    let frame = chart.frame(up);
    let on = |v: [f64; 3]| frame.map(|f| f[0] * v[0] + f[1] * v[1] + f[2] * v[2]);
    let [yaw, pitch, roll] = eye_turn(on(back).map(|c| -c), on(right));
    At { up, y: far - r, yaw, pitch, roll }
}

impl Flown {
    /// The nose of the ship told what it points at, out in space.
    pub(crate) fn nose_told(&mut self, s: f64) {
        let Some((ship, a)) = self.ship.as_ref().zip(self.aloft()) else { return self.others.nose = sim::near::Nose::default() };
        let at = sim::freed::pointed(ship.bodies(), a.p, sim::drive::nose_of(a.q)).and_then(|b| b.id);
        self.others.nose.points(at, s);
    }
    /// Where one goes, its world made before any other (`sim::near`): the free camera, to what it was sent to; in a ship, to the body set on its
    /// list, else to what its nose was held on.
    pub(crate) fn goes_to(&self) -> Option<u32> {
        if self.flies_free() {
            return self.freed.aims;
        }
        let listed = match self.hud.displays.go.picked.filter(|_| self.in_ship()) {
            Some(crate::displays::go::Of::Body(b)) => Some(b),
            _ => None,
        };
        listed.or(self.others.nose.to)
    }
    /// Whether the eye is the free camera's: on foot nowhere, in no seat.
    pub fn flies_free(&self) -> bool {
        !self.walks && !self.seated
    }
    /// Tied to the world there from now on, however far off (worlds looked at beside it, by a test that puts the eye by them).
    pub fn stays_by_its_world(&mut self) {
        self.freed.stays = true;
    }
    /// Whether it is out in space, untied from the world under it.
    pub fn is_out(&self) -> bool {
        self.flies_free() && self.freed.out.is_some()
    }
    /// What a body of its system is called, by its place on the system's map; none, no such one.
    pub(crate) fn called(&self, id: u32) -> Option<String> {
        let (map, seed) = (&self.over.light.sky.system.map, self.over.place().mapped.facts.which.seed);
        ((id as usize) < map.bodies.len()).then(|| rules::names::body(map, &rules::names::star_of(seed), id as usize, &rules::names::gate_world(seed)))
    }
    /// Another of its cameras: flying where it looks, over a body as over its ground, round one.
    pub fn next_camera(&mut self) {
        if !self.flies_free() || self.posed.is_some() || self.freed.stays {
            return;
        }
        self.freed_told();
        let axes = self.over.light.hour.heavens.axes;
        let sky = Skies { bodies: &self.freed.bodies, axes: &axes };
        let (at, looks) = place_of(&self.at, &self.over.under.chart, self.over.radius());
        self.freed.camera = self.freed.camera.next(&sky, at, self.freed.out.is_some().then(|| looks[2].map(|c| -c)));
        self.freed.changed = Some(Instant::now());
    }
    /// The wheel turned by so many notches: round a body, nearer to it; false: not that camera's.
    pub fn camera_wheel(&mut self, by: f64) -> bool {
        let free = self.flies_free();
        match &mut self.freed.camera {
            Camera::Round(r) if free => r.wheeled(by),
            _ => return false,
        }
        true
    }
    /// Which camera it is, in a word: none, not flying freely.
    pub fn camera(&self) -> Option<&'static str> {
        (self.flies_free() && self.posed.is_none()).then_some(match self.freed.camera {
            Camera::Fly => "Fly",
            Camera::Over(_) => "Reference",
            Camera::Round(_) => "Orbit",
        })
    }
    /// The same and the body it goes by, as the screen says them: as long as there is one; else for a moment, once changed.
    pub fn camera_shown(&self) -> Option<(&'static str, Option<u32>)> {
        let (of, new) = (self.freed.camera.of(), self.freed.changed.is_some_and(|t| t.elapsed().as_secs_f64() < WHEELED));
        self.camera().filter(|_| of.is_some() || new).map(|c| (c, of))
    }
    /// How far off the ground of that body it is, m.
    pub fn camera_far(&self) -> Option<f64> {
        let b = self.freed.camera.of().and_then(|id| self.freed.bodies.iter().find(|b| b.id == Some(id)))?;
        let r = self.over.radius() + self.at.y;
        Some(if b.key == Which::Home { self.high() } else { length([0, 1, 2].map(|k| self.at.up[k] * r - b.at[k])) - b.radius })
    }
    /// The body the free camera points at, out in space: what it goes to, straight ahead.
    /// (Not the one its camera goes by, which is told low in the view.)
    pub fn pointed(&self) -> Option<Pointed> {
        let (out, _) = self.freed.out.as_ref().filter(|_| self.is_out())?;
        let axes = self.over.light.hour.heavens.axes;
        let (at, looks) = out.eye(&Skies { bodies: &self.freed.bodies, axes: &axes });
        // (Not the world it is by: that is all there is under it.)
        let b = freed::pointed(&self.freed.bodies, at, looks[2].map(|c| -c)).filter(|b| length([0, 1, 2].map(|k| b.at[k] - at[k])) > 2.0 * b.radius)?;
        if b.id == self.freed.camera.of() {
            return None;
        }
        let to = [0, 1, 2].map(|k| b.at[k] - at[k]);
        let [x, y, z] = looks.map(|w| w[0] * to[0] + w[1] * to[1] + w[2] * to[2]);
        let (far, wide) = (length(to), f64::from(self.wide()));
        Some(Pointed { id: b.id?, far: far - b.radius, on: [x / -z / wide, y / -z / wide], large: b.radius / far / wide })
    }
    /// How fast the free camera goes, m/s, and how many times as fast as a ship the wheel has it: as it goes or as the wheel is turned; else none.
    pub fn free_speed(&self) -> Option<(f64, f64)> {
        let (v, wheeled) = (self.freed.pace.now(), self.freed.wheeled.is_some_and(|t| t.elapsed().as_secs_f64() < WHEELED));
        (self.camera().is_some() && (v > 0.0 || wheeled)).then_some((v, self.freed.share / SHARE))
    }
    /// Whether it may stand where it is: not out in space, where there is no ground (told so then).
    pub(crate) fn has_ground(&mut self) -> bool {
        let out = self.flies_free() && self.posed.is_none() && freed::is_out(self.at.y, self.over.radius(), self.freed.out.is_some());
        self.freed.refused = out.then(Instant::now);
        !out
    }
    /// What is told of that, for a moment.
    pub(crate) fn no_ground(&self) -> Option<&'static str> {
        self.freed.refused.filter(|t| t.elapsed().as_secs_f64() < TOLD).map(|_| "No ground to stand on: fly down to a world")
    }
    /// The sky's bodies told it as they are from this world now.
    pub(crate) fn freed_told(&mut self) {
        let hour = &self.over.light.hour;
        let now = (self.over.place().mapped.facts.which, hour.time);
        if self.freed.told != Some(now) {
            crate::piloting::told(&self.over.light.sky.system, (&hour.heavens, hour.time), self.over.radius(), &mut self.freed.bodies, &mut self.freed.grounds);
            self.freed.told = Some(now);
        }
    }
    /// The hands' asks out there: turned with nothing to stop it straight up or down (`Asked` has the turn over the way it looks).
    pub(crate) fn turned_freely(&mut self, held: &Held, mouse: [f64; 2], seen: Seen, (h, speed): (&Hands, f64)) -> Asked {
        let ahead = At { yaw: 0.0, pitch: 0.0, ..self.at };
        let a = self.controls.read(held, mouse, seen, &ahead, (h, speed), BEAT);
        Asked { yaw: self.at.yaw + a.yaw, pitch: self.at.pitch + a.pitch, ..a }
    }
    /// A beat of the free camera, `turn` how far it is turned left and down: true where it is out in space, all of it done here.
    pub(crate) fn goes_freely(&mut self, a: &Asked, turn: [f64; 2]) -> bool {
        self.freed_told();
        self.freed.asked(a.speed);
        let r = self.over.radius();
        // (Its body gone from the sky, as another star's is come to: flying again.)
        if self.freed.camera.of().is_some_and(|id| !self.freed.bodies.iter().any(|b| b.id == Some(id))) {
            self.freed.camera = Camera::Fly;
        }
        let round = matches!(self.freed.camera, Camera::Round(_));
        if self.posed.is_some() || self.freed.stays || !round && !freed::is_out(self.at.y, r, self.freed.out.is_some()) {
            (self.freed.out, self.freed.aims) = (None, None);
            // (Low over a ground, it is that ground it flies over.)
            if let (Camera::Over(id), Some(own)) = (&mut self.freed.camera, self.freed.bodies.iter().find(|b| b.key == Which::Home).and_then(|b| b.id)) {
                *id = own;
            }
            // (Come down leaning, looking straight at the ground: level again as it is moved.)
            if self.at.roll != 0.0 && self.posed.is_none() && (a.go != [0.0; 3] || turn != [0.0; 2]) {
                self.at.roll = if self.at.roll.abs() < 1e-3 { 0.0 } else { self.at.roll * (1.0 - 3.0 * BEAT) };
            }
            return false;
        }
        let (chart, axes) = (self.over.under.chart, self.over.light.hour.heavens.axes);
        let sky = Skies { bodies: &self.freed.bodies, axes: &axes };
        let kept = self.freed.out.filter(|(_, was)| *was == self.at).map(|(out, _)| out);
        let mut out = kept.unwrap_or_else(|| {
            let (p, looks) = place_of(&self.at, &chart, r);
            // (Put elsewhere, it is as far off the body it goes round as it is now.)
            if let (Camera::Round(was), true) = (&self.freed.camera, self.freed.out.is_some()) {
                let b = self.freed.bodies.iter().find(|b| b.id == Some(was.of));
                self.freed.camera = b.and_then(|b| freed::Round::new(b, p)).map_or(Camera::Fly, Camera::Round);
            }
            freed::Freed::new(p, looks, &sky)
        });
        if round {
            self.freed.aims = self.freed.camera.of();
        } else if a.go[2] > 0.0 {
            let (at, looks) = out.eye(&sky);
            self.freed.aims = freed::pointed(sky.bodies, at, looks[2].map(|c| -c)).map_or(self.freed.aims, |b| b.id);
        }
        let times = if a.fast { FAST } else { 1.0 } * if round { 1.0 } else { a.speed / SHARE };
        out.step(&Goes { go: a.go, turn, times }, &sky, (BEAT, &mut self.freed.pace), &mut self.freed.camera);
        let (p, looks) = out.eye(&sky);
        self.at = eye_of(p, looks, &chart, r);
        self.over.follow(&mut self.at);
        self.freed.out = Some((out, self.at));
        true
    }
    /// A beat of it tied to its world: as fast as a ship so high over its ground, gone along the land.
    pub(crate) fn goes_tied(&mut self, a: &Asked) {
        let much = length(a.go);
        if much == 0.0 && self.freed.pace.now() == 0.0 {
            return;
        }
        let (chart, axes, r) = (self.over.under.chart, self.over.light.hour.heavens.axes, self.over.radius());
        let frame = chart.frame(self.at.up);
        let sky = Skies { bodies: &self.freed.bodies, axes: &axes };
        let (look, [s, c]) = (self.at.in_sky(), [self.at.yaw.sin(), self.at.yaw.cos()]);
        let [right, up, ahead] = a.go;
        let on = [look[0] * ahead + c * right, look[1] * ahead + up, -look[2] * ahead - s * right];
        let far = length(on);
        let way = if far > 0.0 { sky.to_stars([0, 1, 2].map(|i| (0..3).map(|k| frame[k][i] * on[k]).sum::<f64>() / far)) } else { self.freed.pace.way() };
        let p = self.at.up.map(|v| v * (r + self.at.y));
        let [most, left] = freed::allows(sky.bodies, p, sky.to_land(way), Some(self.high()));
        let times = a.speed / SHARE * if a.fast { FAST } else { 1.0 };
        let v = self.freed.pace.on(&Push { way, much, most, left, grows: grows_in(sky.bodies, p, &FLIGHT), times }, BEAT);
        let v = sky.to_land(v);
        self.at = self.at.gone(&chart, frame.map(|f| (f[0] * v[0] + f[1] * v[1] + f[2] * v[2]) * BEAT), r);
    }
    /// Another world of its system is the one flown over from now on, its hour told: the eye where it was among the stars.
    pub(crate) fn freed_over(&mut self) {
        self.freed_told();
        let (chart, r, axes) = (self.over.under.chart, self.over.radius(), self.over.light.hour.heavens.axes);
        let Some((out, _)) = self.freed.out else { return };
        let (p, looks) = out.eye(&Skies { bodies: &self.freed.bodies, axes: &axes });
        self.at = eye_of(p, looks, &chart, r);
        self.over.follow(&mut self.at);
        self.freed.out = Some((out, self.at));
    }
}

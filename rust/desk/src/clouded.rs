//! A world's clouds as it is flown over or walked under, behind the weather's switch (on by itself; `--no-weather` or `--clear`, or ordered, `weather off`: none): its weather's systems and the clouds' shapes made on
//! threads, then its map kept up with its moment (`draw::clouds`).
use std::sync::Arc;

use base::bytemuck::Zeroable;
use base::jobs::{Asked, Need, Pool, State};
use draw::clouds::{Block, shapes};
use draw::scene::Scene;
use world::moment::{At, Over};
use world::weather::systems::{Lows, Made, Systems, Systems_, over};
use world::weather::{Grounds, Hours};
use world::worlds::Placed;

use crate::card::Card;

/// How high the flat sheet they are drawn on stands, m over the sea on an Earth, seen from the first height down: over most mountains; from the second up it lies where
/// low and middle clouds do. It is a stand-in (weather 5): within so far of it, m, none of it is seen, whole from the second.
const SHEET: f64 = 6000.0;
const SINKS: [f64; 2] = [18_000.0, 45_000.0];
const THROUGH: [f64; 2] = [150.0, 1200.0];
/// How often what hides the sun is asked again, h of the weather's, and how fast it is taken, s.
const ASKED_EACH: f64 = 0.02;
const TAKEN: f64 = 1.0;
/// How long they take to come, s, once their map is there.
const COMES: f64 = 1.5;

type Weather = Arc<(Arc<Placed>, Made)>;
/// Its shapes on the threads: their parts, those done, then the whole of them.
#[derive(Default)]
struct Shaping {
    asked: Vec<Asked<Vec<[f32; 4]>>>,
    done: Vec<Vec<[f32; 4]>>,
    whole: Option<Asked<Vec<u8>>>,
}
impl Shaping {
    /// The whole block, once it is there; asked for by the first call.
    fn beat(&mut self, pool: &Pool) -> Option<Vec<u8>> {
        if let Some(whole) = &mut self.whole {
            match whole.take() {
                State::Done(b) => return Some(b),
                State::Failed => *self = Shaping::default(),
                State::Waiting => {}
            }
            return None;
        }
        if self.asked.is_empty() {
            self.asked = (0..shapes::PARTS).map(|k| pool.ask(Need::Ahead, move |_| shapes::part(shapes::SIDE, k))).collect();
        }
        // (Taken in their order.)
        while let Some(next) = self.asked.get_mut(self.done.len()) {
            match next.take() {
                State::Done(p) => self.done.push(p),
                State::Failed => {
                    *self = Shaping::default();
                    return None;
                }
                State::Waiting => return None,
            }
        }
        let parts = std::mem::take(&mut self.done);
        self.whole = Some(pool.ask(Need::Ahead, move |_| shapes::made(&parts)));
        None
    }
}
#[derive(Default)]
pub struct Clouded {
    pub on: bool,
    /// Its shapes, the same on every world.
    shapes: Option<Arc<Vec<u8>>>,
    shaping: Shaping,
    weather: Option<Weather>,
    making: Option<Asked<Weather>>,
    came: f64,
    /// How long the last frame was, s: for the worlds beside.
    pub(crate) step: f64,
    /// Whether the world it is over has any, worked out once.
    any: Option<(Arc<Placed>, bool)>,
    sun: Before,
}
/// How much of the sun they hide from the eye: as it is taken, as it was last worked out, when, and the next on its way.
#[derive(Default)]
struct Before {
    now: f64,
    to: f64,
    hour: Option<f64>,
    asked: Option<Asked<f64>>,
}
/// Whether a world has the air for clouds, and any rain to make them of.
pub(crate) fn any(p: &Placed) -> bool {
    p.gate.env.atmosphere.pressure >= 0.02 && p.mapped.plan.weather.rain.iter().flatten().any(|v| *v > 1e-3)
}
/// Where in the clouds' shapes a world's own begin.
pub(crate) fn begins(seed: u32) -> [f32; 3] {
    [0, 9, 21].map(|k| (seed.wrapping_mul(2_654_435_761).rotate_left(k) >> 8) as f32 / 16_777_216.0)
}
/// How much of a place's sky is covered by what hides the sun, at an hour of its weather.
fn hides(of: &Weather, hours: f64, d: [f64; 3]) -> f64 {
    let (p, made) = &**of;
    let table = &p.mapped.plan.weather;
    let (mut room, mut all, mut told) = (Lows::new(), Systems::new(), Box::new(<Systems_ as Zeroable>::zeroed()));
    made.at(table, hours, &mut room, &mut all);
    all.give(made, &mut told);
    let grounds = Grounds::new(table, made.tracks.clock.season_at(hours));
    let o = over(&p.numbers, &told, d, &grounds.at(d));
    let [low, middle, high, tower] = [o.low, o.middle, o.high, o.tower].map(f64::from);
    1.0 - (1.0 - 0.95 * low) * (1.0 - 0.95 * middle) * (1.0 - 0.4 * high) * (1.0 - tower)
}
/// Where the way to the sun goes through their sheet, `rise` radii over the eye.
fn towards(eye: [f64; 3], sun: [f64; 3], rise: f64) -> [f64; 3] {
    let mu: f64 = (0..3).map(|k| eye[k] * sun[k]).sum();
    let v: [f64; 3] = core::array::from_fn(|k| eye[k] + (sun[k] - eye[k] * mu) / mu.max(0.1) * rise);
    v.map(|c| c / base::sums::length(v))
}
/// What the pass is told of this world, its gas thinning out to a third in so many m: the Earth's tops, by how deep its air is; the eye so high, m, as deep in its water.
fn block(p: &Placed, gas: f64, came: f64, (y, deep): (f64, f64)) -> Block {
    let begins = begins(p.mapped.facts.seed);
    let by = gas / 8000.0;
    let tops = [1900.0, 5000.0, 10_000.0, 12_500.0].map(|h| h * by);
    let sheet = SHEET * by;
    let sinks = base::sums::smooth(SINKS[0], SINKS[1], y);
    let stands = sheet + sinks * (0.7 * tops[0] + 0.3 * tops[1] - sheet);
    // (None from under water: its surface has them mirrored in no way yet.)
    let came = came * (1.0 - base::sums::smooth(0.0, 0.3, deep));
    let much = came * base::sums::smooth(THROUGH[0], THROUGH[1], (y - stands).abs());
    Block {
        much: much as f32,
        thick: (p.gate.env.atmosphere.pressure.sqrt()).clamp(0.4, 1.6) as f32,
        rests: [stands as f32, came as f32],
        tops: tops.map(|h| h as f32),
        begins: [begins[0], begins[1], begins[2], y as f32],
    }
}
impl Clouded {
    /// Whether this world has some, not all come yet.
    pub(crate) fn waits(&self) -> bool {
        self.on && self.any.as_ref().is_some_and(|w| w.1) && self.came < 1.0
    }
    fn any(&mut self, place: &Arc<Placed>) -> bool {
        if self.any.as_ref().is_none_or(|(p, _)| !Arc::ptr_eq(p, place)) {
            self.any = Some((place.clone(), any(place)));
        }
        self.any.as_ref().is_some_and(|w| w.1)
    }
    fn shapes(&mut self, pool: &Pool) -> Option<Arc<Vec<u8>>> {
        if self.shapes.is_none() {
            self.shapes = self.shaping.beat(pool).map(Arc::new);
        }
        self.shapes.clone()
    }
    fn weather(&mut self, place: &Arc<Placed>, pool: &Pool) -> Option<&Weather> {
        if self.weather.as_ref().is_some_and(|w| !Arc::ptr_eq(&w.0, place)) {
            self.weather = None;
        }
        if self.weather.is_none() {
            let of = place.clone();
            let asked = self.making.get_or_insert_with(|| pool.ask(Need::Ahead, move |_| Arc::new((of.clone(), of.weather()))));
            match asked.take() {
                State::Done(w) => (self.weather, self.making) = (Some(w).filter(|w| Arc::ptr_eq(&w.0, place)), None),
                State::Failed => self.making = None,
                State::Waiting => {}
            }
        }
        self.weather.as_ref()
    }
}
impl Clouded {
    /// What it needs made on threads and put on the card of `scene`, which draws this world; with the switch off, or none to be seen here, all of it let go of.
    pub(crate) fn readied(&mut self, (card, pool): (&Card, &Pool), scene: &mut Scene, place: &Arc<Placed>) -> Result<(), String> {
        let any = self.on && self.any(place);
        // (Made on a world with no clouds of its own too: for those of the worlds in its sky.)
        let shapes = if self.on { self.shapes(pool) } else { None };
        if !any {
            *self = Clouded { on: self.on, shapes: self.shapes.take(), shaping: std::mem::take(&mut self.shaping), any: self.any.take(), ..Clouded::default() };
            return if scene.clouds_has() { scene.clouds_gone(&card.device) } else { Ok(()) };
        }
        if let Some(why) = scene.clouds_failed() {
            return Err(format!("the weather's map: {why}"));
        }
        let known = self.weather.as_ref().is_some_and(|w| Arc::ptr_eq(&w.0, place));
        let Some(shapes) = shapes else { return Ok(()) };
        if self.weather(place, pool).is_none() || (known && scene.clouds_has()) {
            return Ok(());
        }
        self.came = 0.0;
        scene.clouds_put((&card.device, &card.queue, pool), place, &shapes)
    }
    /// This frame's, `s` seconds on, once all of it is there: `scene` was just told its moment, its eye at `at` over `over`, its gas so deep (`Frame.u_airs`).
    pub(crate) fn told(&mut self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, scene: &mut Scene, (over, at, gas): (&Over, &At, f32), s: f64) {
        let Some((p, weather)) = self.weather.as_deref().filter(|_| scene.clouds_has()) else { return };
        let gas = f64::from(gas) * over.radius();
        let block = block(p, gas, self.came, (at.y, over.under.deep));
        let hours = Hours::of(over.light.hour.time).told();
        let whole = scene.clouds_told(queue, encoder, (weather, p), (hours, p.globe.to_map(at.up)), &block);
        self.came = if whole { (self.came + s / COMES).min(1.0) } else { 0.0 };
    }
    /// How much of the sun they hide from the eye this frame, its glare and its rays with it, `s` seconds on (the sky's `Sky::clouds`): none told while they are not drawn.
    /// (By how much of the sky there is covered, not by the very cloud before it: the sheet's shapes are the card's.)
    pub(crate) fn before(&mut self, pool: &Pool, over: &Over, at: &At, s: f64) -> Option<f64> {
        let Some(of) = self.weather.clone().filter(|_| self.on && self.came > 0.0) else {
            self.sun = Before::default();
            return None;
        };
        let sun = &mut self.sun;
        match sun.asked.as_mut().map(Asked::take) {
            Some(State::Done(v)) => {
                (sun.to, sun.asked) = (v, None);
            }
            Some(State::Failed) => sun.asked = None,
            _ => {}
        }
        let hours = Hours::of(over.light.hour.time).told();
        if sun.asked.is_none() && sun.hour.is_none_or(|h| (hours - h).abs() >= ASKED_EACH) {
            sun.hour = Some(hours);
            let globe = &of.0.globe;
            let d = towards(globe.to_map(at.up), globe.to_map(over.light.hour.heavens.sun), (SHEET - at.y).max(0.0) / over.radius());
            let of = of.clone();
            sun.asked = Some(pool.ask(Need::Ahead, move |_| hides(&of, hours, d)));
        }
        sun.now += (sun.to - sun.now) * (s / TAKEN).min(1.0);
        Some(self.came * sun.now * (1.0 - base::sums::smooth(SHEET - THROUGH[1], SHEET, at.y)))
    }
    /// Switched and given the shapes as another has them: those of a world beside, as its own.
    pub(crate) fn as_of(&mut self, own: &(bool, Option<Arc<Vec<u8>>>)) {
        self.on = own.0;
        if self.shapes.is_none() {
            self.shapes.clone_from(&own.1);
        }
    }
    pub(crate) fn own(&self) -> (bool, Option<Arc<Vec<u8>>>) {
        (self.on, self.shapes.clone())
    }
}
impl crate::flown::Flown {
    /// Its clouds this frame, `s` seconds on.
    pub(crate) fn clouds_beat(&mut self, with: (&Card, &Pool), scene: &mut Scene, encoder: &mut wgpu::CommandEncoder, s: f64) -> Result<(), String> {
        self.clouded.readied(with, scene, self.over.place())?;
        self.clouded.told(&with.0.queue, encoder, scene, (&self.over, &self.at, self.moment.frame.u_airs.x), s);
        self.clouded.step = s;
        self.over.light.sky.clouds = self.clouded.before(with.1, &self.over, &self.at, s);
        Ok(())
    }
}

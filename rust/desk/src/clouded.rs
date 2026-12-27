//! A world's clouds as it is flown over, behind the weather's switch (`--weather`; ordered, `weather on`; off by itself): its weather's systems and the clouds' shapes made on
//! threads, then its map kept up with its moment (`draw::clouds`).
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use draw::clouds::{Block, shapes};
use draw::scene::Scene;
use world::given::Frame;
use world::moment::{At, Over};
use world::weather::Hours;
use world::weather::systems::Made;
use world::worlds::Placed;

use crate::card::Card;

/// Seen from so high over the ground on, m, whole from the second: under it, one is among them, and they are not there yet (weather 5).
const FROM: [f64; 2] = [18_000.0, 45_000.0];
/// How long they take to come, s, once their map is there.
const COMES: f64 = 1.5;

type Weather = (Arc<Placed>, Made);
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
    /// How wet the world it is over is, worked out once.
    wet: Option<(Arc<Placed>, f64)>,
}
/// Whether a world has the air for clouds, and how wet its climate is: how much of what its weather has it has the water for.
pub(crate) fn wet(p: &Placed) -> f64 {
    let (rain, n) = (&p.mapped.plan.weather.rain, p.mapped.plan.weather.rain.len().max(1));
    let mean = rain.iter().map(|r| r.iter().map(|v| f64::from(*v)).sum::<f64>() / 4.0).sum::<f64>() / n as f64;
    if p.gate.env.atmosphere.pressure < 0.02 { 0.0 } else { base::sums::smooth(0.0, 0.25, mean) }
}
/// Where in the clouds' shapes a world's own begin.
pub(crate) fn begins(seed: u32) -> [f32; 3] {
    [0, 9, 21].map(|k| (seed.wrapping_mul(2_654_435_761).rotate_left(k) >> 8) as f32 / 16_777_216.0)
}
/// What the pass is told of this world, its gas thinning out to a third in so many m: the Earth's tops, by how deep its air is.
fn block(p: &Placed, wet: f64, gas: f64, much: f64) -> Block {
    let [x, y, z] = begins(p.mapped.facts.seed);
    let by = gas / 8000.0;
    Block {
        much: much as f32,
        thick: (p.gate.env.atmosphere.pressure.sqrt()).clamp(0.4, 1.6) as f32,
        rests: [0.0; 2],
        tops: [1900.0, 5000.0, 10_000.0, 12_500.0].map(|h| (h * by) as f32),
        begins: [x, y, z, wet as f32],
    }
}
impl Clouded {
    /// None of it made yet, its switch so.
    pub fn switched(on: bool) -> Clouded {
        Clouded { on, ..Clouded::default() }
    }
    /// Whether this world has some, not all come yet.
    pub(crate) fn waits(&self) -> bool {
        self.on && self.wet.as_ref().is_some_and(|w| w.1 > 0.0) && self.came < 1.0
    }
    fn wet(&mut self, place: &Arc<Placed>) -> f64 {
        if self.wet.as_ref().is_none_or(|(p, _)| !Arc::ptr_eq(p, place)) {
            self.wet = Some((place.clone(), wet(place)));
        }
        self.wet.as_ref().map_or(0.0, |w| w.1)
    }
    fn shapes(&mut self, pool: &Pool) -> Option<Arc<Vec<u8>>> {
        if self.shapes.is_none() {
            self.shapes = self.shaping.beat(pool).map(Arc::new);
        }
        self.shapes.clone()
    }
    fn weather(&mut self, place: &Arc<Placed>, pool: &Pool) -> Option<&Weather> {
        if self.weather.as_ref().is_some_and(|(p, _)| !Arc::ptr_eq(p, place)) {
            self.weather = None;
        }
        if self.weather.is_none() {
            let of = place.clone();
            let asked = self.making.get_or_insert_with(|| pool.ask(Need::Ahead, move |_| (of.clone(), of.weather())));
            match asked.take() {
                State::Done(w) => (self.weather, self.making) = (Some(w).filter(|(p, _)| Arc::ptr_eq(p, place)), None),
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
        let wet = if self.on { self.wet(place) } else { 0.0 };
        // (Made on a world with no clouds of its own too: for those of the worlds in its sky.)
        let shapes = if self.on { self.shapes(pool) } else { None };
        if wet <= 0.0 {
            *self = Clouded { on: self.on, shapes: self.shapes.take(), shaping: std::mem::take(&mut self.shaping), wet: self.wet.take(), ..Clouded::default() };
            return if scene.clouds_has() { scene.clouds_gone(&card.device) } else { Ok(()) };
        }
        if let Some(why) = scene.clouds_failed() {
            return Err(format!("the weather's map: {why}"));
        }
        let known = self.weather.as_ref().is_some_and(|(p, _)| Arc::ptr_eq(p, place));
        let Some(shapes) = shapes else { return Ok(()) };
        if self.weather(place, pool).is_none() || (known && scene.clouds_has()) {
            return Ok(());
        }
        self.came = 0.0;
        scene.clouds_put((&card.device, &card.queue, pool), place, &shapes)
    }
    /// This frame's, `s` seconds on, once all of it is there: `scene` was just told its moment (`frame`), its eye at `at` over `over`.
    pub(crate) fn told(&mut self, queue: &wgpu::Queue, encoder: &mut wgpu::CommandEncoder, scene: &mut Scene, (over, at, frame): (&Over, &At, &Frame), s: f64) {
        let Some((p, weather)) = self.weather.as_ref().filter(|_| scene.clouds_has()) else { return };
        let high = at.y - over.under.high;
        let gas = f64::from(frame.u_airs.x) * over.radius();
        let block = block(p, self.wet.as_ref().map_or(0.0, |w| w.1), gas, self.came * base::sums::smooth(FROM[0], FROM[1], high));
        let hours = Hours::of(over.light.hour.time).told();
        let whole = scene.clouds_told(queue, encoder, (weather, p), (hours, p.globe.to_map(at.up)), &block);
        self.came = if whole { (self.came + s / COMES).min(1.0) } else { 0.0 };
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
        self.clouded.told(&with.0.queue, encoder, scene, (&self.over, &self.at, &self.moment.frame), s);
        self.clouded.step = s;
        Ok(())
    }
}

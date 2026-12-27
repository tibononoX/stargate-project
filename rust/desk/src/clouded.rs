//! A world's clouds as it is flown over, behind the weather's switch (`--weather`; ordered, `weather on`; off by itself): its weather's systems and the clouds' shapes made on
//! threads, then its map kept up with its moment (`draw::clouds`).
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use draw::clouds::{Block, shapes};
use draw::scene::Scene;
use world::weather::Hours;
use world::weather::systems::Made;
use world::worlds::Placed;

use crate::card::Card;

/// Seen from so high over the ground on, m, whole from the second: under it, one is among them, and they are not there yet (weather 5).
const FROM: [f64; 2] = [18_000.0, 45_000.0];
/// How long they take to come, s, once their map is there.
const COMES: f64 = 1.5;

type Weather = (Arc<Placed>, Made);
#[derive(Default)]
pub struct Clouded {
    pub on: bool,
    /// Its shapes, the same on every world.
    shapes: Option<Arc<Vec<u8>>>,
    shaping: Option<Asked<Vec<u8>>>,
    weather: Option<Weather>,
    making: Option<Asked<Weather>>,
    came: f64,
    /// How wet the world it is over is, worked out once.
    wet: Option<(Arc<Placed>, f64)>,
}
/// Whether a world has the air for clouds, and how wet its climate is: how much of what its weather has it has the water for.
fn wet(p: &Placed) -> f64 {
    let (rain, n) = (&p.mapped.plan.weather.rain, p.mapped.plan.weather.rain.len().max(1));
    let mean = rain.iter().map(|r| r.iter().map(|v| f64::from(*v)).sum::<f64>() / 4.0).sum::<f64>() / n as f64;
    if p.gate.env.atmosphere.pressure < 0.02 { 0.0 } else { base::sums::smooth(0.0, 0.25, mean) }
}
/// What the pass is told of this world, its gas thinning out to a third in so many m: the Earth's tops, by how deep its air is.
fn block(p: &Placed, wet: f64, gas: f64, much: f64) -> Block {
    let seed = p.mapped.facts.seed;
    let share = |k: u32| (seed.wrapping_mul(2_654_435_761).rotate_left(k) >> 8) as f32 / 16_777_216.0;
    let by = gas / 8000.0;
    Block {
        much: much as f32,
        thick: (p.gate.env.atmosphere.pressure.sqrt()).clamp(0.4, 1.6) as f32,
        rests: [0.0; 2],
        tops: [1900.0, 5000.0, 10_000.0, 12_500.0].map(|h| (h * by) as f32),
        begins: [share(0), share(9), share(21), wet as f32],
    }
}
impl Clouded {
    /// None of it made yet, its switch so.
    pub fn switched(on: bool) -> Clouded {
        Clouded { on, ..Clouded::default() }
    }
    fn wet(&mut self, place: &Arc<Placed>) -> f64 {
        if self.wet.as_ref().is_none_or(|(p, _)| !Arc::ptr_eq(p, place)) {
            self.wet = Some((place.clone(), wet(place)));
        }
        self.wet.as_ref().map_or(0.0, |w| w.1)
    }
    fn shapes(&mut self, pool: &Pool) -> Option<Arc<Vec<u8>>> {
        if self.shapes.is_none() {
            match self.shaping.get_or_insert_with(|| pool.ask(Need::Ahead, |_| shapes::made(shapes::SIDE))).take() {
                State::Done(b) => self.shapes = Some(Arc::new(b)),
                State::Failed => self.shaping = None,
                State::Waiting => {}
            }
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
impl crate::flown::Flown {
    /// Its clouds this frame, `s` seconds on; with the switch off nothing of them, their memory given back.
    pub(crate) fn clouds_beat(&mut self, (card, pool): (&Card, &Pool), scene: &mut Scene, encoder: &mut wgpu::CommandEncoder, s: f64) -> Result<(), String> {
        let (place, high) = (self.over.place().clone(), self.high());
        let wet = if self.clouded.on { self.clouded.wet(&place) } else { 0.0 };
        if wet <= 0.0 {
            let c = &mut self.clouded;
            *c = Clouded { on: c.on, shapes: c.shapes.take(), wet: c.wet.take(), ..Clouded::default() };
            return if scene.clouds_has() { scene.clouds_gone(&card.device) } else { Ok(()) };
        }
        if let Some(why) = scene.clouds_failed() {
            return Err(format!("the weather's map: {why}"));
        }
        let known = self.clouded.weather.as_ref().is_some_and(|(p, _)| Arc::ptr_eq(p, &place));
        let Some(shapes) = self.clouded.shapes(pool) else { return Ok(()) };
        if self.clouded.weather(&place, pool).is_none() {
            return Ok(());
        }
        if !known || !scene.clouds_has() {
            scene.clouds_put((&card.device, &card.queue, pool), &place, &shapes)?;
            self.clouded.came = 0.0;
        }
        let gas = f64::from(self.moment.frame.u_airs.x) * self.over.radius();
        let much = self.clouded.came * base::sums::smooth(FROM[0], FROM[1], high);
        let hours = Hours::of(self.over.light.hour.time).told();
        let Some((p, weather)) = &self.clouded.weather else { return Ok(()) };
        let whole = scene.clouds_told(&card.queue, encoder, (weather, p), (hours, p.globe.to_map(self.at.up)), &block(p, wet, gas, much));
        self.clouded.came = if whole { (self.clouded.came + s / COMES).min(1.0) } else { 0.0 };
        Ok(())
    }
}

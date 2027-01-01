//! A world's clouds as it is flown over or walked under, behind the weather's switch (on by itself; `--no-weather` or `--clear`, or ordered, `weather off`: none): its weather's systems and the clouds' shapes made on
//! threads, then its map kept up with its moment (`draw::clouds`).
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use draw::clouds::{Block, Laid, shapes};
use draw::scene::Scene;
use world::moment::{At, Over, SHEET};
use world::weather::{AtEye, Hours};
use world::weather::round::Round;
use world::weather::systems::Made;
use world::worlds::Placed;

use crate::card::Card;
use crate::clouded_before::Before;

/// Those near are marched through (weather 5): all of them from the first height down, none from the second up, m, their columns made from the third down; so far off, km, they end,
/// and the flat ones lie, on a sheet where low and middle clouds do: within so far of it, m, none of it is seen, whole from the second.
const MARCHED: [f64; 3] = [40_000.0, 80_000.0, 120_000.0];
const REACH: f64 = 240.0;
const THROUGH: [f64; 2] = [150.0, 1200.0];
/// How long they take to come, s, once their map is there; the showers round the eye too, each itself, seen from up to so high, m: from over that the map's towers alone.
const COMES: f64 = 1.5;
const SINGLY: [f64; 2] = [15_000.0, 60_000.0];

/// A world and its weather's systems.
pub(crate) type Weather = Arc<(Arc<Placed>, Made)>;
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
        self.whole = Some(pool.ask(Need::Ahead, move |_| shapes::whole_of(&parts)));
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
    /// Its map and its shapes being put on this card, by a job.
    laying: Option<(wgpu::Device, Asked<Laid>)>,
    came: f64,
    /// The same of those near, once their columns are there.
    near: f64,
    /// The showers round the eye; how far they have come, and whether they still do.
    round: Round,
    singly: f64,
    comes: bool,
    /// How long the last frame was, s: for the worlds beside.
    pub(crate) step: f64,
    /// Whether the world it is over has any, worked out once.
    any: Option<(Arc<Placed>, bool)>,
    sun: Before,
}
/// Whether a world has the air for clouds, and any rain to make them of.
pub(crate) fn any(p: &Placed) -> bool {
    p.gate.env.atmosphere.pressure >= 0.02 && p.mapped.plan.weather.rain.iter().flatten().any(|v| *v > 1e-3)
}
/// Where in the clouds' shapes a world's own begin.
pub(crate) fn begins(seed: u32) -> [f32; 3] {
    [0, 9, 21].map(|k| (seed.wrapping_mul(2_654_435_761).rotate_left(k) >> 8) as f32 / 16_777_216.0)
}
/// What the pass is told of this world, its gas thinning out to a third in so many m: the Earth's tops, by how deep its air is; the eye so high, m, as deep in its water.
fn block(p: &Placed, gas: f64, (came, near): (f64, f64), (y, deep): (f64, f64)) -> Block {
    let begins = begins(p.mapped.facts.seed);
    let by = gas / 8000.0;
    let tops = [1900.0, 5000.0, 10_000.0, 12_500.0].map(|h| h * by);
    let stands = 0.7 * tops[0] + 0.3 * tops[1];
    let marched = near * (1.0 - base::sums::smooth(MARCHED[0], MARCHED[1], y));
    // (None from under water: its surface has them mirrored in no way yet.)
    let came = came * (1.0 - base::sums::smooth(0.0, 0.3, deep));
    let much = came * base::sums::smooth(THROUGH[0], THROUGH[1], (y - stands).abs());
    Block {
        much: much as f32,
        thick: (p.gate.env.atmosphere.pressure.sqrt()).clamp(0.4, 1.6) as f32,
        rests: [stands as f32, came as f32],
        tops: tops.map(|h| h as f32),
        begins: [begins[0], begins[1], begins[2], y as f32],
        march: [(came * marched) as f32, if y < MARCHED[2] { REACH as f32 } else { 0.0 }, 0.0, 0.0],
    }
}
impl Clouded {
    /// Whether this world has some, not all come yet.
    pub(crate) fn waits(&self) -> bool {
        self.on && self.any.as_ref().is_some_and(|w| w.1) && (self.came < 1.0 || self.comes || self.laying.is_some())
    }
    /// What of them is not there, for whoever waited in vain.
    pub(crate) fn waits_for(&self, scene: &Scene) -> String {
        if !self.waits() {
            return "all there".into();
        }
        let there = [
            ("their shapes", self.shapes.is_some()),
            ("the weather", self.weather.is_some()),
            ("laid on the card", self.laying.is_none() && scene.clouds_has()),
            ("the showers", !self.comes),
            ("their map's windows", !scene.clouds_late()),
        ];
        let not: Vec<&str> = there.iter().filter(|t| !t.1).map(|t| t.0).collect();
        format!("come {:.2}, not there: {}; their map: {}", self.came, not.join(", "), scene.clouds_wait())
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
            (self.weather, self.laying, self.round, self.singly) = (None, None, Round::default(), 0.0);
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
        if self.weather(place, pool).is_none() {
            return Ok(());
        }
        self.laying = self.laying.take().filter(|(d, _)| *d == card.device);
        if self.laying.is_none() && known && scene.clouds_has() {
            return Ok(());
        }
        self.came = 0.0;
        let (_, asked) = self.laying.get_or_insert_with(|| {
            let (device, queue, trust, place) = (card.device.clone(), card.queue.clone(), scene.trust.clone(), place.clone());
            (card.device.clone(), crate::laying::beside(pool, Need::Ahead, move || Laid::of((&device, &queue), &trust, &place, &shapes)))
        });
        match asked.take() {
            State::Done(laid) => {
                self.laying = None;
                scene.clouds_put((&card.device, pool), laid)
            }
            // (Asked for again by the next.)
            State::Failed => {
                self.laying = None;
                Ok(())
            }
            State::Waiting => Ok(()),
        }
    }
    /// This frame's, `s` seconds on, once all of it is there: `scene` was just told its moment, its eye at `at` over `over`, its gas so deep (`Frame.u_airs`).
    pub(crate) fn told(&mut self, pool: Option<&Pool>, queue: &draw::writes::Queue, encoder: &mut wgpu::CommandEncoder, scene: &mut Scene, (over, at, gas): (&Over, &At, f32), s: f64) {
        let Some(of) = self.weather.as_ref().filter(|_| self.laying.is_none() && scene.clouds_has()) else { return };
        let (p, weather) = &**of;
        let gas = f64::from(gas) * over.radius();
        let block = block(p, gas, (self.came, self.near), (at.y, over.under.deep));
        let hours = Hours::of(over.light.hour.time).told();
        let eye = p.globe.to_map(at.up);
        let low = 1.0 - base::sums::smooth(SINGLY[0], SINGLY[1], at.y);
        if low > 0.0
            && let Some(pool) = pool
        {
            self.round.beat(pool, of, (hours, eye));
        }
        self.singly = if low > 0.0 && self.round.whole(hours) { (self.singly + s / COMES).min(1.0) } else { (self.singly - s / COMES).max(0.0) };
        self.comes = pool.is_some() && low > 0.0 && self.singly < 1.0;
        let whole = scene.clouds_told(queue, encoder, (weather, p), (hours, eye), ((self.round.showers(), (low * self.singly) as f32), self.sun.aloft(), &block));
        self.near = if scene.clouds_near() { (self.near + s / COMES).min(1.0) } else { 0.0 };
        self.comes |= scene.clouds_late() || pool.is_some() && block.march[1] > 0.0 && self.near < 1.0;
        self.came = if whole { (self.came + s / COMES).min(1.0) } else { 0.0 };
    }
    /// The weather where the eye is this frame (`Before`), `s` seconds on: clear while its clouds are not drawn.
    pub(crate) fn before(&mut self, pool: &Pool, over: &Over, at: &At, s: f64) -> AtEye {
        let Some(of) = self.weather.as_ref().filter(|_| self.on && self.came > 0.0) else {
            self.sun = Before::default();
            return AtEye::CLEAR;
        };
        let (light, rise) = (&over.light.hour, (SHEET - at.y).max(0.0) / over.radius());
        let there = self.sun.beat(pool, (of, self.round.showers(), self.singly), (Hours::of(light.time).told(), at.up, light.heavens.sun, rise), s);
        let shown = self.came * (1.0 - base::sums::smooth(SHEET - THROUGH[1], SHEET, at.y));
        there.shown(self.came, shown)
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
        // (Nobody sees them come: all there at once.)
        let s = if self.unwatched() { s + COMES } else { s };
        self.clouded.told(Some(with.1), &with.0.queue, encoder, scene, (&self.over, &self.at, self.moment.frame.u_airs.x), s);
        self.clouded.step = s;
        self.over.light.sky.weather = self.clouded.before(with.1, &self.over, &self.at, s);
        Ok(())
    }
}

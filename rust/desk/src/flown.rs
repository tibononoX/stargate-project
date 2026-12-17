//! A world made from its seed, flown over freely from its ground to space, or walked on: all of it, its land, its sky and its light, by our own rules.
use std::sync::Arc;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base::jobs::{Asked, Need, Pool, State};
use base::table::Id;
use draw::given::Given;
use draw::ground::{MOST, SQUARES};
use draw::programs::Trust;
use draw::scene::Scene;
use rules::environment::time_at;
use rules::galaxy::{Galaxy, GalaxySky, galaxy_sky};
use rules::weather::WeatherKind;
use world::moment::{At, Back, Chart, LOOKS, Moment, Over, View};
use world::pieces::{Detail, Land};
use world::worlds::{Eye, Which, World, Worlds};

use crate::card::Card;
use crate::fly::WIDE;
use crate::open;

/// How far the squares reach round an eye, times their own: as far as the finest pieces are drawn (today's reachFor).
const REACH: f64 = 4.2353;
/// An eye on foot is so high, m; it walks and runs so fast, m/s.
const EYES: f64 = 1.7;
const WALKS: [f64; 2] = [1.6, 5.0];
/// A world not there in so long never will be.
const LONG: Duration = Duration::from_secs(60);

/// From where one starts, and when.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct From {
    /// On the gate's chart: x and z, m; how high over the gate's ground; round and down, degrees.
    pub place: [f64; 5],
    /// The tangent of half the window's width; none: the game's own.
    pub wide: Option<f64>,
    /// The hour its clock shows; none: what it is.
    pub hour: Option<f64>,
    /// The server's ms; none: now.
    pub now: Option<f64>,
    /// How many times as fast as it is time goes by.
    pub pace: f64,
    pub clear: bool,
}
impl Default for From {
    fn default() -> From {
        From { place: [0.0, 12.0, 60.0, 0.0, 5.0], wide: None, hour: None, now: None, pace: 1.0, clear: false }
    }
}
/// What hands ask in a beat: to the right, up, ahead, each from -1 to 1; by how much faster.
#[derive(Clone, Copy, Debug, Default)]
pub struct Hands {
    pub go: [f64; 3],
    pub fast: f64,
}

pub struct Flown {
    worlds: Worlds,
    id: Id<World>,
    pub over: Over,
    stars: Option<Asked<Option<GalaxySky>>>,
    pub at: At,
    pub walks: bool,
    wide: f32,
    time: f64,
    pace: f64,
    still: bool,
    forced: Option<WeatherKind>,
    pub moment: Moment,
    began: Instant,
    last: Instant,
}

fn scene_of(card: &Card, pool: &Pool, over: &Over, window: ([u32; 2], wgpu::TextureFormat), trust: Trust) -> Result<Scene, String> {
    let kind = if over.sky.airless() { "airless" } else { "living" };
    let mut scene = open::opened(card, pool, Given::empty(window.0, kind), window.1, trust)?;
    scene.over(&card.device, &card.queue, over)?;
    Ok(scene)
}

impl Flown {
    /// A world waited for, and the scene it is drawn in.
    pub fn new(card: &Card, pool: &Pool, which: Which, from: &From, window: ([u32; 2], wgpu::TextureFormat), trust: Trust) -> Result<(Flown, Scene), String> {
        let began = Instant::now();
        let mut worlds = Worlds::new(1, SQUARES, pool.threads());
        let id = worlds.ask(which, Need::UnderTheFeet, pool).ok_or("there is no such world")?;
        let seed = which.seed;
        let stars = Some(pool.ask(Need::Ahead, move |_| galaxy_sky(&Galaxy::new(), seed)));
        while !worlds.get(id).is_some_and(|w| w.ready()) {
            worlds.beat(&[], pool);
            std::thread::sleep(Duration::from_millis(1));
            if began.elapsed() > LONG {
                return Err("its world is not made".into());
            }
        }
        let place = worlds.get(id).and_then(World::placed).ok_or("no world")?.clone();
        let over = Over::new(place.clone(), None, Land::new(&place, Detail::default())).ok_or("its system cannot say where it is")?;
        println!("its world in {:.2} s", began.elapsed().as_secs_f64());
        let scene = scene_of(card, pool, &over, window, trust)?;
        let now = from.now.unwrap_or_else(|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0));
        let time = from.hour.map_or(now, |h| time_at(&place.gate.env.day, h, 0.0, now));
        let [x, z, high, yaw, pitch] = from.place;
        let at = At::on_chart(&Chart::default(), [x, z], high, yaw.to_radians(), pitch.to_radians(), over.radius());
        let wide = from.wide.map_or(WIDE.to_radians().tan(), |w| w as f32);
        let (forced, last) = (from.clear.then_some(WeatherKind::Clear), Instant::now());
        let still = from.now.is_some();
        let moment = Moment::default();
        Ok((Flown { worlds, id, over, stars, at, walks: false, wide, time, pace: from.pace, still, forced, moment, began, last }, scene))
    }

    /// On another card, the last one lost: its land to be made again, its light read again.
    pub fn again(&mut self, card: &Card, pool: &Pool, window: ([u32; 2], wgpu::TextureFormat), trust: Trust) -> Result<Scene, String> {
        self.over.land = Land::new(&self.over.place, Detail::default());
        self.over.back = Back::default();
        let mut scene = scene_of(card, pool, &self.over, window, trust)?;
        if let Some(g) = &self.over.galaxy {
            scene.stars(&card.device, &card.queue, g)?;
        }
        Ok(scene)
    }
    /// So many hours of its clock later.
    pub fn later(&mut self, hours: f64) {
        self.time += hours / 24.0 * self.over.place.gate.env.day.minutes * 60_000.0;
    }
    pub fn turn(&mut self, x: f64, y: f64, wide: u32) {
        let each = 2.0 * f64::from(self.wide) / f64::from(wide);
        self.at.yaw -= x * each;
        self.at.pitch = (self.at.pitch + y * each).clamp(-LOOKS, LOOKS);
    }
    /// How high over the ground, m.
    pub fn high(&self) -> f64 {
        self.at.y - self.over.under
    }
    /// Carried on: on foot along the ground; flying as fast as it is high.
    pub fn go(&mut self, h: &Hands, speed: f64, s: f64) {
        if h.go != [0.0; 3] {
            let by = if self.walks { WALKS[usize::from(h.fast > 1.0)] } else { speed * h.fast * self.high().max(20.0) } * s;
            let r = self.over.radius();
            let [right, up, ahead] = h.go.map(|v| v * by);
            self.at = if self.walks {
                let level = At { pitch: 0.0, ..self.at };
                At { pitch: self.at.pitch, ..level.flown(&self.over.chart, [right, 0.0, ahead], r) }
            } else {
                self.at.flown(&self.over.chart, [right, up, ahead], r)
            };
        }
        let r = self.over.radius();
        self.over.chart.follow(&mut self.at, r);
        if let Some(w) = self.worlds.get(self.id)
            && let Some(ground) = self.over.ground(self.at.up, &w.squares)
        {
            // (On foot on it; flying never in it.)
            self.at.y = if self.walks { ground + EYES } else { self.at.y.max(ground + EYES) };
        }
    }
    /// On foot, or flying again from there.
    pub fn walk(&mut self) {
        self.walks = !self.walks;
    }

    /// A beat of it: what was made taken in, its moment told, the frame before it begun. False: something it is drawn with is not there yet.
    pub fn beat(&mut self, card: &Card, pool: &Pool, scene: &mut Scene, encoder: &mut wgpu::CommandEncoder, s: f64) -> Result<bool, String> {
        if let Some(a) = &mut self.stars {
            match a.take() {
                State::Waiting => {}
                State::Failed => self.stars = None,
                State::Done(g) => {
                    self.stars = None;
                    if let Some(g) = g {
                        scene.stars(&card.device, &card.queue, &g)?;
                        self.over.galaxy = Some(Arc::new(g));
                    }
                }
            }
        }
        let size = scene.size();
        let view = View { walks: self.walks, wide: self.wide, tall: size[1] as f32 / size[0] as f32, across: size[0] };
        let (place, r) = (self.over.place.clone(), self.over.radius());
        let on = Eye { at: place.globe.to_map(self.at.up).map(|v| v * (1.0 + self.at.y / r)), high: self.high().max(0.0), reach: REACH };
        self.worlds.beat(&[(self.id, on)], pool);
        let w = self.worlds.get(self.id).ok_or("no world")?;
        let seen = self.over.seen(&self.at, &view);
        self.over.land.beat(&place, &w.squares, &seen, self.began.elapsed().as_secs_f64(), MOST);
        if !scene.land(&card.queue, encoder, &place, &w.squares, &self.over.land) {
            return Ok(false);
        }
        if !self.still {
            self.time += s * 1000.0 * self.pace;
        }
        self.over.at(&self.at, &view, &w.squares, self.time, s, self.forced, &mut self.moment);
        let there = scene.told(&card.queue, encoder, &self.moment);
        self.worlds.also(self.id, &self.over.land.wanted);
        Ok(there)
    }
    /// The seconds since it was last asked.
    pub fn since(&mut self) -> f64 {
        let s = self.last.elapsed().as_secs_f64();
        self.last = Instant::now();
        s.min(0.25)
    }

    /// All it wants waited for: its land whole, its light read back, the eye settled.
    pub fn settled(&mut self, card: &Card, pool: &Pool, scene: &mut Scene) -> Result<(), String> {
        let from = Instant::now();
        let mut still = 0;
        while still < 40 {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            self.began -= Duration::from_secs(1);
            let there = self.beat(card, pool, scene, &mut encoder, 1.0)?;
            card.queue.submit([encoder.finish()]);
            scene.sent(&mut self.over.back);
            card.device.poll(wgpu::PollType::wait_indefinitely()).map_err(|e| e.to_string())?;
            let waits = !there
                || self.stars.is_some()
                || self.over.land.waiting() > 0
                || self.over.back.light.is_none()
                || self.over.back.read.is_none()
                || self.over.back.ground.is_none();
            still = if waits { 0 } else { still + 1 };
            if from.elapsed() > LONG {
                return Err(format!("{} pieces still wait", self.over.land.waiting()));
            }
        }
        println!("all of it in {:.2} s", from.elapsed().as_secs_f64());
        Ok(())
    }
}

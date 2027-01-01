//! The worlds' grounds from afar, kept on the card (today's maps/ground.ts, its neighbours' grounds and its finer ones): what the star map draws their
//! balls with, and the sky its bodies (skyward.rs): one look of a world from afar to landing on it. Each is that world's own: its map made on the jobs'
//! threads, its sky and land the same, then its ground baked by the one program that bakes the world one is on's (`Scene::bake_elsewhere`,
//! draw/src/globed.rs), as today's: 128 a side, or 512 for one drawn big. One at a time, the last asked first; so many kept, those wanted longest ago
//! let go first; a finer one let go as soon as it is not wanted.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};

use base::jobs::{Asked, Need, Pool, State};
use draw::globed::Halver;
pub use draw::globed::{SIDE as FINE, SMALL, mean_of};
use draw::scene::Scene;
use world::other_world::Body;
use world::moment::{At, Moment, Over, View, When};
use world::pieces::{Detail, Land};
use world::other_world::Which;
use world::worlds::{Begun, Placed, Worlds};

use crate::opens::Baking;

/// So many kept at most (some 500 kB of the card's each), so many finer (some 8 MB each).
pub const MOST: usize = 24;
pub const MOST_FINE: usize = 2;
/// A world's ground asked for, so many points a face (`draw::globed::SMALL` or `SIDE`).
pub type Ask = (Which, u32);
/// Room for the squares round a world's gate, all a bake reads them for (where its sky's seasons stand).
const ROOM: usize = 32;

/// One kept: which, so many points a face, the number the draws name it by, how it lies on its ball (`Placed::ground_frame`), the card's cube; when it was
/// last wanted.
pub struct Kept {
    pub ask: Ask,
    pub key: i32,
    pub frame: [f64; 9],
    /// The longitude of its map, degrees, of the first way of that frame: what its ball is turned by.
    pub zero: f64,
    /// Its gate's latitude and longitude, degrees (none, no gate); how its map lies from its land's ways and its map's seed (`ui::Kept::lies`).
    pub gate: Option<[f64; 2]>,
    pub lies: ([f64; 9], u32),
    /// What it reflects on the mean over its whole face (linear, by colour; today's ground.ts `mean`), once read back; its faces on their way back.
    pub mean: Option<[f64; 3]>,
    /// Its highest land over its sea, m: what its heights (in its alpha) are a share of.
    pub top: f64,
    back: Option<(wgpu::Buffer, Arc<AtomicBool>)>,
    pub view: wgpu::TextureView,
    pub cube: wgpu::Texture,
    wanted: u64,
    /// Its faces as they were read back and its clouds, behind the weather's switch alone.
    faces: Option<Vec<u8>>,
    cloudy: Option<crate::clouded_balls::Cloudy>,
}
/// The one being made.
enum Making {
    /// What its world begins with being made (`Worlds::begins`).
    Begins(Ask, Asked<Option<Begun>>),
    /// (Its world the one its `Worlds` holds.)
    Mapped(Ask),
    Over(Ask, Arc<Placed>, Asked<Option<Over>>),
    /// Its sky and land there, its map being put on the card, and what its ground is baked in.
    Baking(Ask, Arc<Placed>, Box<Over>, Asked<Baking>),
    /// All of it there, waiting for the program that bakes.
    Made(Ask, Arc<Placed>, Box<Over>, Box<Baking>),
}

pub struct Afar {
    worlds: Option<Worlds>,
    making: Option<Making>,
    pub kept: Vec<Kept>,
    /// Those that cannot be made (no such world, or no land came of it): not asked again.
    never: Vec<Ask>,
    halver: Option<Halver>,
    /// The next number to name one by (0 is the world one is on's own); beats.
    key: i32,
    beats: u64,
    /// The weather's switch, the shapes its clouds are cut to once they are there (`Clouded::own`).
    pub clouds: Option<Arc<Vec<u8>>>,
    /// The ball of the world one is on, with its clouds: for the map.
    pub(crate) home: Option<crate::clouded_home::Home>,
}
impl Default for Afar {
    fn default() -> Afar {
        Afar { worlds: None, making: None, kept: Vec::new(), never: Vec::new(), halver: None, key: 1, beats: 0, clouds: None, home: None }
    }
}

/// Its six faces asked back, as they are, not waited for (the card's polled each frame).
pub(crate) fn read_back(device: &wgpu::Device, queue: &draw::writes::Queue, cube: &wgpu::Texture) -> (wgpu::Buffer, Arc<AtomicBool>) {
    let side = cube.width();
    let row = side * 4;
    let usage = wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ;
    let buffer = device.create_buffer(&wgpu::BufferDescriptor { label: Some("a ground's faces"), size: u64::from(row * side * 6), usage, mapped_at_creation: false });
    let mut encoder = device.create_command_encoder(&Default::default());
    let layout = wgpu::TexelCopyBufferLayout { offset: 0, bytes_per_row: Some(row), rows_per_image: Some(side) };
    encoder.copy_texture_to_buffer(cube.as_image_copy(), wgpu::TexelCopyBufferInfo { buffer: &buffer, layout }, wgpu::Extent3d { width: side, height: side, depth_or_array_layers: 6 });
    queue.send(encoder.finish());
    let here = Arc::new(AtomicBool::new(false));
    let flag = here.clone();
    buffer.slice(..).map_async(wgpu::MapMode::Read, move |r| flag.store(r.is_ok(), Relaxed));
    (buffer, here)
}
impl Kept {
    /// Its mean, once its faces are back.
    fn read(&mut self) {
        let Some((buffer, _)) = self.back.take_if(|b| b.1.load(Relaxed)) else { return };
        if let Ok(data) = buffer.slice(..).get_mapped_range() {
            if self.ask.1 == SMALL {
                self.mean = Some(mean_of(&data, self.cube.width() as usize));
            }
            self.faces = self.cloudy.is_some().then(|| data.to_vec());
        }
    }
}

/// The world a map's ask names: a system's gate's, or one of its planets; and back.
pub fn which_of(w: ui::Want) -> Option<Which> {
    let body = match w.planet {
        None => Body::Gate,
        Some(k) => Body::Planet(u8::try_from(k).ok()?),
    };
    Some(Which { seed: w.seed, body })
}
pub fn want_of(w: Which) -> Option<ui::Want> {
    match w.body {
        Body::Gate => Some(ui::Want { seed: w.seed, planet: None }),
        Body::Planet(k) => Some(ui::Want { seed: w.seed, planet: Some(usize::from(k)) }),
        Body::Moon(_) => None,
    }
}

impl Afar {
    /// The weather switched on (the shapes of its clouds) or off: every ground baked anew, with its clouds or without.
    pub fn clouded(&mut self, shapes: Option<Arc<Vec<u8>>>) {
        if self.clouds.is_some() != shapes.is_some() {
            self.kept.clear();
            self.home = None;
        }
        self.clouds = shapes;
    }
    /// The card lost, and every cube with it: those still wanted are baked again on the next.
    pub fn lost(&mut self) {
        self.kept.clear();
        (self.home, self.halver) = (None, None);
        // (The one being made: its sky and its land are there still, what its ground is baked in is made again.)
        self.making = match self.making.take() {
            Some(Making::Baking(w, place, over, _) | Making::Made(w, place, over, _)) => Some(Making::Over(w, place, Asked::there(Some(*over)))),
            other => other,
        };
    }
    /// A frame: those asked for (by the map and the sky) marked wanted, finer ones not let go, the last of those not kept made (`time`: the game's, its
    /// seasons'), baked by `scene` once made.
    pub fn beat(&mut self, (device, queue): (&wgpu::Device, &draw::writes::Queue), pool: &Pool, scene: &Scene, wanted: &[Ask], time: f64) {
        self.beats += 1;
        for k in &mut self.kept {
            if wanted.contains(&k.ask) {
                k.wanted = self.beats;
            }
        }
        self.kept.retain(|k| k.ask.1 <= SMALL || k.wanted == self.beats);
        for k in &mut self.kept {
            k.read();
            if let (Some(shapes), Some(c)) = (&self.clouds, k.cloudy.as_mut().filter(|_| k.wanted == self.beats))
                && let Some(picture) = c.beat(pool, &mut k.faces, shapes, time)
            {
                queue.lay_sizes(&k.cube, &picture.0);
                // (Another number: who draws it by its number copies it anew.)
                (k.key, self.key) = (self.key, self.key + 1);
            }
        }
        if self.making.is_none()
            && let Some(w) = wanted.iter().rev().find(|w| !self.kept.iter().any(|k| k.ask == **w) && !self.never.contains(w))
        {
            self.ask(*w, pool);
        }
        let Some(worlds) = &mut self.worlds else { return };
        worlds.beat(&[], pool);
        self.making = match self.making.take() {
            Some(Making::Begins(w, mut job)) => match job.take() {
                State::Waiting => Some(Making::Begins(w, job)),
                State::Done(Some(b)) => worlds.begun(b, Need::Ahead, pool).map(|_| Making::Mapped(w)),
                _ => {
                    self.never.push(w);
                    None
                }
            },
            Some(Making::Mapped(w)) => match worlds.ids().next().and_then(|id| worlds.get(id)) {
                Some(x) if x.ready() => x.placed().cloned().map(|place| {
                    let p = place.clone();
                    Making::Over(w, place, pool.ask(Need::Ahead, move |_| Over::new(p.clone(), Land::new(&p, Detail::default()))))
                }),
                Some(_) => Some(Making::Mapped(w)),
                None => {
                    self.never.push(w);
                    None
                }
            },
            Some(Making::Over(w, place, mut job)) => match job.take() {
                State::Waiting => Some(Making::Over(w, place, job)),
                State::Done(Some(over)) => {
                    let baking = crate::opens::baking((device, queue), pool, (&place, w.1), self.halver.as_ref());
                    Some(Making::Baking(w, place, Box::new(over), baking))
                }
                _ => {
                    self.never.push(w);
                    None
                }
            },
            Some(Making::Baking(w, place, over, mut job)) => match job.take() {
                State::Waiting => Some(Making::Baking(w, place, over, job)),
                State::Done(with) => {
                    self.halver.get_or_insert_with(|| with.by.clone());
                    Some(Making::Made(w, place, over, Box::new(with)))
                }
                State::Failed => None,
            },
            Some(Making::Made(w, place, mut over, mut with)) => (!self.baked((device, queue), scene, (w, &place, &mut over, &mut with), time)).then_some(Making::Made(w, place, over, with)),
            None => None,
        };
        if self.making.is_none()
            && let Some(worlds) = &mut self.worlds
        {
            // (Its world let go of, all but its ground.)
            for id in worlds.ids().collect::<Vec<_>>() {
                worlds.let_go(id);
            }
        }
    }
    /// Its world asked for: what it begins with first.
    fn ask(&mut self, w: Ask, pool: &Pool) {
        let worlds = self.worlds.get_or_insert_with(|| Worlds::new(1, ROOM, pool.threads()));
        let begins = worlds.begins(w.0);
        self.making = Some(Making::Begins(w, pool.ask(Need::Ahead, move |_| begins())));
    }
    /// Its ground baked and kept, its moment told as at its gate, far over it; false, the program not there yet.
    fn baked(&mut self, (device, queue): (&wgpu::Device, &draw::writes::Queue), scene: &Scene, (w, place, over, with): (Ask, &Arc<Placed>, &mut Over, &mut Baking), time: f64) -> bool {
        let Some(worlds) = &self.worlds else { return false };
        let Some(squares) = worlds.ids().find_map(|id| worlds.get(id)).map(|x| &x.squares) else { return false };
        let mut moment = Moment::default();
        let at = At { up: [0.0, 1.0, 0.0], y: 10.0 * over.radius(), yaw: 0.0, pitch: 0.0, roll: 0.0 };
        over.at(&at, &View { walks: false, wide: 1.0, tall: 1.0, across: 128 }, squares, &When { time, played: time, since: 0.0, forced: None }, &mut moment);
        let maps: Vec<(&str, &wgpu::TextureView)> = with.maps.iter().map(|(name, view)| (*name, view)).collect();
        let Some(cube) = scene.bake_elsewhere(device, queue, (&place.numbers, &maps), &moment, &mut with.into) else { return false };
        let (fine, most) = if w.1 > SMALL { (true, MOST_FINE) } else { (false, MOST) };
        if self.kept.iter().filter(|k| (k.ask.1 > SMALL) == fine).count() >= most
            && let Some(old) = self.kept.iter().enumerate().filter(|(_, k)| (k.ask.1 > SMALL) == fine).min_by_key(|(_, k)| k.wanted).map(|(i, _)| i)
        {
            self.kept.swap_remove(old);
        }
        let view = cube.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() });
        let cloudy = self.cloudy_of(place);
        let back = (w.1 == SMALL || cloudy.is_some()).then(|| read_back(device, queue, &cube));
        let frame = place.ground_frame();
        let facts = &place.mapped.facts;
        let zero = world::other_world::lat_lon_on_planet(facts.seed, [frame[0], frame[1], frame[2]])[1].to_degrees();
        let gate = (facts.which.body == Body::Gate).then(|| world::other_world::lat_lon_on_planet(facts.seed, place.gate.place.up).map(f64::to_degrees));
        let lies = (place.globe.turn, facts.seed);
        self.kept.push(Kept { ask: w, key: self.key, frame, zero, gate, lies, mean: None, top: f64::from(place.numbers.top_), back, view, cube, wanted: self.beats, faces: None, cloudy });
        self.key += 1;
        true
    }
    /// What the map is told it has (the worlds it can name, as small as it draws them), and the cubes it draws them with.
    pub fn told(&self) -> Vec<ui::Kept> {
        self.kept.iter().filter(|k| k.ask.1 == SMALL).filter_map(|k| Some(ui::Kept { want: want_of(k.ask.0)?, key: k.key, frame: k.frame, zero: k.zero, gate: k.gate, lies: k.lies })).collect()
    }
    pub fn cubes(&self) -> impl Iterator<Item = (i32, &wgpu::TextureView)> {
        self.kept.iter().filter(|k| k.ask.1 == SMALL).map(|k| (k.key, &k.view))
    }
    /// Whether one asked for is still to come: not kept, but it can be made, and there is room for it among the finer ones.
    pub fn owes(&self, ask: Ask) -> bool {
        let room = ask.1 <= SMALL || self.kept.iter().filter(|k| k.ask.1 > SMALL).count() < MOST_FINE;
        room && self.of(ask).is_none() && !self.never.contains(&ask)
    }
    /// One world's, so fine, if it is kept.
    pub fn of(&self, ask: Ask) -> Option<&Kept> {
        self.kept.iter().find(|k| k.ask == ask)
    }
}

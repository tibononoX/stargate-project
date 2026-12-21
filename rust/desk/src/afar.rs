//! The other worlds' grounds from afar, kept on the card (today's maps/ground.ts, its neighbours' grounds): what the star map draws their balls with,
//! and what the sky will (one look of a world from afar to landing on it). Each is that world's own: its map made on the jobs' threads, its sky and
//! land the same, then its ground baked by the one program that bakes the world one is on's (`Scene::bake_elsewhere`, draw/src/globed.rs), as
//! small as today's (128 a side). One at a time, the last asked first; so many kept, those wanted longest ago let go first.
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use world::other_world::Body;
use world::moment::{At, Moment, Over, View, When};
use world::pieces::{Detail, Land};
use world::other_world::Which;
use world::worlds::{Placed, Worlds};

/// So many kept at most (some 400 kB of the card's each).
pub const MOST: usize = 16;
/// Room for the squares round a world's gate, all a bake reads them for (where its sky's seasons stand).
const ROOM: usize = 32;

/// One kept: which, the number the map's draws name it by, how it lies on its ball, the card's cube; when it was last wanted.
pub struct Kept {
    pub told: ui::Kept,
    pub view: wgpu::TextureView,
    pub cube: wgpu::Texture,
    wanted: u64,
}
/// The one being made.
enum Making {
    /// (Its world the one its `Worlds` holds.)
    Mapped(ui::Want),
    Over(ui::Want, Arc<Placed>, Asked<Option<Over>>),
    /// Its sky and land there, waiting for the program that bakes.
    Made(ui::Want, Arc<Placed>, Box<Over>),
}

pub struct Afar {
    worlds: Option<Worlds>,
    making: Option<Making>,
    pub kept: Vec<Kept>,
    /// The next number to name one by (0 is the world one is on's own); beats.
    key: i32,
    beats: u64,
}
impl Default for Afar {
    fn default() -> Afar {
        Afar { worlds: None, making: None, kept: Vec::new(), key: 1, beats: 0 }
    }
}

/// The world a map's ask names: a system's gate's, or one of its planets.
pub fn which_of(w: ui::Want) -> Option<Which> {
    let body = match w.planet {
        None => Body::Gate,
        Some(k) => Body::Planet(u8::try_from(k).ok()?),
    };
    Some(Which { seed: w.seed, body })
}

impl Afar {
    /// A frame: those the map asks for marked wanted, the last of those not kept made (`time`: the game's, its seasons'), baked by `scene` once made.
    pub fn beat(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), pool: &Pool, scene: &Scene, wanted: &[ui::Want], time: f64) {
        self.beats += 1;
        for k in &mut self.kept {
            if wanted.contains(&k.told.want) {
                k.wanted = self.beats;
            }
        }
        if self.making.is_none()
            && let Some(w) = wanted.iter().rev().find(|w| !self.kept.iter().any(|k| k.told.want == **w))
        {
            self.ask(*w, pool);
        }
        let Some(worlds) = &mut self.worlds else { return };
        worlds.beat(&[], pool);
        self.making = match self.making.take() {
            Some(Making::Mapped(w)) => match worlds.ids().next().and_then(|id| worlds.get(id)) {
                Some(x) if x.ready() => x.placed().cloned().map(|place| {
                    let p = place.clone();
                    Making::Over(w, place, pool.ask(Need::Ahead, move |_| Over::new(p.clone(), Land::new(&p, Detail::default()))))
                }),
                Some(_) => Some(Making::Mapped(w)),
                None => None,
            },
            Some(Making::Over(w, place, mut job)) => match job.take() {
                State::Waiting => Some(Making::Over(w, place, job)),
                State::Done(Some(over)) => Some(Making::Made(w, place, Box::new(over))),
                _ => None,
            },
            Some(Making::Made(w, place, mut over)) => (!self.baked((device, queue), scene, (w, &place, &mut over), time)).then_some(Making::Made(w, place, over)),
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
    /// Its world asked for, unless there is no such world.
    fn ask(&mut self, w: ui::Want, pool: &Pool) {
        let Some(which) = which_of(w) else { return };
        let worlds = self.worlds.get_or_insert_with(|| Worlds::new(1, ROOM, pool.threads()));
        self.making = worlds.ask(which, Need::Ahead, pool).map(|_| Making::Mapped(w));
    }
    /// Its ground baked and kept, its moment told as at its gate, far over it; false, the program not there yet.
    fn baked(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), scene: &Scene, (w, place, over): (ui::Want, &Arc<Placed>, &mut Over), time: f64) -> bool {
        let Some(worlds) = &self.worlds else { return false };
        let Some(squares) = worlds.ids().find_map(|id| worlds.get(id)).map(|x| &x.squares) else { return false };
        let mut moment = Moment::default();
        let at = At { up: [0.0, 1.0, 0.0], y: 10.0 * over.radius(), yaw: 0.0, pitch: 0.0, roll: 0.0 };
        over.at(&at, &View { walks: false, wide: 1.0, tall: 1.0, across: 128 }, squares, &When { time, since: 0.0, forced: None }, &mut moment);
        let maps = draw::ground::map_cubes(device, queue, place);
        let maps: Vec<(&str, &wgpu::TextureView)> = draw::ground::MAPS.into_iter().zip(&maps).collect();
        let Some(cube) = scene.bake_elsewhere(device, queue, (&place.numbers, &maps), &moment) else { return false };
        if self.kept.len() >= MOST
            && let Some(old) = self.kept.iter().enumerate().min_by_key(|(_, k)| k.wanted).map(|(i, _)| i)
        {
            self.kept.swap_remove(old);
        }
        let view = cube.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::Cube), ..Default::default() });
        let told = ui::Kept { want: w, key: self.key, frame: place.ground_frame() };
        self.key += 1;
        self.kept.push(Kept { told, view, cube, wanted: self.beats });
        true
    }
    /// What the map is told it has, and the cubes it draws them with.
    pub fn told(&self) -> Vec<ui::Kept> {
        self.kept.iter().map(|k| k.told).collect()
    }
    pub fn cubes(&self) -> impl Iterator<Item = (i32, &wgpu::TextureView)> {
        self.kept.iter().map(|k| (k.told.key, &k.view))
    }
    /// One world's, for the sky: its cube and how it lies on its ball.
    pub fn of(&self, w: ui::Want) -> Option<(&wgpu::TextureView, [f64; 9])> {
        self.kept.iter().find(|k| k.told.want == w).map(|k| (&k.view, k.told.frame))
    }
}

//! Another world got ready to be gone over to, unseen: its sky and its land made on a job's thread, then its scene opened on the card, its
//! programs compiled aside. One at a time.
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use base::table::Id;
use draw::given::Given;
use draw::programs::Trust;
use draw::scene::Scene;
use world::moment::Over;
use world::pieces::{Detail, Land};
use world::worlds::{Placed, World};

use crate::card::Card;

pub type WorldId = Id<World>;
/// One ready: its place in the system's map, its world, its sky and its land, its scene.
pub struct Ahead {
    pub id: u32,
    pub world: WorldId,
    pub over: Over,
    pub scene: Scene,
}
#[derive(Default)]
pub struct Making {
    job: Option<(u32, WorldId, Asked<Option<Over>>)>,
    made: Option<Ahead>,
}
impl Making {
    /// A world's sky, land and scene asked for, unless they are there or another's are being made.
    pub fn ask(&mut self, id: u32, world: WorldId, place: Arc<Placed>, pool: &Pool) {
        if self.job.is_none() && self.made.as_ref().is_none_or(|a| a.id != id) {
            self.job = Some((id, world, pool.ask(Need::Ahead, move |_| Over::new(place.clone(), Land::new(&place, Detail::default())))));
        }
    }
    /// A frame: what was made taken, its scene opened (`window`: its size and the screen's colours), its programs taken as they come.
    pub fn beat(&mut self, card: &Card, pool: &Pool, window: ([u32; 2], wgpu::TextureFormat), trust: &Trust) -> Result<(), String> {
        if let Some((id, world, job)) = &mut self.job {
            match job.take() {
                State::Waiting => {}
                State::Done(Some(over)) => {
                    let kind = if over.light.sky.airless() { "airless" } else { "living" };
                    let mut scene = Scene::new(&card.device, &card.queue, pool, Given::empty(window.0, kind), window.1, trust.clone())?;
                    scene.over(&card.device, &card.queue, &over)?;
                    (self.made, self.job) = (Some(Ahead { id: *id, world: *world, over, scene }), None);
                }
                _ => self.job = None,
            }
        }
        if let Some(a) = &mut self.made {
            let (_, wrong) = a.scene.programs.take();
            if let Some((_, e)) = wrong.into_iter().next() {
                return Err(e);
            }
        }
        Ok(())
    }
    /// Whether a world has its scene, being made or there.
    pub fn has(&self, id: u32) -> bool {
        self.made.as_ref().is_some_and(|a| a.id == id)
    }
    /// The one ready, if it is that world and all its programs are there.
    pub fn take(&mut self, id: u32) -> Option<Ahead> {
        self.made.take_if(|a| a.id == id && !a.scene.programs.waiting())
    }
    /// A world let go of: what was made for it too.
    pub fn let_go(&mut self, id: u32) {
        self.made.take_if(|a| a.id == id);
        self.job.take_if(|j| j.0 == id);
    }
}

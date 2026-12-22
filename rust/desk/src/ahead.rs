//! Another world got ready to be gone over to, unseen: its sky and its land made on a job's thread, then its scene opened on the card, its
//! programs compiled aside. One at a time.
use std::sync::Arc;

use base::jobs::{Asked, Need, Pool, State};
use base::table::Id;
use draw::given::Given;
use draw::programs::Trust;
use draw::scene::Scene;
use world::moment::{Moment, Over};
use world::pieces::{Detail, Land};
use world::worlds::{Placed, World};

use crate::card::Card;

pub type WorldId = Id<World>;
/// One ready: its place in the system's map, its world, its sky and its land, its scene; the moment its land is drawn at beside one's own
/// (`beside.rs`); which of those made it is, counted from the first.
pub struct Ahead {
    pub id: u32,
    pub world: WorldId,
    pub over: Over,
    pub scene: Scene,
    pub moment: Moment,
    pub count: u64,
}
#[derive(Default)]
pub struct Making {
    job: Option<(u32, WorldId, Asked<Option<Over>>)>,
    made: Option<Ahead>,
    count: u64,
}
impl Making {
    /// A world's sky, land and scene asked for, its land as fine as one's own (`detail`), unless they are there or another's are being made:
    /// before the worlds made ahead of it (`Need::UnderTheFeet`), or with four held those made after it kept it waiting till its frame took the ship.
    pub fn ask(&mut self, id: u32, world: WorldId, place: Arc<Placed>, detail: Detail, pool: &Pool) {
        if self.job.is_none() && self.made.as_ref().is_none_or(|a| a.id != id) {
            self.job = Some((id, world, pool.ask(Need::UnderTheFeet, move |_| Over::new(place.clone(), Land::new(&place, detail)))));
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
                    self.count += 1;
                    (self.made, self.job) = (Some(Ahead { id: *id, world: *world, over, scene, moment: Moment::default(), count: self.count }), None);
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
    /// The world left at a switch kept as made, its sky and its land as they were (`over`): its land drawn beside the one gone over to from the
    /// first frame (the seamless-travel rule), none of it made again. Its scene is opened anew, as one made ahead is (`window`: its size and the
    /// screen's colours): the one that drew it till then holds what was near its eye, the jumper, its woods, which a scene beside never is told
    /// (drawn from the moon, a long streak where its land is). What was being made for another is let go of.
    pub fn keep(&mut self, card: &Card, pool: &Pool, (id, world, over): (u32, WorldId, Over), window: ([u32; 2], wgpu::TextureFormat), trust: &Trust) -> Result<(), String> {
        let kind = if over.light.sky.airless() { "airless" } else { "living" };
        let mut scene = Scene::new(&card.device, &card.queue, pool, Given::empty(window.0, kind), window.1, trust.clone())?;
        scene.over(&card.device, &card.queue, &over)?;
        self.count += 1;
        (self.made, self.job) = (Some(Ahead { id, world, over, scene, moment: Moment::default(), count: self.count }), None);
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
    /// The same, left where it is: its land drawn beside one's own.
    pub fn ready(&mut self, id: u32) -> Option<&mut Ahead> {
        self.made.as_mut().filter(|a| a.id == id && !a.scene.programs.waiting())
    }
    /// The one made, if any.
    pub fn made(&mut self) -> Option<&mut Ahead> {
        self.made.as_mut()
    }
    pub fn held(&self) -> Option<&Ahead> {
        self.made.as_ref()
    }
    /// A world let go of: what was made for it too.
    pub fn let_go(&mut self, id: u32) {
        self.made.take_if(|a| a.id == id);
        self.job.take_if(|j| j.0 == id);
    }
}

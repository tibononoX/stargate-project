//! Another world got ready to be gone over to, unseen: its sky and its land made on a job's thread, then its scene opened on the card, its
//! programs compiled aside. Several held, made one at a time.
use std::sync::Arc;
use std::time::Duration;
use web_time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use base::table::Id;
use draw::given::Given;
use draw::programs::Trust;
use draw::scene::Scene;
use world::moment::{Moment, Over};
use world::pieces::{Detail, Land};
use world::worlds::{Placed, World};

use crate::card::Card;
use crate::forest::Forest;
use crate::made::SCENES;

pub type WorldId = Id<World>;
/// One ready: its place in the system's map, its world, its sky and its land, its scene; the moment its land is drawn at beside one's own
/// (`beside.rs`); which of those made it is, counted from the first; what its scene took on the card, once it was first drawn beside (none
/// inside where the card tells no time).
pub struct Ahead {
    pub id: u32,
    pub world: WorldId,
    pub over: Over,
    pub scene: Scene,
    pub moment: Moment,
    pub count: u64,
    pub(crate) times: Option<Option<crate::window::Clock>>,
    /// Whether its land was made whole (`whole`); whether it is wanted so (its pages may soon be wanted: `beside.rs`); what it lacks for it,
    /// being made on a job's thread.
    pub(crate) whole: bool,
    pub(crate) wants_whole: bool,
    making_whole: Option<base::jobs::Asked<draw::ground::WholeMade>>,
    /// The pages its land is baked for afar in, being made on a job's thread (`far_land`); the season it was last baked by.
    making_far: Option<base::jobs::Asked<draw::afar::Afar>>,
    pub(crate) season: Option<f64>,
    /// Its woods, and what lies among them, once begun (`grow`).
    pub(crate) forest: Option<Forest>,
}
impl Ahead {
    /// Its woods and what lies among them begun, once: each kind grown on the jobs' threads before one is there (9c, w), not from the switch on. Through
    /// a gate, as soon as its land is made; by ship, as its frame is about to take the jumper. They go on the card after the switch, a little a beat.
    pub fn grow(&mut self, pool: &Pool) {
        if self.forest.is_none() {
            self.forest = Some(Forest::new(self.over.place(), pool));
        }
    }
    /// The pages its land is baked for afar in (`draw::afar`, some 188 MB of the card's), so that it is seen from another world as from its own orbit (the
    /// owner, 2026-12-24: "Yes, give it"): made on a job's thread as soon as one is wanted, then put in their place.
    pub fn far_land(&mut self, card: &Card, pool: &Pool) -> Result<(), String> {
        if self.scene.afar_there() || !self.scene.afar_able() || self.over.land.afar.asks.is_empty() {
            return Ok(());
        }
        let made = match self.making_far.as_mut().map(base::jobs::Asked::take) {
            None => {
                let (device, queue) = (card.device.clone(), card.queue.clone());
                self.making_far = Some(crate::card::beside(pool, Need::Ahead, move || draw::afar::Afar::made(&device, &queue)));
                return Ok(());
            }
            Some(State::Waiting) => return Ok(()),
            Some(State::Done(made)) => made,
            // (Not made there: made here.)
            Some(State::Failed) => draw::afar::Afar::made(&card.device, &card.queue),
        };
        self.making_far = None;
        self.scene.afar_given(&card.device, made)
    }
    /// Its land made whole (`Scene::whole_land`): all its relief's pages held from now on, room for all its pieces. What it lacks for it (some
    /// 400 MB of the card's: 66 ms made in a frame) made on a job's thread first (`Scene::whole_asked`), asked the first time; then put in its
    /// place. When that was now, when it began and how long it took in this frame (the frame's parts, the developer's panel).
    pub fn whole(&mut self, card: &Card, pool: &Pool) -> Result<Option<(Instant, Duration)>, String> {
        if self.whole {
            return Ok(None);
        }
        let made = match self.making_whole.as_mut().map(base::jobs::Asked::take) {
            None => {
                if let Some(asked) = self.scene.whole_asked() {
                    let device = card.device.clone();
                    self.making_whole = Some(crate::card::beside(pool, Need::Ahead, move || asked.make(&device)));
                    return Ok(None);
                }
                None
            }
            Some(State::Waiting) => return Ok(None),
            Some(State::Done(made)) => Some(made),
            // (Not made there: made here.)
            Some(State::Failed) => None,
        };
        self.making_whole = None;
        let began = Instant::now();
        self.over.land.whole_room();
        match made {
            Some(made) => self.scene.whole_given(&card.device, &card.queue, made)?,
            None => self.scene.whole_land(&card.device, &card.queue)?,
        }
        self.over.land.hold_pages(true);
        self.whole = true;
        Ok(Some((began, began.elapsed())))
    }
}
/// The frame's part that is a world beside made whole (`Ahead::whole`).
pub const WHOLE: &str = "a world beside made whole";
/// Those made, up to `SCENES` (the owner, 2026-12-22: "we'll very rarely have more than 3 planets in the same sky"), and the one being made:
/// one at a time.
#[derive(Default)]
pub struct Making {
    job: Option<(u32, WorldId, Asked<Option<Over>>)>,
    made: Vec<Ahead>,
    count: u64,
}
impl Making {
    /// A world's sky, land and scene asked for, its land as fine as one's own (`detail`), unless they are there or there is no room for one more
    /// (`room_for`): the first wanted before the worlds made ahead of it (`Need::UnderTheFeet`), or with four held those made after it kept it
    /// waiting till its frame took the ship, in the place of another's being made; the others after them (`Need::Ahead`), one at a time.
    pub fn ask(&mut self, (id, world): (u32, WorldId), place: Arc<Placed>, (detail, need): (Detail, Need), pool: &Pool) {
        let first = matches!(need, Need::UnderTheFeet | Need::ThisFrame);
        if self.has(id) || self.made.len() >= SCENES || self.job.as_ref().is_some_and(|j| j.0 == id || !first) {
            return;
        }
        self.job = Some((id, world, pool.ask(need, move |_| Over::new(place.clone(), Land::beside(&place, detail)))));
    }
    /// Room for the one so many places down those wanted (`wanted`, the first first): made by letting go of the one held ranked last, after it,
    /// one not wanted last of all; never one of `kept` (drawn beside, `Others.stays`). For the first, always but while it is being made (another
    /// one's making let go of for it: seed 107's small moon, made after another, was not drawn beside before its frame took the jumper); for the
    /// others, none while another is being made or a scene's programs are still compiled (the world left at a switch, opened anew, waited for
    /// others' lands: seed 107's planet, 255 beats undrawn beside its small moon when they were made meanwhile).
    pub fn room_for(&mut self, rank: usize, wanted: &[u32], kept: &[u32]) -> bool {
        let busy = self.job.as_ref().is_some_and(|j| rank > 0 || wanted.first() == Some(&j.0));
        if busy || (rank > 0 && self.made.iter().any(|a| a.scene.programs.waiting())) {
            return false;
        }
        if self.made.len() < SCENES {
            return true;
        }
        let ranked = |id: u32| wanted.iter().position(|w| *w == id).unwrap_or(usize::MAX);
        let last = self.made.iter().enumerate().filter(|(_, a)| !kept.contains(&a.id) && ranked(a.id) > rank).max_by_key(|(_, a)| ranked(a.id)).map(|(k, _)| k);
        last.map(|k| self.made.swap_remove(k)).is_some()
    }
    /// A frame: what was made taken, its scene opened (`window`: its size and the screen's colours), its programs taken as they come.
    pub fn beat(&mut self, card: &Card, pool: &Pool, window: ([u32; 2], wgpu::TextureFormat), trust: &Trust) -> Result<(), String> {
        if let Some((id, world, job)) = &mut self.job {
            match job.take() {
                State::Waiting => {}
                // (No room left since it was asked: the world left at a switch came. Asked again.)
                State::Done(Some(_)) if self.made.len() >= SCENES => self.job = None,
                State::Done(Some(over)) => {
                    let (id, world) = (*id, *world);
                    self.job = None;
                    self.opened(card, pool, (id, world, over), window, trust)?;
                }
                _ => self.job = None,
            }
        }
        for a in &mut self.made {
            let (_, wrong) = a.scene.programs.take();
            if let Some((_, e)) = wrong.into_iter().next() {
                return Err(e);
            }
        }
        Ok(())
    }
    /// A world's scene opened from its sky and its land, held among those made.
    fn opened(&mut self, card: &Card, pool: &Pool, (id, world, mut over): (u32, WorldId, Over), window: ([u32; 2], wgpu::TextureFormat), trust: &Trust) -> Result<(), String> {
        let kind = if over.light.sky.airless() { "airless" } else { "living" };
        // (Drawn beside one's own till its frame takes the jumper: its colour and its depth alone, and none of its land that cannot reach a pixel
        // from so far, `Scene::take_over` then. Its relief's pages none till they may be wanted, `Scene::whole_land`.)
        let mut scene = Scene::new_beside(&card.device, &card.queue, pool, Given::empty(window.0, kind), window.1, trust.clone())?;
        over.land.hold_pages(false);
        scene.over(&card.device, &card.queue, &over)?;
        self.count += 1;
        if self.made.capacity() == 0 {
            self.made.reserve(SCENES);
        }
        self.made.push(Ahead { id, world, over, scene, moment: Moment::default(), count: self.count, times: None, whole: false, wants_whole: false, making_whole: None, making_far: None, season: None, forest: None });
        Ok(())
    }
    /// The world left at a switch kept as made, its sky and its land as they were (`over`): its land drawn beside the one gone over to from the
    /// first frame (the seamless-travel rule), none of it made again. Its scene is opened anew, as one made ahead is (`window`: its size and the
    /// screen's colours): the one that drew it till then holds what was near its eye, the jumper, its woods, which a scene beside never is told
    /// (drawn from the moon, a long streak where its land is). Its pieces' lists are that one's (`was`), as its land tells them made there.
    /// Those made for the others stay, and the one being made: the one taken left room.
    pub fn keep(&mut self, card: &Card, pool: &Pool, (id, world, over): (u32, WorldId, Over), (window, trust): (([u32; 2], wgpu::TextureFormat), &Trust), was: &mut Scene) -> Result<(), String> {
        self.let_go(id);
        if self.made.len() >= SCENES {
            self.made.swap_remove(0);
        }
        self.opened(card, pool, (id, world, over), window, trust)?;
        match self.made.last_mut() {
            Some(a) => {
                a.over.land.afar.bakes.clear();
                a.over.land.afar.all = true;
                a.scene.pieces_from(&card.device, &card.queue, was)
            }
            None => Ok(()),
        }
    }
    /// Which worlds have their scenes there.
    pub fn held(&self) -> impl Iterator<Item = u32> + '_ {
        self.made.iter().map(|a| a.id)
    }
    /// All those made.
    pub fn all_mut(&mut self) -> impl Iterator<Item = &mut Ahead> {
        self.made.iter_mut()
    }
    /// Whether a world has its scene there.
    pub fn has(&self, id: u32) -> bool {
        self.made.iter().any(|a| a.id == id)
    }
    /// The one ready, if it is that world and all its programs are there.
    pub fn take(&mut self, id: u32) -> Option<Ahead> {
        let k = self.made.iter().position(|a| a.id == id && !a.scene.programs.waiting())?;
        Some(self.made.swap_remove(k))
    }
    /// The same, left where it is: its land drawn beside one's own.
    pub fn ready(&mut self, id: u32) -> Option<&mut Ahead> {
        self.made.iter_mut().find(|a| a.id == id && !a.scene.programs.waiting())
    }
    /// That world's, if it is made.
    pub fn get(&self, id: u32) -> Option<&Ahead> {
        self.made.iter().find(|a| a.id == id)
    }
    pub fn get_mut(&mut self, id: u32) -> Option<&mut Ahead> {
        self.made.iter_mut().find(|a| a.id == id)
    }
    /// A world let go of: what was made for it too.
    pub fn let_go(&mut self, id: u32) {
        if let Some(k) = self.made.iter().position(|a| a.id == id) {
            self.made.swap_remove(k);
        }
        self.job.take_if(|j| j.0 == id);
    }
}

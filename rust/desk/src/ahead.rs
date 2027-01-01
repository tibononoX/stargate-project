//! Another world got ready to be gone over to, unseen: its sky and its land made on a job's thread, then its scene opened on the card, its
//! programs compiled aside. Several held, made one at a time.
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::time::Duration;
use web_time::Instant;

use base::jobs::{Asked, Need, Pool, State};
use base::table::Id;
use draw::programs::Trust;
use draw::scene::Scene;
use world::moment::{Moment, Over};
use world::pieces::{Detail, Land};
use world::worlds::{Placed, World};

use crate::card::Card;
use crate::forest::Forest;
use crate::kinds::{Kinds, kind_of};
use crate::made::SCENES;
use crate::opens::{Opens, Window};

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
    pub(crate) making_whole: Option<base::jobs::Asked<draw::ground::WholeMade>>,
    /// What its land seen from afar is kept in, being made on a job's thread (`far_land.rs`); the season it was last baked by.
    pub(crate) far: crate::far_land::FarLand,
    pub(crate) season: Option<f64>,
    /// Its woods, and what lies among them, once begun (`grow`); being begun.
    pub(crate) forest: Option<Forest>,
    pub(crate) growing: Option<base::jobs::Asked<Forest>>,
    /// Its relief's pages may be wanted soon (`beside.rs`): what makes them no longer gives way to the frame.
    pub(crate) hurries: Arc<AtomicBool>,
    /// Its clouds from high up (`clouded.rs`).
    pub(crate) clouded: crate::clouded::Clouded,
}
impl Ahead {
    /// Its woods and what lies among them begun, once: each kind grown on the jobs' threads before one is there (9c, w), not from the switch on. Through
    /// a gate, as soon as its land is made; by ship, as its frame is about to take the jumper. They go on the card after the switch, a little a beat.
    /// Begun on a job's thread: what grows on a world is worked out from its whole map (46 ms of a frame, 2026-12-26).
    pub fn grow(&mut self, pool: &Pool) {
        if self.forest.is_some() {
            return;
        }
        let place = self.over.place();
        let begun = self.growing.get_or_insert_with(|| {
            let (place, asks) = (place.clone(), pool.asker());
            crate::laying::beside(pool, Need::Ahead, move || Forest::new(&place, &asks))
        });
        self.forest = match begun.take() {
            State::Waiting => return,
            State::Done(f) => Some(f),
            State::Failed => Some(Forest::new(place, pool)),
        };
        self.growing = None;
    }
    /// Whether its land is whole, its far land's pages there, its woods begun.
    fn made(&self) -> bool {
        self.whole && self.forest.is_some() && (self.scene.afar_there() || !self.scene.afar_able())
    }
    /// Whether all it needs to be gone over to is there: that, and what the jumper is drawn by.
    pub fn laid(&self) -> bool {
        self.made() && !self.scene.ship_owes()
    }
    /// What the jumper is drawn by got ready in its scene, a little a frame, once all else is.
    pub fn jumper(&mut self, card: &Card) -> Result<(), String> {
        /// Of its draws' groups, a frame.
        const MOST: usize = 24;
        if self.made() {
            self.scene.ship_ahead(&card.device, MOST)?;
        }
        Ok(())
    }
    /// Its land made whole (`Scene::whole_land`): all its relief's pages held from now on, room for all its pieces. What it lacks for it (some
    /// 400 MB of the card's: 66 ms made in a frame) made on a job's thread first (`Scene::whole_asked`), asked the first time; then put in its
    /// place; with it the jumper, the person and the HUD, as the scene drawn `now` has them. When that was now, when it began and how long it took in this frame (the frame's parts, the developer's panel).
    pub fn whole(&mut self, card: &Card, pool: &Pool, now: &Scene) -> Result<Option<(Instant, Duration)>, String> {
        if self.whole {
            return Ok(None);
        }
        let made = match self.making_whole.as_mut().map(base::jobs::Asked::take) {
            None => {
                if let Some(asked) = self.scene.whole_asked() {
                    let (device, queue) = (card.device.clone(), card.queue.clone());
                    // (Before every kind of tree its woods grow; its relief about to be wanted, at once: it was there late, a moon come down to at full
                    // speed.)
                    let hurries = self.hurries.clone();
                    let goes_on = move || {
                        let late = hurries.load(Relaxed);
                        if !late {
                            crate::laying::gives_way();
                        }
                        !late
                    };
                    self.making_whole = Some(crate::laying::beside(pool, Need::UnderTheFeet, move || asked.make(&device, &queue, goes_on)));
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
        // (And all that goes with the one who plays, as the scene that draws them now has it: its groups are made again here, not at the switch.)
        self.scene.hands(now);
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
    /// The one whose sky and land are made, its scene being opened (`Opens`).
    opening: Option<(u32, WorldId, Box<Over>, Asked<Result<Scene, String>>)>,
    /// The scene the world one is on will be drawn by beside the next one, opened as its switch comes near (`keeps`).
    kept: Option<(WorldId, Asked<Result<Scene, String>>)>,
    made: Vec<Ahead>,
    count: u64,
    /// The programs their scenes are opened with.
    pub(crate) kinds: Kinds,
    /// The card is short of memory: no more than `FEW` held, but for the first wanted.
    pub(crate) thrift: bool,
}
/// Those held on a card short of memory (some 400 MB each): the one gone to and the one left.
const FEW: usize = 2;
impl Making {
    /// A world's sky, land and scene asked for, its land as fine as one's own (`detail`), unless they are there or there is no room for one more
    /// (`room_for`): the first wanted before the worlds made ahead of it (`Need::UnderTheFeet`), or with four held those made after it kept it
    /// waiting till its frame took the ship, in the place of another's being made; the others after them (`Need::Ahead`), one at a time.
    pub fn ask(&mut self, (id, world): (u32, WorldId), place: Arc<Placed>, (detail, need): (Detail, Need), pool: &Pool) {
        let first = matches!(need, Need::UnderTheFeet | Need::ThisFrame);
        if self.has(id) || self.made.len() >= SCENES || self.begun().is_some_and(|j| j == id || !first) {
            return;
        }
        self.opening = None;
        self.job = Some((id, world, pool.ask(need, move |_| Over::new(place.clone(), Land::beside(&place, detail)))));
    }
    /// Room for the one so many places down those wanted (`wanted`, the first first): made by letting go of the one held ranked last, after it,
    /// one not wanted last of all; never one of `kept` (drawn beside, `Others.stays`). For the first, always but while it is being made (another
    /// one's making let go of for it: seed 107's small moon, made after another, was not drawn beside before its frame took the jumper); for the
    /// others, none while another is being made or a scene's programs are still compiled (the world left at a switch, opened anew, waited for
    /// others' lands: seed 107's planet, 255 beats undrawn beside its small moon when they were made meanwhile).
    pub fn room_for(&mut self, rank: usize, wanted: &[u32], kept: &[u32]) -> bool {
        let busy = self.begun().is_some_and(|j| rank > 0 || wanted.first() == Some(&j));
        // (Short of memory, none but the first: a moon by the one gone to was made, whole a scene, as the card had two worlds already, and it ran out: ticket 293.)
        if busy || (rank > 0 && self.thrift) || (rank > 0 && self.made.iter().any(|a| a.scene.programs.waiting())) {
            return false;
        }
        if self.made.len() < if rank > 0 { self.most() } else { SCENES } {
            return true;
        }
        let ranked = |id: u32| wanted.iter().position(|w| *w == id).unwrap_or(usize::MAX);
        let last = self.made.iter().enumerate().filter(|(_, a)| !kept.contains(&a.id) && ranked(a.id) > rank).max_by_key(|(_, a)| ranked(a.id)).map(|(k, _)| k);
        last.map(|k| self.made.swap_remove(k)).is_some()
    }
    fn most(&self) -> usize {
        if self.thrift { FEW } else { SCENES }
    }
    /// One too many for a card short of memory: the one ranked last, never the first wanted nor one drawn beside (`room_for`).
    pub(crate) fn spare(&mut self, wanted: &[u32], kept: &[u32]) -> Option<Ahead> {
        let ranked = |id: u32| wanted.iter().position(|w| *w == id).unwrap_or(usize::MAX);
        let last = self.made.iter().enumerate().filter(|(_, a)| !kept.contains(&a.id) && ranked(a.id) > 0).max_by_key(|(_, a)| ranked(a.id)).map(|(k, _)| k);
        last.filter(|_| self.made.len() > self.most()).map(|k| self.made.swap_remove(k))
    }
    /// The one being made: its sky and its land, or its scene.
    fn begun(&self) -> Option<u32> {
        self.job.as_ref().map(|j| j.0).or(self.opening.as_ref().map(|o| o.0))
    }
    /// The world one is on, its frame soon to be left (none: not so): its scene for being drawn beside the next is opened ahead, once, for the switch to
    /// find it there (`keep`).
    pub fn keeps(&mut self, card: &Card, pool: &Pool, left: Option<(WorldId, &Over)>, by_what: (Window, &Trust), by: &Scene) {
        if self.kept.as_ref().map(|k| k.0) == left.map(|l| l.0) {
            return;
        }
        if let Some(k) = self.kept.take() {
            drop(crate::laying::beside(pool, Need::Idle, move || drop(k)));
        }
        self.kept = left.map(|(world, over)| (world, Opens::of(card, over, by_what, (by, &self.kinds)).asked(pool)));
    }
    /// A frame: what was made taken, its scene opened (`window`: its size and the screen's colours; `by`: the one drawn now, whose programs it draws
    /// with where they are the same), its programs taken as they come.
    pub fn beat(&mut self, card: &Card, pool: &Pool, window: ([u32; 2], wgpu::TextureFormat), trust: &Trust, by: &Scene) -> Result<(), String> {
        if let Some((id, world, job)) = &mut self.job {
            match job.take() {
                State::Waiting => {}
                // (No room left since it was asked: the world left at a switch came. Asked again.)
                State::Done(Some(_)) if self.made.len() >= SCENES => self.job = None,
                State::Done(Some(mut over)) => {
                    let (id, world) = (*id, *world);
                    self.job = None;
                    over.land.hold_pages(false);
                    let scene = Opens::of(card, &over, (window, trust), (by, &self.kinds)).asked(pool);
                    self.opening = Some((id, world, Box::new(over), scene));
                }
                _ => self.job = None,
            }
        }
        let scene = match self.opening.as_mut().map(|o| o.3.take()) {
            None | Some(State::Waiting) => None,
            Some(State::Done(scene)) => Some(scene?),
            Some(State::Failed) => return Err("a world beside: its scene was not opened".into()),
        };
        if let Some(scene) = scene
            && let Some((id, world, over, _)) = self.opening.take()
            && self.made.len() < SCENES
        {
            self.opened(card, pool, (id, world, *over), scene);
        }
        for a in &mut self.made {
            let (_, wrong) = a.scene.programs.take();
            if let Some((_, e)) = wrong.into_iter().next() {
                return Err(e);
            }
            self.kinds.have(kind_of(&a.over), &a.scene.programs);
        }
        Ok(())
    }
    /// The programs of the other sort of world than the one drawn (`over`, its screen's colours) made ahead.
    pub(crate) fn other_kind(&mut self, card: &Card, pool: &Pool, (over, screen): (&Over, wgpu::TextureFormat), trust: &Trust) {
        let waited = self.opening.is_some() || self.made.iter().any(|a| a.scene.programs.waiting());
        self.kinds.beat(card, pool, (kind_of(over), screen), trust, waited);
    }
    /// A world's scene opened, held among those made with its sky and its land; its programs asked for.
    fn opened(&mut self, card: &Card, pool: &Pool, (id, world, over): (u32, WorldId, Over), mut scene: Scene) {
        scene.asks(&card.device, pool);
        self.count += 1;
        if self.made.capacity() == 0 {
            self.made.reserve(SCENES);
        }
        self.made.push(Ahead { clouded: Default::default(), id, world, over, scene, moment: Moment::default(), count: self.count, times: None, whole: false, wants_whole: false, making_whole: None, growing: None, hurries: Default::default(), far: Default::default(), season: None, forest: None });
    }
    /// The world left at a switch kept as made, its sky and its land as they were (`over`): its land drawn beside the one gone over to from the
    /// first frame (the seamless-travel rule), none of it made again. Its scene is opened anew, as one made ahead is (`window`: its size and the
    /// screen's colours): the one that drew it till then holds what was near its eye, the jumper, its woods, which a scene beside never is told
    /// (drawn from the moon, a long streak where its land is). Its pieces' lists are that one's (`was`), as its land tells them made there.
    /// Those made for the others stay, and the one being made: the one taken left room.
    pub fn keep(&mut self, card: &Card, pool: &Pool, (id, world, mut over): (u32, WorldId, Over), (window, trust): (Window, &Trust), was: &mut Scene) -> Result<(), String> {
        self.let_go(id);
        self.kinds.have(kind_of(&over), &was.programs);
        if self.made.len() >= SCENES {
            self.made.swap_remove(0);
        }
        over.land.hold_pages(false);
        // (Opened ahead as the switch came near, `keeps`; here and now, if it is not there yet.)
        let ahead = self.kept.take().filter(|k| k.0 == world).map(|mut k| k.1.take());
        let mut scene = if let Some(State::Done(scene)) = ahead { scene? } else { Opens::of(card, &over, (window, trust), (&*was, &self.kinds)).open()? };
        scene.resize_by(&card.device, &card.queue, window.0, Some(was))?;
        self.opened(card, pool, (id, world, over), scene);
        match self.made.last_mut() {
            Some(a) => {
                a.over.land.afar.bakes.clear();
                a.over.land.afar.all = true;
                a.scene.clouds_from(&card.device, was)?;
                a.scene.pieces_from(&card.device, &card.queue, was)
            }
            None => Ok(()),
        }
    }
    /// Whether one is being made still: its land, its programs, or, about to be gone over to, what that needs.
    pub(crate) fn busy(&self) -> bool {
        self.begun().is_some() || self.made.iter().any(|a| a.scene.programs.waiting() || (a.wants_whole && !a.laid()))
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
    /// Whether all that a switch to that world needs is made: its own (`Ahead::laid`), the scene the world left is drawn by from then on
    /// (`keeps`; what failed there is made in the switch's frame).
    pub fn laid(&self, id: u32) -> bool {
        self.get(id).is_some_and(Ahead::laid) && self.kept.as_ref().is_some_and(|k| k.1.is_there())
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
    /// The card lost: every scene made was on it, one being opened too. Each world still wanted has another made, on the next card (its sky and its land,
    /// which a job may be making, are not the card's).
    pub fn lost(&mut self) {
        self.kinds.lost();
        self.made.clear();
        (self.opening, self.kept) = (None, None);
    }
    /// A world let go of: what was made for it too.
    pub fn let_go(&mut self, id: u32) {
        if let Some(k) = self.made.iter().position(|a| a.id == id) {
            self.made.swap_remove(k);
        }
        self.job.take_if(|j| j.0 == id);
        self.opening.take_if(|o| o.0 == id);
    }
}

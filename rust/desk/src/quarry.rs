//! A world's own stones (`stones.rs`) made on the jobs' threads, with the grain every rock is painted by, and those of its own kinds (`sown.rs`); put on
//! the card as they come.
use base::jobs::{Asked, Need, Pool, State};
use draw::looks::{Look, Room as LooksRoom};
use draw::scene::Scene;
use draw::specks::{Paints, Room};
use draw::strewn::{Grain, Model};
use forms::rocks::grain::{SIDE, grain_blocks, smaller};
use forms::rocks::whole::Form;
use forms::soft;
use world::worlds::Placed;

use crate::card::Card;
use crate::laying::{Closing, Laying, beside, gives_way};
use crate::sown::Own;
use crate::stones::Stone;

/// The things' pictures' layers, one a kind a world may have (its stones, its plants, what is left on its ground), the same on every world.
pub const LAYERS: usize = draw::sown::MANY;

/// A world's stones and their forms, and their grain with its smaller blocks; its own kinds and theirs.
struct Quarried {
    stones: (Vec<(usize, Stone)>, Vec<Vec<Form>>),
    grain: [Vec<Vec<u8>>; 2],
    /// The noise of what lies on metal, with its smaller blocks.
    soft: Vec<Vec<u8>>,
    sown: (Vec<(usize, Own)>, Vec<crate::sown::Made>),
}
/// The same with all that goes on the card there: its models, each by the number it is given as, its grain.
struct Laid {
    stones: Vec<crate::stones::Kept>,
    sown: (Vec<(usize, Own)>, Vec<crate::sown::Made>),
    models: Vec<(usize, Model)>,
    grain: Grain,
}
fn laid(device: &wgpu::Device, queue: &draw::writes::Queue, q: Quarried) -> Laid {
    let ((stones, forms), sown) = (q.stones, q.sown);
    let mut models = crate::stones::modelled(device, &stones, &forms);
    models.extend(crate::sown::modelled(device, sown.0.iter().map(|k| k.0), &sown.1));
    let sizes = |k: usize| -> Vec<&[u8]> { q.grain[k].iter().map(Vec::as_slice).collect() };
    let grain = Grain::of(device, queue, SIDE as u32, [&sizes(0), &sizes(1)], (soft::SIDE as u32, &q.soft.iter().map(Vec::as_slice).collect::<Vec<_>>()));
    Laid { stones: crate::stones::kept(stones, forms), sown, models, grain }
}
pub struct Quarry {
    asked: Option<Laying<Quarried, Laid>>,
    /// The room for its things' pictures, and for those its stones wear (with these), being made on a job's thread.
    room: Option<Asked<Room>>,
    wears: Option<(Vec<Look>, Asked<LooksRoom>)>,
    /// The world's own kinds; its own stones.
    pub sown: crate::sown::Sown,
    pub stones: crate::stones::Stones,
    /// The kinds whose pictures are still to be painted, once their models are on the card.
    unpainted: Vec<usize>,
    /// Those written, on their way to the card.
    closing: Closing<usize>,
    /// Whether pictures its stones wear are being painted.
    dressing: bool,
    /// The window's size (px) as those seen by their pictures were last told it.
    window: Option<[f32; 2]>,
}

impl Quarry {
    pub fn new(p: &Placed, pool: &Pool) -> Quarry {
        let (seed, mapped) = (p.mapped.facts.seed, p.mapped.clone());
        let asked = pool.ask(Need::Ahead, move |_| {
            let grain = grain_blocks().map(|block| {
                let mut sizes = vec![block];
                let mut side = SIDE;
                while side > 1 {
                    sizes.push(smaller(&sizes[sizes.len() - 1], side));
                    side /= 2;
                }
                sizes
            });
            // (Its own kinds: its low cacti, where its deserts call for them; its mushrooms, its woods and its meadows; its bushes and its small plants, its places.)
            let mut own = crate::sown::of_world(mapped.trees().map(|t| t.low).unwrap_or_default(), mapped.mushrooms(), mapped.bushes(), mapped.herbs(), mapped.remains());
            // (What creeps over its woods' ground, the last of the things' kinds.)
            own.extend(mapped.creepers().map(|k| (world::numbers::creeping::KIND, Own::from(k))));
            let mut sown = crate::sown::made(own.iter().map(|k| &k.1));
            if let Some(g) = mapped.glows() {
                crate::sown::glow(&own, &mut sown, &g);
            }
            let stones = crate::stones::of_world(mapped.stones());
            let forms = crate::stones::made(stones.iter().map(|k| &k.1));
            Quarried { stones: (stones, forms), grain, soft: soft::blocks(), sown: (own, sown) }
        });
        let sown = crate::sown::Sown::new(world::numbers::own_forms::blooms_of(seed));
        Quarry { asked: Some(Laying::Made(asked)), room: None, wears: None, sown, stones: crate::stones::Stones::new(crate::dress::Dress::of(&p.mapped.facts).hollow(&p.mapped)), unpainted: Vec::new(), closing: Closing::default(), dressing: false, window: None }
    }
    /// Whether its rocks are still being made.
    pub fn waits(&self) -> bool {
        self.asked.is_some()
    }
    /// Whether some kinds' pictures are still to be painted, or some its stones wear.
    pub fn unpainted(&self) -> bool {
        self.dressing || self.wears.is_some() || !self.unpainted.is_empty() || !self.closing.is_empty()
    }
    /// The pictures its stones wear painted, then its kinds' own, seen from afar, `most` of them at a time, once what paints them is there. True: none is left.
    pub fn paint(&mut self, card: &Card, scene: &mut Scene, pool: &Pool, most: usize) -> bool {
        // (Played on, the room for them made on a job's thread, as all that goes on the card is.)
        let played = most < LAYERS;
        if let Some(all) = self.stones.to_wear() {
            let (device, layers) = (card.device.clone(), all.len());
            self.dressing = false;
            if played && layers > 0 {
                self.wears = Some((all, beside(pool, Need::Ahead, move || LooksRoom::of(&device, layers))));
            } else {
                self.wears = None;
                scene.looks_asked(&card.device, pool, all, LooksRoom::of(&card.device, layers));
                self.dressing = true;
            }
        }
        if let Some((all, mut room)) = self.wears.take() {
            match room.take() {
                State::Waiting => self.wears = Some((all, room)),
                there => {
                    let room = if let State::Done(room) = there { room } else { LooksRoom::of(&card.device, all.len()) };
                    scene.looks_asked(&card.device, pool, all, room);
                    self.dressing = true;
                }
            }
        }
        if self.dressing {
            // (Played on meanwhile, one a beat, as its ground's are.)
            match scene.looks_painted((&card.device, &card.queue), if most == LAYERS { LAYERS } else { 1 }) {
                Ok(false) => {}
                Ok(true) => {
                    self.stones.worn(&card.queue, scene);
                    self.dressing = false;
                }
                Err(e) => {
                    eprintln!("the stones' pictures: {e}");
                    self.dressing = false;
                }
            }
        }
        if played && !self.unpainted.is_empty() && !scene.has_things_room() {
            let (device, queue) = (card.device.clone(), card.queue.clone());
            match self.room.get_or_insert_with(|| beside(pool, Need::Ahead, move || Room::of(&device, LAYERS as u32).blank(&device, &queue, gives_way))).take() {
                State::Waiting => {}
                State::Done(room) => {
                    self.room = None;
                    scene.things_room(&card.device, room);
                }
                State::Failed => self.room = None,
            }
            return false;
        }
        while self.closing.sent(&card.queue).is_some() {}
        for _ in 0..most {
            if played && self.closing.is_full() {
                break;
            }
            let Some(kind) = self.unpainted.last().copied() else { break };
            let (slot, by, of, ball) = if let Some((of, ball)) = self.stones.painted(kind) {
                // (Seen from afar in what it wears: its plants', which come first, wait for none of it.)
                if self.dressing || self.wears.is_some() {
                    break;
                }
                (draw::stones::slot(kind, self.stones.afar(kind), draw::stones::Level::Full), Paints::Stone, of, ball)
            } else {
                (self.sown.pictured(kind), Paints::Plant, self.sown.painted(kind), self.sown.ball(kind))
            };
            let Some(orders) = scene.thing_pictured(&card.device, (kind, slot, by), LAYERS as u32, &of, ball) else { break };
            self.closing.ask(played.then_some(pool), kind, orders);
            self.unpainted.pop();
        }
        while !played && self.closing.sent(&card.queue).is_some() {}
        self.asked.is_none() && !self.unpainted()
    }
    /// The window's size told to what is seen by its pictures, once and as it changes.
    pub fn windowed(&mut self, card: &Card, scene: &Scene, window: [f32; 2]) {
        if self.window != Some(window) {
            self.window = Some(window);
            scene.things_specks(&card.queue, window);
        }
    }
    /// Its stones, once made, onto the card, with their grain (`played`: on the pool's threads).
    pub fn taken(&mut self, card: &Card, scene: &mut Scene, played: Option<&Pool>) {
        let Some(asked) = &mut self.asked else { return };
        match asked.take((&card.device, &card.queue), played.map(|p| (p, Need::Ahead)), laid) {
            State::Waiting => {}
            State::Failed => self.asked = None,
            State::Done(q) => {
                self.asked = None;
                q.models.into_iter().for_each(|(at, m)| scene.things.put(at, m));
                self.stones.put(&card.queue, scene, q.stones);
                let (own, sown) = q.sown;
                self.sown.put(&card.queue, scene, own, &sown);
                self.unpainted = self.sown.kinds().chain(self.stones.kinds()).collect();
                self.unpainted.reverse();
                let _ = scene.grain(&card.device, q.grain);
            }
        }
    }
}

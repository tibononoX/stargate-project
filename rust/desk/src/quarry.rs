//! A world's own stones (`stones.rs`) made on the jobs' threads, with the grain every rock is painted by, and those of its own kinds (`sown.rs`); put on
//! the card as they come.
use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use draw::specks::Paints;
use forms::rocks::grain::{SIDE, grain_blocks, smaller};
use forms::rocks::whole::Form;
use world::worlds::Placed;

use crate::card::Card;
use crate::sown::Own;
use crate::stones::Stone;

/// The things' pictures' layers, one a kind a world may have (its stones, its plants, what is left on its ground), the same on every world.
pub const LAYERS: usize = draw::sown::MANY;

/// A world's stones and their forms, and their grain with its smaller blocks; its own kinds and theirs.
struct Quarried {
    stones: (Vec<(usize, Stone)>, Vec<Vec<Form>>),
    grain: [Vec<Vec<u8>>; 2],
    sown: (Vec<(usize, Own)>, Vec<crate::sown::Made>),
}
pub struct Quarry {
    asked: Option<Asked<Quarried>>,
    /// The world's own kinds; its own stones.
    pub sown: crate::sown::Sown,
    pub stones: crate::stones::Stones,
    /// The kinds whose pictures are still to be painted, once their models are on the card.
    unpainted: Vec<usize>,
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
            let sown = crate::sown::made(own.iter().map(|k| &k.1));
            let stones = crate::stones::of_world(mapped.stones());
            let forms = crate::stones::made(stones.iter().map(|k| &k.1));
            Quarried { stones: (stones, forms), grain, sown: (own, sown) }
        });
        let sown = crate::sown::Sown::new(world::numbers::own_forms::blooms_of(seed));
        Quarry { asked: Some(asked), sown, stones: crate::stones::Stones::new(crate::dress::Dress::of(&p.mapped.facts)), unpainted: Vec::new(), dressing: false, window: None }
    }
    /// Whether its rocks are still being made.
    pub fn waits(&self) -> bool {
        self.asked.is_some()
    }
    /// Whether some kinds' pictures are still to be painted, or some its stones wear.
    pub fn unpainted(&self) -> bool {
        self.dressing || !self.unpainted.is_empty()
    }
    /// The pictures its stones wear painted, then its kinds' own, seen from afar, `most` of them at a time, once what paints them is there. True: none is left.
    pub fn paint(&mut self, card: &Card, scene: &mut Scene, pool: &Pool, most: usize) -> bool {
        if let Some(all) = self.stones.to_wear() {
            scene.looks_asked(&card.device, pool, all);
            self.dressing = true;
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
        for _ in 0..most {
            let Some(kind) = self.unpainted.last().copied() else { break };
            let (slot, by, of, ball) = if let Some((of, ball)) = self.stones.painted(kind) {
                // (Seen from afar in what it wears: its plants', which come first, wait for none of it.)
                if self.dressing {
                    break;
                }
                (draw::stones::slot(kind, self.stones.afar(kind), draw::stones::Level::Full), Paints::Stone, of, ball)
            } else {
                (self.sown.pictured(kind), Paints::Plant, self.sown.painted(kind), self.sown.ball(kind))
            };
            if !scene.thing_pictured((&card.device, &card.queue), (kind, slot, by), LAYERS as u32, &of, ball) {
                break;
            }
            self.unpainted.pop();
        }
        self.asked.is_none() && !self.unpainted()
    }
    /// The window's size told to what is seen by its pictures, once and as it changes.
    pub fn windowed(&mut self, card: &Card, scene: &Scene, window: [f32; 2]) {
        if self.window != Some(window) {
            self.window = Some(window);
            scene.things_specks(&card.queue, window);
        }
    }
    /// Its stones, once made, onto the card, with their grain.
    pub fn taken(&mut self, card: &Card, scene: &mut Scene) {
        let Some(asked) = &mut self.asked else { return };
        match asked.take() {
            State::Waiting => {}
            State::Failed => self.asked = None,
            State::Done(q) => {
                self.asked = None;
                let (stones, forms) = q.stones;
                self.stones.put((&card.device, &card.queue), scene, stones, forms);
                let (own, sown) = q.sown;
                self.sown.put((&card.device, &card.queue), scene, own, &sown);
                self.unpainted = self.sown.kinds().chain(self.stones.kinds()).collect();
                self.unpainted.reverse();
                let sizes = |k: usize| -> Vec<&[u8]> { q.grain[k].iter().map(Vec::as_slice).collect() };
                let _ = scene.grain(&card.device, &card.queue, SIDE as u32, [&sizes(0), &sizes(1)]);
            }
        }
    }
}

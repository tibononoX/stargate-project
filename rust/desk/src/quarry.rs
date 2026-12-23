//! A world's own stones (`stones.rs`) made on the jobs' threads, with the grain every rock is painted by, the plants' models (`sprigs.rs`) and those of
//! its own kinds (`sown.rs`); put on the card as they come, with the tuft's model.
use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use draw::specks::Paints;
use draw::strewn::{Drawn, Triangles};
use forms::rocks::grain::{SIDE, grain_blocks, smaller};
use forms::rocks::whole::Form;
use forms::things::{self, Model};
use world::worlds::Placed;

use crate::card::Card;
use crate::sown::Own;
use crate::stones::Stone;

/// The things' pictures' layers, one a kind: today's, then room for a world's own past them (its low cacti, its mushrooms, its stones, its bushes, its small plants), the same on every world.
pub const LAYERS: usize = 58;

/// A world's stones and their forms, and their grain with its smaller blocks; the plants' models; its own kinds and theirs.
struct Quarried {
    stones: (Vec<(usize, Stone)>, Vec<Vec<Form>>),
    grain: [Vec<Vec<u8>>; 2],
    plants: Vec<crate::sprigs::Sprig>,
    sown: (Vec<(usize, Own)>, Vec<crate::sown::Made>),
}
pub struct Quarry {
    asked: Option<Asked<Quarried>>,
    /// The plants among them: their years. The world's own kinds; its own stones.
    pub sprigs: crate::sprigs::Sprigs,
    pub sown: crate::sown::Sown,
    pub stones: crate::stones::Stones,
    /// The kinds whose pictures are still to be painted, once their models are on the card.
    unpainted: Vec<usize>,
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
            let own = crate::sown::of_world(mapped.trees().map(|t| t.low).unwrap_or_default(), mapped.mushrooms(), mapped.bushes(), mapped.herbs(), mapped.remains());
            let sown = crate::sown::made(own.iter().map(|k| &k.1));
            let stones = crate::stones::of_world(mapped.stones());
            let forms = crate::stones::made(stones.iter().map(|k| &k.1));
            Quarried { stones: (stones, forms), grain, plants: crate::sprigs::made(), sown: (own, sown) }
        });
        let sprigs = crate::sprigs::Sprigs::new(seed);
        let sown = crate::sown::Sown::new(sprigs.blooms());
        Quarry { asked: Some(asked), sprigs, sown, stones: Default::default(), unpainted: Vec::new() }
    }
    /// Whether its rocks are still being made.
    pub fn waits(&self) -> bool {
        self.asked.is_some()
    }
    /// Whether some kinds' pictures are still to be painted.
    pub fn unpainted(&self) -> bool {
        !self.unpainted.is_empty()
    }
    /// Its kinds' pictures painted, `most` of them at a time, once what paints them is there. True: none is left.
    pub fn paint(&mut self, card: &Card, scene: &mut Scene, most: usize) -> bool {
        for _ in 0..most {
            let Some(kind) = self.unpainted.last().copied() else { break };
            let (slot, by, of, ball) = if let Some((of, ball)) = self.stones.painted(kind) {
                (draw::stones::slot(kind, 0, draw::stones::Level::Full), Paints::Stone, of, ball)
            } else if !draw::sown::ours(kind) {
                let by = if matches!(things::model_of(kind), Model::Plant(_)) { Paints::Plant } else { Paints::Tuft };
                (kind, by, self.sprigs.painted(kind), self.sprigs.ball(kind))
            } else {
                (self.sown.pictured(kind), Paints::Plant, self.sown.painted(kind), self.sown.ball(kind))
            };
            if !scene.thing_pictured((&card.device, &card.queue), (kind, slot, by), LAYERS as u32, &of, ball) {
                break;
            }
            self.unpainted.pop();
        }
        self.asked.is_none() && self.unpainted.is_empty()
    }
    /// Its stones, once made, onto the card, with their grain and the tuft.
    pub fn taken(&mut self, card: &Card, scene: &mut Scene) {
        let Some(asked) = &mut self.asked else { return };
        match asked.take() {
            State::Waiting => {}
            State::Failed => self.asked = None,
            State::Done(q) => {
                self.asked = None;
                for kind in (0..things::MANY).filter(|k| things::model_of(*k) == Model::Tuft) {
                    scene.things.put(&card.device, kind, &things::tuft(), Triangles::InTurn(9), Drawn::Things);
                }
                let (stones, forms) = q.stones;
                self.stones.put((&card.device, &card.queue), scene, stones, forms);
                self.sprigs.put(card, scene, &q.plants);
                let (own, sown) = q.sown;
                self.sown.put((&card.device, &card.queue), scene, own, &sown);
                self.unpainted = (0..things::MANY).filter(|k| !draw::sown::ours(*k) && things::stone_of(*k).is_none()).chain(self.sown.kinds()).chain(self.stones.kinds()).collect();
                self.unpainted.reverse();
                let sizes = |k: usize| -> Vec<&[u8]> { q.grain[k].iter().map(Vec::as_slice).collect() };
                let _ = scene.grain(&card.device, &card.queue, SIDE as u32, [&sizes(0), &sizes(1)]);
            }
        }
    }
}

//! A world's rocks made on the jobs' threads, with the grain every rock is painted by and the plants' models (`sprigs.rs`); put on the card as
//! they come, with the tuft's model.
use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use draw::strewn::Triangles;
use forms::rocks::grain::{SIDE, grain_blocks, smaller};
use forms::rocks::whole::{Mesh, rocks_of};
use forms::things::{self, Model};
use world::worlds::Placed;

use crate::card::Card;

/// The number a rock's corners are told by: the world's rock colour.
const ROCK_TINT: f64 = -3.0;

/// A world's rocks whole, and their grain with its smaller blocks.
struct Quarried {
    rocks: Vec<Mesh>,
    grain: [Vec<Vec<u8>>; 2],
    plants: Vec<crate::sprigs::Sprig>,
}
pub struct Quarry {
    asked: Option<Asked<Quarried>>,
    /// The plants among them: their years.
    pub sprigs: crate::sprigs::Sprigs,
    /// The kinds whose pictures are still to be painted, once their models are on the card.
    unpainted: Vec<usize>,
    /// Its rocks' shapes as whoever walks meets them, by form, once they are made.
    pub shapes: Vec<std::sync::Arc<forms::rocks::shape::Shape>>,
}

impl Quarry {
    pub fn new(p: &Placed, pool: &Pool) -> Quarry {
        let (rock, seed) = (rules::environment::rock_of(&p.mapped.facts.env, p.mapped.facts.seed), p.mapped.facts.seed);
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
            Quarried { rocks: rocks_of(rock, seed, ROCK_TINT).full, grain, plants: crate::sprigs::made() }
        });
        Quarry { asked: Some(asked), sprigs: crate::sprigs::Sprigs::new(seed), unpainted: Vec::new(), shapes: Vec::new() }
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
            let plant = matches!(things::model_of(kind), Model::Plant(_));
            if !scene.thing_pictured((&card.device, &card.queue), (kind, plant), things::MANY as u32, &self.sprigs.painted(kind), self.sprigs.ball(kind)) {
                break;
            }
            self.unpainted.pop();
        }
        self.asked.is_none() && self.unpainted.is_empty()
    }
    /// Its rocks, once made, onto the card, with their grain and the tuft.
    pub fn taken(&mut self, card: &Card, scene: &mut Scene) {
        let Some(asked) = &mut self.asked else { return };
        match asked.take() {
            State::Waiting => {}
            State::Failed => self.asked = None,
            State::Done(q) => {
                self.asked = None;
                for kind in 0..things::MANY {
                    match things::model_of(kind) {
                        Model::Rock(form) => scene.things.put(&card.device, kind, &q.rocks[form].corners, Triangles::Narrow(&q.rocks[form].triangles), false),
                        Model::Tuft => scene.things.put(&card.device, kind, &things::tuft(), Triangles::InTurn(9), false),
                        Model::Plant(_) => {}
                    }
                }
                self.shapes = q.rocks.iter().filter_map(|m| m.shape.clone()).map(std::sync::Arc::new).collect();
                self.sprigs.put(card, scene, &q.plants);
                self.unpainted = (0..things::MANY).rev().collect();
                let sizes = |k: usize| -> Vec<&[u8]> { q.grain[k].iter().map(Vec::as_slice).collect() };
                let _ = scene.grain(&card.device, &card.queue, SIDE as u32, [&sizes(0), &sizes(1)]);
            }
        }
    }
}

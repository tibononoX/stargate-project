//! A world's rocks made on the jobs' threads, with the grain every rock is painted by; put on the card as they come, with the tuft's model.
use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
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
}
pub struct Quarry(Option<Asked<Quarried>>);

impl Quarry {
    pub fn new(p: &Placed, pool: &Pool) -> Quarry {
        let (rock, seed) = (rules::environment::rock_of(&p.mapped.facts.env, p.mapped.facts.seed), p.mapped.facts.seed);
        Quarry(Some(pool.ask(Need::Ahead, move |_| {
            let grain = grain_blocks().map(|block| {
                let mut sizes = vec![block];
                let mut side = SIDE;
                while side > 1 {
                    sizes.push(smaller(&sizes[sizes.len() - 1], side));
                    side /= 2;
                }
                sizes
            });
            Quarried { rocks: rocks_of(rock, seed, ROCK_TINT).full, grain }
        })))
    }
    /// Whether its rocks are still being made.
    pub fn waits(&self) -> bool {
        self.0.is_some()
    }
    /// Its rocks, once made, onto the card, with their grain and the tuft.
    pub fn taken(&mut self, card: &Card, scene: &mut Scene) {
        let Some(asked) = &mut self.0 else { return };
        match asked.take() {
            State::Waiting => {}
            State::Failed => self.0 = None,
            State::Done(q) => {
                self.0 = None;
                for kind in 0..things::MANY {
                    match things::model_of(kind) {
                        Model::Rock(form) => scene.things.put(&card.device, kind, &q.rocks[form].corners, Some(&q.rocks[form].triangles)),
                        Model::Tuft => scene.things.put(&card.device, kind, &things::tuft(), None),
                        Model::Plant(_) => {}
                    }
                }
                let sizes = |k: usize| -> Vec<&[u8]> { q.grain[k].iter().map(Vec::as_slice).collect() };
                let _ = scene.grain(&card.device, &card.queue, SIDE as u32, [&sizes(0), &sizes(1)]);
            }
        }
    }
}

//! A world's trees grown: each of its species at its seven ages, grown and meshed on the pool's threads, put on the card as it comes, its year's look told
//! as the season moves.
use base::jobs::{Asked, Need, Pool, State};
use base::num::{Pad, V3, V4};
use draw::bound::made::Tree;
use draw::scene::Scene;
use forms::age::AGES;
use forms::mesh::packed::Packed;
use forms::mesh::tree::made;
use forms::species::Whole;
use world::worlds::Placed;

/// One of the pool as its standing ones are listed: its ball in its own frame, whether it lies, its numbers but for its year's.
pub struct Model {
    pub centre: [f64; 3],
    pub radius: f64,
    pub lies: bool,
    numbers: Tree,
}
/// A world's pool: each kind's species and the kind whose trees it is drawn as (its own, or another's that has the same); those still being grown; each of
/// the pool that is there, by its kind times seven and its age.
pub struct Grown {
    species: Vec<Option<(Whole, usize)>>,
    asked: Vec<(usize, Asked<Packed>)>,
    models: Vec<Option<Model>>,
    /// The year's moment its looks were last told at.
    told: Option<f64>,
    /// Those whose pictures are still to be made, and each one's layer of them once it has one.
    unpictured: Vec<usize>,
    layers: Vec<Option<u32>>,
}

fn three(v: [f64; 3]) -> V3<f32> {
    V3::from(v.map(|c| if c.is_finite() { c as f32 } else { 0.0 }))
}
fn four(v: &[f64]) -> V4<f32> {
    V4::new(v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32)
}
fn numbers_of(p: &Packed) -> Tree {
    let none = [V4::new(1.0, 1.0, 1.0, 0.0); 2];
    Tree {
        u_bark: three(p.bark),
        pad0: [0; 1],
        u_barkA: four(&p.barks[0..4]),
        u_barkB: four(&p.barks[4..8]),
        u_barkC: four(&p.barks[8..12]),
        u_blooms: none,
        u_budsOf: [V4::new(0.0, 0.0, 0.0, 0.0); 2],
        u_crown: three(p.crown),
        pad1: [0; 1],
        u_crownSize: three(p.crown_size.map(|v| if v.is_nan() { 0.3 } else { v.max(0.3) })),
        pad2: [0; 1],
        u_fit: four(&p.fit),
        u_fruits: none,
        u_leafA: four(&p.leaf[0..4]),
        u_leafB: four(&p.leaf[4..8]),
        u_leafC: four(&p.leaf[8..12]),
        u_shares: [V4::new(1.0, 0.0, 0.0, 0.0); 2],
        u_toneAs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
        u_toneBs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
    }
}

impl Grown {
    /// Its world's trees asked for, the oldest first: they take the longest.
    pub fn new(p: &Placed, pool: &Pool) -> Grown {
        let trees = p.mapped.trees();
        let mut species: Vec<Option<(Whole, usize)>> = Vec::new();
        for (k, (kind, _)) in trees.iter().flat_map(|t| t.species.iter()).enumerate() {
            let Some(whole) = trees.as_ref().and_then(|t| t.wholes.get(k)) else { continue };
            let of = *kind as usize;
            if species.len() <= of {
                species.resize(of + 1, None);
            }
            // (Two kinds may share a species: grown once.)
            let own = species.iter().position(|s| s.as_ref().is_some_and(|s| s.0 == *whole)).unwrap_or(of);
            species[of] = Some((whole.clone(), own));
        }
        let mut asked = Vec::new();
        for age in AGES.iter().rev() {
            for (kind, s) in species.iter().enumerate() {
                let Some((whole, own)) = s else { continue };
                if *own == kind {
                    let (whole, age) = (whole.clone(), *age);
                    asked.push((kind * AGES.len() + age as usize, pool.ask(Need::Ahead, move |_| made(&whole, 0, age).packed())));
                }
            }
        }
        let models = (0..species.len() * AGES.len()).map(|_| None).collect();
        let layers = vec![None; species.len() * AGES.len()];
        Grown { species, asked, models, told: None, unpictured: Vec::new(), layers }
    }
    /// Whether some of its trees are still being grown.
    /// Which layer of the trees' pictures one of the pool has, once made.
    pub fn layer(&self, which: usize) -> Option<u32> {
        self.layers.get(which).copied().flatten()
    }
    pub fn waits(&self) -> bool {
        !self.asked.is_empty() || !self.unpictured.is_empty()
    }
    /// Those grown since it was last asked, onto the card.
    pub fn taken(&mut self, card: (&wgpu::Device, &wgpu::Queue), scene: &mut Scene) {
        let mut k = 0;
        while k < self.asked.len() {
            let (which, state) = (self.asked[k].0, self.asked[k].1.take());
            match state {
                State::Waiting => k += 1,
                State::Failed => {
                    self.asked.swap_remove(k);
                }
                State::Done(p) => {
                    self.asked.swap_remove(k);
                    let numbers = numbers_of(&p);
                    scene.tree(card, which, [(&p.full.corners, &p.full.index, p.full.twigs), (&p.mid.corners, &p.mid.index, p.mid.twigs)], &numbers);
                    self.models[which] = Some(Model { centre: p.centre, radius: p.radius, lies: p.end.is_some(), numbers });
                    self.told = None;
                    self.unpictured.push(which);
                }
            }
        }
        // (Its pictures from all sides: one tree's a call, once what makes them is there.)
        if let Some(which) = self.unpictured.last().copied()
            && let Some(Some(m)) = self.models.get(which)
        {
            let (layer, all) = (self.layers.iter().flatten().count() as u32, (self.species.iter().filter(|s| s.as_ref().is_some_and(|s| s.1 < usize::MAX)).count() * AGES.len()) as u32);
            if scene.tree_pictured(card, (which, layer), all, (m.centre, m.radius), [1.0; 3]) {
                self.layers[which] = Some(layer);
                self.unpictured.pop();
            }
        }
    }
    /// Each tree's look at this moment of its year, the north's and the south's `later` more: told again as the season goes on.
    pub fn looks(&mut self, queue: &wgpu::Queue, scene: &Scene, phase: f64, later: f64) {
        if self.told.is_some_and(|t| (t - phase).abs() < 1e-4) {
            return;
        }
        self.told = Some(phase);
        for (which, model) in self.models.iter_mut().enumerate() {
            let (Some(m), Some(Some((whole, _)))) = (model, self.species.get(which / AGES.len())) else { continue };
            for (h, at) in [phase, phase + later].into_iter().enumerate() {
                let look = whole.look(at, AGES[which % AGES.len()]);
                m.numbers.u_toneAs[h] = Pad { v: three(look.tone[0]), pad: 0.0 };
                m.numbers.u_toneBs[h] = Pad { v: three(look.tone[1]), pad: 0.0 };
                m.numbers.u_shares[h] = V4::new(look.leaves as f32, 0.0, 0.0, 0.0);
            }
            scene.tree_told(queue, which, &m.numbers);
        }
    }
    /// The one of the pool a standing tree is drawn as (its kind's species may be another kind's), and its model, once it is there.
    pub fn model(&self, tree: usize) -> Option<(usize, &Model)> {
        let (_, own) = self.species.get(tree / AGES.len())?.as_ref()?;
        let which = own * AGES.len() + tree % AGES.len();
        Some((which, self.models.get(which)?.as_ref()?))
    }
}

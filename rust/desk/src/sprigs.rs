//! The plants among the things on the card: each kind's model made (on a job's thread, with the rocks), its corners told once each; its own numbers
//! (its bark, its crown, its year now in each half of the planet) kept in the trees' list after the trees' own, told again as the season goes on.
use std::collections::HashMap;

use base::bytemuck::Zeroable;
use base::num::{Pad, V3, V4};
use draw::bound::made::Tree;
use draw::scene::Scene;
use draw::strewn::Triangles;
use draw::trees::PLANTS_AT;
use forms::flora::STRIDE;
use forms::flora::kinds::{Kind, kinds};
use forms::flora::year::Blooms;
use forms::things::{self, Model};

use crate::card::Card;

/// The small plants drawn in their fewer faces, the flora's middle level: all but the bushes and the dead wood (today's `FEWER`).
const FEWER: [&str; 20] =
    ["berry", "lichen", "cushion", "fern", "yellow", "orange", "white", "spike", "mushroom", "tussock", "cotton", "feather", "heather", "glasswort", "lily", "reed", "cattail", "papyrus", "iris", "pencils"];

/// A plant's model for the card: its corners, each told once; which makes each corner of each triangle; its bark and its crown.
pub struct Sprig {
    corners: Vec<f32>,
    triangles: Vec<u32>,
    numbers: Tree,
}
fn three(v: [f64; 3]) -> V3<f32> {
    V3::from(v.map(|c| c as f32))
}
fn four(v: [f64; 4]) -> V4<f32> {
    V4::new(v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32)
}
/// Every plant's model: on a thread of its own, some 40 ms.
pub fn made() -> Vec<Sprig> {
    kinds()
        .iter()
        .map(|kind| {
            let p = kind.plant();
            let mesh = if FEWER.contains(&kind.name) { &p.mid } else { &p.full };
            let (mut corners, mut triangles, mut seen) = (Vec::new(), Vec::with_capacity(mesh.len() / STRIDE), HashMap::new());
            for c in mesh.chunks_exact(STRIDE) {
                let key: [u32; STRIDE] = core::array::from_fn(|k| c[k].to_bits());
                let next = (corners.len() / STRIDE) as u32;
                triangles.push(*seen.entry(key).or_insert_with(|| {
                    corners.extend_from_slice(c);
                    next
                }));
            }
            // (Its crown's size its own, however small. One with no leaves has no crown: the whole of it its crown, as broad as high, never darker
            // inside.)
            let has = p.crown.iter().chain(&p.crown_size).all(|v| v.is_finite());
            let none = [V4::new(1.0, 1.0, 1.0, 0.0); 2];
            let numbers = Tree {
                u_bark: three(p.bark),
                u_crown: if has { three(p.crown) } else { V3::from([0.0; 3]) },
                u_crownSize: if has { three(p.crown_size.map(|v| v.max(0.03))) } else { V3::from([100.0; 3]) },
                u_blooms: none,
                u_fruits: none,
                u_shares: [V4::new(1.0, 0.0, 0.0, 0.0); 2],
                u_toneAs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
                u_toneBs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
                ..Tree::zeroed()
            };
            Sprig { corners, triangles, numbers }
        })
        .collect()
}

/// The plants' years, and what each is told now.
pub struct Sprigs {
    kinds: Vec<Kind>,
    numbers: Vec<Tree>,
    /// Its world's flowers' colours.
    blooms: Blooms,
    told: Option<f64>,
}
impl Sprigs {
    pub fn new(seed: u32) -> Sprigs {
        Sprigs { kinds: kinds(), numbers: Vec::new(), blooms: world::numbers::own_forms::blooms_of(seed), told: None }
    }
    /// Their models onto the card.
    pub fn put(&mut self, card: &Card, scene: &mut Scene, made: &[Sprig]) {
        for kind in 0..things::MANY {
            if let Some(s) = Some(things::model_of(kind)).and_then(|m| if let Model::Plant(i) = m { made.get(i) } else { None }) {
                scene.things.put(&card.device, kind, &s.corners, Triangles::Wide(&s.triangles), true);
            }
        }
        self.numbers = made.iter().map(|s| s.numbers).collect();
        self.told = None;
    }
    /// Each plant's look at this moment of its year, the north's and the south's `later` more: told again as the season goes on.
    pub fn looks(&mut self, queue: &wgpu::Queue, scene: &Scene, phase: f64, later: f64) {
        if self.numbers.is_empty() || self.told.is_some_and(|t| (t - phase).abs() < 1e-4) {
            return;
        }
        self.told = Some(phase);
        for kind in 0..things::MANY {
            let Model::Plant(i) = things::model_of(kind) else { continue };
            let (Some(of), Some(n)) = (self.kinds.get(i), self.numbers.get_mut(i)) else { continue };
            for (h, at) in [phase, phase + later].into_iter().enumerate() {
                let look = of.look(at, Some(&self.blooms));
                n.u_toneAs[h] = Pad { v: three(look.tone_a), pad: 0.0 };
                n.u_toneBs[h] = Pad { v: three(look.tone_b), pad: 0.0 };
                n.u_shares[h] = V4::new(look.leaves as f32, 0.0, 0.0, 0.0);
                (n.u_blooms[h], n.u_fruits[h]) = (four(look.bloom), four(look.fruit));
                n.u_budsOf[h] = V4::new(look.buds as f32, 0.0, 0.0, 0.0);
            }
            scene.tree_told(queue, PLANTS_AT + kind, n);
        }
    }
}

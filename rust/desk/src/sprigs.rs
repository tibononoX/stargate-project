//! The plants among the things on the card: each kind's model made (on a job's thread, with the rocks), its corners told once each; its own numbers
//! (its bark, its crown, its year now in each half of the planet) kept in the trees' list after the trees' own, told again as the season goes on.
use std::collections::HashMap;

use base::bytemuck::Zeroable;
use base::num::{Pad, V2, V3, V4};
use draw::bound::made::{Painted, Specks, Tree};
use draw::scene::Scene;
use draw::strewn::{Drawn, Triangles};
use draw::trees::PLANTS_AT;
use forms::flora::STRIDE;
use forms::flora::kinds::{Kind, kinds};
use forms::flora::year::{Blooms, LookNow};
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
    /// The mean of its leaves' colours: what its pictures far off are tinted from.
    mean: [f64; 3],
}
pub(crate) fn three(v: [f64; 3]) -> V3<f32> {
    V3::from(v.map(|c| c as f32))
}
pub(crate) fn four(v: [f64; 4]) -> V4<f32> {
    V4::new(v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32)
}
/// A model's corners (`STRIDE` numbers each), each told once, and which makes each corner of each triangle.
pub(crate) fn told_once(mesh: &[f32]) -> (Vec<f32>, Vec<u32>) {
    let (mut corners, mut triangles, mut seen) = (Vec::new(), Vec::with_capacity(mesh.len() / STRIDE), HashMap::new());
    for c in mesh.chunks_exact(STRIDE) {
        let key: [u32; STRIDE] = core::array::from_fn(|k| c[k].to_bits());
        let next = (corners.len() / STRIDE) as u32;
        triangles.push(*seen.entry(key).or_insert_with(|| {
            corners.extend_from_slice(c);
            next
        }));
    }
    (corners, triangles)
}
/// A plant's look now in one half of the planet (`h`), as the trees' list holds it.
pub(crate) fn year_told(n: &mut Tree, h: usize, look: &LookNow) {
    n.u_toneAs[h] = Pad { v: three(look.tone_a), pad: 0.0 };
    n.u_toneBs[h] = Pad { v: three(look.tone_b), pad: 0.0 };
    n.u_shares[h] = V4::new(look.leaves as f32, 0.0, 0.0, 0.0);
    (n.u_blooms[h], n.u_fruits[h]) = (four(look.bloom), four(look.fruit));
    n.u_budsOf[h] = V4::new(look.buds as f32, 0.0, 0.0, 0.0);
}
/// Every plant's model: on a thread of its own, some 40 ms.
pub fn made() -> Vec<Sprig> {
    kinds()
        .iter()
        .map(|kind| {
            let p = kind.plant();
            let (corners, triangles) = told_once(if FEWER.contains(&kind.name) { &p.mid } else { &p.full });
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
            Sprig { corners, triangles, numbers, mean: forms::flora::year::mean_leaf(&p.full) }
        })
        .collect()
}

/// The plants' years, and what each is told now.
pub struct Sprigs {
    kinds: Vec<Kind>,
    numbers: Vec<Tree>,
    /// Its world's flowers' colours.
    blooms: Blooms,
    balls: Vec<things::Ball>,
    means: Vec<[f64; 3]>,
    /// When of its year they were told last, to a window how wide.
    told: Option<(f64, [f32; 2])>,
    specks: Box<Specks>,
}
impl Sprigs {
    pub fn new(seed: u32) -> Sprigs {
        Sprigs { kinds: kinds(), numbers: Vec::new(), blooms: world::numbers::own_forms::blooms_of(seed), balls: things::balls(), means: Vec::new(), told: None, specks: Box::new(Specks::zeroed()) }
    }
    /// Its world's flowers' colours.
    pub fn blooms(&self) -> Blooms {
        self.blooms
    }
    /// A kind's own numbers as its pictures are painted: a plant's, in the look of its year's most in flower (else its summer's); a rock's, a
    /// stone's or the tuft's, the two of the world's colours it is painted in and how wide a pixel of its picture is.
    pub fn painted(&self, kind: usize) -> Painted {
        let mut n = Painted::zeroed();
        n.which = kind as u32;
        match things::model_of(kind) {
            Model::Plant(i) => {
                let (Some(of), Some(mean)) = (self.kinds.get(i), self.means.get(i)) else { return n };
                let l = of.picture_look(Some(&self.blooms));
                let bit = |b: Option<([f64; 3], f64)>| b.map_or(V4::new(1.0, 1.0, 1.0, 0.0), |(c, share)| four([c[0], c[1], c[2], share]));
                (n.u_scale, n.u_meanLeaf, n.u_pair) = (of.scale as f32, three(*mean), V2::new(6, 6));
                (n.u_toneA, n.u_toneB, n.u_leaves) = (three(l.tone[0]), three(l.tone[1]), l.leaves as f32);
                (n.u_bloom, n.u_fruit, n.u_buds) = (bit(l.bloom), bit(l.fruit), f32::from(u8::from(l.on_buds)));
            }
            model => {
                let rock = matches!(model, Model::Rock(_));
                (n.u_pair, n.u_rocky) = (if rock { V2::new(2, 4) } else { V2::new(3, 1) }, f32::from(u8::from(rock)));
                n.u_wide = (2.0 * self.balls[kind].radius / f64::from(draw::specks::PX)) as f32;
            }
        }
        n
    }
    /// Its ball, a kind's: what its pictures are filled by.
    pub fn ball(&self, kind: usize) -> ([f64; 3], f64) {
        (self.balls[kind].centre, self.balls[kind].radius)
    }
    /// Their models onto the card, but for the kinds a maker has taken over (`draw::sown::TAKEN`).
    pub fn put(&mut self, card: &Card, scene: &mut Scene, made: &[Sprig]) {
        for kind in (0..things::MANY).filter(|k| !draw::sown::ours(*k)) {
            if let Some(s) = Some(things::model_of(kind)).and_then(|m| if let Model::Plant(i) = m { made.get(i) } else { None }) {
                scene.things.put(&card.device, kind, &s.corners, Triangles::Wide(&s.triangles), Drawn::Plants);
            }
        }
        self.numbers = made.iter().map(|s| s.numbers).collect();
        self.means = made.iter().map(|s| s.mean).collect();
        self.told = None;
    }
    /// Each plant's look at this moment of its year, the north's and the south's `later` more: told again as the season goes on; what their
    /// pictures far off are told with them, and the window's size (px).
    pub fn looks(&mut self, queue: &wgpu::Queue, scene: &Scene, (phase, later): (f64, f64), window: [f32; 2]) {
        if self.numbers.is_empty() || self.told.is_some_and(|t| (t.0 - phase).abs() < 1e-4 && t.1 == window) {
            return;
        }
        self.told = Some((phase, window));
        self.specks.u_plantLooks = [V4::new(1.0, 1.0, 1.0, 1.0); 86];
        (self.specks.u_window, self.specks.u_smooth) = (V2::new(window[0], window[1]), 0.0);
        for kind in (0..things::MANY).filter(|k| !draw::sown::ours(*k)) {
            let Model::Plant(i) = things::model_of(kind) else { continue };
            let (Some(of), Some(n)) = (self.kinds.get(i), self.numbers.get_mut(i)) else { continue };
            for (h, at) in [phase, phase + later].into_iter().enumerate() {
                let look = of.look(at, Some(&self.blooms));
                year_told(n, h, &look);
                if let Some(mean) = self.means.get(i) {
                    let s = forms::flora::year::speck(of, *mean, &look);
                    self.specks.u_plantLooks[kind * 2 + h] = V4::new(s[0], s[1], s[2], s[3]);
                }
            }
            scene.tree_told(queue, PLANTS_AT + kind, n);
        }
        scene.things_specks(queue, &self.specks);
    }
}

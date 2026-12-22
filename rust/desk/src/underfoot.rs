//! What whoever walks meets near him: the rocks there as they lie, and its stumps and its world's barrel cacti (`sown.rs`), round posts as tall
//! over their ground wherever it is (today's `glThings.ts` `near`; the trees' trunks: `forest.rs`).
use std::sync::Arc;

use forms::things::{self, Model};
use sim::foot::Solid;
use sim::met::{Lies, RockHere, laid, post_around, round_post};
use world::moment::Chart;
use world::worlds::Placed;

/// What he meets, gathered: the rocks, and all he bumps into (the stumps' posts, then each rock's pieces in its turn). Those met are kept while
/// he is within `KEPT` m of them, each rock with its pieces: one met again is taken from there, and asks for memory only the first time.
#[derive(Default)]
pub struct Met {
    pub rocks: Vec<Arc<RockHere>>,
    pub blocks: Vec<Solid>,
    kept: (Vec<(Arc<RockHere>, Vec<Solid>)>, Vec<Solid>),
}
/// How far from him those met are kept, m.
const KEPT: f64 = 40.0;
impl Met {
    /// Those within `reach` m of a place of the chart, of what lies among the trees.
    pub fn gather(&mut self, lying: &crate::lying::Lying, p: &Placed, chart: &Chart, at: [f64; 2], reach: f64) {
        let far = |x: f64, z: f64| (x - at[0]) * (x - at[0]) + (z - at[1]) * (z - at[1]) > KEPT * KEPT;
        self.kept.0.retain(|(r, _)| !far(r.at[0], r.at[2]));
        self.kept.1.retain(|b| !far(0.5 * (b.x0 + b.x1), 0.5 * (b.z0 + b.z1)));
        self.rocks.clear();
        self.blocks.clear();
        met(lying, p, chart, at, reach, &mut self.rocks, &mut self.blocks, (&self.kept.0, &self.kept.1));
        for b in &self.blocks {
            if !self.kept.1.iter().any(|k| [k.x0, k.x1, k.z0, k.z1] == [b.x0, b.x1, b.z0, b.z1]) {
                self.kept.1.push(b.clone());
            }
        }
        for r in &self.rocks {
            // (Its pieces as they were kept, else made now and kept.)
            if !self.kept.0.iter().any(|(k, _)| Arc::ptr_eq(k, r)) {
                let mut pieces = Vec::new();
                r.solids(&mut pieces);
                self.kept.0.push((r.clone(), pieces));
            }
            if let Some((_, pieces)) = self.kept.0.iter().find(|(k, _)| Arc::ptr_eq(k, r)) {
                self.blocks.extend_from_slice(pieces);
            }
        }
    }
}
impl Met {
    /// A round post met (a tree's trunk: `Forest::trunks`), taken from those kept if it is there, else made and kept as the stumps' are: its
    /// outline asks for memory only the first time.
    pub fn post(&mut self, x: f64, z: f64, r: f64, foot: f64) {
        let around = post_around(x, z, r);
        let kept = self.kept.1.iter().find(|k| [k.x0, k.x1, k.z0, k.z1] == around).cloned();
        let post = kept.unwrap_or_else(|| {
            let made = round_post(x, z, r, foot);
            self.kept.1.push(made.clone());
            made
        });
        self.blocks.push(post);
    }
}
/// Those within `reach` m of a place of the chart, of what lies among the trees: each taken from those near before (`was`) if it is there.
#[allow(clippy::too_many_arguments)]
fn met(lying: &crate::lying::Lying, p: &Placed, chart: &Chart, at: [f64; 2], reach: f64, rocks: &mut Vec<Arc<RockHere>>, posts: &mut Vec<Solid>, was: (&[(Arc<RockHere>, Vec<Solid>)], &[Solid])) {
    let (big, quarry) = lying.big(p, chart);
    for (t, ([x, z], lean)) in big {
        let model = things::model_of(t.kind);
        // (A world's own kind: a barrel stops one as a stump does, by its foot's width.)
        let foot = if things::name(t.kind) == "stump" { Some(0.4) } else { quarry.sown.foot(t.kind) };
        if !matches!(model, Model::Rock(_)) && foot.is_none() {
            continue;
        }
        if (x - at[0]) * (x - at[0]) + (z - at[1]) * (z - at[1]) > reach * reach {
            continue;
        }
        match model {
            Model::Rock(form) => {
                let Some(shape) = quarry.shapes.get(form) else { continue };
                // (The flat slab, the eighth, lies nearly level; the others lean a little their own way.)
                let lies = if form == 7 { Lies::Slab } else { Lies::Leaning };
                let (at, to) = ([x, t.foot, z], laid(lies, t.turn, [-lean[0], 1.0, -lean[1]]));
                match was.0.iter().map(|(w, _)| w).find(|w| w.at == at && w.size == t.size && w.to == to && Arc::ptr_eq(&w.shape, shape)) {
                    Some(w) => rocks.push(w.clone()),
                    None => rocks.push(Arc::new(RockHere { at, size: t.size, to, shape: shape.clone() })),
                }
            }
            _ => {
                let r = foot.unwrap_or(0.4) * t.size;
                match was.1.iter().find(|w| [w.x0, w.x1, w.z0, w.z1] == post_around(x, z, r)) {
                    Some(w) => posts.push(w.clone()),
                    None => posts.push(round_post(x, z, r, t.foot)),
                }
            }
        }
    }
}

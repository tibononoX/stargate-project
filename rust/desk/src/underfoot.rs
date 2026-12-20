//! What whoever walks meets near him: the rocks there as they lie, and its stumps, round posts (today's `glThings.ts` `near`).
use std::sync::Arc;

use forms::things::{self, Model};
use sim::foot::Solid;
use sim::met::{Lies, RockHere, laid, round_solid};
use world::moment::Chart;
use world::worlds::Placed;

/// Those within `reach` m of a place of the chart, of what lies among the trees.
pub fn met(lying: &crate::lying::Lying, p: &Placed, chart: &Chart, at: [f64; 2], reach: f64, rocks: &mut Vec<Arc<RockHere>>, posts: &mut Vec<Solid>) {
    rocks.clear();
    posts.clear();
    let (big, quarry) = lying.big();
    for t in big {
        let model = things::model_of(t.kind);
        if !matches!(model, Model::Rock(_)) && things::name(t.kind) != "stump" {
            continue;
        }
        let ([x, z], lean) = t.on(p, chart);
        if (x - at[0]) * (x - at[0]) + (z - at[1]) * (z - at[1]) > reach * reach {
            continue;
        }
        match model {
            Model::Rock(form) => {
                let Some(shape) = quarry.shapes.get(form) else { continue };
                // (The flat slab, the eighth, lies nearly level; the others lean a little their own way.)
                let lies = if form == 7 { Lies::Slab } else { Lies::Leaning };
                rocks.push(Arc::new(RockHere { at: [x, t.foot, z], size: t.size, to: laid(lies, t.turn, [-lean[0], 1.0, -lean[1]]), shape: shape.clone() }));
            }
            _ => posts.push(round_solid(x, z, 0.4 * t.size)),
        }
    }
}

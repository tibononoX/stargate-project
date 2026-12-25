//! What creeps at a world's gate (docs/rust-plan/22-how-plants-look/08; `forms::climbers::creep`): the climber its woods carry, where the gate stands
//! among what is wet and grown; how much of it, by the world's seed.
use forms::climbers::creep::patch::{Patch, SIZED};
use forms::climbers::creep::{Creep, much_of, spread_of};
use forms::climbers::{Climber, Form};

use super::covers::COVERS;
use super::four;
use super::trees::WorldTrees;
use crate::given::World_;

/// The things' kind of its patches over the ground (world/rules/creepPlaces.wgsl `CREEPER_`): the last there is, a number of today's own none has.
pub const KIND: usize = 63;

/// How well it grows in each cover (`COVERS`' order): the woods, the jungles and the swamps; less in meadows, marshes and by the warm seas.
#[rustfmt::skip]
const GROWS: [f32; COVERS.len()] = [
    0.0, 0.0, 0.0, 0.0, 1.0, 0.6, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.9, 0.5, 0.0, 1.0,
    0.6, 1.0, 0.0, 0.8, 0.0, 0.0, 0.0, 0.0,
];
/// What creeps at a world's gate, `shares` its covers there, `lives` how far its world bears life; `told`: how much, whatever its draw. None: nothing.
pub fn creeping(seed: u32, (shares, lives): (&[f32; COVERS.len()], f64), trees: &WorldTrees, told: Option<f64>) -> Option<Creep> {
    let its = climber(trees)?;
    let grows = shares.iter().zip(GROWS).map(|(s, g)| f64::from(s * g)).sum::<f64>() * lives;
    let much = told.unwrap_or_else(|| if grows > 0.3 { much_of(seed) * (0.5 + 0.5 * grows.min(1.0)) } else { 0.0 });
    (much > 0.0).then_some(Creep { its, much })
}
/// Its patches over the ground of its woods; none where none of its trees' climbers creeps, or its world has none there.
pub fn patches(seed: u32, trees: Option<&WorldTrees>) -> Option<Patch> {
    climber(trees?).filter(|_| spread_of(seed) > 0.0).map(|its| Patch::of(seed, its))
}
/// How much of it lies there, into its world's block.
pub fn laid(w: &mut World_, seed: u32, trees: Option<&WorldTrees>) {
    w.creepers_ = four([trees.and_then(climber).map_or(0.0, |_| spread_of(seed) as f32), 0.0, 0.0, 0.0]);
}
/// How big one is, least and how much more, m.
pub fn sized(kind: usize) -> Option<[f64; 2]> {
    (kind == KIND).then_some(SIZED)
}
/// The climber of its woods that creeps as well: an ivy first, a big leaf, then a twiner; one green all year.
fn climber(trees: &WorldTrees) -> Option<Climber> {
    let all = || trees.wholes.iter().filter_map(|w| w.matter.climbers).flat_map(|c| c.all).flatten().filter(|c| !c.falls);
    [Form::Ivy, Form::Shingles, Form::Twiner].into_iter().find_map(|f| all().find(|c| c.form == f))
}

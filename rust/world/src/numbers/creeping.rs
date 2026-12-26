//! What creeps at a world's gate (docs/rust-plan/22-how-plants-look/08; `forms::climbers::creep`): the climber its woods carry, where the gate stands
//! among what is wet and grown; how much of it, by the world's seed.
use forms::climbers::creep::patch::{Patch, SIZED};
use forms::climbers::creep::{Creep, Season, much_of, spread_of};
use forms::climbers::{Climber, Form};
use forms::flora::ribbed::ColumnForm;
use forms::species::{Build, Whole};
use forms::year::Habit;

use super::covers::COVERS;
use super::four;
use super::kinds::Kind;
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
/// What creeps at a world's gate, `shares` its covers there, `lives` how far its world bears life, `winter` its coldest season there, °C; `told`: how much, whatever
/// its draw. None: nothing.
pub fn creeping(seed: u32, (shares, lives, winter): (&[f32; COVERS.len()], f64, f64), trees: &WorldTrees, told: Option<f64>) -> Option<Creep> {
    let (its, host) = climber(trees, Some(winter))?;
    let grows = shares.iter().zip(GROWS).map(|(s, g)| f64::from(s * g)).sum::<f64>() * lives;
    let much = told.unwrap_or_else(|| if grows > 0.3 { much_of(seed) * (0.5 + 0.5 * grows.min(1.0)) } else { 0.0 });
    (much > 0.0).then(|| Creep { its, season: Season::of(seed, &its, Some(host)), much })
}
/// Its patches over the ground of its woods; none where none of its trees' climbers creeps, or its world has none there.
pub fn patches(seed: u32, trees: Option<&WorldTrees>) -> Option<Patch> {
    climber(trees?, None).filter(|_| spread_of(seed) > 0.0).map(|(its, host)| Patch::of(seed, its, Season::of(seed, &its, Some(host))))
}
/// Into its world's block (world/rules/world.wgsl `creepers_`): how much of it lies there, whether it sheds its leaves (1) and is an ivy (2), the coldest season it bears; the coldest its
/// desert's column cacti do, the woolly ones hardier.
pub fn laid(w: &mut World_, seed: u32, trees: Option<&WorldTrees>) {
    let its = trees.and_then(|t| climber(t, None)).map(|c| c.0);
    let woolly = |w: &Whole| matches!(&w.build, Build::Ribbed { ribbed } if ribbed.form == ColumnForm::Woolly);
    let column = trees.map_or(0.0, |t| if t.wholes.iter().any(woolly) { 1.0 } else { 6.0 });
    w.creepers_ = four([its.map_or(0.0, |_| spread_of(seed) as f32), its.map_or(0.0, |c| if c.falls { 1.0 } else { 0.0 } + if c.form == Form::Ivy { 2.0 } else { 0.0 }), its.map_or(0.0, |c| least(&c) as f32), column]);
}
/// How big one is, least and how much more, m.
pub fn sized(kind: usize) -> Option<[f64; 2]> {
    (kind == KIND).then_some(SIZED)
}
/// The coldest season it has all its leaves in, °C (`Climber::bears`; whether they fall is told already: `climber`).
fn least(c: &Climber) -> f64 {
    c.bears(Habit::Cold)
}
/// Whether it grows under such a winter: a mild wood's ivy in no jungle, one that sheds its leaves for the cold where there is some.
fn lives(c: &Climber, winter: f64) -> bool {
    let most = if c.form != Form::Ivy { f64::INFINITY } else if c.falls { 9.0 } else { 16.0 };
    (least(c) - 1.0..=most).contains(&winter)
}
/// The climber of its woods that creeps as well, and the host that carries it: the one most of its trees do; at a place, of those that live through its `winter`.
fn climber(trees: &WorldTrees, winter: Option<f64>) -> Option<(Climber, &Whole)> {
    let share = |kind: Kind| trees.shares.iter().find(|s| s.0 == kind).map_or(0.0, |s| s.1);
    let mut met: Vec<(Climber, &Whole, f64)> = Vec::new();
    for ((kind, _), w) in trees.species.iter().zip(&trees.wholes) {
        let own = w.matter.climbers.into_iter().flat_map(|c| c.all.into_iter().flatten());
        // (On an evergreen host its leaves never fall: it is an evergreen's.)
        let own = own.map(|c| Climber { falls: c.sheds(w.habit), ..c });
        for c in own.filter(|c| matches!(c.form, Form::Ivy | Form::Shingles | Form::Twiner) && winter.is_none_or(|t| lives(c, t))) {
            match met.iter_mut().find(|m| m.0.form == c.form && m.0.falls == c.falls) {
                Some(m) => m.2 += share(*kind),
                None => met.push((c, w, share(*kind))),
            }
        }
    }
    met.into_iter().reduce(|a, b| if b.2 > a.2 { b } else { a }).map(|(c, w, _)| (c, w))
}

//! What is left on a world's ground (the plant maker's, docs/plant-maker-plan/19-what-is-left.md): old stumps of its own trees, their driftwood, the
//! mounds of those the wind tore up, its termites' mounds, made from its woods' commonest tree, its savanna's year, its earth and its turf
//! (`forms::flora::remains`). Its rules place them as they placed today's: nothing of its block tells of them.
pub use ::forms::flora::remains::Remains;
use ::forms::flora::herbs::Home;
use ::forms::flora::remains::{Form, Ground, Wood, earth_of, remains};
use ::forms::place::TreeWorld;
use rules::environment::normalized_gases;

use super::Whose;
use super::covers::{cell_areas, covers_of};
use super::grass::WorldGrass;
use super::herbs::turf_of;
use super::kinds::Kind;
use super::trees::{WorldTrees, place_of};
use crate::map::covers::QuickBiome as Q;
use crate::map::{GlobeMap, WET};

/// The things' kind each is, in their forms' order: today's own numbers, so that the rules place them as they did; the small mounds' own (world/rules/treePlaces.wgsl
/// `SMALL_NEST_`).
pub const fn kind_of(form: Form) -> usize {
    match form {
        Form::Stump => 9,
        Form::Drift => 28,
        Form::Uprooted => 32,
        Form::Nest => 23,
        Form::SmallNest => 58,
    }
}
/// How big one is, least and how much more, m, whose kind is none of today's.
pub fn sized(kind: usize) -> Option<[f64; 2]> {
    (kind == kind_of(Form::SmallNest)).then(|| Form::SmallNest.sized())
}
/// Trees whose stems are no wood that stands as a stump or drifts: palms, tree ferns, cacti, bamboos.
fn woody(kind: Kind) -> bool {
    !matches!(kind, Kind::Palm | Kind::TreeFern | Kind::ColumnCactus | Kind::Bamboo)
}
/// Whose wood it is: its woods' commonest tree.
pub fn wood_of(t: &WorldTrees) -> Option<Kind> {
    let share = |k: Kind| t.shares.iter().find(|s| s.0 == k).map_or(0.0, |s| s.1);
    t.species.iter().map(|s| s.0).filter(|k| woody(*k)).max_by(|a, b| share(*a).total_cmp(&share(*b)))
}
/// Wood fresh under its bark, before the years grey it.
const FRESH: [f64; 3] = [0.6, 0.5, 0.36];

/// What they are left on: its woods' commonest tree; its savanna's place, its cells' mean; its earth, by its warmest covers' year; its turf's green.
pub fn ground_of(map: &GlobeMap, world: &Whose, trees: Option<&WorldTrees>, green: Option<[f64; 3]>) -> Ground {
    let areas = cell_areas(map.size);
    let (mut sums, mut land) = ([0.0; 6], [0.0; 2]);
    for (c, q) in covers_of(map).iter().enumerate() {
        let Some(q) = *q else { continue };
        let (mean, rain) = (f64::from(map.cells[c * WET + 1]), f64::from(map.cells[c * WET + 2]));
        let w = f64::from(areas[c % areas.len()]);
        if matches!(q, Q::Woods | Q::Taiga | Q::Jungle | Q::EvergreenForest | Q::TemperateRainforest | Q::Savanna) {
            (land[0], land[1]) = (land[0] + w, land[1] + w * mean);
        }
        if q == Q::Savanna {
            let [swing, term, least] = [0, 1, 2].map(|k| f64::from(map.climate[c * 4 + k]));
            for (sum, v) in sums.iter_mut().zip([1.0, mean, swing, rain, term, least]) {
                *sum += w * v;
            }
        }
    }
    let savanna = (sums[0] > 0.0).then(|| {
        let [mean, swing, rain, term, least] = core::array::from_fn(|k| sums[k + 1] / sums[0]);
        place_of(mean, swing, rain, term, least, 0.8)
    });
    let wood = trees.and_then(|t| {
        let kind = wood_of(t)?;
        let (_, best) = t.species.iter().zip(&t.wholes).find(|(s, _)| s.0 == kind)?;
        let bark = &best.matter.bark;
        Some(Wood { thick: best.genes.foot, bark: bark.col, under: core::array::from_fn(|i| 0.7 * FRESH[i] + 0.3 * bark.under[i]) })
    });
    let warm = savanna.map_or(if land[0] > 0.0 { land[1] / land[0] } else { 10.0 }, |s| s.mean());
    let oxygen = normalized_gases(&world.env.atmosphere).o2 * world.env.atmosphere.pressure > 0.01;
    Ground { savanna, wood, earth: earth_of(warm, oxygen), green: green.unwrap_or([0.28, 0.36, 0.15]) }
}
/// What is left on a world, each with the things' kind it is: none where nothing grows.
pub fn of_map(map: &GlobeMap, world: &Whose, trees: Option<&WorldTrees>, grass: Option<&WorldGrass>) -> Vec<(usize, Remains)> {
    if map.kit.no_water > 0.5 || map.kit.no_plants > 0.5 {
        return Vec::new();
    }
    // (The moss on them is its woods' grass's green, else its meadows'.)
    let green = grass.and_then(|g| turf_of(Home::Woods, g).or_else(|| turf_of(Home::Meadow, g))).map(|t| t.green);
    let ground = ground_of(map, world, trees, green);
    remains(world.seed, &ground, &TreeWorld::of(world.env, world.system, world.body)).into_iter().map(|k| (kind_of(k.form), k)).collect()
}

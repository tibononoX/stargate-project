//! A world's bushes as its rules are told of them (the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md): which it grows, by the twelve sorts of
//! places its covers make (`forms::flora::shrubs::shrubs_in`, its forms as saved); their two rows a kind at the end of its block (`bushMany_`, `bushKinds_`,
//! world/rules/world.wgsl), which the rules place them by (world/rules/bushPlaces.wgsl); read back from the block by kind, so that the processor's things
//! are as big as the rules made them (`super::sown`).
pub use ::forms::flora::shrubs::Shrub;
use ::forms::flora::shrubs::{Grounds, HOMES, Home, MOST, shrubs_in};
use ::forms::place::TreeWorld;

use super::covers::{COVERS, Cover, beside, cell_areas, covers_of};
use super::trees::place_of;
use super::{Whose, four};
use crate::given::World_;
use crate::map::covers::QuickBiome as Q;
use crate::map::{GlobeMap, WET};

/// The things' kinds they are, in their order: today's six bushes' first, then two of the free ones.
pub const KINDS: [usize; MOST] = [0, 18, 22, 24, 34, 35, 56, 57];
/// Two rows a kind.
pub const ROWS: usize = 2 * MOST;

/// The covers a sort of place is: each cover one's at the most.
fn covers(home: Home) -> &'static [Cover] {
    match home {
        Home::Mild => &[Cover::Map(Q::Woods), Cover::Map(Q::Meadows), Cover::Map(Q::EvergreenForest), Cover::Map(Q::TemperateRainforest), Cover::OldLava],
        Home::Cold => &[Cover::Map(Q::Taiga), Cover::Map(Q::Tundra)],
        Home::Wet => &[Cover::Marsh, Cover::SwampForest, Cover::Bog],
        Home::Savanna => &[Cover::Map(Q::Savanna)],
        Home::Desert => &[Cover::Map(Q::Desert)],
        Home::DrySummer => &[Cover::Map(Q::Mediterranean)],
        Home::Heath => &[Cover::Map(Q::HeathAndMoor)],
        Home::Jungle => &[Cover::Map(Q::Jungle)],
        Home::Steppe => &[Cover::Map(Q::Steppe)],
        Home::ColdDesert => &[Cover::Map(Q::ColdDesert)],
        Home::Ribbon => &[Cover::GreenRibbon],
        Home::Moor => &[Cover::Map(Q::TussockMoor)],
    }
}
/// How much of the cells beside it a cover too narrow for the map's cells takes (~).
const NARROW: f64 = 0.06;

/// How much of a cell of the map's is a sort of place: all of it, or what a narrow cover beside it takes.
fn share(home: Home, q: Q) -> f64 {
    let whole = |c: &Cover| match c {
        Cover::Map(own) if *own == q => 1.0,
        Cover::Map(_) | Cover::OldLava => 0.0,
        narrow if beside(*narrow).contains(&q) => NARROW,
        _ => 0.0,
    };
    covers(home).iter().map(whole).fold(0.0, f64::max)
}
/// Where a world's bushes may grow: each sort of place it has, its cells' mean by how much land they are; how much that is.
pub fn grounds_of(map: &GlobeMap, on: &[Option<Q>]) -> Grounds {
    if map.kit.no_water > 0.5 || map.kit.no_plants > 0.5 {
        return Grounds::default();
    }
    let areas = cell_areas(map.size);
    let mut sums = [[0.0; 6]; HOMES.len()];
    for (c, q) in on.iter().enumerate() {
        let Some(q) = *q else { continue };
        let (mean, rain) = (f64::from(map.cells[c * WET + 1]), f64::from(map.cells[c * WET + 2]));
        let (swing, term, least) = (f64::from(map.climate[c * 4]), f64::from(map.climate[c * 4 + 1]), f64::from(map.climate[c * 4 + 2]));
        for (sum, home) in sums.iter_mut().zip(HOMES) {
            let w = share(home, q) * f64::from(areas[c % areas.len()]);
            for (s, v) in sum.iter_mut().zip([1.0, mean, swing, rain, term, least]) {
                *s += w * v;
            }
        }
    }
    sums.map(|s| {
        (s[0] > 0.0).then(|| {
            let [mean, swing, rain, term, least] = core::array::from_fn(|k| s[k + 1] / s[0]);
            (place_of(mean, swing, rain, term, least, 0.6), s[0])
        })
    })
}
/// A world's own bushes (none where nothing grows), which its block tells of by `laid`.
pub fn of_map(map: &GlobeMap, world: &Whose) -> Vec<Shrub> {
    bushes_of(map, &covers_of(map), world)
}
/// The same, its cells' covers known: in the order of its rows.
pub fn bushes_of(map: &GlobeMap, on: &[Option<Q>], world: &Whose) -> Vec<Shrub> {
    shrubs_in(world.seed, &grounds_of(map, on), &TreeWorld::of(world.env, world.system, world.body), &world.saved.shrubs)
}

/// Whether a kind grows on a cover.
pub fn grows_on(k: &Shrub, cover: Cover) -> bool {
    HOMES.iter().enumerate().any(|(i, h)| k.homes >> i & 1 == 1 && covers(*h).contains(&cover))
}
/// A block told of a world's bushes: how many kinds; two rows each: its size's least, m, how much more at its most, the covers it grows on (a bit each,
/// the first sixteen, the rest); how thick it stands there, how much of that under trees, the room it takes round it times its size (0: a low one), how much of it
/// stands in thickets.
pub fn laid(w: &mut World_, kinds: &[Shrub]) {
    let mut rows = [[0f32; 4]; ROWS];
    for (i, k) in kinds.iter().take(MOST).enumerate() {
        let bits = COVERS.iter().enumerate().filter(|(_, c)| grows_on(k, **c)).fold(0u32, |b, (c, _)| b | 1 << c);
        rows[2 * i] = [k.sized[0] as f32, k.sized[1] as f32, (bits & 0xffff) as f32, (bits >> 16) as f32];
        rows[2 * i + 1] = [k.ranges.stands as f32, k.ranges.shade as f32, k.ranges.room.unwrap_or(0.0) as f32, if k.low() { 0.0 } else { k.gathers() as f32 }];
    }
    (w.bushMany_, w.bushKinds_) = (kinds.len().min(MOST) as f32, rows.map(four));
}
/// The row of a kind that is one of a world's own bushes.
fn row(block: &World_, kind: usize) -> Option<usize> {
    KINDS.iter().position(|k| *k == kind).filter(|i| (*i as f32) < block.bushMany_)
}
/// How big one is, m: its least, how much more at its most; none where the kind is none of its.
pub fn sized(block: &World_, kind: usize) -> Option<[f64; 2]> {
    let r = block.bushKinds_[2 * row(block, kind)?];
    Some([f64::from(r.x), f64::from(r.y)])
}
/// The least size of one that stands in thickets, m (world/rules/bushPlaces.wgsl `bushGathers_`); none where the kind is none of its, or stands alone.
pub fn gathers(block: &World_, kind: usize) -> Option<f64> {
    let i = 2 * row(block, kind)?;
    (block.bushKinds_[i + 1].w > 0.0).then(|| f64::from(block.bushKinds_[i].x))
}
/// The room it takes round it, times its size (0: a low one); none where the kind is none of its.
pub fn room(block: &World_, kind: usize) -> Option<f64> {
    Some(f64::from(block.bushKinds_[2 * row(block, kind)? + 1].z))
}

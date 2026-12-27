//! A world's small plants as its rules are told of them (the plant maker's slice 7, docs/plant-maker-plan/10-small-plants.md): which it grows, by the nine
//! sorts of places its covers make (`forms::flora::herbs::herbs`); at the end of its block (`herbMany_`, `herbKinds_`, `herbHere_`,
//! world/rules/world.wgsl), two rows a kind, and which kind takes each part on each cover, which the rules place them by (world/rules/herbPlaces.wgsl);
//! read back from the block by kind, so that the processor's things are as big as the rules made them (`super::sown`).
pub use ::forms::flora::herbs::Herb;
use ::forms::flora::herbs::{Ground, Grounds, HOMES, Home, Law, MOST, Turf, herbs_in};
use ::forms::place::TreeWorld;

use super::covers::{COVERS, Cover, beside, cell_areas, covers_of};
use super::grass::WorldGrass;
use super::trees::place_of;
use super::{Whose, four};
use crate::given::World_;
use crate::map::covers::QuickBiome as Q;
use crate::map::{GlobeMap, WET};

/// The things' kinds they are, today's 22 small plants': the parts too, each by the kind of today's that had it (`Home::needs`). A part's first kind
/// has its number, another one that of a part the world has no kind for.
pub const KINDS: [usize; MOST] = [10, 13, 14, 15, 16, 19, 20, 21, 25, 26, 27, 29, 30, 31, 33, 36, 37, 38, 39, 40, 41, 42];
/// Two rows a kind; a number for each part on each cover, four to a row.
pub const ROWS: usize = 2 * MOST;
pub const HERE: usize = 32 * MOST / 4;

/// The covers a sort of place is. (A wet one is two: what stands in its water, and the ground beside it.)
fn covers(home: Home) -> &'static [Cover] {
    match home {
        Home::Woods => &[Cover::Map(Q::Taiga), Cover::Map(Q::Woods), Cover::Map(Q::EvergreenForest), Cover::Map(Q::TemperateRainforest), Cover::OldLava],
        Home::Meadow => &[Cover::Map(Q::Meadows), Cover::Map(Q::HeathAndMoor), Cover::Marsh, Cover::SaltMarsh, Cover::GreenRibbon],
        Home::Dry => &[Cover::Map(Q::Steppe), Cover::Map(Q::Savanna), Cover::Map(Q::Mediterranean)],
        Home::Cold => &[Cover::Map(Q::Tundra), Cover::Map(Q::TussockMoor), Cover::Map(Q::PolarDesert), Cover::Map(Q::BareRock), Cover::Bog],
        Home::Desert => &[Cover::Map(Q::Desert), Cover::Map(Q::ColdDesert), Cover::Map(Q::Beach)],
        Home::Jungle => &[Cover::Map(Q::Jungle)],
        Home::Wet => &[Cover::Marsh, Cover::SwampForest, Cover::Bog, Cover::GreenRibbon],
        Home::Salt => &[Cover::SaltMarsh, Cover::Map(Q::DriedSeaBed)],
        Home::Mangrove => &[Cover::Mangrove],
    }
}
/// How much of the cells beside it a cover too narrow for the map's cells takes (~); one that may lie by any (a salt marsh, a salt flat's rim).
const NARROW: f64 = 0.06;
const ANYWHERE: f64 = 0.004;

/// How much of a cell of the map's is a sort of place: all of it, or what a narrow cover beside it takes.
fn share(home: Home, q: Q) -> f64 {
    let whole = |c: &Cover| match c {
        Cover::Map(own) if *own == q => 1.0,
        Cover::Map(_) | Cover::OldLava => 0.0,
        Cover::SaltMarsh if home == Home::Salt => ANYWHERE,
        narrow if beside(*narrow).contains(&q) => NARROW,
        _ => 0.0,
    };
    covers(home).iter().map(whole).fold(0.0, f64::max)
}
/// The grass of a sort of place: what grows the most on the first of its covers that has some.
pub(crate) fn turf_of(home: Home, grass: &WorldGrass) -> Option<Turf> {
    let number = |c: &Cover| COVERS.iter().position(|o| o == c);
    let kind = covers(home).iter().filter_map(number).find_map(|c| grass.slots[c][0].as_ref().map(|s| s.kind).or(grass.shade[c]))?;
    let k = &grass.kinds[kind];
    Some(Turf { tall: k.tall, green: k.green, straw: k.straw })
}
/// Where a world's small plants may grow: each sort of place it has, its cells' mean by how much land they are; its grass there.
pub fn grounds_of(map: &GlobeMap, on: &[Option<Q>], grass: Option<&WorldGrass>) -> Grounds {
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
    core::array::from_fn(|i| {
        let s = sums[i];
        (s[0] > 0.0).then(|| {
            let [mean, swing, rain, term, least] = core::array::from_fn(|k| s[k + 1] / s[0]);
            Ground { place: place_of(mean, swing, rain, term, least, 0.6), area: s[0], turf: grass.and_then(|g| turf_of(HOMES[i], g)) }
        })
    })
}
/// A world's own small plants, each with the things' kind it is (none where nothing grows), which its block tells of by `laid`.
pub fn of_map(map: &GlobeMap, world: &Whose) -> Vec<(usize, Herb)> {
    let on = covers_of(map);
    herbs_of(map, &on, world, super::grass::grass_for(map, &on, world).as_ref())
}
/// The same, its cells' covers and its grass known.
pub fn herbs_of(map: &GlobeMap, on: &[Option<Q>], world: &Whose, grass: Option<&WorldGrass>) -> Vec<(usize, Herb)> {
    let all = herbs_in(world.seed, &grounds_of(map, on, grass), &TreeWorld::of(world.env, world.system, world.body), &world.saved.herbs);
    let first = |i: usize| all[..i].iter().all(|o: &Herb| o.part != all[i].part);
    let mut free = KINDS.into_iter().filter(|k| all.iter().all(|o| usize::from(o.part) != *k)).collect::<Vec<_>>().into_iter();
    let numbers: Vec<usize> = (0..all.len()).filter_map(|i| if first(i) { Some(usize::from(all[i].part)) } else { free.next() }).collect();
    numbers.into_iter().zip(all).collect()
}

/// Which of a world's kinds takes a part on a cover.
pub fn at(kinds: &[(usize, Herb)], cover: Cover, part: u8) -> Option<usize> {
    let takes = |k: &Herb| k.takes.iter().any(|(home, p)| *p == part && covers(HOMES[*home]).contains(&cover));
    // (By its water the wet ground's own first.)
    let wet = |k: &Herb| k.takes.iter().any(|(home, p)| *p == part && HOMES[*home] == Home::Wet);
    let mut there = kinds.iter().filter(|(_, k)| takes(k));
    let first = there.clone().find(|(_, k)| wet(k));
    first.or_else(|| there.next()).map(|k| k.0)
}
/// A block told of a world's small plants: how many kinds; by its number's place in `KINDS`, two rows each: its size's least, m, how much more at its
/// most, the room it takes round it times its size (0: a small one), how thick it stands; its law (`Law`). Then for each cover each part's kind, 0 none.
pub fn laid(w: &mut World_, kinds: &[(usize, Herb)]) {
    let mut rows = [[0f32; 4]; ROWS];
    for (kind, k) in kinds {
        let Some(i) = KINDS.iter().position(|n| n == kind) else { continue };
        rows[2 * i] = [k.sized[0] as f32, k.sized[1] as f32, k.ranges.room.unwrap_or(0.0) as f32, k.ranges.stands as f32];
        rows[2 * i + 1] = [f32::from(k.ranges.law as u8), 0.0, 0.0, 0.0];
    }
    let mut here = [[0f32; 4]; HERE];
    for (c, cover) in COVERS.into_iter().enumerate() {
        for (p, part) in KINDS.into_iter().enumerate() {
            let i = c * MOST + p;
            here[i / 4][i % 4] = at(kinds, cover, part as u8).map_or(0.0, |k| k as f32);
        }
    }
    (w.herbMany_, w.herbKinds_, w.herbHere_) = (kinds.len() as f32, rows.map(four), here.map(four));
}
/// The row of a kind that is one of a world's own small plants.
fn row(block: &World_, kind: usize) -> Option<usize> {
    KINDS.iter().position(|k| *k == kind).filter(|i| block.herbKinds_[2 * i].y > 0.0)
}
/// Whether a kind is one of its small plants (none of today's is left where a world has its own).
pub fn which(block: &World_, kind: usize) -> bool {
    row(block, kind).is_some()
}
/// How big one is, m: its least, how much more at its most; none where the kind is none of its.
pub fn sized(block: &World_, kind: usize) -> Option<[f64; 2]> {
    let r = block.herbKinds_[2 * row(block, kind)?];
    Some([f64::from(r.x), f64::from(r.y)])
}
/// The room it takes round it, times its size (0: a small one); none where the kind is none of its.
pub fn room(block: &World_, kind: usize) -> Option<f64> {
    Some(f64::from(block.herbKinds_[2 * row(block, kind)?].z))
}
/// (The laws' numbers, as the rules read them: herbPlaces.wgsl `herbKept_`.)
const _: () = assert!(Law::Creeps as u8 == 1 && Law::Dry as u8 == 2 && Law::Deep as u8 == 3 && Law::Bracken as u8 == 4 && Law::Floor as u8 == 5);

//! A world's mushrooms as its rules are told of them (the plant maker's slice 4, docs/plant-maker-plan/05-mushrooms.md): which it grows, by the places its
//! woods and its meadows lie in (`forms::flora::fungi::mushrooms`); their two rows a kind at the end of its block (`fungiMany_`, `fungiKinds_`,
//! world/rules/world.wgsl), which the rules place them by (world/rules/treePlaces.wgsl `fungusOf`, `fungusKept`, `ringed_`); read back from the block by
//! kind, so that the processor's things are as big as the rules made them (`super::sown`).
pub use ::forms::flora::fungi::Mushroom;
use ::forms::flora::fungi::{Form, Grounds, Home, MOST, mushrooms_in};
use ::forms::place::{TreePlace, TreeWorld, within};

use super::covers::{COVERS, Cover, cell_areas, covers_of};
use super::trees::place_of;
use super::{Whose, four};
use crate::given::World_;
use crate::map::climate::edge_of;
use crate::map::covers::QuickBiome as Q;
use crate::map::{GlobeMap, WET};

/// The things' kinds they are, in their order: the first takes today's mushroom's, the rest follow the low cacti's (`super::trees::LOW_AT`).
pub const KINDS: [usize; MOST] = [17, 47, 48, 49];
/// Two rows a kind.
pub const ROWS: usize = 2 * MOST;
/// A meadow too dry has none: its rain over its dry edge (the rules' `fungusKept`, the same).
const MOIST: f64 = 0.7;

/// The covers a form grows on, of its home.
fn covers(form: Form, home: Home) -> &'static [Cover] {
    const COOL: &[Cover] = &[Cover::Map(Q::Taiga), Cover::Map(Q::Woods), Cover::Map(Q::TemperateRainforest)];
    const ALL: &[Cover] = &[Cover::Map(Q::Taiga), Cover::Map(Q::Woods), Cover::Map(Q::Jungle), Cover::Map(Q::EvergreenForest), Cover::Map(Q::TemperateRainforest)];
    const GRASS: &[Cover] = &[Cover::Map(Q::Meadows), Cover::Map(Q::Steppe), Cover::Map(Q::Savanna), Cover::Map(Q::Mediterranean), Cover::GreenRibbon];
    match (home, form) {
        (Home::Meadows, _) => GRASS,
        (Home::Woods, Form::Agaric) => COOL,
        (Home::Woods, _) => ALL,
    }
}
/// How many of its home's cells each form takes against the others there: the small tufts more than the big ones.
fn weight(form: Form) -> f64 {
    match form {
        Form::WoodTuft => 0.4,
        Form::Funnel => 0.3,
        Form::Bolete => 0.2,
        _ => 0.3,
    }
}
/// How many of the squares a ring may stand in have one of its (docs/plant-maker-plan/05: rings, in meadows the most).
fn rings(form: Form) -> f64 {
    match form {
        Form::Parasol | Form::Puffball => 0.4,
        Form::Funnel | Form::Agaric => 0.2,
        Form::Bolete | Form::InkCap | Form::WoodTuft => 0.0,
    }
}

/// Where a world's mushrooms may grow: its woods' place and its moist meadows', each its cells' mean by how much land they are; how much of its woods'
/// trees keep needles.
pub fn grounds_of(map: &GlobeMap, on: &[Option<Q>]) -> Grounds {
    if map.kit.no_water > 0.5 || map.kit.no_plants > 0.5 {
        return Grounds::default();
    }
    let areas = cell_areas(map.size);
    let mut sums = [[0.0; 6]; 2];
    let mut needles = 0.0;
    for (c, q) in on.iter().enumerate() {
        let Some(q) = *q else { continue };
        let cover = Cover::Map(q);
        let (mean, rain) = (f64::from(map.cells[c * WET + 1]), f64::from(map.cells[c * WET + 2]));
        let (swing, term, least) = (f64::from(map.climate[c * 4]), f64::from(map.climate[c * 4 + 1]), f64::from(map.climate[c * 4 + 2]));
        let k = if covers(Form::Bolete, Home::Woods).contains(&cover) {
            0
        } else if covers(Form::Parasol, Home::Meadows).contains(&cover) && rain > MOIST * edge_of(mean, term) {
            1
        } else {
            continue;
        };
        let w = f64::from(areas[c % areas.len()]);
        for (sum, v) in sums[k].iter_mut().zip([1.0, mean, swing, rain, term, least]) {
            *sum += w * v;
        }
        if k == 0 {
            needles += w * match q {
                Q::Taiga => 0.9,
                Q::Woods => within((9.0 - mean) / 12.0, 0.04, 0.96),
                _ => 0.0,
            };
        }
    }
    let place = |s: [f64; 6], open: f64| -> Option<TreePlace> {
        (s[0] > 0.0).then(|| {
            let [mean, swing, rain, term, least] = core::array::from_fn(|k| s[k + 1] / s[0]);
            place_of(mean, swing, rain, term, least, open)
        })
    };
    Grounds { woods: place(sums[0], 0.25), needles: if sums[0][0] > 0.0 { needles / sums[0][0] } else { 0.0 }, meadows: place(sums[1], 0.9) }
}
/// A world's own mushrooms (none where neither woods nor moist meadows are), which its block tells of by `laid`.
pub fn of_map(map: &GlobeMap, world: &Whose) -> Vec<Mushroom> {
    fungi_of(map, &covers_of(map), world)
}
/// The same, its cells' covers known: in the order of its rows.
pub fn fungi_of(map: &GlobeMap, on: &[Option<Q>], world: &Whose) -> Vec<Mushroom> {
    mushrooms_in(world.seed, &grounds_of(map, on), &TreeWorld::of(world.env, world.system, world.body), &world.saved.fungi)
}

/// Which covers a kind grows on: a bit each by its number, sixteen to a number.
fn mask(k: &Mushroom) -> [f32; 2] {
    let on = covers(k.form, k.home);
    let bits = COVERS.iter().enumerate().filter(|(_, c)| on.contains(c)).fold(0u32, |b, (i, _)| b | 1 << i);
    [(bits & 0xffff) as f32, (bits >> 16) as f32]
}
/// A block told of a world's mushrooms: how many kinds; two rows each: its size's least, m, how much more at its most, the covers it grows on (a bit each,
/// the first sixteen, the rest); how many of the cells there it takes against the others, 1 in woods or 0 in meadows, how many squares have a ring of it.
pub fn laid(w: &mut World_, kinds: &[Mushroom]) {
    let mut rows = [[0f32; 4]; ROWS];
    for (i, k) in kinds.iter().take(MOST).enumerate() {
        let [low, high] = mask(k);
        rows[2 * i] = [k.sized[0] as f32, k.sized[1] as f32, low, high];
        rows[2 * i + 1] = [weight(k.form) as f32, f32::from(u8::from(k.home == Home::Woods)), rings(k.form) as f32, 0.0];
    }
    (w.fungiMany_, w.fungiKinds_) = (kinds.len().min(MOST) as f32, rows.map(four));
}
/// How big a thing of a world's own mushrooms is, m: its least, how much more at its most; none where the kind is none of its.
pub fn sized(block: &World_, kind: usize) -> Option<[f64; 2]> {
    let i = KINDS.iter().position(|k| *k == kind).filter(|i| (*i as f32) < block.fungiMany_)?;
    let row = block.fungiKinds_[2 * i];
    Some([f64::from(row.x), f64::from(row.y)])
}

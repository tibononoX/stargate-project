//! A world's grounds as stones came to them (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md, "How it came where it lies"): the ways it has,
//! each with the covers it lies on, their year on the mean and how much of its land they are, from its map; its bedrock and what else its crust makes.
use ::forms::rocks::kinds::{Grounds, Place, Way};
use rules::environment::{Rock, normalized_gases, rock_of};
use rules::geology::{has_water, rock_possible};
use rules::system::planet_body;

use super::Whose;
use super::covers::{COVERS, Cover, cell_areas};
use crate::map::climate::edge_of;
use crate::map::covers::QuickBiome as Q;
use crate::map::{GlobeMap, WET};

/// Every rock a crust may make.
const ROCKS: [Rock; 6] = [Rock::Granite, Rock::Basalt, Rock::Sandstone, Rock::Limestone, Rock::Slate, Rock::Quartz];

/// The covers with soil under them, in cool and mild climates; in hot ones; those without.
const SOIL: &[Cover] = &[
    Cover::Map(Q::Taiga),
    Cover::Map(Q::Woods),
    Cover::Map(Q::Meadows),
    Cover::Map(Q::Steppe),
    Cover::Map(Q::EvergreenForest),
    Cover::Map(Q::Mediterranean),
    Cover::Map(Q::HeathAndMoor),
    Cover::Map(Q::TemperateRainforest),
    Cover::Map(Q::TussockMoor),
];
const HOT: &[Cover] = &[Cover::Map(Q::Savanna), Cover::Map(Q::Jungle)];
const BARE: &[Cover] = &[Cover::Map(Q::Badlands), Cover::Map(Q::BareRock), Cover::Map(Q::HighGround)];
const DRY: &[Cover] = &[Cover::Map(Q::Desert), Cover::Map(Q::ColdDesert), Cover::Map(Q::PolarDesert), Cover::Map(Q::DriedSeaBed)];
const FROZEN: &[Cover] = &[Cover::Map(Q::Tundra), Cover::Map(Q::FrostBrokenStone), Cover::Map(Q::PolarDesert), Cover::Map(Q::HighGround)];
const ICED: &[Cover] = &[Cover::Map(Q::Tundra), Cover::Map(Q::Taiga), Cover::Map(Q::HeathAndMoor), Cover::Map(Q::TussockMoor), Cover::Map(Q::Meadows), Cover::Map(Q::Woods)];
/// An erratic's ground was under ice when the world was colder: its year's mean at most, °C.
const ICED_UNDER: f64 = 8.0;
/// Below so much air (of the Earth's) no wind polishes a stone, and craters' old stones lie instead.
const WINDLESS: f64 = 0.003;
/// How much oxygen (of the Earth's whole air) reddens rock.
const REDDENS: f64 = 0.01;

/// A way of a world's grounds: which covers it lies on.
pub struct Laid {
    pub grounds: Grounds,
    pub on: Vec<u32>,
}
fn mask(on: impl Iterator<Item = Cover>) -> u32 {
    on.fold(0, |b, c| b | COVERS.iter().position(|o| *o == c).map_or(0, |i| 1 << i))
}
/// What a world's stones are made from, its cells' covers known.
pub fn grounds_of(map: &GlobeMap, on: &[Option<Q>], world: &Whose) -> Laid {
    // (Each cover's year on the mean, by how much land it is.)
    let areas = cell_areas(map.size);
    let mut sums = [[0f64; 4]; COVERS.len()];
    for (c, q) in on.iter().enumerate() {
        let Some(k) = q.and_then(|q| COVERS.iter().position(|o| *o == Cover::Map(q))) else { continue };
        let (mean, rain) = (f64::from(map.cells[c * WET + 1]), f64::from(map.cells[c * WET + 2]));
        let edge = edge_of(mean, f64::from(map.climate[c * 4 + 1]));
        let w = f64::from(areas[c % areas.len()]);
        for (sum, v) in sums[k].iter_mut().zip([1.0, mean, f64::from(map.climate[c * 4]), rain / edge]) {
            *sum += w * v;
        }
    }
    let land: f64 = sums.iter().map(|s| s[0]).sum();
    let place = |bits: u32| -> Option<Place> {
        let s = (0..COVERS.len()).filter(|k| bits >> k & 1 == 1).fold([0.0; 4], |a, k| core::array::from_fn(|i| a[i] + sums[k][i]));
        (s[0] > 0.0).then(|| Place { mean: s[1] / s[0], half: s[2] / s[0], wets: s[3] / s[0], share: s[0] / land })
    };
    let mean = |c: &Cover| COVERS.iter().position(|o| o == c).filter(|k| sums[*k][0] > 0.0).map_or(99.0, |k| sums[k][1] / sums[k][0]);
    let (env, wet) = (world.env, map.kit.no_water < 0.5 && has_water(world.env));
    let air = env.atmosphere.pressure;
    let all = mask(COVERS.into_iter().filter(|c| *c != Cover::Map(Q::Ice) && *c != Cover::Map(Q::SandSea)));
    let of = |covers: &[&[Cover]]| mask(covers.iter().flat_map(|c| c.iter()).copied());
    let mut ways: Vec<(Way, u32, Option<Place>)> = Vec::new();
    let mut way = |w: Way, bits: u32| ways.push((w, bits, place(bits)));
    if air < WINDLESS {
        way(Way::InPlace, of(&[BARE, DRY, SOIL, HOT]));
        way(Way::OldCrater, all);
    } else {
        way(Way::Field, of(&[SOIL]));
        way(Way::Field, of(&[HOT]));
        way(Way::Field, of(&[BARE]));
        way(Way::InPlace, of(&[SOIL, HOT]) | mask([Cover::Map(Q::Tundra)].into_iter()));
        way(Way::InPlace, of(&[BARE, DRY]));
        way(Way::Wind, of(&[DRY]));
    }
    if wet {
        way(Way::Frost, of(&[FROZEN]));
        way(Way::Ice, mask(ICED.iter().copied().filter(|c| mean(c) < ICED_UNDER)));
    }
    way(Way::Fallen, all);
    if map.craters.rate > 0.0 && map.craters.old > 0.0 {
        way(Way::Crater, all);
    }
    // (Those narrower than its map's cells: by its land's year.)
    let anywhere = place(all);
    if wet {
        ways.push((Way::River, all, anywhere.map(|p| Place { share: 0.02, ..p })));
        ways.push((Way::Shore, mask([Cover::Map(Q::Beach)].into_iter()), anywhere.map(|p| Place { share: 0.02, ..p })));
    }
    let lava = place(mask([Cover::Map(Q::LavaPlain)].into_iter()));
    if lava.is_some() || !map.fires.is_empty() {
        let bits = mask([Cover::Map(Q::LavaPlain), Cover::FreshLava, Cover::OldLava].into_iter());
        ways.push((Way::Lava, bits, lava.or(anywhere.map(|p| Place { share: 0.01, ..p }))));
    }
    // (What stands on its ice, and what broke off it (docs/rust-plan/20, part 15, I5): cut by the sun where there is no air. A glacier's tongue may be narrower
    // than its map's cells: where its land is cold enough for one.)
    let iced = mask([Cover::Map(Q::Ice)].into_iter());
    let tongues = anywhere.filter(|_| wet && FROZEN.iter().any(|c| mean(c) < 0.0)).map(|p| Place { mean: -8.0, share: 0.01, ..p });
    if let Some(p) = place(iced).or(tongues) {
        for w in [if air < WINDLESS { Way::Blade } else { Way::Tower }, Way::Block] {
            ways.push((w, iced, Some(Place { wets: if air < WINDLESS { 0.0 } else { p.wets.max(0.05) }, ..p })));
        }
    }
    // (What is left standing of a wall of rock (docs/rust-plan/27-caves.md, C10): sandstone's where little grows; limestone's anywhere, for water ate it.)
    let rock = rock_of(env, world.seed);
    let walls = match rock {
        Rock::Sandstone => of(&[BARE, DRY]),
        Rock::Limestone => of(&[BARE, DRY, SOIL, HOT]),
        _ => 0,
    };
    if let Some(p) = place(walls).filter(|_| air >= WINDLESS) {
        ways.extend([Way::Arch, Way::Shelter].map(|w| (w, walls, Some(Place { share: 0.02, ..p }))));
    }
    // (Frost splits rock where its year sits long enough between -3 and -8 degrees.)
    let there: Vec<(Way, u32, Place)> = ways.into_iter().filter_map(|(w, b, p)| p.map(|p| (w, b, p))).filter(|(w, _, p)| *w != Way::Frost || p.splitting() > 0.02).collect();
    let regime = planet_body(env, world.seed).regime;
    let grounds = Grounds {
        rock,
        makes: ROCKS.into_iter().filter(|r| rock_possible(*r, regime, wet, air, env.biome)).collect(),
        oxygen: normalized_gases(&env.atmosphere).o2 * air > REDDENS,
        ways: there.iter().map(|(w, _, p)| (*w, *p)).collect(),
    };
    Laid { grounds, on: there.iter().map(|w| w.1).collect() }
}

use base::sums::round;
use rules::environment::Environment;
use rules::system::{PlanetBody, StarSystem};
use serde::Serialize;

use super::covers::{Cover, cell_areas, covers_of, off_maps};
use super::kinds::{KINDS, Kind, Spot, cool_cloud, jungles};
use super::own_forms::CLOUDED;
use crate::map::GlobeMap;
use crate::map::climate::edge_of;
use crate::map::covers::QuickBiome as Q;
use ::forms::climbers::{Host, climbers_in};
use ::forms::flora::cacti::LowCactus;

use crate::saved::Saved;
use ::forms::place::{Mark, TreePlace, TreeWorld, within};
use ::forms::species::{Guise, Sort, Species, Want, Whole, seed_in, unlike, whole_of};

/// How one is picked among some drawn: the one that bears the most shade, that comes first on open ground, that is the most unlike those taken; or the first drawn.
#[derive(Clone, Copy, PartialEq)]
enum Most {
    Shade,
    First,
    Unlike,
    Any,
}
/// What each place asks of the species that fills it, a wood's main trees first.
const ASKS: [(Kind, Want, Most); 30] = {
    const BROAD: Want = Want::a(Sort::Broad);
    const SPREAD: Want = Want { flat: Some(false), ..BROAD };
    const PLAIN: Want = Want { column: Some(false), ..SPREAD };
    [
        (Kind::Beech, BROAD, Most::Shade),
        (Kind::Oak, BROAD, Most::Unlike),
        (Kind::Birch, BROAD, Most::First),
        (Kind::Spruce, Want::a(Sort::Spire), Most::Any),
        (Kind::Larch, Want::a(Sort::Larch), Most::Any),
        (Kind::Pine, Want::a(Sort::Pine), Most::Any),
        // (A third as high, where the woods end at their cold limit.)
        (Kind::DwarfPine, Want { tall: 0.3, ..Want::a(Sort::Pine) }, Most::Any),
        (Kind::Blossom, Want { tall: 0.42, ..PLAIN }, Most::Any),
        (Kind::Acacia, Want { flat: Some(true), bottle: Some(false), ..BROAD }, Most::Any),
        (Kind::BushTree, Want { tall: 0.55, bottle: Some(false), ..SPREAD }, Most::Unlike),
        (Kind::Baobab, Want { bottle: Some(true), ..BROAD }, Most::Any),
        (Kind::CanopyTree, SPREAD, Most::Shade),
        (Kind::Giant, Want { giant: true, ..PLAIN }, Most::Any),
        (Kind::Palm, Want::a(Sort::Palm), Most::Any),
        (Kind::TreeFern, Want::a(Sort::Fern), Most::Any),
        (Kind::MossyTree, Want { tall: 0.55, mossy: true, ..PLAIN }, Most::Any),
        (Kind::GiantRosette, Want { tall: 0.7, ..Want::a(Sort::Forked) }, Most::Any),
        (Kind::Laurel, Want { keeps: true, ..SPREAD }, Most::Any),
        (Kind::Gum, Want { keeps: true, ..SPREAD }, Most::Unlike),
        (Kind::Olive, Want { tall: 0.6, keeps: true, ..SPREAD }, Most::Any),
        (Kind::StonePine, Want::a(Sort::Pine), Most::Any),
        (Kind::Cypress, Want::a(Sort::Cypress), Most::Any),
        (Kind::GiantFir, Want { tall: 1.5, ..Want::a(Sort::Spire) }, Most::Any),
        (Kind::MossMaple, Want { mossy: true, ..PLAIN }, Most::Any),
        (Kind::Willow, Want { weeps: Some(true), ..PLAIN }, Most::Any),
        (Kind::Poplar, Want { column: Some(true), ..BROAD }, Most::Any),
        (Kind::SwampCypress, Want { planks: Some(true), ..Want::a(Sort::Larch) }, Most::Any),
        (Kind::Mangrove, Want { tall: 0.5, stilts: Some(true), keeps: true, ..PLAIN }, Most::Any),
        // (The desert's column, ribbed, the plant maker's (docs/plant-maker-plan/04): grown only on a world with the cactus form, `RIBBED_ON`.)
        (Kind::ColumnCactus, Want::a(Sort::Ribbed), Most::Any),
        // (The monsoon forest's bamboo, or the cloud forest's, one of five forms, the plant maker's (docs/plant-maker-plan/03): its culms its own maker's.)
        (Kind::Bamboo, Want::a(Sort::Culms), Most::Any),
    ]
};
/// How many are drawn where one is picked, and how many more for those that won't do.
const AMONG: usize = 6;
const SPARE: usize = 3;
/// A kind that is less of a world's trees may be red all year.
const RARE: f64 = 0.01;
/// The most species a world has.
const MOST: usize = 20;
/// One no species fills where its world has no cactus form, the column cactus: how far it reaches, how thick it is, m.
const BY_HAND: [(Kind, f32, f32); 1] = [(Kind::ColumnCactus, 0.9, 0.3)];
/// Grown only on a world with this form (`own_forms`): the column cactus, its ribbed maker's; elsewhere left to `BY_HAND`, as it was, or half the
/// worlds would grow it for nothing (seven ages, some 76 ms each).
const RIBBED_ON: (Kind, i32) = (Kind::ColumnCactus, super::own_forms::CACTUS);
/// Those of the pool never folded into another (`fewer`), nor counted among its species: theirs is a maker apart.
const APART: [Kind; 2] = [Kind::ColumnCactus, Kind::Bamboo];

/// One kind's place in a world: how much of its trees it is, where it grows on the whole.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Role {
    pub share: f64,
    pub place: TreePlace,
}

/// What its places add up to: their weight, then each by it.
#[derive(Clone, Copy, Default)]
struct Sum([f64; 7]);

/// Every so many of the map's cells asked which kinds its rule grows there, and in the covers beside it that are on no map. In the order they are met.
pub fn roles_of(map: &GlobeMap, forms: i32) -> Vec<(Kind, Role)> {
    let covers = covers_of(map);
    roles_by(map, forms_on(map, forms, &covers), &covers)
}
/// How much cooler a cell's own mountains are than its mean, °C, by how high it stands, m: they rise over it about as much as it does over its sea, half a
/// kilometre at most (6.5 °C a kilometre). A jungle's cloud forests stand there: hardly a cell is cool enough on the mean, while the card has each place at its
/// own height (world/rules/ground.wgsl).
pub fn cooler_up(high: f64) -> f64 {
    0.0065 * high.clamp(0.0, 500.0)
}
/// A world's forms (`own_forms::forms_of`) with what its land says of them: `CLOUDED` where its jungles' mountains and its mild woods' are cloud forest more
/// than its jungles' lowlands are monsoon forest. It has one bamboo (slot 18, every tree's slot taken): the mountains' there, the monsoon's elsewhere.
pub fn forms_on(map: &GlobeMap, forms: i32, covers: &[Option<Q>]) -> i32 {
    let areas = cell_areas(map.size);
    let mut much = [0.0; 2];
    for (c, on) in covers.iter().enumerate().filter(|(_, on)| matches!(on, Some(Q::Jungle | Q::Woods))) {
        let at = |list: &[f32], k: usize| f64::from(list[4 * c + k]);
        let (high, mean, rain, term) = (at(&map.cells, 0), at(&map.cells, 1), at(&map.cells, 2), at(&map.climate, 1));
        let wets = rain / edge_of(mean, term);
        let shares = if *on == Some(Q::Woods) { [cool_cloud(mean, at(&map.climate, 0), high), 0.0] } else { [jungles(mean - cooler_up(high), wets)[0], jungles(mean, wets)[1]] };
        for (sum, share) in much.iter_mut().zip(shares) {
            *sum += share * f64::from(areas[c % areas.len()]);
        }
    }
    if much[0] > much[1] { forms | CLOUDED } else { forms & !CLOUDED }
}
/// The same, its cells' covers told.
pub fn roles_by(map: &GlobeMap, forms: i32, covers: &[Option<Q>]) -> Vec<(Kind, Role)> {
    let areas = cell_areas(map.size);
    let every = 1f64.max(round(covers.len() as f64 / 9000.0)) as usize;
    let grows = map.kit.no_water < 0.5 && map.kit.no_plants < 0.5;
    let beside = if grows { off_maps(covers, !map.fires.is_empty()) } else { Vec::new() };
    let mut sums: Vec<(Kind, Sum)> = Vec::new();
    for (c, on) in covers.iter().enumerate().step_by(every) {
        let Some(on) = *on else { continue };
        let area = f64::from(areas[c % areas.len()]);
        let cover = Cover::Map(on);
        if cover.wooded() > 0.0 || matches!(on, Q::Desert | Q::TussockMoor) {
            ask(map, c, cover, area, forms, &mut sums);
        }
        for (b, by) in &beside {
            if if by.is_empty() { cover.wooded() > 0.0 } else { by.contains(&on) } {
                ask(map, c, *b, 0.02 * area, forms, &mut sums);
            }
        }
    }
    let all = sums.iter().fold(0.0, |sum, (_, s)| sum + s.0[0]);
    let all = if all == 0.0 { 1.0 } else { all };
    let role = |(kind, Sum([w, rest @ ..])): (Kind, Sum)| {
        let [mean, swing, rain, term, least, open] = rest.map(|v| v / w);
        (kind, Role { share: w / all, place: place_of(mean, swing, rain, term, least, open) })
    };
    sums.into_iter().map(role).collect()
}
/// How much warmer a cell's lowest land is than its mean, and its highest cooler, °C (some 450 m of height).
const LOW_BY: f64 = 3.0;
/// Ten of a cell's trees, half in its valleys, half on its ridges, two where the wood is thin at its limit. A jungle's ridges are asked again as cool as its
/// mountains, for what only its cloud forests grow: its lowland's trees keep the climate they had.
#[allow(clippy::too_many_lines)]
fn ask(map: &GlobeMap, c: usize, cover: Cover, weight: f64, forms: i32, sums: &mut Vec<(Kind, Sum)>) {
    let at = |list: &[f32], k: usize| f64::from(list[4 * c + k]);
    let (high, mean, rain) = (at(&map.cells, 0), at(&map.cells, 1), at(&map.cells, 2));
    let (swing, term, least) = (at(&map.climate, 0), at(&map.climate, 1), at(&map.climate, 2));
    let firs = match cover {
        Cover::Map(Q::Taiga) => 0.9,
        Cover::Map(Q::Woods) | Cover::Marsh | Cover::Bog => within((9.0 - mean) / (9.0 - -3.0), 0.04, 1.0 - 0.04),
        _ => 0.0,
    };
    for k in 0..10 {
        let floor = f64::from(k % 2);
        let spot = |warm: f64| Spot {
            cover,
            firs,
            warm,
            summer: warm + swing,
            wets: rain / edge_of(mean, term),
            grown: if k % 5 == 0 { 0.2 } else { 1.0 },
            wooded: 0.8,
            above: 5f64.max(high),
            floor,
            ridge: 1.0 - floor,
            forms,
        };
        let giant = if cover == Cover::Map(Q::Jungle) && k == 0 { 0.0 } else { 1.0 };
        let u = (f64::from(k) + 0.5) / 10.0;
        let mut add = |kind: Kind, warm: f64, much: f64| {
            let i = sums.iter().position(|(had, _)| *had == kind).unwrap_or_else(|| {
                sums.push((kind, Sum::default()));
                sums.len() - 1
            });
            let w = much * weight / 10.0;
            for (sum, v) in sums[i].1.0.iter_mut().zip([1.0, warm, swing, rain, term, least, cover.open()]) {
                *sum += w * v;
            }
        };
        let its = spot(mean).kind(u, giant);
        add(its, mean, 1.0);
        // (What a cell's valley or its height grows and its mean does not, where a kind goes by its winter: a few, or the card stands trees no species is made for.)
        if matches!(cover, Cover::Map(Q::Mediterranean | Q::TemperateRainforest | Q::Beach) | Cover::GreenRibbon) {
            for warm in [mean + LOW_BY, mean - LOW_BY] {
                let other = spot(warm).kind(u, giant);
                if other != its {
                    add(other, warm, 0.2);
                }
            }
        }
        // (A savanna's baobabs, under three of its trees in a hundred: missed by ten asked.)
        if k == 0 && cover == Cover::Map(Q::Savanna) && spot(mean).kind(0.01, giant) != its {
            add(spot(mean).kind(0.01, giant), mean, 0.3);
        }
        if cover == Cover::Map(Q::Jungle) && floor < 0.5 {
            let cool = mean - cooler_up(high);
            let clouds = [mean, cool].map(|warm| jungles(warm, rain / edge_of(mean, term))[0]);
            if (clouds[0]..clouds[1]).contains(&u) {
                add(spot(cool).kind(u, 1.0), cool, 1.0);
            }
        }
    }
}

/// A place's four moments from what a map keeps of it: its year's mean and half its swing, °C; its rain, m a year; what its rain's season adds to its dry edge; its driest moment.
pub fn place_of(mean: f64, swing: f64, rain: f64, term: f64, least: f64, open: f64) -> TreePlace {
    let by = within((term - 0.14) / 0.14, -1.0, 1.0);
    let dry = rain.min(0f64.max(least));
    let wet = 0f64.max(2.0 * rain - dry);
    let (summer, winter) = if by >= 0.0 { (rain + by * (wet - rain), rain + by * (dry - rain)) } else { (rain - by * (dry - rain), rain - by * (wet - rain)) };
    TreePlace { warmth: [mean + swing, mean, mean - swing, mean], rain: [summer, rain, winter, rain], drying: 0.25f64.max(2.0 * edge_of(mean, term)), wind: 3.0, open }
}

/// A world's trees: the species of each kind it grows; by kind, how far the grown one's crown reaches and how thick its trunk is at its foot, m (0: none of it there), what shares of them are ancient and stand dead.
#[derive(Clone, Debug)]
pub struct WorldTrees {
    pub world: TreeWorld,
    /// The forms it was asked with, its land's with them (`forms_on`): its block tells its rules the same.
    pub forms: i32,
    pub species: Vec<(Kind, Species)>,
    /// Each of them whole, in the same order: all its trees are grown, meshed and coloured by.
    pub wholes: Vec<Whole>,
    pub shares: Vec<(Kind, f64)>,
    pub reach: [f32; KINDS],
    pub foot: [f32; KINDS],
    pub ancient: [f32; KINDS],
    pub dead: [f32; KINDS],
    /// Its low cacti (the plant maker's slice 2, docs/plant-maker-plan/04): the things of kinds `LOW_AT`, `LOW_AT + 1`... in this order; none
    /// but on a world with the cacti's form.
    pub low: Vec<LowCactus>,
}

/// The things' kind of a world's first low cactus: its others follow (`things::MANY` is today's 43).
pub const LOW_AT: usize = 43;

/// What a kind of tree is to what climbs (`forms::climbers`): none for palms, tree ferns, a savanna's or a dry hill's trees, those of the tide, cacti.
pub fn host_of(kind: Kind) -> Option<Host> {
    Some(match kind {
        Kind::Giant => Host::Giant,
        Kind::MossyTree | Kind::MossMaple | Kind::GiantFir => Host::Mossy,
        Kind::SwampCypress => Host::Swamp,
        Kind::Spruce | Kind::Larch | Kind::Pine => Host::Needles,
        Kind::Beech | Kind::Oak | Kind::Birch | Kind::CanopyTree | Kind::Laurel | Kind::Gum | Kind::Willow | Kind::Poplar => Host::Broad,
        _ => return None,
    })
}
/// None where nothing grows.
pub fn trees_of(map: &GlobeMap, forms: i32, seed: u32, env: &Environment, system: &StarSystem, body: &PlanetBody) -> Option<WorldTrees> {
    trees_of_in(map, forms, seed, (env, system, body), &crate::saved::CODE)
}
/// The same, its cacti's forms as the Ascended Editor saved them (`saved`).
pub fn trees_of_in(map: &GlobeMap, forms: i32, seed: u32, (env, system, body): (&Environment, &StarSystem, &PlanetBody), saved: &Saved) -> Option<WorldTrees> {
    let covers = covers_of(map);
    let forms = forms_on(map, forms, &covers);
    trees_by_in(&roles_by(map, forms, &covers), (map, forms), seed, (env, system, body), saved)
}
/// The same, by the kinds its covers grow (`roles_of`) and its own forms (`own_forms`).
pub fn trees_by(roles: &[(Kind, Role)], (map, forms): (&GlobeMap, i32), seed: u32, env: &Environment, system: &StarSystem, body: &PlanetBody) -> Option<WorldTrees> {
    trees_by_in(roles, (map, forms), seed, (env, system, body), &crate::saved::CODE)
}
/// The same, its cacti's forms as the Ascended Editor saved them (`saved`: its column's ranges, its low ones').
pub fn trees_by_in(
    roles: &[(Kind, Role)],
    (map, forms): (&GlobeMap, i32),
    seed: u32,
    (env, system, body): (&Environment, &StarSystem, &PlanetBody),
    saved: &Saved,
) -> Option<WorldTrees> {
    if map.kit.no_plants > 0.5 {
        return None;
    }
    let world = TreeWorld::of(env, system, body);
    let role = |kind: Kind| roles.iter().find(|(k, _)| *k == kind).map(|(_, role)| role);
    let none = [0f32; KINDS];
    let mut t = WorldTrees { world, forms, species: Vec::new(), wholes: Vec::new(), shares: Vec::new(), reach: none, foot: none, ancient: none, dead: none, low: Vec::new() };
    for (kind, want, most) in ASKS {
        let Some(role) = role(kind) else { continue };
        if kind == RIBBED_ON.0 && forms & RIBBED_ON.1 == 0 {
            continue;
        }
        let mut own = picked((kind, want, most), seed, role, &t, saved);
        own.matter.climbers = host_of(kind).and_then(|host| climbers_in(seed, (&role.place, &world), host, kind as u32, &saved.climbers));
        t.species.push((kind, own.told()));
        t.wholes.push(own);
        t.shares.push((kind, role.share));
        let mark = Mark::of(&world, &role.place);
        if APART.contains(&kind) {
            // (Never old nor dead, as they were by hand: `kinds::NEVER_DEAD`.)
            continue;
        }
        let tufted = matches!(want.sort, Sort::Palm | Sort::Fern);
        let old = if tufted {
            0.004
        } else if role.place.open > 0.6 {
            0.02
        } else {
            0.007
        };
        t.ancient[kind as usize] = (old * (1.0 + 1.5 * mark.mossy) * (1.0 - 0.85 * mark.burnt)) as f32;
        t.dead[kind as usize] = (if tufted { 0.015 } else { 0.04 } * (1.0 + 0.5 * mark.mossy) * (1.0 - 0.75 * mark.burnt)) as f32;
    }
    t.fewer();
    for (kind, s) in &t.species {
        let swollen = if s.genes.bottle > 0.0 { 1.0 + 5.0 * s.genes.bottle } else { 1.0 };
        t.reach[*kind as usize] = (s.genes.wide / 2.0) as f32;
        t.foot[*kind as usize] = (s.genes.foot * swollen) as f32;
    }
    for (kind, reach, foot) in BY_HAND {
        if let Some(role) = role(kind).filter(|_| !t.species.iter().any(|s| s.0 == kind)) {
            (t.reach[kind as usize], t.foot[kind as usize]) = (reach, foot);
            t.shares.push((kind, role.share));
        }
    }
    // (Its low cacti by its desert's place, the column's role: none but with the cacti's form.)
    t.low = super::cacti::low_of_in(seed, forms, role(Kind::ColumnCactus).map(|r| &r.place), &world, &saved.lows);
    Some(t)
}
/// The one of some drawn that fills its place best; never one red all year where it is many.
fn picked((kind, want, most): (Kind, Want, Most), seed: u32, role: &Role, t: &WorldTrees, saved: &Saved) -> Whole {
    let among = if most == Most::Any { 1 } else { AMONG };
    // (A column cactus by its forms' ranges as saved: the code's where none are.)
    let made = |s: u32| match want.sort {
        Sort::Ribbed => super::cacti::column_whole(s, (&role.place, &t.world), want, saved),
        Sort::Culms => super::bamboo::bamboo_whole(s, (&role.place, &t.world), want, t.forms & CLOUDED != 0, saved),
        _ => whole_of(s, &role.place, &t.world, want),
    };
    let wholes: Vec<Whole> = (0..among + SPARE).map(|k| made(seed_in(seed.wrapping_add(1), (64 * kind as usize + k) as u32))).collect();
    let drawn: Vec<(usize, Species)> = wholes.iter().map(Whole::told).enumerate().collect();
    let green: Vec<(usize, Species)> = drawn.iter().filter(|(_, s)| role.share < RARE || s.guise != Guise::Red).copied().collect();
    let worth = |(_, s): &(usize, Species)| {
        let own = match most {
            Most::Shade => s.ways.shade,
            Most::First => s.ways.first,
            _ => 0.0,
        };
        let nearest = t.species.iter().fold(4f64, |least, (_, had)| least.min(unlike(s, had)));
        own + if t.species.is_empty() { 0.0 } else { 0.25 * nearest }
    };
    let some = if green.is_empty() { &drawn } else { &green };
    let mut best = some[0];
    for s in &some[1..among.min(some.len())] {
        if worth(s) > worth(&best) {
            best = *s;
        }
    }
    wholes[best.0].clone()
}
impl WorldTrees {
    /// Where it has too many, those it has the fewest of take the species of the likest of their own sort.
    fn fewer(&mut self) {
        let sort = |kind: Kind| ASKS.iter().find(|a| a.0 == kind).map(|a| a.1.sort);
        let mut rarest: Vec<usize> = (0..self.species.len()).filter(|k| !APART.contains(&self.species[*k].0)).collect();
        rarest.sort_by(|a, b| self.shares[*a].1.total_cmp(&self.shares[*b].1));
        let mut many = rarest.len();
        for &i in &rarest {
            if many <= MOST {
                break;
            }
            let (kind, own) = self.species[i];
            let like = rarest.iter().filter(|k| sort(self.species[**k].0) == sort(kind) && self.shares[**k].1 > self.shares[i].1);
            let likest = like.map(|k| (unlike(&self.species[*k].1, &own), self.species[*k].1, *k)).min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some((_, s, from)) = likest {
                self.species[i].1 = s;
                self.wholes[i] = self.wholes[from].clone();
                many -= 1;
            }
        }
    }
    pub fn species(&self, kind: usize) -> Option<&Species> {
        self.species.iter().find(|(k, _)| *k as usize == kind).map(|(_, s)| s)
    }
    pub fn whole(&self, kind: usize) -> Option<&Whole> {
        self.species.iter().position(|(k, _)| *k as usize == kind).and_then(|i| self.wholes.get(i))
    }
}

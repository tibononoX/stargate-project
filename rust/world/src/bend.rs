//! How each standing tree bends for good, worked out once as its tile comes (docs/seeded-trees-plan/10): toward the light, to the lee of a wind that always
//! blows, a palm out over the sea. A way on the chart, how far its tip leans, how much its windward side is shorn.
use base::sums::smooth;

use crate::map::MapPlan;
use crate::map::climate::{Winds, latitude_of};
use crate::map::ways::{RAD, V3, cross, dot, unit};
use crate::moment::Chart;
use crate::numbers::kinds::Kind;
use crate::woods::{AGES, Standing};
use crate::worlds::Placed;

/// How far a tree's neighbours shade it, m; how much of them it takes for a full lean (the sum of one over their distance, a metre's).
pub const NEAR: f64 = 12.0;
const CROWDED: f64 = 1.0;
/// Toward the open, the most, degrees: a broadleaf, a conifer (its leader holds it), a palm or a tree fern. The sun's side, as much again of the
/// broadleaf's: 2° at a pole, 4° at a locked world's edge of day.
const OPEN: [f64; 4] = [5.0, 2.0, 8.0, 8.0];
const SUN_SIDE: [f64; 2] = [2.0, 4.0];
/// The wind, m/s, over open land in the belts' strongest (forms' `TreePlace::wind`): nothing under the first, at the second 25° to the lee and its windward
/// side 0.6 shorn (Griggs and Putnam); a little more beyond, to carpeting.
pub const OPEN_WIND: f64 = 3.0;
const WIND: [f64; 2] = [3.0, 9.0];
const THROWN: f64 = 25.0;
const SHORN: f64 = 0.6;
const BEYOND: f64 = 1.25;
/// More on a ridge, by how high it stands over its map's cell, m (at most twice, half in a hollow); more on a shore, as the sea's own wind.
const RIDGE: f64 = 500.0;
const SHORE: f64 = 0.6;
/// A palm within so far over the sea's level leans out over it, from so much to so much, degrees; one in so many not at all.
const BY_SEA: f64 = 6.0;
const OUT: [f64; 2] = [10.0, 30.0];
const UPRIGHT: f64 = 0.25;
/// The most any leans, degrees.
pub const MOST: f64 = 35.0;

/// How a kind bends: a broadleaf, a conifer, a palm, a tree fern (or a rosette on its stem), none (a cactus, a dead one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    Broad,
    Conifer,
    Palm,
    Fern,
    Stiff,
}
impl Habit {
    /// One of the pool's, by which it is (`Standing::tree`).
    pub fn of(tree: usize) -> Habit {
        const CONIFERS: [Kind; 8] = [Kind::Spruce, Kind::Larch, Kind::Pine, Kind::DwarfPine, Kind::StonePine, Kind::Cypress, Kind::GiantFir, Kind::SwampCypress];
        let kind = tree / AGES;
        match kind {
            k if k == Kind::Palm as usize => Habit::Palm,
            k if k == Kind::TreeFern as usize || k == Kind::GiantRosette as usize => Habit::Fern,
            k if k == Kind::ColumnCactus as usize || k == Kind::Snag as usize => Habit::Stiff,
            k if CONIFERS.iter().any(|c| *c as usize == k) => Habit::Conifer,
            _ => Habit::Broad,
        }
    }
    fn open(self) -> f64 {
        match self {
            Habit::Broad => OPEN[0],
            Habit::Conifer => OPEN[1],
            Habit::Palm => OPEN[2],
            Habit::Fern => OPEN[3],
            Habit::Stiff => 0.0,
        }
    }
}

/// One tree as its bend is worked out: where it is on the chart, m, and how its ground slopes along x and z (`Standing::on`); its habit; its own chance
/// and how thick its wood is round it (`Standing`); its foot over the sea's level, m (none on a world without one); its sun's side on the chart, its
/// way times how far it pulls, degrees; the way its wind blows to on the chart, a unit long, and how strong it is there, m/s, its air's push as the Earth's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tree {
    pub at: [f64; 2],
    pub slope: [f64; 2],
    pub habit: Habit,
    pub chance: f64,
    pub thick: f64,
    pub over_sea: Option<f64>,
    pub sun: [f64; 2],
    pub lee: [f64; 2],
    pub wind: f64,
}
/// A tree's bend: the way its top leans on the chart, a unit long; tan of its lean (its tip so far off for each metre of its height); how much its windward
/// side is shorn, 0 to 1, and the way its wind blows to, a unit long (the shorn side faces from it).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bend {
    pub way: [f64; 2],
    pub tan: f64,
    pub shorn: f64,
    pub lee: [f64; 2],
}

fn flat_unit(v: [f64; 2]) -> [f64; 2] {
    let l = (v[0] * v[0] + v[1] * v[1]).sqrt();
    if l < 1e-12 { [0.0; 2] } else { [v[0] / l, v[1] / l] }
}

/// Its bend, from its neighbours' places on the same chart (any farther than `NEAR` and itself are passed over): each cause a lean, added as the tips'
/// offsets, the whole held under `MOST`.
pub fn bend(t: &Tree, near: impl IntoIterator<Item = [f64; 2]>) -> Bend {
    if t.habit == Habit::Stiff {
        return Bend::default();
    }
    let mut tip = [0.0; 2];
    let mut lean = |way: [f64; 2], degrees: f64| {
        let k = (degrees.clamp(0.0, 89.0) * RAD).tan();
        tip = [tip[0] + way[0] * k, tip[1] + way[1] * k];
    };
    // (Toward the open: away from each neighbour as one over its distance, by how lopsided they stand round it and how many.)
    let (mut away, mut all) = ([0.0; 2], 0.0);
    for n in near {
        let d = [t.at[0] - n[0], t.at[1] - n[1]];
        let l = (d[0] * d[0] + d[1] * d[1]).sqrt();
        if l > 0.05 && l <= NEAR {
            away = [away[0] + d[0] / (l * l), away[1] + d[1] / (l * l)];
            all += 1.0 / l;
        }
    }
    let lopsided = if all > 0.0 { (away[0] * away[0] + away[1] * away[1]).sqrt() / all } else { 0.0 };
    let crowd = (all / CROWDED).min(1.0);
    let open = t.habit.open();
    lean(flat_unit(away), open * lopsided * crowd);
    // (The sun's side, none under a closed roof.)
    let lit = 1.0 - crowd * (1.0 - lopsided);
    let by = open / OPEN[0] * lit;
    lean(flat_unit(t.sun), (t.sun[0] * t.sun[0] + t.sun[1] * t.sun[1]).sqrt() * by);
    // (The wind, broken by the wood round it.)
    let blown = (t.wind * (1.0 - t.thick.clamp(0.0, 1.0)) - WIND[0]) / (WIND[1] - WIND[0]);
    let index = blown.clamp(0.0, BEYOND);
    lean(t.lee, THROWN * index * index);
    let shorn = if matches!(t.habit, Habit::Broad | Habit::Conifer) { SHORN * index.sqrt() } else { 0.0 };
    // (A palm by the sea: out over it, down its slope.)
    if let (Habit::Palm, Some(h)) = (t.habit, t.over_sea) {
        let down = flat_unit([-t.slope[0], -t.slope[1]]);
        if h <= BY_SEA && t.chance >= UPRIGHT && down != [0.0; 2] {
            lean(down, OUT[0] + (OUT[1] - OUT[0]) * (t.chance - UPRIGHT) / (1.0 - UPRIGHT));
        }
    }
    let tan = (tip[0] * tip[0] + tip[1] * tip[1]).sqrt();
    Bend { way: flat_unit(tip), tan: tan.min((MOST * RAD).tan()), shorn, lee: if index > 0.0 { t.lee } else { [0.0; 2] } }
}

/// Toward the equator along the ground at the way `d` (its map's frame), as long as it pulls, degrees: `sin |lat|` of 2°; on a world locked to its sun
/// (`sunward`), toward the point under it, the sine of how far from it of 4°.
pub fn sun_side(d: V3, sunward: Option<V3>) -> V3 {
    let d = unit(d);
    // (Away from its own pole: toward the pole it is not on, along the ground.)
    let (to, by) = match sunward {
        Some(s) => (s, SUN_SIDE[1]),
        None => ([0.0, if d[1] < 0.0 { 1.0 } else { -1.0 }, 0.0], SUN_SIDE[0]),
    };
    let along: V3 = core::array::from_fn(|k| to[k] - d[k] * dot(d, to));
    let l = dot(along, along).sqrt();
    if l < 1e-9 {
        return [0.0; 3];
    }
    // (Its sine: from the equator, or from the point under the sun, how far round.)
    let sine = if sunward.is_some() { l } else { d[1].abs().min(1.0) };
    along.map(|c| c / l * sine * by)
}

/// The way its prevailing wind blows to at the way `d` (its map's frame), along the ground, as long as it is strong there (1 in a belt's middle, less where
/// one gives way to the next, its calms).
pub fn lee_of(winds: &Winds, d: V3) -> V3 {
    let d = unit(d);
    if winds.sunward.is_some() {
        return winds.at(d).map(|c| -c);
    }
    let east = unit([d[2], 0.0, -d[0]]);
    let north = cross(d, east);
    let mut from = [0.0; 3];
    for (w, e, n) in winds.eased(latitude_of(d, None)).into_iter().flatten() {
        from = core::array::from_fn(|k| from[k] + w * (east[k] * e + north[k] * n));
    }
    // (Each belt's own about a unit long.)
    let strongest = (0.95f64 * 0.95 + 0.3 * 0.3).sqrt();
    from.map(|c| -c / strongest)
}

/// The same at a place of the planet, on a chart: x and z, as long as it is strong there.
pub fn lee_on(p: &Placed, chart: &Chart, way: V3) -> [f64; 2] {
    let g = p.globe.from_map(lee_of(&Here::of(p).winds, p.globe.to_map(way)));
    let [right, _, back] = chart.frame(way);
    [dot(g, right), dot(g, back)]
}

/// What a world gives each of its trees alike: its winds, its sea's level over the gate's ground (none without one), its wind over open land as its
/// air pushes, m/s (`OPEN_WIND` in the Earth's air).
#[derive(Clone, Copy, Debug)]
pub struct Here {
    pub winds: Winds,
    pub sea: Option<f64>,
    pub wind: f64,
}
impl Here {
    pub fn of(p: &Placed) -> Here {
        Here::by(&p.mapped.plan, &p.mapped.facts.env, p.mapped.map.kit.no_water > 0.5, p.globe.land[0])
    }
    /// The same from its map's plan, its air, whether it is dry and its sea's level over the gate's ground.
    pub fn by(plan: &MapPlan, env: &rules::environment::Environment, dry: bool, sea: f64) -> Here {
        let winds = Winds { tropics: plan.tropics, jets: plan.jets, retrograde: plan.retrograde, sunward: plan.sunward };
        // (A wind pushes as its air's weight: as fast a wind as pushes as hard in the Earth's air, at 15 °C.)
        let air = env.atmosphere.pressure * rules::environment::mean_molar_mass(&env.atmosphere) / 29.0;
        Here { winds, sea: (!dry).then_some(sea), wind: OPEN_WIND * air.max(0.0).sqrt() }
    }
    /// One standing tree as its bend is worked out on the chart `chart` (`Standing::on`), of so a habit.
    pub fn tree(&self, p: &Placed, chart: &Chart, s: &Standing, habit: Habit) -> Tree {
        self.with(&self.round(p, chart, s.face, s.cell), p, chart, s, habit)
    }
    /// What is the same for every tree round a place of a face's cells (a tile's few hundred metres): its sun's side and its wind's way on the
    /// chart, how strong its wind is, its map's cell's height.
    pub fn round(&self, p: &Placed, chart: &Chart, face: usize, [i, j]: [f64; 2]) -> Round {
        let d = p.lattice.way(face, i, j);
        let way = p.globe.from_map(d);
        let [right, _, back] = chart.frame(way);
        let on = |v: V3| {
            let g = p.globe.from_map(v);
            [dot(g, right), dot(g, back)]
        };
        let lee = on(lee_of(&self.winds, d));
        Round { sun: on(sun_side(d, self.winds.sunward)), lee, high: p.high(way) }
    }
    /// One standing tree by what is the same round it (`round`).
    pub fn with(&self, r: &Round, p: &Placed, chart: &Chart, s: &Standing, habit: Habit) -> Tree {
        let (at, slope) = s.on(p, chart);
        let over_sea = s.foot - self.sea.unwrap_or(p.globe.land[0]);
        // (Its map's cell's height round it: over it on a ridge, under it in a hollow; near the sea's level in a cell that holds its shore.)
        let ridge = (1.0 + (over_sea - r.high) / RIDGE).clamp(0.5, 2.0);
        let shore = if self.sea.is_some() { (1.0 - smooth(5.0, 25.0, over_sea)) * (1.0 - smooth(20.0, 120.0, r.high)) } else { 0.0 };
        let strength = (r.lee[0] * r.lee[0] + r.lee[1] * r.lee[1]).sqrt();
        Tree {
            at,
            slope,
            habit,
            chance: s.chance,
            thick: s.thick,
            over_sea: self.sea.map(|_| over_sea),
            sun: r.sun,
            lee: flat_unit(r.lee),
            wind: self.wind * strength.min(1.0) * ridge * (1.0 + SHORE * shore),
        }
    }
}
/// What is the same for the trees round a place (`Here::round`): its sun's side and its wind's way on the chart (`Tree`'s), its map's cell's height
/// over the gate's ground, m.
#[derive(Clone, Copy, Debug)]
pub struct Round {
    pub sun: [f64; 2],
    pub lee: [f64; 2],
    pub high: f64,
}

/// The bends of a tile's trees (`Woods::tile`, in its order), on the chart `chart`: each by its neighbours within `NEAR`, those of the tiles next to it
/// taken as the tile's own mirrored over its edge (the wood is as thick past it, and no line of trees leans out along it; worked out alone, a tile is
/// bent the same near and far). Those `stiff` stand upright.
pub fn tile(here: &Here, p: &Placed, chart: &Chart, t: crate::patch::trees::Tile, trees: &[Standing], stiff: impl Fn(&Standing) -> bool) -> Vec<Bend> {
    use crate::patch::trees::{CELL, TILE};
    use std::collections::HashMap;
    let r = p.globe.radius;
    let flat = |i: f64, j: f64| chart.flat(p.globe.from_map(p.lattice.way(t.face, i, j)), r);
    // (Its sun, its wind and its map's height as at its middle: the same over its few hundred metres.)
    let middle = f64::from(TILE) / 2.0;
    let round = here.round(p, chart, t.face, [f64::from(t.i * TILE) + middle, f64::from(t.j * TILE) + middle]);
    let lone: Vec<Tree> = trees.iter().map(|s| here.with(&round, p, chart, s, if stiff(s) { Habit::Stiff } else { Habit::of(s.tree) })).collect();
    // (Every tree's place, and its mirror over each edge it is near; by the square of `NEAR` it is in.)
    let (low, high, edge) = ([f64::from(t.i * TILE), f64::from(t.j * TILE)], [f64::from((t.i + 1) * TILE), f64::from((t.j + 1) * TILE)], NEAR / CELL);
    let mut points: Vec<[f64; 2]> = lone.iter().map(|l| l.at).collect();
    for s in trees {
        let [i, j] = s.cell;
        for k in 0..2 {
            for b in [low[k], high[k]] {
                if (s.cell[k] - b).abs() < edge {
                    points.push(if k == 0 { flat(2.0 * b - i, j) } else { flat(i, 2.0 * b - j) });
                }
            }
        }
    }
    let square = |a: [f64; 2]| ((a[0] / NEAR).floor() as i64, (a[1] / NEAR).floor() as i64);
    let mut by: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (k, a) in points.iter().enumerate() {
        by.entry(square(*a)).or_default().push(k);
    }
    lone.iter()
        .map(|l| {
            let (x, z) = square(l.at);
            let near = (-1..=1).flat_map(|a| (-1..=1).map(move |b| (x + a, z + b))).filter_map(|q| by.get(&q)).flatten().map(|k| points[*k]);
            bend(l, near)
        })
        .collect()
}

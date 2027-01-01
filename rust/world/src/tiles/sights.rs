//! What stands out on a world, for who looks for somewhere to go (the jumper's places: `desk`'s `hud_sights.rs`): of each kind the few greatest, none near another of
//! its kind: its burning volcanoes, its highest ones, its great calderas, craters and basins, its canyons, its peaks, its glaciers, its deltas and fjords, its lakes
//! and salt flats, its hot springs. Off its map and its plan, each put where the finer squares draw it. Worked out once a world, in some milliseconds.
use super::Planes;
use super::chords::Cutter;
use super::courses::back;
use super::laid::Reach;
use crate::map::fire::{Drawn, across_at};
use crate::map::shapes::MouthKind;
use crate::map::volcanoes::{Kind as Made, State};
use crate::map::ways::{V3, angle, beside, laid, unit};
use crate::map::{GlobeMap, MapPlan};

/// What a sight is. Its `great`: how high over its sea (m) a volcano, a peak; how wide (km) a caldera, a crater, a basin; how deep (m) a canyon, a fjord; how far out (km) a delta;
/// how large (km²) a lake, a salt flat; how wide (m) a field of springs; a glacier's land's height, m; how long a cave, m.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Burning,
    Volcano,
    Caldera,
    Crater,
    Basin,
    Canyon,
    Peak,
    Glacier,
    Delta,
    Fjord,
    Lake,
    SaltLake,
    FrozenLake,
    SaltFlat,
    Springs,
    /// (A cave: not told here, for a map knows none. Who lists them finds a few, `caves::few`.)
    Cave,
}
/// One: where (a way out from the planet's middle, the map's frame), how great, how wide it is seen, km; its top over the map's sea where that is known, m; whether
/// the volcano may burn again.
#[derive(Clone, Copy, Debug)]
pub struct Sight {
    pub kind: Kind,
    pub at: V3,
    pub great: f64,
    pub wide: f64,
    pub top: Option<f64>,
    pub state: Option<State>,
}
/// Of each kind: so many at the most, so great at the least, no less than so much of its greatest.
struct Rule {
    most: usize,
    least: f64,
    of: f64,
}
const fn rule(most: usize, least: f64, of: f64) -> Rule {
    Rule { most, least, of }
}
fn rule_of(k: Kind) -> Rule {
    match k {
        Kind::Burning => rule(6, 0.0, 0.0),
        Kind::Volcano => rule(6, 1_500.0, 0.35),
        Kind::Caldera => rule(4, 15.0, 0.25),
        Kind::Crater => rule(5, 15.0, 0.25),
        Kind::Basin => rule(3, 100.0, 0.25),
        Kind::Canyon => rule(6, 300.0, 0.3),
        Kind::Peak => rule(8, 2_000.0, 0.5),
        Kind::Glacier => rule(6, 0.0, 0.0),
        Kind::Delta => rule(4, 20.0, 0.3),
        Kind::Fjord => rule(4, 100.0, 0.3),
        Kind::Lake | Kind::SaltLake | Kind::FrozenLake => rule(3, 400.0, 0.05),
        Kind::SaltFlat => rule(3, 200.0, 0.05),
        Kind::Springs => rule(5, 1.0, 0.0),
        Kind::Cave => rule(0, 0.0, 0.0),
    }
}
/// None of a kind so near a greater one of it, radians: some 500 km on the Earth.
const APART: f64 = 0.08;
/// A volcano is told of from so high over its own foot, m.
const MOUNTAIN: f64 = 1_000.0;
/// A peak so near a volcano, or a volcano so near a burning one, is the same mountain.
const SAME: f64 = 0.02;
/// A peak's cell is so mountainous; a glacier's, and as cold in its warmest month, °C: its tongue is well down its valley.
const RUGGED: f32 = 0.4;
const ICED: (f32, f32) = (0.35, 1.5);

/// The few that stand out of those of one kind, the greatest first.
fn out_of(mut all: Vec<Sight>, taken: &mut Vec<Sight>) {
    all.sort_by(|a, b| b.great.total_cmp(&a.great));
    let Some(first) = all.first().copied() else { return };
    let r = rule_of(first.kind);
    let from = taken.len();
    for s in all {
        if taken.len() - from >= r.most || s.great < r.least.max(r.of * first.great) {
            break;
        }
        if taken[from..].iter().all(|t| angle(t.at, s.at) > APART) {
            taken.push(s);
        }
    }
}

/// A world's, one kind after another, each the greatest first. `high`: how high its land stands over its sea there, m; none: under it (that is no place one
/// goes to, nor takes another's).
pub fn sights(plan: &MapPlan, map: &GlobeMap, planes: &Planes, high_of: &dyn Fn(V3) -> Option<f64>) -> Vec<Sight> {
    let mut all: Vec<Sight> = Vec::with_capacity(64);
    fires(plan, map, high_of, &mut all);
    let apart = all.len();
    let grid = &planes.grid;
    let high = |c: usize| map.cells[4 * c];
    let is = |c: usize| map.cells[4 * c + 3] > RUGGED && beside(&grid.neighbours, c).all(|n| high(n) <= high(c));
    let of = |kind, at, great, wide| Sight { kind, at, great, wide, top: None, state: None };
    let cell_km = map.radius_km * core::f64::consts::FRAC_PI_2 / map.size as f64;
    let peaks = (0..grid.len()).filter(|c| f64::from(high(*c)) >= rule_of(Kind::Peak).least && is(*c));
    let peaks = peaks.filter(|c| all[..apart].iter().all(|v| angle(v.at, grid.ways[*c]) > SAME)).map(|c| of(Kind::Peak, laid(grid.ways[c], map.radius_km), f64::from(high(c)), cell_km)).collect();
    out_of(peaks, &mut all);
    waters(plan, map, planes, &mut all);
    all
}
/// Its volcanoes, its craters, its springs.
fn fires(plan: &MapPlan, map: &GlobeMap, high_of: &dyn Fn(V3) -> Option<f64>, all: &mut Vec<Sight>) {
    let out_of = |mut found: Vec<Sight>, all: &mut Vec<Sight>| {
        found.retain(|s| high_of(s.at).is_some());
        out_of(found, all);
    };
    let (km, radius) = (map.radius_km, map.radius_km * 1000.0);
    let high = |at: V3| high_of(at).unwrap_or(0.0);
    let live = || map.fires.iter().filter(|f| f.active);
    let burning = live().filter(|f| Drawn::new(f, radius).erupts());
    let burning = burning.map(|f| Sight { kind: Kind::Burning, at: f.at, great: high(f.at), wide: (2.0 * f.wide * km).max(1.0), top: None, state: Some(State::Active) });
    out_of(burning.collect(), all);
    let apart = all.len();
    let made = |which: &dyn Fn(Made) -> Option<Kind>| -> Vec<Sight> {
        let of = plan.volcanoes.iter().chain(&plan.craters).filter_map(|v| {
            let kind = which(v.kind).filter(|k| *k != Kind::Volcano || v.high >= MOUNTAIN)?;
            let across = 2.0 * if v.crater > 0.0 { v.crater } else { v.wide } * km;
            let great = if kind == Kind::Volcano { high(v.at) } else { across };
            Some(Sight { kind, at: v.at, great, wide: (2.0 * v.wide * km).max(across).max(1.0), top: None, state: (kind == Kind::Volcano).then_some(v.state) })
        });
        of.collect()
    };
    let volcanoes = made(&|k| matches!(k, Made::Shield | Made::Giant | Made::Swell | Made::Strato | Made::Patera).then_some(Kind::Volcano));
    out_of(volcanoes.into_iter().filter(|v| all[..apart].iter().all(|b| angle(b.at, v.at) > SAME)).collect(), all);
    out_of(made(&|k| (k == Made::Caldera).then_some(Kind::Caldera)), all);
    out_of(made(&|k| (k == Made::Impact).then_some(Kind::Crater)), all);
    out_of(made(&|k| (k == Made::Basin).then_some(Kind::Basin)), all);
    let springs = map.fires.iter().filter(|f| f.spring[2] > 0.0).map(|f| {
        let (east, north) = across_at(f.at);
        let at = unit(core::array::from_fn(|k| f.at[k] + (east[k] * f.spring[0] + north[k] * f.spring[1]) / radius));
        Sight { kind: Kind::Springs, at, great: 2.0 * f.spring[2], wide: 2.0 * f.spring[2] / 1000.0, top: None, state: None }
    });
    out_of(springs.collect(), all);
}
/// Its canyons, its glaciers, its deltas, its fjords, its lakes.
fn waters(plan: &MapPlan, map: &GlobeMap, planes: &Planes, all: &mut Vec<Sight>) {
    let (w, v, grid) = (&plan.water, &plan.valleys, &planes.grid);
    let cut = Cutter::of(plan, map, planes, 500.0, true);
    // (Where its land is drawn, not where its map is read.)
    let drawn = |p: V3| laid((0..8).fold(p, |d, _| back(p, d, cut.warp(d))), map.radius_km);
    let on = |kind, c: usize, great: f64, wide: f64| cut.leaving(c).map(|l| Sight { kind, at: drawn(l.at), great, wide, top: None, state: None });
    let cell = |c: usize, k: usize| map.cells[4 * c + k];
    let canyons = (0..grid.len()).filter(|c| plan.marks.canyon.get(*c) == Some(&1) && v.runs(*c));
    out_of(canyons.filter_map(|c| on(Kind::Canyon, c, f64::from(cell(c, 0) - v.bed[c]), 40.0)).collect(), all);
    // (Where a river's valley is high and its warmest month stays by the snow line; whether its ice is there is for who reads the ground to say.)
    let iced = |c: &usize| cell(*c, 3) > ICED.0 && cell(*c, 0) > 0.0 && cell(*c, 1) + map.climate.get(4 * c).copied().unwrap_or(f32::INFINITY) < ICED.1;
    out_of((0..grid.len()).filter(|c| v.runs(*c) && iced(c)).filter_map(|c| on(Kind::Glacier, c, f64::from(cell(c, 0)), 10.0)).collect(), all);
    let every = Reach { cut: &cut, middle: [0.0, 1.0, 0.0], reach: 4.0 };
    let deltas = every.mouths().filter(|m| matches!(m.kind, Some(MouthKind::River | MouthKind::Wave | MouthKind::Tide)));
    out_of(deltas.map(|m| Sight { kind: Kind::Delta, at: drawn(m.at), great: m.radius / 1000.0, wide: m.radius / 1000.0, top: Some(0.0), state: None }).collect(), all);
    let fjords = plan.shapes.mouths.iter().map(|m| m.cell as usize).filter(|c| v.glacial[*c] == 1 && v.mouth[*c] < 0.0);
    out_of(fjords.filter_map(|c| on(Kind::Fjord, c, f64::from(-v.mouth[c]), 30.0)).map(|s| Sight { top: Some(0.0), ..s }).collect(), all);
    for kind in [Kind::Lake, Kind::SaltLake, Kind::FrozenLake, Kind::SaltFlat] {
        let lakes = w.lakes.iter().filter(|l| !l.plain).filter(|l| {
            kind == match (l.flat, l.frozen, l.closed) {
                (true, ..) => Kind::SaltFlat,
                (_, true, _) => Kind::FrozenLake,
                (.., true) => Kind::SaltLake,
                _ => Kind::Lake,
            }
        });
        // (Over its deepest cell: its cells' middle may lie on land.)
        let deepest = |l: &crate::map::water::Lake| l.cells.iter().map(|c| *c as usize).max_by(|a, b| w.channels[4 * a].total_cmp(&w.channels[4 * b]));
        out_of(lakes.filter_map(|l| Some(Sight { kind, at: laid(grid.ways[deepest(l)?], map.radius_km), great: l.area, wide: l.area.sqrt(), top: Some(l.level), state: None })).collect(), all);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Of many of a kind the few greatest are kept, none beside a greater one, none too small beside the greatest.
    #[test]
    fn the_few_that_stand_out_are_kept() {
        let at = |a: f64| [a.cos(), 0.0, a.sin()];
        let of = |a: f64, great: f64| Sight { kind: Kind::Volcano, at: at(a), great, wide: 1.0, top: None, state: None };
        let mut all = vec![of(5.0, 9_000.0)];
        let many = (0..40).map(|k| of(0.1 * f64::from(k), 2_000.0 + 100.0 * f64::from(k % 9))).chain([of(3.95, 6_000.0), of(3.99, 5_900.0), of(5.5, 1_000.0)]);
        out_of(many.collect(), &mut all);
        let kept = &all[1..];
        assert_eq!((kept.len(), kept[0].great), (rule_of(Kind::Volcano).most, 6_000.0));
        assert!(kept.windows(2).all(|w| w[0].great >= w[1].great) && kept.iter().all(|s| s.great >= 2_100.0 && s.great != 5_900.0));
    }
}

use core::f64::consts::PI;
use std::collections::BTreeMap;

use base::stream::Stream;
use base::sums;
use rules::environment::{Biome, Environment};
use rules::geology::{Regime, continent_share};
use rules::system::PlanetBody;

use super::belts::Belts;
use super::craters::{CraterFacts, crater_world};
use super::crew::Crew;
use super::kit::{GroundKind, Kit, ground_kind};
use super::map_craters::map_craters;
use super::plates::{Finer, Ground, Meet, Plate, Round, plates_of, push_of};
use super::rock::{ROCK_UNDER, RockShape};
use super::volcanoes::{BigFacts, PlateFacts, Volcano, big_volcanoes};
use super::water::Hollow;
use super::ways::{Grid, Turns, V3, angle, cell_of, cross, face_way, long};
use super::{DEEP, VENTS};

/// How wide its continents are: their crust where their sea stands when they have spread as far as its land is dry, no further than `most`; how much more of
/// its plates carry them than its land needs.
const SPREAD_RIM: f64 = 0.6;
const SPREAD_MOST: f64 = 0.5;
const SPREAD_OVER: f64 = 1.15;
/// Which of its plates' meetings are belts on land: how near their edge a cell counts, km; so many km² of them.
const BELT_NEAR: f64 = 160.0;
const BELT_LEAST: f64 = 125_000.0;

/// Its plates, and each cell's: how far their edge is, km; its crust and how old its ocean's floor is, Myr, both none without plates.
pub struct Crust {
    pub ground: Ground,
    pub rounds: Vec<Round>,
    pub edges: Vec<f32>,
    pub crust: Vec<f32>,
    pub ages: Vec<f32>,
}
impl Crust {
    pub fn new(land: rules::geology::GlobeLand, seed: u32, body: &PlanetBody, age: f64, grid: &Grid, crew: Crew<'_>) -> Crust {
        let n = grid.len();
        // (A small moon's land is its shape alone: no plates move it.)
        let rock = (body.radius_km * 1000.0 < ROCK_UNDER).then(|| RockShape::new(seed, body.radius_km * 1000.0));
        let plated = body.regime == Regime::Plates && rock.is_none();
        let plates = if plated { plates_of(seed, body.radius) } else { Vec::new() };
        let belts = Belts::new(&land, seed, plates.len(), body.radius);
        let mut ground = Ground { land, plates, radius_km: body.radius_km, spread: 0.0, belts, turns: Turns::default(), rock };
        if !plated {
            return Crust { ground, rounds: Vec::new(), edges: vec![0.0; n], crust: vec![0.0; n], ages: vec![0.0; n] };
        }
        let swerves = crew.fill(n, |c| ground.swerved(grid.ways[c], 0));
        let first = crew.fill(n, |c| ground.round(swerves[c]));
        let edges = first.iter().map(|r| ground.edge(r) as f32).collect();
        let mut owned = vec![0.0; ground.plates.len()];
        for (c, r) in first.iter().enumerate() {
            owned[r.first] += grid.area(c);
        }
        carry(&mut ground.plates, &owned, seed, continent_share(seed, age).max(SPREAD_OVER * (1.0 - land.sea)));
        let rounds = crew.fill(n, |c| ground.round(swerves[c]));
        let mut crust: Vec<f32> = crew.fill(n, |c| ground.crust(grid.ways[c], &rounds[c], ground.grain(grid.ways[c], 0)) as f32);
        ground.spread = spread_of(&crust, grid, 1.0 - land.sea);
        crust.iter_mut().for_each(|v| *v = (f64::from(*v) + ground.spread) as f32);
        let met = met(&ground, grid, &rounds, &crust);
        ground.belts.settle(met);
        let ages = crew.fill(n, |c| ground.floor_age(grid.ways[c], swerves[c], &rounds[c]) as f32);
        Crust { ground, rounds, edges, crust, ages }
    }
    pub fn plated(&self) -> bool {
        !self.ground.plates.is_empty()
    }
}
/// Where two of its plates push together on its land: which, the longest first.
fn met(g: &Ground, grid: &Grid, rounds: &[Round], crust: &[f32]) -> Vec<(usize, usize)> {
    let km = 4.0 * PI * g.radius_km * g.radius_km / grid.total;
    let mut found: BTreeMap<(usize, usize), f64> = BTreeMap::new();
    for (c, r) in rounds.iter().enumerate() {
        if crust[c] >= 0.5 && g.edge(r) <= BELT_NEAR && push_of(&g.plates[r.first], &g.plates[r.second], grid.ways[c]) > 0.05 {
            *found.entry((r.first.min(r.second), r.first.max(r.second))).or_default() += grid.area(c) * km;
        }
    }
    let mut long: Vec<((usize, usize), f64)> = found.into_iter().filter(|(_, area)| *area >= BELT_LEAST).collect();
    long.sort_by(|a, b| b.1.total_cmp(&a.1));
    long.into_iter().map(|(pair, _)| pair).collect()
}
/// Which carry continents: in a seeded order, until they make its share of continental crust, a little more (their edges are shelves).
fn carry(plates: &mut [Plate], owned: &[f64], seed: u32, share: f64) {
    let all = owned.iter().fold(0.0, |s, v| s + v);
    let mut pick = Stream::new(seed, 2004);
    pick.share();
    let mut order: Vec<(usize, f64)> = (0..plates.len()).map(|k| (k, pick.share())).collect();
    order.sort_by(|a, b| a.1.total_cmp(&b.1));
    let mut carried = 0.0;
    for (k, _) in order {
        if carried >= share * 1.1 || carried + owned[k] / all > share * 1.6 {
            continue;
        }
        plates[k].continent = true;
        carried += owned[k] / all;
    }
}
/// How far those have spread: until its land (so much of it, `dry`) is all theirs, its sea at their rim.
fn spread_of(crust: &[f32], grid: &Grid, dry: f64) -> f64 {
    let most = sorted(crust, |a, b| b.partial_cmp(&a));
    let mut sum = 0.0;
    for c in most {
        sum += grid.area(c);
        if sum >= dry * grid.total {
            return (SPREAD_RIM - f64::from(crust[c])).max(0.0).min(SPREAD_MOST);
        }
    }
    0.0
}
/// The cells in the order of a number of theirs; as they come where it is the same.
pub fn sorted(values: &[f32], by: impl Fn(f32, f32) -> Option<core::cmp::Ordering>) -> Vec<usize> {
    let mut out: Vec<usize> = (0..values.len()).collect();
    out.sort_by(|a, b| by(values[*a], values[*b]).unwrap_or(core::cmp::Ordering::Equal));
    out
}

/// Its land as its plates, its volcanoes and its craters make it, before its sea: each cell's height, m, how mountainous, its continents' crust, what made its
/// hollows, where it may hold small volcanoes, how much its volcanoes raise it, m.
pub struct Raw {
    pub raw: Vec<f32>,
    pub mount: Vec<f32>,
    pub crusts: Vec<f32>,
    pub kind: Vec<Hollow>,
    pub volcanic: Vec<u8>,
    pub rose: Vec<f32>,
    pub volcanoes: Vec<Volcano>,
    pub craters: Vec<Volcano>,
}
impl Raw {
    pub fn new(crust: &Crust, big: BigFacts, craters: &CraterFacts, grid: &Grid, crew: Crew<'_>) -> Raw {
        let n = grid.len();
        let g = &crust.ground;
        // (A small moon has no heat to build any.)
        let volcanoes = if g.rock.is_some() { Vec::new() } else { big_volcanoes(big, |d| plate_at(g, d)) };
        let shapes = crew.fill(n, |c| {
            let shape = g.shape(grid.ways[c], crust.rounds.get(c), super::coasts::floor_depth(f64::from(crust.ages[c])), &Finer::default());
            let e = f64::from(crust.edges[c]);
            let arc = matches!(shape.meet, Meet::Coast | Meet::Arc) && shape.push > 0.1 && e > 20.0 && e < 330.0;
            let rift = shape.meet == Meet::Rift && shape.push < -0.1 && e < 280.0;
            let sunk = shape.meet == Meet::Rift && shape.shift < -200.0;
            (shape.raw as f32, shape.mount as f32, shape.crust as f32, if arc || rift { VENTS } else { 0 }, sunk)
        });
        // (On a world of plates, only those on its continents: its sea floors are too young to keep any so big.)
        let world = crater_world(craters);
        let mut big_ones = map_craters(&world, &g.turns, g.radius_km);
        big_ones.retain(|v| !crust.plated() || crust.crust[cell_of(v.at, grid.size)] > 0.5);
        // (A small moon's are its own, from as wide as its lattices' widest on: so much of its sphere's radius, at its lowest place.)
        if let Some(rock) = &g.rock {
            let lowest = shapes.iter().fold(f64::MAX, |l, s| l.min(f64::from(s.0)));
            big_ones = rock.craters_on(big.seed, &world, (rock.radius + lowest) / 1000.0);
        }
        let mut out = Raw {
            raw: shapes.iter().map(|s| s.0).collect(),
            mount: shapes.iter().map(|s| s.1).collect(),
            crusts: shapes.iter().map(|s| s.2).collect(),
            volcanic: shapes.iter().map(|s| s.3).collect(),
            // (A rift's floor sinks as fast as it fills.)
            kind: shapes.iter().map(|s| if s.4 { Hollow::Rift } else { Hollow::Basin }).collect(),
            rose: Vec::new(),
            volcanoes,
            craters: big_ones,
        };
        out.raise(grid, crew);
        out
    }
    /// Its volcanoes and its craters over everything: each face in blocks, each block with those that reach it. (How much the volcanoes raise each cell kept:
    /// its glaciers wear the land under them, never them.)
    fn raise(&mut self, grid: &Grid, crew: Crew<'_>) {
        let size = grid.size;
        let cell = PI / 2.0 / size as f64;
        let blocks = (sums::round(size as f64 / 12.0) as usize).max(1);
        let laid: Vec<&Volcano> = self.volcanoes.iter().chain(&self.craters).collect();
        let near: Vec<Vec<&Volcano>> = crew.fill(6 * blocks * blocks, |k| {
            let (f, bi, bj) = (k / blocks / blocks, k % blocks, k / blocks % blocks);
            let at = |x: f64, y: f64| face_way(f, (bi as f64 + x) / blocks as f64, (bj as f64 + y) / blocks as f64);
            let middle = at(0.5, 0.5);
            let reach = [(0.0, 0.0), (0.0, 1.0), (1.0, 0.0), (1.0, 1.0)].iter().fold(0.0f64, |m, (x, y)| m.max(angle(middle, at(*x, *y))));
            laid.iter().copied().filter(|v| angle(v.at, middle) < reach + v.wide.max(1.2 * cell)).collect()
        });
        let block: Vec<usize> = (0..blocks).flat_map(|b| vec![b; (b + 1) * size / blocks - b * size / blocks]).collect();
        let (raw, mount) = (&self.raw, &self.mount);
        let raised = crew.fill(grid.len(), |c| {
            let (mut high, mut rough, mut rose) = (raw[c], mount[c], 0.0f32);
            for v in &near[(c / size / size * blocks + block[c / size % size]) * blocks + block[c % size]] {
                let off = angle(grid.ways[c], v.at);
                let up = v.rise(off, cell);
                high = (f64::from(high) + up) as f32;
                // (A crater is a hollow of its land, worn as it is towards its sea, never under it: not built over it as a volcano.)
                if !v.is_crater() {
                    rose = (f64::from(rose) + up) as f32;
                }
                rough = f64::from(rough).max(v.rough(off, cell)) as f32;
            }
            (high, rough, rose)
        });
        self.rose = raised.iter().map(|r| r.2).collect();
        self.raw = raised.iter().map(|r| r.0).collect();
        self.mount = raised.iter().map(|r| r.1).collect();
    }
    /// The lowest of its land filled until the water covers its share: how high that is, m.
    pub fn level(&self, sea: f64, grid: &Grid) -> f64 {
        let order = sorted(&self.raw, |a, b| a.partial_cmp(&b));
        let mut filled = 0.0;
        if sea > 0.0 {
            for c in &order {
                filled += grid.area(*c);
                if filled >= sea * grid.total {
                    return f64::from(self.raw[*c]);
                }
            }
        }
        f64::from(self.raw[order[0]]) - 1.0
    }
    /// Its sea's floor where its seamounts may stand.
    pub fn deep(&mut self, c: usize) {
        self.volcanic[c] |= DEEP;
    }
}
/// A hot spot's plate there, how it moves, some 6 cm a year for each of its units.
fn plate_at(g: &Ground, d: V3) -> PlateFacts {
    if g.plates.is_empty() {
        return PlateFacts { plate: -1, motion: [0.0; 3], speed: 0.0, continent: false, parting: f64::INFINITY };
    }
    let r = g.round(g.swerved(d, 0));
    let under = g.shape(d, Some(&r), 0.0, &Finer::default());
    let motion = cross(g.plates[r.first].spin, d);
    let parting = if under.push < -0.05 { g.edge(&r) } else { f64::INFINITY };
    PlateFacts { plate: r.first as i32, motion, speed: 6.0 * long(motion), continent: under.crust > 0.5, parting }
}

/// What its craters come from, before its map is made.
pub fn crater_facts(env: &Environment, seed: u32, body: &PlanetBody, age: f64, kit: Kit, tides: f64) -> CraterFacts {
    let ground = ground_kind(env);
    CraterFacts {
        pressure: env.atmosphere.pressure,
        seed,
        regime: body.regime,
        age,
        gravity: body.gravity * 9.80665,
        water: kit.water,
        high: 0.0,
        ice: env.biome == Biome::Ice || body.regime == Regime::Ice,
        giant_moon: tides > 0.0,
        titan: ground == Some(GroundKind::Titan),
        dusty: ground == Some(GroundKind::Mars),
    }
}

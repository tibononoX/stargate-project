use core::f64::consts::PI;

use base::jobs::Pool;
use base::sums::{self, smooth};
use rules::bodies::system_bodies;
use rules::calendar::tidal_heat;
use rules::environment::{Environment, Made};
use rules::geology::{EARTH_HEAT, GlobeLand, globe_land, inner_heat};
use rules::history::{IceAges, TideRaiser, raisers_in, tides_of};
use rules::system::{PlanetBody, star_system};

use super::climate::{Winds, real_orbit, tropics_of};
use super::craters::{CraterFacts, crater_world};
use super::crew::Crew;
use super::fire::{LiveFire, live_fire, may_live};
use super::graded::{GradeFacts, graded_of};
use super::grain::grain_of;
use super::ice::line_of;
use super::kit::{Kit, kit_numbers, kit_of};
use super::land::{Crust, Raw, crater_facts};
use super::marks::{CanyonRuns, MarkFacts, Marks, marks_of};
use super::sea::Sea;
use super::stands::ice_cap;
use super::shapes::{ShapeFacts, Shapes, shapes_of};
use super::valleys::{ValleyFacts, Valleys, valleys_of};
use super::volcanoes::BigFacts;
use super::warmth::Warmths;
use super::water::{Hollow, Water, WaterFacts, oceans_of, water_of};
use super::ways::{CHANNELS, Grid, map_at};
use super::wet::{WET, inlets_of, wet_of};
use super::year::{Climate, ClimateFacts, climate_of};
use super::{GlobeMap, MapPlan, small_facts, wear_of};

/// What a world's map reads of its system: its year, days; what raises its tides; whether a big moon steadies its axis.
#[derive(Clone, Debug)]
pub struct MapOrbit {
    pub year_days: f64,
    pub raisers: Vec<TideRaiser>,
    pub steadied: bool,
    /// Its orbit's eccentricity, and when it is nearest its sun, radians of its year from its northern summer's solstice (`SystemBodies::round_of`;
    /// a planet of the Sun's its real one, `real_orbit`).
    pub round: (f64, f64),
}
/// A gate's world's, from its own system.
pub fn gate_orbit(env: &Environment, seed: u32) -> MapOrbit {
    let bodies = system_bodies(&star_system(env, seed), env, seed);
    let r = raisers_in(&bodies);
    // (The Earth goes round the Sun as it does; any other gate's world as its system's bodies go round.)
    let real = if env.world == Some(Made::Earth) { real_orbit("earth") } else { None };
    let round = real.unwrap_or_else(|| bodies.round_of(bodies.gate()));
    MapOrbit { year_days: bodies.system.orbit.period_days, raisers: r.raisers, steadied: r.steadied, round }
}

pub(super) struct World<'a> {
    pub env: &'a Environment,
    pub seed: u32,
    pub body: &'a PlanetBody,
    pub orbit: &'a MapOrbit,
    pub kit: Kit,
    pub crew: Crew<'a>,
}

/// The map of a world and what it was made from: `age` its star's, Gyr; `size` cells a face's side; `orbit` a gate's world's own (`gate_orbit`), or one of
/// its system's other planets' from that system.
pub fn globe_plan(env: &Environment, seed: u32, body: &PlanetBody, age: f64, size: usize, orbit: &MapOrbit, pool: Option<&Pool>) -> (GlobeMap, MapPlan) {
    let crew = Crew(pool);
    let w = World { env, seed, body, orbit, kit: kit_of(env, seed, body), crew };
    let (grid, tides) = (Grid::new(size, crew), tidal_heat(env, seed));
    let crust = Crust::new(globe_land(env, seed, body, age, None), seed, body, age, &grid, crew);
    let land = crust.ground.land;
    let heat = inner_heat(body.gravity, age, tides) / EARTH_HEAT;
    let big = BigFacts { seed, radius_km: body.radius_km, regime: body.regime, heat, shield: land.shield };
    let craters = crater_facts(env, seed, body, age, w.kit, tides);
    let mut raw = Raw::new(&crust, big, &craters, &grid, crew);
    let level = raw.level(land.sea, &grid);
    let warmths = Warmths::new(&w, &grid, |c| f64::from(raw.raw[c]) <= level, land.sea);
    let sea = Sea::new(&w, &grid, &crust, &mut raw, &warmths, (heat, level));
    let top = Top::new(&w, &grid, &crust, &mut raw, &warmths, &sea);
    Told { w, grid, crust, raw, warmths, sea, top, heat, craters }.told()
}

/// What the map's own stages leave that its end no longer has (`globe_steps`; the Ascended Editor's Planet Viewer, its plan's part 05, AV3): its
/// heights before its sea wore them and the level its sea stood at then, m; each cell's year and warmest season before its climate, its
/// latitude's at its sea, °C; its heights as its sea left them, over the sea's level then, before its climate, its water and its marks, m.
#[derive(Clone, Debug, PartialEq)]
pub struct Stages {
    pub raw: Vec<f32>,
    pub raw_level: f64,
    pub years: Vec<f32>,
    pub summers: Vec<f32>,
    pub worn: Vec<f32>,
    pub level: f64,
}

/// The map as `globe_plan` makes it, by the same stages in the same order, and what they leave that its end no longer has (`Stages`). Its map
/// and its plan are `globe_plan`'s to the bit (`globe_steps_are_globe_plan_s`): a stage changed in one is changed in the other.
pub fn globe_steps(env: &Environment, seed: u32, body: &PlanetBody, age: f64, size: usize, orbit: &MapOrbit, pool: Option<&Pool>) -> (GlobeMap, MapPlan, Stages) {
    let crew = Crew(pool);
    let w = World { env, seed, body, orbit, kit: kit_of(env, seed, body), crew };
    let (grid, tides) = (Grid::new(size, crew), tidal_heat(env, seed));
    let crust = Crust::new(globe_land(env, seed, body, age, None), seed, body, age, &grid, crew);
    let land = crust.ground.land;
    let heat = inner_heat(body.gravity, age, tides) / EARTH_HEAT;
    let big = BigFacts { seed, radius_km: body.radius_km, regime: body.regime, heat, shield: land.shield };
    let craters = crater_facts(env, seed, body, age, w.kit, tides);
    let mut raw = Raw::new(&crust, big, &craters, &grid, crew);
    let level = raw.level(land.sea, &grid);
    let warmths = Warmths::new(&w, &grid, |c| f64::from(raw.raw[c]) <= level, land.sea);
    let (before, (years, summers)) = (raw.raw.clone(), (0..grid.len()).map(|c| (warmths.year(c) as f32, warmths.summer(c) as f32)).unzip());
    let sea = Sea::new(&w, &grid, &crust, &mut raw, &warmths, (heat, level));
    let worn = raw.raw.iter().map(|v| (f64::from(*v) - sea.level) as f32).collect();
    let stages = Stages { raw: before, raw_level: level, years, summers, worn, level: sea.level };
    let top = Top::new(&w, &grid, &crust, &mut raw, &warmths, &sea);
    let (map, plan) = Told { w, grid, crust, raw, warmths, sea, top, heat, craters }.told();
    (map, plan, stages)
}

/// What lies on its land once that stands: its cells' numbers, its climate, its water and what that carved, its past climates' marks.
struct Top {
    cells: Vec<f32>,
    climate: Climate,
    tropics: f64,
    water: Water,
    raised: Vec<f32>,
    lowered: Vec<f32>,
    marks: Marks,
    valleys: Valleys,
    shapes: Shapes,
}
impl Top {
    fn new(w: &World<'_>, grid: &Grid, crust: &Crust, raw: &mut Raw, warmths: &Warmths, sea: &Sea) -> Top {
        let land = crust.ground.land;
        let tropics = if warmths.sunward.is_some() { 90.0 } else { tropics_of(w.body.day_hours, w.body.radius) };
        let above: Vec<f32> = raw.raw.iter().map(|v| (f64::from(*v) - sea.level) as f32).collect();
        // (Its oceans as its water finds them, from its heights as the map keeps them.)
        let ocean = oceans_of(&above.iter().map(|v| sums::round(f64::from(*v)) as f32).collect::<Vec<_>>(), grid);
        let climate = climate_of(&w.climate(grid, &above, &ocean, warmths, (land.lapse, tropics)), w.crew);
        let mut cells = cells_of(&above, &climate, &raw.mount);
        soften(&mut cells, grid.size);
        let iced: Vec<u8> = (0..grid.len()).map(|c| u8::from(sea.ice_lay.is_some_and(|lay| warmths.cold(c) >= lay))).collect();
        for (kind, _) in raw.kind.iter_mut().zip(&iced).filter(|(kind, iced)| **iced != 0 && **kind != Hollow::Rift) {
            *kind = Hollow::Ice;
        }
        let summer = |cells: &[f32]| -> Vec<f32> { climate.summer.iter().zip(channel(cells, 1)).map(|(s, t)| (f64::from(t) + f64::from(*s)) as f32).collect() };
        let wear: Vec<f32> = channel(&cells, 3).iter().map(|m| wear_of(f64::from(*m), land.young) as f32).collect();
        let mut water = water_of(&WaterFacts {
            grid,
            over: &channel(&cells, 0),
            rain: &channel(&cells, 2),
            summer: &summer(&cells),
            pet: &climate.pet,
            kind: &raw.kind,
            wear: &wear,
            liquid: w.kit.water,
            km: w.body.radius_km,
        });
        let raised = raise(&mut cells, &water, land.lapse);
        let winds = Winds { tropics, jets: climate.jets, retrograde: w.body.retrograde, sunward: warmths.sunward };
        let cut = Cut { w, grid, crust, raw, sea, climate: &climate, water: &water, cells: &cells, summer: &summer(&cells), iced: &iced, warmths, winds };
        let canyons = cut.canyons();
        let (ground, mountains) = (channel(&cells, 0), channel(&cells, 3));
        let facts = GradeFacts { grid, radius_km: w.body.radius_km, ground: &ground, mountains: &mountains, raised: &raised, canyon: &canyons.canyon, young: land.young };
        let lowered = graded_of(&water, &facts);
        lower(&mut cells, &mut water, &lowered, land.lapse);
        let cut = Cut { w, grid, crust, raw, sea, climate: &climate, water: &water, cells: &cells, summer: &summer(&cells), iced: &iced, warmths, winds };
        let (marks, valleys, shapes) = cut.told(&canyons);
        lay_loess(&mut cells, &marks, land.lapse);
        Top { cells, climate, tropics, water, raised, lowered, marks, valleys, shapes }
    }
}
impl World<'_> {
    fn climate<'a>(&self, grid: &'a Grid, above: &'a [f32], ocean: &'a [u8], warmths: &'a Warmths, (lapse, tropics): (f64, f64)) -> ClimateFacts<'a> {
        let (env, body) = (self.env, self.body);
        ClimateFacts {
            grid,
            above,
            ocean,
            lapse,
            zonal: &warmths.years,
            sunward: warmths.sunward,
            year: self.orbit.year_days,
            orbit: self.orbit.round,
            tilt: warmths.tilt,
            day_hours: body.day_hours,
            retrograde: body.retrograde,
            radius: body.radius,
            pressure: env.atmosphere.pressure,
            insolation: env.star.insolation,
            liquid: self.kit.water,
            plants: self.kit.plants,
            tropics,
            ground: super::year::ground_of(grid, above, ocean),
            radius_km: body.radius_km,
            seed: self.seed,
        }
    }
}

fn channel(cells: &[f32], k: usize) -> Vec<f32> {
    cells.iter().skip(k).step_by(CHANNELS).copied().collect()
}
/// So many places after the point.
fn to(v: f64, places: f64) -> f32 {
    (sums::round(v * places) / places) as f32
}
fn cells_of(above: &[f32], climate: &Climate, mount: &[f32]) -> Vec<f32> {
    let of = |c: usize| [to(f64::from(above[c]), 1.0), to(f64::from(climate.warmth[c]), 10.0), to(f64::from(climate.rain[c]).max(0.0), 1000.0), to(f64::from(mount[c]), 1000.0)];
    (0..above.len()).flat_map(of).collect()
}
/// Its rain a little smoothed over the cells round each of its face: what was worked out along a few ways.
fn soften(cells: &mut [f32], size: usize) {
    let fell = channel(cells, 2);
    for c in 0..fell.len() {
        let (i, j, f) = (c % size, c / size % size, c / size / size);
        let (mut sum, mut all) = (0.0, 0.0);
        for b in j.saturating_sub(1)..=(j + 1).min(size - 1) {
            for a in i.saturating_sub(1)..=(i + 1).min(size - 1) {
                let w = if a == i && b == j { 2.0 } else { 1.0 };
                sum += w * f64::from(fell[(f * size + b) * size + a]);
                all += w;
            }
        }
        cells[c * CHANNELS + 2] = to(sum / all, 1000.0);
    }
}
/// A cell's ground raised from `was` to `now`, m: a little cooler for it.
fn cooler(cells: &mut [f32], c: usize, (was, now): (f64, f64), lapse: f64) {
    let warmth = f64::from(cells[c * CHANNELS + 1]);
    cells[c * CHANNELS + 1] = to(warmth - (lapse * (now.max(0.0) - was.max(0.0))) / 1000.0, 10.0);
}
/// Where its rivers' rock settled: 1 where its ground is raised.
fn raise(cells: &mut [f32], water: &Water, lapse: f64) -> Vec<f32> {
    let of = |(c, ground): (usize, &f32)| {
        let (was, now) = (f64::from(cells[c * CHANNELS]), f64::from(*ground));
        if now <= was + 0.5 {
            return 0.0;
        }
        cells[c * CHANNELS] = to(now, 1.0);
        cooler(cells, c, (was, now), lapse);
        1.0
    };
    water.ground.iter().enumerate().map(of).collect()
}
/// Its land brought down to its great rivers, its water's ground with it, a little warmer.
fn lower(cells: &mut [f32], water: &mut Water, down: &[f32], lapse: f64) {
    for (c, down) in down.iter().enumerate().filter(|(_, v)| **v > 0.0) {
        let was = f64::from(cells[c * CHANNELS]);
        cells[c * CHANNELS] -= down;
        water.ground[c] = cells[c * CHANNELS];
        cooler(cells, c, (was, was - f64::from(*down)), lapse);
    }
}
/// Its loess laid over its land, once its rivers are cut: higher by it, a little cooler, smoother.
fn lay_loess(cells: &mut [f32], marks: &Marks, lapse: f64) {
    for (c, thick) in marks.loess.iter().map(|v| f64::from(*v)).enumerate().filter(|(_, v)| *v > 0.0) {
        let was = f64::from(cells[c * CHANNELS]);
        cells[c * CHANNELS] = to(was + thick, 1.0);
        cooler(cells, c, (was, was + thick), lapse);
        let mount = f64::from(cells[c * CHANNELS + 3]);
        cells[c * CHANNELS + 3] = to(mount * (1.0 - 0.6 * smooth(0.0, 150.0, thick)), 1000.0);
    }
}

/// What its marks, its valleys and its rivers' shapes are cut from.
struct Cut<'a> {
    w: &'a World<'a>,
    grid: &'a Grid,
    crust: &'a Crust,
    raw: &'a Raw,
    sea: &'a Sea,
    climate: &'a Climate,
    water: &'a Water,
    cells: &'a [f32],
    summer: &'a [f32],
    iced: &'a [u8],
    warmths: &'a Warmths,
    winds: Winds,
}
/// Its cells' numbers each on its own, and where its glaciers carved.
struct Lands {
    ground: Vec<f32>,
    warmth: Vec<f32>,
    rain: Vec<f32>,
    mountains: Vec<f32>,
    glacial: Vec<u8>,
    ice: Vec<[f32; 2]>,
}
impl Cut<'_> {
    fn lands(&self) -> Lands {
        let [ground, warmth, rain, mountains] = core::array::from_fn(|k| channel(self.cells, k));
        let lapse = self.crust.ground.land.lapse;
        let ice: Vec<[f32; 2]> = (0..self.grid.len()).map(|c| line_of(ice_cap(&self.sea.history, lapse, self.warmths.summer(c)), f64::from(rain[c]), lapse)).collect();
        // (Where its ice came down to its land's mean: under that, its rivers' own.)
        let came = |c: usize| self.raw.kind[c] == Hollow::Ice && f64::from(mountains[c]) > 0.1 && ground[c] >= ice[c][1];
        let glacial = (0..self.grid.len()).map(|c| u8::from(came(c))).collect();
        Lands { ground, warmth, rain, mountains, glacial, ice }
    }
    fn per_area(&self) -> f64 {
        (4.0 * PI * sums::pow(self.w.body.radius_km * 1000.0, 2.0)) / self.grid.total
    }
    fn facts<'a>(&'a self, l: &'a Lands) -> MarkFacts<'a> {
        MarkFacts {
            grid: self.grid,
            per_area: self.per_area(),
            ground: &l.ground,
            mountains: &l.mountains,
            rain: &l.rain,
            summer: self.summer,
            koppen: &self.climate.koppen,
            crust: &self.raw.crusts,
            edge: self.crust.plated().then_some(&self.crust.edges),
            water: self.water,
            glacial: &l.glacial,
            ice_lay: self.iced,
            history: &self.sea.history,
            winds: self.winds,
            canyon_bed: None,
            canyons: None,
        }
    }
    fn valleys(&self, l: &Lands, m: &Marks) -> Valleys {
        let (radius_km, history) = (self.w.body.radius_km, &self.sea.history);
        let facts = ValleyFacts {
            grid: self.grid,
            radius_km,
            spacing: ((PI / 2.0) * radius_km * 1000.0) / self.grid.size as f64,
            ground: &l.ground,
            mountains: &l.mountains,
            ice: &l.ice,
            per_area: self.per_area(),
            young: self.crust.ground.land.young,
            sea_fall: if history.ice_ages == IceAges::None { 0.0 } else { history.sea_fall },
            canyon: &m.canyon,
            dried: &m.dried,
        };
        valleys_of(self.water, &facts)
    }
    /// Its canyons, before its land comes down to its rivers: every river that might run in one, its valleys cut so; then only those their fall lets cut deep.
    fn canyons(&self) -> CanyonRuns {
        let lands = self.lands();
        let facts = self.facts(&lands);
        let might = facts.canyon_runs();
        if might.many == 0 {
            return might;
        }
        let bed = self.valleys(&lands, &marks_of(&MarkFacts { canyons: Some(&might), ..self.facts(&lands) })).bed;
        MarkFacts { canyon_bed: Some(&bed), ..facts }.canyon_runs()
    }
    fn told(&self, canyons: &CanyonRuns) -> (Marks, Valleys, Shapes) {
        let lands = self.lands();
        let marks = marks_of(&MarkFacts { canyons: Some(canyons), ..self.facts(&lands) });
        let valleys = self.valleys(&lands, &marks);
        let radius_km = self.w.body.radius_km;
        let shapes = shapes_of(
            self.water,
            &valleys,
            &ShapeFacts {
                grid: self.grid,
                radius_km,
                per_area: self.per_area(),
                ground: &lands.ground,
                mountains: &lands.mountains,
                rain: &lands.rain,
                warmth: &lands.warmth,
                summer: self.summer,
                plants: self.w.kit.plants,
                tides: tides_of(self.w.body.mass, radius_km, &self.w.orbit.raisers),
                ice_lay: self.iced,
            },
        );
        (marks, valleys, shapes)
    }
}

/// All of it, to be told as its map and its plan.
struct Told<'a> {
    w: World<'a>,
    grid: Grid,
    crust: Crust,
    raw: Raw,
    warmths: Warmths,
    sea: Sea,
    top: Top,
    heat: f64,
    craters: CraterFacts,
}
impl Told<'_> {
    fn told(self) -> (GlobeMap, MapPlan) {
        let Told { w, grid, crust, raw, warmths, sea, top, heat, craters } = self;
        let (n, sunward) = (grid.len(), warmths.sunward);
        // (A small moon's heights are over its lowest place, as a dry world's are: its sphere there, so that its land stands where its shape has it.)
        let radius_km = w.body.radius_km + if crust.ground.rock.is_some() { sea.level / 1000.0 } else { 0.0 };
        let land: GlobeLand = crust.ground.land;
        let wet = wet_of(&top.water, &top.cells, &top.marks, &grid, radius_km);
        let kit = kit_numbers(w.kit, &top.cells, &top.climate.cells, w.env, w.seed);
        let marks = &top.marks;
        let plan = MapPlan {
            ground: crust.ground,
            volcanoes: raw.volcanoes,
            craters: raw.craters,
            volcanic: raw.volcanic,
            seed: w.seed,
            heat,
            gravity: w.body.gravity,
            level: sea.graded,
            standing: sea.standing,
            shelves: sea.shelves.as_flattened().to_vec(),
            shore: sea.shore,
            tropics: top.tropics,
            jets: top.climate.jets,
            retrograde: w.body.retrograde,
            base_rain: channel(&top.climate.cells, 3),
            summers: warmths.summers,
            sunward,
            history: sea.history,
            settled: top.water.ground.clone(),
            raised: top.raised,
            lowered: top.lowered,
            surface: inlets_of(&wet, &top.cells, &grid),
            salt: wet.iter().skip(2).step_by(WET).copied().collect(),
            lakes: (0..n).map(|c| if !top.water.is_ocean(c) && top.water.stands(c) { 1.0 } else { 0.0 }).collect(),
            benches: (0..n).flat_map(|c| [marks.bench[c], marks.bench_base[c], marks.bench_top[c], marks.bench_step[c]]).collect(),
            mantle: (0..n).flat_map(|c| [marks.loess[c], marks.domes[c], marks.scab[c], sea.stands[c]]).collect(),
            water: top.water,
            valleys: top.valleys,
            shapes: top.shapes,
            grain: grain_of(&grid, &channel(&top.cells, 0), &channel(&top.cells, 3), w.crew),
            marks: top.marks,
            weather: top.climate.table.as_mapped(&top.cells),
        };
        let craters = crater_world(&CraterFacts { high: kit.high, ..craters });
        let fires = fires_of(&plan, &top.cells, grid.size, kit.no_water < 0.5, w.crew);
        let map = GlobeMap {
            size: grid.size,
            cells: top.cells,
            land,
            radius_km,
            history: sea.history,
            water: plan.water.channels.clone(),
            wet,
            climate: top.climate.cells,
            sunward,
            kit,
            craters,
            fires,
        };
        (map, plan)
    }
}
/// Its live volcanoes, its big ones, then its arcs' and its rifts' small ones all over it.
fn fires_of(plan: &MapPlan, cells: &[f32], size: usize, water: bool, crew: Crew<'_>) -> Vec<LiveFire> {
    let facts = small_facts(plan);
    let spots = facts.spots([0.0, 1.0, 0.0], PI, 0.5, true);
    let small = crew.fill(spots.len(), |k| facts.at(spots[k]));
    let live: Vec<_> = plan.volcanoes.iter().copied().chain(small.into_iter().flatten()).filter(may_live).collect();
    let high_at = |d| f64::from(map_at(cells, size, d)[0]);
    crew.fill(live.len(), |k| live_fire(&live[k], plan.ground.radius_km, high_at, water)).into_iter().flatten().collect()
}

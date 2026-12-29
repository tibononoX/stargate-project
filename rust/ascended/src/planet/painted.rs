//! The Planet Viewer's pictures of a world's map, a step at a time (docs/ascended-editor-plan/05-the-planet-viewer.md): what each step left in each
//! of its cells, or worked out again from its plates at each pixel; what is told of a place under the pointer; its rivers as lines.
use world::map::Stages;
use world::map::lattices::Places;
use world::map::plates::{Finer, Meet};
use world::map::ways::{V3, cell_of, face_way};
use world::map::{WET, covers::QuickBiome};
use world::worlds::Mapped;

use super::{CRUST, FACES, HEIGHTS, Here, ICE, MARKS, MEETS, SHAPES, SHELVES, Step, VALLEYS, WARMTH, WATERS, coloured, covered, hue, mix, scaled};
use super::{HIGH, WIDE, way_at};

/// A moment of its year: how far through it from its north's spring equinox (0 to 1); how much later its south's is (`Tones::later`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct When {
    pub phase: f64,
    pub later: f64,
}

/// A cell's warmth (°C) and rain (m a year) at a moment, as the game's own year of a place has them (`numbers::trees::place_of`, `forms::year::through`'s
/// sum): its year's mean, how much warmer its warmest moment is, its rain's season and its driest moment, from its map; in its south, as much later.
pub fn at_moment(map: &world::map::GlobeMap, c: usize, south: bool, when: When) -> (f64, f64) {
    let at = |list: &[f32], k: usize| f64::from(list[4 * c + k]);
    let p = world::numbers::trees::place_of(at(&map.cells, 1), at(&map.climate, 0), at(&map.cells, 2), at(&map.climate, 1), at(&map.climate, 2), 1.0);
    let phase = when.phase + if south { when.later } else { 0.0 };
    let a = 2.0 * std::f64::consts::PI * (phase - 0.25);
    let f = |v: [f64; 4]| (v[0] + v[1] + v[2] + v[3]) / 4.0 + (v[0] - v[2]) / 2.0 * a.cos() + (v[1] - v[3]) / 2.0 * a.sin() + (v[0] - v[1] + v[2] - v[3]) / 4.0 * (2.0 * a).cos();
    (f(p.warmth), f(p.rain).max(0.0))
}

/// What the map holds at a cell, as `coloured` reads it (at a moment of its year: its warmth and rain then).
pub fn here_of(mapped: &Mapped, c: usize, d: V3, when: Option<When>, most: f32) -> Here {
    let map = &mapped.map;
    let cell = |k: usize| f64::from(map.cells[c * 4 + k]);
    let w = &map.water[c * 4..c * 4 + 4];
    let (warmth, rain) = match when {
        Some(when) => at_moment(map, c, world::other_world::lat_lon_on_planet(mapped.facts.seed, d)[0] < 0.0, when),
        None => (cell(1), cell(2)),
    };
    let river = f64::from(w[2]).max(0.0).ln_1p() / f64::from(most.max(1.0)).ln_1p();
    Here { high: cell(0), warmth, rain, mountains: cell(3), sea: cell(0) <= 0.0 && map.wet[c * WET] >= -0.5, standing: f64::from(w[0]), salt: w[1] > 0.5, river }
}

/// What its map's own stages left, made again stage by stage as the game makes its map (`globe_steps`, its map `Mapped`'s to the bit).
pub fn stages(mapped: &Mapped) -> Stages {
    let f = &mapped.facts;
    world::map::globe_steps(&f.env, f.seed, &f.body, f.system.star.age, mapped.map.size, &f.orbit, None).2
}

/// A step's picture of a world's map: four bytes a pixel, rows from its north pole (at a moment of its year, for warmth and rain); a stage's own
/// (`Step::staged`) from `stages`, grey without.
pub fn painted(step: Step, mapped: &Mapped, when: Option<When>, stages: Option<&Stages>) -> Vec<u8> {
    let map = &mapped.map;
    let covers = (step == Step::Covers).then(|| world::numbers::covers::covers_of(map));
    let most = most_flow(map);
    let mut out = vec![255u8; WIDE * HIGH * 4];
    for (p, px) in out.chunks_exact_mut(4).enumerate() {
        let d = way_at(mapped.facts.seed, [p % WIDE, p / WIDE]);
        let c = cell_of(d, map.size);
        let rgb = match step {
            Step::Cells => {
                let (face, j, i) = (c / (map.size * map.size), (c / map.size) % map.size, c % map.size);
                mix(FACES[face], [255, 255, 255], if (i + j) % 2 == 0 { 0.0 } else { 0.35 })
            }
            Step::Plates | Step::Meet | Step::Continents | Step::Raw => plated(step, &mapped.plan, d),
            Step::Zonal => stages.map_or([90, 90, 90], |s| scaled(&WARMTH, f64::from(s.years[c]))),
            Step::Worn => stages.map_or([90, 90, 90], |s| scaled(&HEIGHTS, f64::from(s.worn[c]))),
            Step::Covers => covers.as_ref().and_then(|v| v.get(c).copied().flatten()).map_or([20, 50, 100], covered),
            Step::Shelves | Step::Valleys | Step::Shapes | Step::Marks | Step::Ice => marked(step, mapped, c),
            Step::Lit => super::lit::coloured(mapped, &super::near::Kept::new(), 0, d, super::lit::STAR),
            Step::Added | Step::Coast => super::levels::whole(step, mapped, d),
            Step::Volcanoes => super::fiery::ground(&mapped.plan, c, coloured(Step::Sea, &here_of(mapped, c, d, None, most)).unwrap_or([0, 0, 0])),
            _ => coloured(step, &here_of(mapped, c, d, when.filter(|_| step.seasonal()), most)).unwrap_or([0, 0, 0]),
        };
        px[..3].copy_from_slice(&rgb);
    }
    out
}
/// Each cell's cover, the game's own (`covers_of`).
pub fn covers(mapped: &Mapped) -> Vec<Option<QuickBiome>> {
    world::numbers::covers::covers_of(&mapped.map)
}
/// Its greatest river's flow, as its map keeps it.
pub fn most_flow(map: &world::map::GlobeMap) -> f32 {
    map.water.chunks_exact(4).map(|w| w[2]).fold(1.0_f32, f32::max)
}

/// What its plates make at a place: whose plate, where they meet, its crust, its land before its sea.
pub fn plated(step: Step, plan: &world::map::MapPlan, d: V3) -> [u8; 3] {
    let g = &plan.ground;
    let round = (!g.plates.is_empty()).then(|| g.round(g.swerved(d, 0)));
    let facts = plan.place_at(d);
    match step {
        Step::Plates => round.map_or([150, 150, 150], |r| hue(r.first, if facts.crust > 0.5 { 0.9 } else { 0.65 })),
        Step::Meet => {
            let ground = mix(scaled(&CRUST, facts.crust), MEETS[6].0, 0.5);
            let near = (1.0 - facts.edge / 300.0).clamp(0.0, 1.0);
            match meet_of(facts.meet) {
                Some(k) => mix(ground, MEETS[k].0, near),
                None => ground,
            }
        }
        Step::Continents => scaled(&CRUST, facts.crust),
        _ => {
            let deep = f64::from(world::map::ways::map_at(&plan.shelves, world::map::side_of(plan.shelves.len() / 4), d)[3]);
            let shape = g.shape(d, round.as_ref(), deep, &Finer::default());
            scaled(&HEIGHTS, shape.raw - plan.level)
        }
    }
}
/// Which of `MEETS` an edge is.
fn meet_of(meet: u8) -> Option<usize> {
    [Meet::Range, Meet::Coast, Meet::Arc, Meet::Trench, Meet::Ridge, Meet::Rift].iter().position(|m| *m as u8 == meet)
}

/// What a cell's land kept of its sea's shelves, its valleys, its rivers' shapes, its marks, its last ice age.
fn marked(step: Step, mapped: &Mapped, c: usize) -> [u8; 3] {
    let (map, plan) = (&mapped.map, &mapped.plan);
    let high = f64::from(map.cells[c * 4]);
    let sea = high <= 0.0 && map.wet[c * WET] >= -0.5;
    let land = SHELVES[3].0;
    let sea_dark = WATERS[0].0;
    match step {
        Step::Shelves if sea => {
            let s = &plan.shelves[c * 4..c * 4 + 4];
            let (brink, floor) = (f64::from(s[1]), f64::from(s[3]));
            SHELVES[if -high < brink.max(50.0) {
                0
            } else if -high < 0.9 * floor {
                1
            } else {
                2
            }]
            .0
        }
        Step::Shelves => land,
        Step::Ice if sea => ICE[if -high < plan.history.sea_fall { 0 } else { 2 }].0,
        Step::Ice => ICE[if plan.valleys.glacial[c] != 0 { 1 } else { 3 }].0,
        _ if sea => sea_dark,
        Step::Valleys if plan.valleys.runs(c) && plan.valleys.glacial[c] != 0 => VALLEYS[2].0,
        Step::Valleys if plan.valleys.runs(c) => mix(VALLEYS[0].0, VALLEYS[1].0, (f64::from(plan.valleys.side[c]) / 0.15).sqrt()),
        Step::Valleys => VALLEYS[3].0,
        Step::Shapes => match (plan.shapes.pattern[c], plan.shapes.district[c]) {
            (p @ 1..=4, _) => SHAPES[usize::from(p) - 1].0,
            (_, d @ 1..=2) => SHAPES[3 + usize::from(d)].0,
            _ => SHAPES[6].0,
        },
        _ => MARKS[usize::from(plan.marks.kind[c]).min(MARKS.len() - 1)].0,
    }
}

/// Its rivers as lines: from each cell's middle to the next one down, where so much flows (m³/s), its flow against its greatest (0 to 1).
pub fn rivers(mapped: &Mapped, least: f32) -> Vec<(V3, V3, f32)> {
    let (water, size) = (&mapped.plan.water, mapped.map.size);
    let middle = |c: usize| {
        let at = |k: usize| (k as f64 + 0.5) / size as f64;
        face_way(c / size / size, at(c % size), at(c / size % size))
    };
    let most = water.flow.iter().copied().fold(1.0_f32, f32::max).ln_1p();
    let mut out = Vec::new();
    for (c, flow) in water.flow.iter().enumerate() {
        let to = water.down.get(c).copied().unwrap_or(-1);
        let to = if to >= 0 { to } else { water.into.get(c).copied().unwrap_or(-1) };
        if *flow >= least && to >= 0 && to as usize != c && f64::from(mapped.map.cells[c * 4]) > 0.0 {
            out.push((middle(c), middle(to as usize), flow.ln_1p() / most));
        }
    }
    out
}

/// What is told of a place: its latitude and longitude, its cell, and what each step left there; the step's own first (`covers`: its map's,
/// `covers_of`, made once; at a moment of its year, its warmth and rain then too).
pub fn told(step: Step, mapped: &Mapped, covers: &[Option<QuickBiome>], d: V3, (when, stages): (Option<When>, Option<&Stages>)) -> Vec<(String, String)> {
    let (map, plan) = (&mapped.map, &mapped.plan);
    let [lat, lon] = world::other_world::lat_lon_on_planet(mapped.facts.seed, d).map(f64::to_degrees);
    let c = cell_of(d, map.size);
    let cell = |k: usize| f64::from(map.cells[c * 4 + k]);
    let facts = plan.place_at(d);
    let g = &plan.ground;
    let plate = (!g.plates.is_empty()).then(|| g.round(g.swerved(d, 0)).first);
    let mut lines =
        vec![("Place".to_string(), format!("{lat:.2}, {lon:.2}")), ("Cell".to_string(), format!("{} of face {}", c % (map.size * map.size), c / (map.size * map.size) + 1))];
    let named = |list: &[([u8; 3], &str)], k: usize| list.get(k).map_or("", |n| n.1).to_string();
    let then = when.map(|w| at_moment(map, c, lat < 0.0, w));
    let mut own: Vec<(Step, String, String)> = vec![
        (Step::Plates, "Plate".into(), plate.map_or_else(|| "one crust".to_string(), |p| format!("{}", p + 1))),
        (Step::Meet, "Its plates there".into(), format!("{} · {:.0} km from their edge", meet_of(facts.meet).map_or("no edge", |k| MEETS[k].1), facts.edge)),
        (Step::Continents, "Crust".into(), format!("{:.2}", facts.crust)),
        (Step::Volcanoes, "Volcano".into(), super::fiery::under(mapped, d).unwrap_or_else(|| "none".into())),
        (
            Step::Volcanoes,
            "Small volcanoes".into(),
            match plan.volcanic.get(c).copied().unwrap_or(0) {
                v if v & world::map::VENTS != 0 => "may hold an arc's or a rift's vents".into(),
                v if v & world::map::DEEP != 0 => "may hold seamounts".into(),
                _ => "none".into(),
            },
        ),
        (Step::Sea, "Height".into(), format!("{:.0} m over its sea", cell(0))),
        (Step::Shelves, "Its shelf".into(), format!("ends {:.0} m down", plan.shelves[c * 4 + 1])),
        (Step::Mountains, "Mountainous".into(), format!("{:.2}", cell(3))),
        (Step::Warmth, "Warmth".into(), format!("{:.1} °C", cell(1))),
        (Step::Rain, "Rain".into(), format!("{:.2} m a year", cell(2))),
        (Step::Water, "Water".into(), format!("{:.1} m deep · flow {:.0} m³/s", map.water[c * 4], plan.water.flow[c])),
        (
            Step::Valleys,
            "Valley".into(),
            if plan.valleys.runs(c) {
                format!(
                    "its sides a slope of {:.3}, its floor {:.0} m wide{}",
                    plan.valleys.side[c],
                    2.0 * plan.valleys.floor[c],
                    if plan.valleys.glacial[c] != 0 { format!(", in a glacier's trough {:.0} m wide", 2.0 * plan.valleys.trough[c]) } else { String::new() }
                )
            } else {
                "none".into()
            },
        ),
        (
            Step::Shapes,
            "River".into(),
            match plan.shapes.pattern[c] {
                p @ 1..=4 => named(&SHAPES, usize::from(p) - 1),
                _ => "none".into(),
            },
        ),
        (Step::Marks, "Mark".into(), named(&MARKS, usize::from(plan.marks.kind[c]))),
    ];
    if let Some((warmth, rain)) = then {
        // (Each right after its year's.)
        for (step, name, v) in [(Step::Warmth, "Warmth then", format!("{warmth:.1} °C")), (Step::Rain, "Rain then", format!("{rain:.2} m a year"))] {
            let at = own.iter().position(|(s, ..)| *s == step).map_or(own.len(), |k| k + 1);
            own.insert(at, (step, name.into(), v));
        }
    }
    if let Some(s) = stages {
        own.push((Step::Raw, "Before its sea".into(), format!("{:.0} m over the level its sea was drawn to, its cell's", f64::from(s.raw[c]) - s.raw_level)));
        own.push((Step::Zonal, "By latitude".into(), format!("its year {:.1} °C, its summer {:.1} °C", s.years[c], s.summers[c])));
        own.push((Step::Worn, "As its sea left it".into(), format!("{:.0} m over its sea", s.worn[c])));
    }
    if let Some(q) = covers.get(c).copied().flatten() {
        own.push((Step::Covers, "Cover".into(), crate::families::rows::words(&format!("{q:?}"))));
    }
    own.sort_by_key(|(s, ..)| *s != step);
    lines.extend(own.into_iter().map(|(_, a, b)| (a, b)));
    lines
}

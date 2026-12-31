//! A small moon's shape against today's (web/src/tuner/camera/rock.ts `rockShape`, `rockRadius` without its craters; written down from it on 2026-12-21, as
//! today's answers keep none): its axes and how far its ground is along seven ways, for five moons of three systems. Then its land as the generator makes it
//! stands where its shape has it: its map, and its squares at each of its levels. Its craters as its stream draws them, against today's, given today's surface.
//! None of a world's hills on it. Where one comes down on it, looked for on no finer ground than it has.
#![allow(clippy::unwrap_used)]

mod common;

use std::sync::Arc;

use base::jobs::Pool;
use world::map::craters::{CRATER_SHAPE, CraterSurface, complex_from, shallower};
use world::map::crew::Crew;
use world::map::place::Finest;
use world::map::rock::{self, RockShape};
use world::map::ways::face_way;
use world::tiles::finest::Underfoot;
use world::tiles::{Lists, SIDE, TILE, TileKey, TileNumbers, finest, level_size};
use world::worlds::{Facts, Mapped, Which};

/// The ways asked, in the moon's own (its prime meridian, east, its axis): any length.
const WAYS: [[f64; 3]; 7] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.3, -0.5, 0.8], [-0.6, 0.2, -0.7], [0.1, 0.9, -0.4]];

struct Today {
    seed: u32,
    which: &'static str,
    own: u32,
    radius: f64,
    axes: [f64; 3],
    /// How far its ground is from its middle along each of `WAYS`, m.
    base: [f64; 7],
}
#[rustfmt::skip]
const TODAY: [Today; 5] = [
    Today { seed: 3000, which: "planet-3000-1-1", own: 242_640_242, radius: 12_200.0,
        axes: [1.2119591545260826, 1.007108047929485, 0.8192867854605064],
        base: [14564.07144054833, 11677.201363613707, 9828.029222561596, 13916.164587868767, 10593.98819150735, 10687.334686184458, 11198.952648209417] },
    Today { seed: 3000, which: "planet-3000-2-1", own: 1_771_589_511, radius: 23_700.0,
        axes: [1.2243057560388255, 0.9583643683606495, 0.8522744130087171],
        base: [29671.728994403187, 22191.287830540394, 20362.58061914211, 30060.845317355783, 21636.49163168781, 23222.326132488986, 21613.995820541404] },
    Today { seed: 3000, which: "planet-3000-7-2", own: 582_557_099, radius: 125_000.0,
        axes: [1.1185248000695949, 0.9880133972393065, 0.9048811653137366],
        base: [138457.13747301698, 121351.60267776494, 111252.87643940894, 137212.9199231028, 115372.45087331408, 120128.14017705417, 120166.05387150087] },
    Today { seed: 107, which: "planet-107-3-moon-3", own: 1_220_201_774, radius: 180_000.0,
        axes: [1.089958379073732, 0.9881576917264675, 0.9284613510382527],
        base: [192642.76014619868, 177183.16691668506, 167078.23471027758, 195777.0515644887, 171281.2463679931, 175993.0716724971, 174476.1607664218] },
    Today { seed: 66, which: "planet-66-6-2", own: 2_122_966_021, radius: 18_100.0,
        axes: [1.1883181447780817, 1.0075053104626077, 0.8352566221106656],
        base: [20659.9888045813, 17513.755207648057, 15056.774756965968, 20953.385788664862, 16062.58020641229, 16255.072241891152, 16410.12989527343] },
];

#[test]
fn a_small_moon_s_shape_is_today_s() {
    for t in &TODAY {
        let facts = Facts::new(Which::named(t.seed, t.which).unwrap()).unwrap();
        assert_eq!((facts.seed, facts.body.radius_km * 1000.0), (t.own, t.radius), "{}", t.which);
        let rock = RockShape::new(facts.seed, t.radius);
        for (ours, today) in rock.axes.iter().zip(t.axes) {
            assert!((ours - today).abs() < 1e-12, "{}: axes {:?}", t.which, rock.axes);
        }
        for (way, today) in WAYS.iter().zip(t.base) {
            let ours = rock.radius * rock.base_of(*way);
            assert!((ours - today).abs() < 1e-9 * today, "{} along {way:?}: {ours} m, today {today} m", t.which);
        }
    }
}

/// Today's craters of three of them (`rockShape`'s, by today's surface: its age, its rate, ice or not, its pull, m/s²): how many, the first three's ways,
/// widths (km) and depths (m), the last's way and width, all their widths and depths summed.
struct Craters {
    which: &'static str,
    surface: (f64, f64, bool, f64),
    count: usize,
    first: [([f64; 3], f64, f64); 3],
    last: ([f64; 3], f64),
    sums: [f64; 2],
}
#[rustfmt::skip]
const CRATERS: [Craters; 3] = [
    Craters { which: "planet-3000-1-1", surface: (4.0, 0.8497530270544431, false, 0.0076688003), count: 161,
        first: [([-0.9166205381392429, -0.013502589888568908, -0.3995303106494248], 10.980000000000002, 1990.6474360266275),
            ([0.3507396747744979, -0.7843262607137663, 0.5116776302456856], 10.391869149023684, 845.234050786541),
            ([-0.9514531696752832, 0.23970359277958497, 0.19307784317061305], 9.075804297943103, 1069.0752283600068)],
        last: ([0.25220664681486615, -0.474413315750324, -0.8434001500718296], 0.8548088491775726), sums: [278.552851184708, 31536.62455202106] },
    Craters { which: "planet-3000-7-2", surface: (4.0, 2.8090314277064232, false, 0.07335374199999999), count: 205,
        first: [([-0.2673216960807758, 0.909120689568247, 0.3194349426776171], 112.5, 8285.049777325341),
            ([-0.7256174513365579, 0.5106652995076646, 0.4611943908967078], 108.18480772409342, 10214.032344588888),
            ([0.8591638526821719, -0.265678515268781, -0.4373241369612515], 96.14657889828341, 11004.992818146331)],
        last: ([0.8108273134062731, -0.5842305005537645, 0.035125347785651684], 8.75398712600204), sums: [3647.781067691025, 397750.36902409873] },
    Craters { which: "planet-107-3-moon-3", surface: (3.16, 2.581286401312623, true, 0.090417313), count: 19,
        first: [([-0.10211976046284164, -0.9931687588275775, -0.05645680660381913], 120.73638655913717, 13790.217449281216),
            ([-0.9930429760415337, 0.09675659304151223, 0.06711042718961835], 91.87490737629935, 4498.34754440029),
            ([0.04029968302079578, 0.7545044847910545, 0.6550564235076308], 70.20065395253336, 3189.815351345182)],
        last: ([-0.13471949418396817, -0.8132145135154064, -0.5661561735905707], 12.833288777067397), sums: [596.5735598786584, 49844.56256195635] },
];

/// Its craters as its stream draws them are today's, given today's surface: how many, each one's way and width, how worn (its depth as today's `rockShape`
/// lays it). On its map, its world's own surface, by the shared crater rule (`a_small_moon_s_land_stands_where_its_shape_has_it`).
#[test]
fn a_small_moon_s_craters_are_today_s() {
    for t in &CRATERS {
        let which = Which::named(if t.which.contains("-107-") { 107 } else { 3000 }, t.which).unwrap();
        let facts = Facts::new(which).unwrap();
        let rock = RockShape::new(facts.seed, facts.body.radius_km * 1000.0);
        let (age, rate, ice, gravity) = t.surface;
        let km = rock.radius / 1000.0;
        let drawn = rock.craters(facts.seed, CraterSurface { age, rate }, rock::CRATERS_FROM * km);
        let deep = |c: &rock::Drawn| {
            let soft = if ice { CRATER_SHAPE.soft_on_ice } else { 1.0 };
            CRATER_SHAPE.deep * 1000.0 * c.wide * c.worn * soft * shallower(c.wide, complex_from(gravity, ice))
        };
        let near = |a: f64, b: f64| (a - b).abs() <= 1e-9 * b.abs().max(1.0);
        assert_eq!(drawn.len(), t.count, "{}", t.which);
        for (c, (way, wide, depth)) in drawn.iter().zip(t.first) {
            assert!(c.way.iter().zip(way).all(|(a, b)| near(*a, b)) && near(c.wide, wide) && near(deep(c), depth), "{}: {c:?}, today {way:?} {wide} {depth}", t.which);
        }
        let last = drawn.last().unwrap();
        assert!(last.way.iter().zip(t.last.0).all(|(a, b)| near(*a, b)) && near(last.wide, t.last.1), "{}: the last {last:?}", t.which);
        let sums = [drawn.iter().map(|c| c.wide).sum::<f64>(), drawn.iter().map(deep).sum()];
        assert!(near(sums[0], t.sums[0]) && near(sums[1], t.sums[1]), "{}: {sums:?}, today {:?}", t.which, t.sums);
    }
}

/// Its map and its squares, each so far from its middle as its shape and its craters have it there: its heights over its lowest place, its sphere's
/// radius there.
#[test]
fn a_small_moon_s_land_stands_where_its_shape_has_it() {
    let pool = Pool::for_this_computer();
    let (mut lists, mut tile) = (Lists::default(), TileNumbers::default());
    let angle = |a: [f64; 3], b: [f64; 3]| (a[0] * b[0] + a[1] * b[1] + a[2] * b[2]).clamp(-1.0, 1.0).acos();
    for (which, levels, many) in [("planet-3000-1-1", 0, 260), ("planet-3000-7-2", 2, 259)] {
        let m = Mapped::new(Arc::new(Facts::new(Which::named(3000, which).unwrap()).unwrap()), Crew(Some(&pool)));
        let rock = m.plan.ground.rock.unwrap();
        // (Its craters by its world's rule, its surface its own and from 0.07 of its sphere's radius at its lowest, not of its mean: as many as the most on 12.2 km, 161 today.)
        assert_eq!(m.plan.craters.len(), many, "{which}");
        let sphere = m.map.radius_km * 1000.0;
        let laid = |d: [f64; 3], cell: f64| rock.radius + rock.height(d) + m.plan.craters.iter().map(|v| v.rise(angle(d, v.at), cell)).sum::<f64>();
        let (size, mut worst) = (m.map.size, 0.0f64);
        for c in (0..6 * size * size).step_by(7) {
            let at = |k: usize| (k as f64 + 0.5) / size as f64;
            let d = face_way(c / size / size, at(c % size), at(c / size % size));
            worst = worst.max((sphere + f64::from(m.map.cells[4 * c]) - laid(d, std::f64::consts::FRAC_PI_2 / size as f64)).abs());
        }
        assert!(worst < 1.0, "{which}: its map {worst} m off its shape");
        assert_eq!(finest(m.map.radius_km), levels, "{which}");
        let mut apart = 0.0f64;
        // (Its finest squares: a coarser one's cell is the mean of the next one's sixteen, `tests/levels.rs`.)
        for level in levels.max(1)..=levels {
            let key = TileKey { level, face: 2, i: level_size(level) / TILE / 2, j: 1 };
            m.tile(key, &mut lists, &mut tile);
            // (No river of its map told, which its ground never reads: all of them were up to 200 MB a square, ticket 257.)
            assert!(lists.texels.len() < 10_000, "{which}: {} told for a square", lists.texels.len());
            for (row, col) in (0..SIDE).flat_map(|r| (0..SIDE).map(move |c| (r, c))) {
                let at = |k: u32, c: usize| (f64::from(k * TILE) + c as f64 - 0.5) / f64::from(level_size(level));
                let d = face_way(2, at(key.i, col), at(key.j, row));
                let over = f64::from(tile.land[4 * (row * SIDE + col)]) - (laid(d, std::f64::consts::FRAC_PI_2 / f64::from(level_size(level))) - sphere);
                apart = apart.max(over.abs());
            }
        }
        assert!(apart < 1.0, "{which}: its squares {apart} m off its shape");
        println!("{which}: its map {worst:.2} m off its shape and craters at most, its squares {apart:.3} m");
    }
}

/// Seed 107's smallest moon, 180 km in its planet's sky, is that size as its own world too (BUGS.md, 2026-12-21: "162 km as its own world"; closed
/// as no fault, the owner, 2026-12-22): its land stands 180 km from its middle on the mean, as its sky's ball does; 162 km is its map's sphere,
/// at its lowest place, which its heights stand over (`making.rs`), the radius one stands on it by.
#[test]
fn a_small_moon_is_one_size_in_a_sky_and_as_its_own_world() {
    let pool = Pool::for_this_computer();
    let m = Mapped::new(Arc::new(Facts::new(Which::named(107, "planet-107-3-moon-3").unwrap()).unwrap()), Crew(Some(&pool)));
    let sphere = m.map.radius_km * 1000.0;
    let cells = 6 * m.map.size * m.map.size;
    let mean = (0..cells).map(|c| sphere + f64::from(m.map.cells[4 * c])).sum::<f64>() / cells as f64;
    println!("its map's sphere {:.1} km, its land {:.1} km from its middle on the mean", sphere / 1000.0, mean / 1000.0);
    assert!((mean - 180_000.0).abs() < 3600.0 && sphere < mean - 10_000.0, "{sphere} {mean}");
}

/// The place one comes down at is looked for on the finest ground its world has: a planet's fourth level; on a small moon, whose squares of that level
/// are some 35 m wide and take seconds each to make, no finer than it is ever drawn (12 of them took 87 s on a moon of 12 km, and another planet's
/// moon was never ready for who flew there, 2026-12-30).
#[test]
fn a_small_moon_is_come_down_on_by_the_ground_it_has() {
    let pool = Pool::for_this_computer();
    for (which, level) in [("planet-3000-1-1", 1), ("planet-3000-2-1", 1), ("planet-3000-7-2", 2)] {
        let m = Mapped::new(Arc::new(Facts::new(Which::named(3000, which).unwrap()).unwrap()), Crew(Some(&pool)));
        assert_eq!(finest(m.map.radius_km).max(1), level, "{which}");
        let mut under = Underfoot::new(&m.plan, &m.map, &m.planes, true, Crew(Some(&pool)));
        under.tilt_at(face_way(2, 0.4, 0.6));
        let made = under.into_tiles();
        assert!(!made.is_empty() && made.iter().all(|(key, _)| key.level == level), "{which}: {:?}", made.iter().map(|t| t.0).collect::<Vec<_>>());
    }
}

/// None of a world's hills on a small moon (world/rules/relief.wgsl `hilly_`): its relief nothing and its slopes none, at any land, by any climate; the same
/// airless world's 300 km or more round has them.
#[test]
fn a_small_moon_has_no_hills() {
    let (mut world, lattices) = common::given("airless");
    assert!(world.R_ >= 300_000.0);
    let most = |world: &world::given::World_| {
        let mut s = world::land::one::State::new(world, &lattices);
        common::points(world, 2000)
            .iter()
            .map(|p| {
                let v = s.slopesHere(p.q, p.land, p.over, p.climate, 2.0, 150.0, p.up, p.lies);
                s.reliefHere(p.q, p.land, p.over, p.climate, 2.0, 6.0, p.up, p.lies).abs().max(v.x.abs().max(v.y.abs()).max(v.z.abs()))
            })
            .fold(0.0f32, f32::max)
    };
    let big = most(&world);
    world.R_ = 125_000.0;
    let small = most(&world);
    println!("the most relief or slope: {big} on the world as given, {small} on a small moon");
    assert!(big > 10.0 && small == 0.0, "{big}, {small}");
}

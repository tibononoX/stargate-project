//! One wind for all, by the world's belts and its season, and what the weather keeps of its climate (docs/systems/weather-and-ground.md).
#![allow(clippy::unwrap_used)]
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::bytemuck::Zeroable;
use base::jobs::{Need, Pool};
use base::num::V3 as Three;
use world::given::Frame;
use world::map::ways::{V3, dot, face_way};
use world::moment::{At, Chart, Under, View};
use world::weather::{Clock, Hours, LATE, in_season, wind_at};
use world::worlds::{Eye, Placed, Which, Worlds};

const SEEDS: [u32; 4] = [3000, 114, 41, 107];

fn placed(seed: u32, pool: &Pool) -> (Worlds, Arc<Placed>) {
    let mut worlds = Worlds::new(2, 64, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, pool).unwrap();
    let from = Instant::now();
    while !worlds.get(id).unwrap().ready() {
        assert!(from.elapsed() < Duration::from_secs(60), "it never came");
        worlds.beat(&[], pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let p = worlds.get(id).unwrap().placed().unwrap().clone();
    (worlds, p)
}
/// Ways all over a world, the same each time.
fn ways(n: usize) -> impl Iterator<Item = V3> {
    (0..n).map(move |k| {
        let y = 1.0 - (2.0 * k as f64 + 1.0) / n as f64;
        let (r, a) = ((1.0 - y * y).sqrt(), k as f64 * 2.399_963);
        [r * a.cos(), y, r * a.sin()]
    })
}

/// What the plants are told, what is heard and what the sea's glint is read by are one wind at a place, wherever one goes and in every season.
#[test]
fn plants_sound_and_glint_have_one_wind() {
    let pool = Pool::for_this_computer();
    let (mut worlds, p) = placed(3000, &pool);
    let id = worlds.ask(Which::gate(3000), Need::Ahead, &pool).unwrap();
    let r = p.globe.radius;
    let view = View { walks: true, wide: 1.0, tall: 0.6, across: 1280 };
    let mut told = std::collections::BTreeSet::new();
    for (flat, time) in [([0.0, 0.0], 0.0), ([400_000.0, 150_000.0], 3e8), ([-2_500_000.0, 1_100_000.0], 6e8), ([100_000.0, -4_000_000.0], 9e8)] {
        let mut at = At::on_chart(&Chart::default(), flat, 2.0, 0.0, 0.0, r);
        let mut chart = Chart::default();
        chart.follow(&mut at, r);
        let mut under = Under::new(p.clone());
        under.chart = chart;
        under.lean = p.clock().lean(time);
        worlds.beat(&[(id, Eye { at: p.globe.to_map(at.up), high: 0.0, reach: 0.4 })], &pool);
        let squares = &worlds.get(id).unwrap().squares;
        under.read(at.up, squares);
        let mut f = Box::new(Frame::zeroed());
        under.give(&at, &view, None, squares, 0.0, &mut f);
        let heard = under.wind();
        // (What the glint is read by: the rule itself, by what the frame tells the card.)
        let middle = under.grass.way([0.0, 0.0], r);
        let d = p.globe.to_map(middle);
        let land = p.mapped.plan.weather.land_at(d) as f32;
        let glint = world::winds::one::State::new(&p.numbers).windOver(Three::from(d.map(|c| c as f32)), land, f.u_light.x);
        let to = p.globe.from_map([glint.x, glint.y, glint.z].map(f64::from));
        let [right, _, back] = under.grass.frame(middle);
        let (x, z) = (dot(to, right), dot(to, back));
        println!("{flat:?}: to {:.2}, {:.2} at {:.1} m/s", heard.to[0], heard.to[1], heard.speed);
        // (The sun leans by thirty-seconds of its tilt for what grows: its gusts would start anew each frame.)
        assert!(heard.to[0] * x + heard.to[1] * z > 0.98 && (heard.speed - f64::from(glint.w)).abs() < 0.35, "{heard:?} for {glint:?}");
        assert!((f64::from(f.u_wind.x) - heard.to[0]).abs() < 1e-6 && (f64::from(f.u_wind.y) - heard.to[1]).abs() < 1e-6);
        assert!((f64::from(f.u_wind.z) - world::weather::pushes(heard.speed)).abs() < 1e-6);
        told.insert(format!("{:.1}", heard.speed));
    }
    assert!(told.len() > 1, "the same wind everywhere");
}

/// Two players who came by other ways at other times, at one moment: one weather; what each keeps of the climate is the same, and its map's own.
#[test]
fn two_players_have_one_weather() {
    let (one, two) = (Pool::new(1), Pool::for_this_computer());
    for seed in SEEDS {
        let ((_, a), (_, b)) = (placed(seed, &one), placed(seed, &two));
        let (s, t) = (&a.mapped.plan.weather, &b.mapped.plan.weather);
        assert_eq!(format!("{:?}", s.belts), format!("{:?}", t.belts));
        assert!(s.warmth == t.warmth && s.rain == t.rain && s.dries == t.dries && s.band == t.band && s.windward == t.windward && s.coast == t.coast);
        for time in [0.0, 1.7e12 + 12_345.0] {
            assert_eq!((a.clock().lean(time), Hours::of(time)), (b.clock().lean(time), Hours::of(time)));
            for d in ways(200) {
                assert_eq!(a.wind(d, a.clock().lean(time)), b.wind(d, b.clock().lean(time)));
            }
        }
        // (The map's own list of it: its year's warmth and rain, the four moments' means here.)
        let (map, mean) = (&a.mapped.map, |v: &[f32; 4]| v.iter().sum::<f32>() / 4.0);
        let mut apart = [0f32; 2];
        for c in 0..s.land.len() {
            let (warmth, rain) = (map.cells[4 * c + 1], map.cells[4 * c + 2]);
            apart = [apart[0].max((mean(&s.warmth[c]) - warmth).abs()), apart[1].max((mean(&s.rain[c]) - rain).abs())];
        }
        println!("{seed}: its four moments' means from its map's year by {} °C and {} m at most", apart[0], apart[1]);
        assert!(apart[0] < 0.001 && apart[1] < 0.0001);
    }
}

/// Away from where one belt gives way to the next, the one wind blows the climate's own way: where its rains were carried from.
#[test]
fn it_blows_as_its_climate_has_it() {
    let pool = Pool::for_this_computer();
    for seed in SEEDS {
        let (_, p) = placed(seed, &pool);
        let t = &p.mapped.plan.weather;
        let n = t.size;
        let locked = p.numbers.locked_ > 0.5;
        let (mut held, mut speeds) = (0, [f64::INFINITY, 0.0f64]);
        for c in (0..n * n * 6).step_by(7) {
            let d = face_way(c / n / n, ((c % n) as f64 + 0.5) / n as f64, ((c / n % n) as f64 + 0.5) / n as f64);
            for (k, lean) in [(0, 1.0), (2, -1.0)] {
                let w = wind_at(&p.numbers, t, d, lean);
                let size = dot(w.to, w.to).sqrt();
                assert!((size - 1.0).abs() < 1e-3 || locked, "{seed}: {w:?}");
                assert!(dot(w.to, d).abs() < 1e-3 && (0.0..16.0).contains(&w.speed), "{seed}: {w:?}");
                speeds = [speeds[0].min(w.speed), speeds[1].max(w.speed)];
                let band = f64::from(t.band[c][k]);
                let [tropics, polar] = t.belts.edges;
                let lat = d[1].asin().to_degrees();
                let near = [(band.abs(), 6.0), ((band.abs() - tropics).abs(), 6.0), ((band.abs() - polar).abs(), 6.0), (lat.abs(), 4.0)];
                if locked || near.iter().any(|(a, b)| a < b) || p.numbers.windSun_.x == 0.0 {
                    continue;
                }
                // (East and north there; the trades from the east and the poles' side, the monsoon's and the westerlies from the west.)
                let l = (d[0] * d[0] + d[2] * d[2]).sqrt();
                let east = dot(w.to, [d[2] / l, 0.0, -d[0] / l]) * t.belts.turns;
                let trades = band.abs() < tropics;
                let west = (trades && lat * band < 0.0) || (!trades && band.abs() < polar);
                assert!(if west { east > 0.3 } else { east < -0.3 }, "{seed}: {east} at {lat}, {band} from its rains");
                held += 1;
            }
        }
        println!("{seed}: {held} places held; {:.1} to {:.1} m/s", speeds[0], speeds[1]);
        assert!(locked || held > 100);
    }
}

/// A number told at a year's four moments, read smoothly between them, has those moments' means over their own seasons.
#[test]
fn the_seasons_give_their_means_back() {
    let four = [23.0f32, 11.0, -4.0, 7.0];
    for (k, was) in four.iter().enumerate() {
        let middle = 0.25 + k as f64 * 0.25 + LATE;
        let mean = (0..1000).map(|j| in_season(four, middle - 0.125 + (f64::from(j) + 0.5) / 4000.0)).sum::<f64>() / 1000.0;
        assert!((mean - f64::from(*was)).abs() < 1e-3, "{k}: {mean} for {was}");
    }
}

/// The weather's hours are the world's own, a day of the Earth's in 24 minutes of ours; its belts follow its sun, some 25 days late.
#[test]
fn its_clock_is_the_worlds_own() {
    let h = Hours::of(24.0 * 60_000.0 * 3.5);
    assert_eq!((h.whole, (h.over * 1e6).round()), (84, 0.0));
    let env = rules::environment::seeded_planet(3000);
    let (clock, year) = (Clock::new(&env, 3000), rules::calendar::year_of(&env, 3000));
    let all: Vec<f64> = (0..400).map(|k| clock.lean(f64::from(k) * year.hours * 3_600_000.0 / 400.0)).collect();
    let most = all.iter().fold(0.0f64, |a, b| a.max(b.abs()));
    assert!(most <= 1.0 + 1e-9 && (year.tilt < 0.01 || most > 0.99), "{most}");
}

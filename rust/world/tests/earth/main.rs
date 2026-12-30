//! The climate map against the real Earth (docs/terrain/4.10-the-earth-check.md): the Earth's heights and seas, its orbit, tilt and sun given to the
//! map's passes as they are, its classes, warmth, rain, sea ice and snow scored against the Earth's own. Prints the score; its pictures (ours, the
//! Earth's, where they differ) go to `rust/out/earth/`. Run: `cargo test -p world --test earth -- --nocapture`.
#![allow(clippy::unwrap_used)]

mod given;
mod picture;
mod score;
mod solar;
mod weather;

use base::jobs::Pool;
use base::sums;
use rules::geology::lapse_rate;
use rules::solar::{earth_body, earth_environment};
use world::map::climate::{EARTH_YEAR, real_orbit, tropics_of};
use world::map::crew::Crew;
use world::map::water::oceans_of;
use world::map::ways::Grid;
use world::map::{Climate, ClimateFacts, FACE, climate_of, ground_of, years_by_latitude};

use given::Earth;
use score::Score;

/// The seeds the Earth is made with: the Earth's own (the address book's 0) and four more; a seed only bends the rain's belts its own way
/// (`BENDS_BY`), which the Earth has not. Its orbit is the Earth's real one whatever the seed (`real_orbit`).
const SEEDS: [u32; 5] = [0, 1, 2, 3, 4];

/// The Earth's climate as the map makes it from its land, seeded so.
fn made(grid: &Grid, earth: &Earth, seed: u32, trial: Trial, crew: Crew<'_>) -> (Climate, Vec<u8>) {
    let (env, body) = (earth_environment(), earth_body());
    let ocean = oceans_of(&earth.above, grid);
    let sea = sea_share(grid, &ocean);
    let round = real_orbit("earth").unwrap();
    let zonal = trial.zonal(years_by_latitude(&env, seed, (body.day_hours, sea), round.0, true));
    let facts = ClimateFacts {
        grid,
        above: &earth.above,
        ocean: &ocean,
        lapse: sums::round(lapse_rate(&env, body.gravity) * 100.0) / 100.0,
        zonal: &zonal,
        sunward: None,
        year: EARTH_YEAR,
        orbit: round,
        tilt: env.year.map_or(23.44, |y| y.tilt),
        day_hours: body.day_hours,
        retrograde: body.retrograde,
        radius: body.radius,
        pressure: env.atmosphere.pressure,
        insolation: solar::light_of("earth").unwrap(),
        liquid: true,
        plants: true,
        tropics: tropics_of(body.day_hours, body.radius),
        ground: ground_of(grid, &earth.above, &ocean),
        radius_km: body.radius_km,
        seed,
    };
    (climate_of(&facts, crew), ocean)
}

fn sea_share(grid: &Grid, ocean: &[u8]) -> f64 {
    (0..grid.len()).filter(|c| ocean[*c] != 0).map(|c| grid.area(c)).sum::<f64>() / grid.total
}

/// The Earth's sea, its air's year by latitude, both halves together, every 5° from the equator to 85° (docs/terrain/4.9, [S221]).
const EARTH_SEA_YEAR: [f64; 18] = [26.7, 26.6, 26.4, 25.1, 23.8, 21.4, 19.0, 15.5, 12.0, 8.3, 4.6, 1.6, -2.2, -5.9, -8.2, -12.4, -12.2, -13.3];
/// Mars's mean warmth at the ground, °C: some 210 K (NASA's fact sheet [S256]).
const MARS_MEAN: f64 = -63.0;
/// The Earth's mean warmth at the ground, 1991-2020, °C [S253].
const EARTH_MEAN: f64 = 14.5;
/// How far the map takes its sea's year from the world's mean, of its latitude's (year.rs `SEAS.even`).
const SEA_EVEN: f64 = 0.8;
fn earth_sea_at(lat: f64) -> f64 {
    let k = (lat.abs() / 5.0).min(16.999);
    let i = k as usize;
    EARTH_SEA_YEAR[i] + (EARTH_SEA_YEAR[(i + 1).min(17)] - EARTH_SEA_YEAR[i]) * (k - i as f64)
}
fn table_mean(z: &[f32]) -> f64 {
    let (s, w) = (0..z.len()).fold((0.0, 0.0), |(s, w), k| {
        let c = sums::cos((-90.0 + k as f64 / 10.0) * core::f64::consts::PI / 180.0);
        (s + c * f64::from(z[k]), w + c)
    });
    s / w
}
/// What the map's sea makes of its warmth by latitude, against the Earth's sea.
fn seas(z: &[f32]) -> String {
    let m = table_mean(z);
    let mut out = format!("The map's sea's year by latitude (its mean {m:.1} °C), the Earth's in brackets:\n ");
    for lat in (0..=85).step_by(10) {
        let sea = m + SEA_EVEN * (f64::from(z[(900 + 10 * lat) as usize]) - m);
        out += &format!(" {lat}°: {sea:.1} ({:.1})", earth_sea_at(f64::from(lat)));
    }
    out
}

/// The map's input warmth by latitude, as made, or changed to try what its pass 3 would give with the Earth's.
#[derive(Clone, Copy)]
enum Trial {
    AsMade,
    /// Raised to the Earth's mean, its fall kept.
    EarthMean,
    /// The one that gives the Earth's sea its own year, latitude by latitude.
    EarthSeas,
}
impl Trial {
    /// The one the whole score is told for: as made, unless `EARTH_TRIAL` says `mean` or `seas`.
    fn chosen() -> Trial {
        match std::env::var("EARTH_TRIAL").as_deref() {
            Ok("mean") => Trial::EarthMean,
            Ok("seas") => Trial::EarthSeas,
            _ => Trial::AsMade,
        }
    }
    fn name(self) -> &'static str {
        match self {
            Trial::AsMade => "as made",
            Trial::EarthMean => "raised to the Earth's mean, 14.5 °C",
            Trial::EarthSeas => "the Earth's sea's year by latitude",
        }
    }
    fn zonal(self, z: Vec<f32>) -> Vec<f32> {
        let m = table_mean(&z);
        match self {
            Trial::AsMade => z,
            Trial::EarthMean => z.iter().map(|v| (f64::from(*v) + EARTH_MEAN - m) as f32).collect(),
            Trial::EarthSeas => {
                let lat = |k: usize| -90.0 + k as f64 / 10.0;
                let seas: Vec<f32> = (0..z.len()).map(|k| earth_sea_at(lat(k)) as f32).collect();
                let mean = table_mean(&seas);
                seas.iter().map(|s| (mean + (f64::from(*s) - mean) / SEA_EVEN) as f32).collect()
            }
        }
    }
}

/// The solar system's bodies, each one's mean warmth by our air's rule against its real one; the Earth's sunlight the star model's.
#[test]
fn the_solar_system_s_warmth() {
    let all = solar::bodies();
    println!("{}", solar::report(&all));
    // (Those with air, by the air's rule fitted on them: within so many °C.)
    for m in all.iter().filter(|m| m.pressure > 0.003) {
        assert!((m.ours - m.real).abs() < 8.0, "{}: {:.1} °C by our rules, {:.1} as it is", m.name, m.ours, m.real);
    }
    let grid = Grid::new(FACE, Crew(None));
    let mola = given::mars(&grid).expect("Mars's heights: tests/given/mars, made by scripts/earth/coarse.mjs");
    let lowest = mola.iter().fold(f32::INFINITY, |a, b| a.min(*b));
    let lands = [
        ("flat", vec![0.0; grid.len()]),
        ("its land over its areoid", mola.clone()),
        ("its land over its lowest place, as the map has a dry world's", mola.iter().map(|h| h - lowest).collect()),
    ];
    let mut means = Vec::new();
    for (name, above) in lands {
        let (rows, mean) = solar::mars_by_latitude(&above);
        means.push(mean);
        println!("Mars, {name}: its year's mean {mean:.1} °C (the real {MARS_MEAN}); latitude, Ls 90, 180, 270, 0, the year (°C)");
        for (lat, s, year) in rows {
            println!("{lat:5.0}  {:7.1} {:7.1} {:7.1} {:7.1}  {year:7.1}", s[0], s[1], s[2], s[3]);
        }
    }
    // (On its land, its heights over its lowest place as the map has a dry world's: within so many °C of its real mean. Its air has its pressure at
    // its mean ground whatever its heights' zero (`ground_of`): before, it was 23 °C colder; docs/terrain/4.10, "Mars on its own land".)
    assert!((means[2] - MARS_MEAN).abs() < 8.0, "Mars on its land: {:.1} °C by the map, {MARS_MEAN} as it is", means[2]);
    assert!((means[2] - means[1]).abs() < 0.1, "Mars's heights' zero moves its warmth: {:.1} °C over its lowest place, {:.1} over its areoid", means[2], means[1]);
    let earth = solar::light_of("earth").unwrap();
    assert!((earth - earth_environment().star.insolation).abs() < 0.01, "the Earth's light: {earth} by the Sun and its distance");
}

#[test]
fn the_earth_s_climate_against_the_real_one() {
    let pool = Pool::new(8);
    let crew = Crew(Some(&pool));
    let grid = Grid::new(FACE, crew);
    let Some(earth) = given::earth(&grid) else {
        panic!("no Earth at {}: made by scripts/earth/coarse.mjs", given::folder().display());
    };
    let seeds = SEEDS;
    let lapse = lapse_rate(&earth_environment(), 1.0);
    let scores: Vec<(u32, Score, Climate, Vec<u8>)> = seeds
        .iter()
        .map(|s| {
            let (climate, ocean) = made(&grid, &earth, *s, Trial::chosen(), crew);
            (*s, score::score(&grid, &earth, &climate, &ocean, lapse), climate, ocean)
        })
        .collect();
    let (seed, first, climate, ocean) = &scores[0];
    println!("{}", score::report(*seed, first));
    println!(
        "Over {} seeds ({:?}), the Earth's orbit, e {:.4}, nearest the Sun {:.2} rad after its June solstice:",
        scores.len(),
        seeds,
        real_orbit("earth").unwrap().0,
        real_orbit("earth").unwrap().1
    );
    for (s, sc, _, _) in &scores {
        println!("  seed {s:>6}: main letter {:5.1} %, full class {:5.1} %, warmth RMSE {:4.1} °C, rain |log2| {:4.2}", sc.letter, sc.full, sc.t_rmse, sc.rain_log);
    }
    picture::all(&grid, &earth, climate, ocean);
    println!("{}", seas(&years_by_latitude(&earth_environment(), *seed, (23.93, sea_share(&grid, ocean)), real_orbit("earth").unwrap().0, true)));
    println!("Trials, seed {seed}: the map's input warmth by latitude changed, all else as made");
    for trial in [Trial::AsMade, Trial::EarthMean, Trial::EarthSeas] {
        let (climate, ocean) = made(&grid, &earth, *seed, trial, crew);
        let s = score::score(&grid, &earth, &climate, &ocean, lapse);
        println!(
            "  {:<44} main letter {:5.1} %, full class {:5.1} %, warmth bias {:5.1} RMSE {:4.1} °C, rain |log2| {:4.2}",
            trial.name(),
            s.letter,
            s.full,
            s.t_bias,
            s.t_rmse,
            s.rain_log
        );
    }
    let worst = scores.iter().fold(f64::INFINITY, |m, s| m.min(s.1.full));
    let worst_letter = scores.iter().fold(f64::INFINITY, |m, s| m.min(s.1.letter));
    // (The score as first measured, 2026-12-22, less a point: a change of the rules may better it, never worsen it unseen.)
    assert!(worst_letter >= score::FLOOR.0 && worst >= score::FLOOR.1, "the Earth's classes worse: {worst_letter:.1} % / {worst:.1} %");
}

/// Told, not held: its weather over years, on the Earth's own seasons and on the map's of it (docs/rust-weather-plan/16). What it tells goes in
/// `rust/out/earth/weather.txt`, its pictures beside. Run: `cargo test --profile live -p world --test earth -- --ignored the_weather`.
#[test]
#[ignore = "told, holds nothing; two minutes"]
fn the_weather_on_the_earth() {
    let pool = Pool::new(8);
    let crew = Crew(Some(&pool));
    let grid = Grid::new(FACE, crew);
    let earth = given::earth(&grid).unwrap();
    let (climate, _) = made(&grid, &earth, 0, Trial::chosen(), crew);
    let mut out = String::new();
    for (own, name) in [(true, "ON THE EARTH'S OWN SEASONS"), (false, "ON THE MAP'S CLIMATE OF IT")] {
        out.push_str(&format!("\n===== {name}\n"));
        let from = std::time::Instant::now();
        let w = weather::whole(&climate, &earth, own, 0);
        weather::by_latitude(&w, &mut out);
        weather::winds(&w, &mut out);
        weather::at_places(&w, 10, &mut out);
        if own {
            weather::rarest(&w, &mut out);
            weather::across(&w, &mut out);
        }
        weather::pictures(&w, |name, size, rgb| picture::png(&format!("weather-{}{name}.png", if own { "" } else { "map-" }), size, rgb));
        println!("{name}: {:.0} s", from.elapsed().as_secs_f64());
    }
    std::fs::write(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../out/earth/weather.txt"), &out).unwrap();
}

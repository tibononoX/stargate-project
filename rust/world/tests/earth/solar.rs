//! The solar system's bodies as our rules make them, against what they are (the owner, 2026-12-22: "The only planets that needs to be fixed are solar
//! system's ones, we can use them as a benchmark with what's known to generate all the other seeded planets"): each one's mean warmth at its ground by
//! our air's rule (`surface_temperature`), its sunlight from the Sun's light and its real distance, against its real mean.

use core::fmt::Write;

use base::sums;
use rules::bodies::Role;
use rules::environment::surface_temperature;
use rules::ephemeris::planet_orbit;
use rules::moons::bare_environment;
use rules::solar::sun;
use rules::solar_bodies::solar_bodies;

/// A body as our rules make it: its name, its sunlight (the Earth's 1), its air's pressure (bar), its mean by our rules and its real one (°C).
pub struct Made {
    pub name: String,
    pub light: f64,
    pub pressure: f64,
    pub ours: f64,
    pub real: f64,
}

/// Each planet and great moon with a ground, its sunlight from the Sun's light and its real distance.
pub fn bodies() -> Vec<Made> {
    let star = sun();
    solar_bodies()
        .iter()
        .filter(|b| matches!(b.role, Role::Planet | Role::Moon))
        .filter_map(|b| {
            let w = b.world()?;
            // (A giant has no ground: its told warmth is at its clouds' tops.)
            if b.role == Role::Planet && w.mass > 5.0 {
                return None;
            }
            let env = bare_environment(w.atmosphere, w.insolation, star.temperature);
            Some(Made {
                name: b.name.map_or_else(|| b.id.clone(), str::to_string),
                light: w.insolation,
                pressure: w.atmosphere.map_or(0.0, |a| a.pressure),
                ours: surface_temperature(&env),
                real: w.temperature,
            })
        })
        .collect()
}

/// Its sunlight as the star model gives it: the Sun's light over the square of the planet's real distance.
pub fn light_of(id: &str) -> Option<f64> {
    planet_orbit(id).map(|o| sun().luminosity / sums::pow(o.distance, 2.0))
}

pub fn report(all: &[Made]) -> String {
    let mut out = "\n## The solar system's bodies, their mean at the ground by our rules\n\n".to_string();
    let _ = writeln!(out, "{:<10} {:>7} {:>9} {:>8} {:>8} {:>7}", "", "light", "air, bar", "ours", "real", "apart");
    for m in all {
        let _ = writeln!(out, "{:<10} {:7.3} {:9.3} {:8.1} {:8.1} {:+7.1}", m.name, m.light, m.pressure, m.ours, m.real, m.ours - m.real);
    }
    out
}

/// Mars as the map makes it from Mars's own facts and the land given (its heights over where its air has its pressure), dry: its rows every 10° of
/// latitude (latitude, its four moments' mean warmth, Ls 90, 180, 270, 0, its year, °C) and its whole year's mean, by area.
pub fn mars_by_latitude(above: &[f32]) -> (Vec<(f64, [f64; 4], f64)>, f64) {
    use rules::calendar::Year;
    use rules::geology::lapse_rate;
    use world::map::climate::{real_orbit, tropics_of};
    use world::map::crew::Crew;
    use world::map::ways::Grid;
    use world::map::{ClimateFacts, FACE, climate_of, ground_of, years_by_latitude};
    let mars = solar_bodies().into_iter().find(|b| b.id == "mars").unwrap();
    let w = mars.world().unwrap().clone();
    let light = light_of("mars").unwrap();
    let (day, year_days) = (w.day.unwrap(), 686.98);
    let mut env = bare_environment(w.atmosphere, light, sun().temperature);
    let round = real_orbit("mars").unwrap();
    env.year = Some(Year { hours: year_days * 24.0, tilt: w.tilt, offset: 0.0, round });
    let grid = Grid::new(FACE, Crew(None));
    let ocean = vec![0u8; grid.len()];
    let zonal = years_by_latitude(&env, 0, (day, 0.0), round.0, false);
    let radius = w.radius_km / 6371.0;
    let facts = ClimateFacts {
        grid: &grid,
        above,
        ocean: &ocean,
        lapse: sums::round(lapse_rate(&env, w.gravity) * 100.0) / 100.0,
        zonal: &zonal,
        sunward: None,
        year: year_days,
        orbit: round,
        tilt: w.tilt,
        day_hours: day,
        retrograde: false,
        radius,
        pressure: w.atmosphere.map_or(0.0, |a| a.pressure),
        insolation: light,
        liquid: false,
        plants: false,
        tropics: tropics_of(day, radius),
        ground: ground_of(&grid, above, &ocean),
        radius_km: w.radius_km,
        seed: 0,
    };
    let climate = climate_of(&facts, Crew(None));
    let rows = (-8..=8)
        .map(|k| {
            let lat = f64::from(k) * 10.0;
            let cells: Vec<usize> = (0..grid.len()).filter(|c| (super::given::lat_lon(grid.ways[*c]).0 - lat).abs() < 5.0).collect();
            let n = cells.len().max(1) as f64;
            let s: [f64; 4] = core::array::from_fn(|m| cells.iter().map(|c| f64::from(climate.seasons[*c][m])).sum::<f64>() / n);
            (lat, s, cells.iter().map(|c| f64::from(climate.warmth[*c])).sum::<f64>() / n)
        })
        .collect();
    let mean = (0..grid.len()).map(|c| grid.area(c) * f64::from(climate.warmth[c])).sum::<f64>() / grid.total;
    (rows, mean)
}

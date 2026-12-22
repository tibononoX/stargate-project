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

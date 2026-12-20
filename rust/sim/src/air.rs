//! The air's own limit on the puddle jumper's speed (today's `camera/airSpeed.ts`): its drive pushing as hard as it can against the air's drag,
//! it goes as fast as the square root of how thin the air is: Mach 1.5 in an air as dense as the Earth's at its sea, faster in a thinner one and
//! as it climbs, as fast as it likes with none. And where space begins over a world. Pure.
use base::sums::{exp, log};
use rules::environment::{Atmosphere, mean_molar_mass, normalized_gases};

/// As fast as so many times the speed of sound in an air as dense as the Earth's at its sea (kg/m³).
pub const MACH: f64 = 1.5;
pub const EARTH: f64 = 1.225;
/// Each gas's heat capacity ratio, as `Gases::list` has them: n2, o2, ar, co2, ch4, h2o, so2.
const GAMMA: [f64; 7] = [1.4, 1.4, 1.67, 1.29, 1.31, 1.33, 1.29];
/// Under this pressure (atm), no air to speak of.
const AIRLESS: f64 = 0.003;

/// A world's air for the jumper: its density at its sea, kg/m³, and its pressure, hPa; how fast it thins with height, m per e-fold; its speed of
/// sound, m/s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Air {
    pub sea: f64,
    pub hpa: f64,
    pub scale: f64,
    pub sound: f64,
}
/// A world's air, from its atmosphere, its ground's warmth (°C) and its scale height (km); none without air.
pub fn air_of(atmosphere: &Atmosphere, celsius: f64, scale_km: f64) -> Option<Air> {
    if atmosphere.pressure < AIRLESS || scale_km <= 0.0 {
        return None;
    }
    let kelvin = (celsius + 273.15).max(30.0);
    let molar = match mean_molar_mass(atmosphere) / 1000.0 {
        m if m == 0.0 || m.is_nan() => 0.029,
        m => m,
    };
    let gamma = match normalized_gases(atmosphere).list().iter().zip(GAMMA).fold(0.0, |sum, (x, g)| sum + x * g) {
        g if g == 0.0 || g.is_nan() => 1.4,
        g => g,
    };
    Some(Air { sea: (atmosphere.pressure * 101_325.0 * molar) / (8.314 * kelvin), hpa: atmosphere.pressure * 1013.25, scale: scale_km * 1000.0, sound: ((gamma * 8.314 * kelvin) / molar).sqrt() })
}
/// The air's density so high over its sea, kg/m³; how much of the air over the ground is over a place so high, 0 to 1; its pressure there, hPa.
pub fn density_at(air: Option<&Air>, altitude: f64) -> f64 {
    air.map_or(0.0, |a| a.sea * exp(-altitude.max(0.0) / a.scale))
}
pub fn air_over(air: Option<&Air>, altitude: f64) -> f64 {
    air.map_or(0.0, |a| exp(-altitude.max(0.0) / a.scale))
}
pub fn pressure_at(air: Option<&Air>, altitude: f64) -> f64 {
    air.map_or(0.0, |a| a.hpa * exp(-altitude.max(0.0) / a.scale))
}
/// Where space begins over a world, m over its sea: the top of its air, where its pressure falls to `AIR_EDGE` hPa; never under what its orbital
/// speed goes in `SPACE_TIME` s (`orbit`, m/s) over its highest land (`highest`, m over its sea).
pub const AIR_EDGE: f64 = 0.01;
pub const SPACE_TIME: f64 = 10.0;
pub fn space_from(air: Option<&Air>, orbit: f64, highest: f64) -> f64 {
    (highest.max(0.0) + SPACE_TIME * orbit.max(0.0)).max(air.map_or(0.0, |a| a.scale * log((a.hpa / AIR_EDGE).max(1.0))))
}
/// The fastest the air lets it go so high over its sea, m/s (none without air).
pub fn air_limit(air: Option<&Air>, altitude: f64) -> f64 {
    air.map_or(f64::INFINITY, |a| MACH * a.sound * (EARTH / density_at(air, altitude).max(1e-12)).sqrt())
}
/// The world's orbital speed at its ground (its gravity, m/s², its radius, m).
pub fn orbit_of(gravity: f64, radius: f64) -> f64 {
    (gravity.max(0.0) * radius.max(0.0)).sqrt()
}

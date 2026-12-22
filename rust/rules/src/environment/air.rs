use base::sums::pow;
use serde::{Deserialize, Serialize};

use super::{Biome, Biome::*, Environment};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Gas {
    N2,
    O2,
    Ar,
    Co2,
    Ch4,
    H2o,
    So2,
}
pub const GASES: [Gas; 7] = [Gas::N2, Gas::O2, Gas::Ar, Gas::Co2, Gas::Ch4, Gas::H2o, Gas::So2];
/// g/mol, in the order of `GASES`.
pub const MOLAR_MASS: [f64; 7] = [28.0, 32.0, 40.0, 44.0, 16.0, 18.0, 64.0];

/// A number of each gas: mostly its share of the air.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Gases {
    pub n2: f64,
    pub o2: f64,
    pub ar: f64,
    pub co2: f64,
    pub ch4: f64,
    pub h2o: f64,
    pub so2: f64,
}
pub(crate) const NO_GAS: Gases = Gases { n2: 0.0, o2: 0.0, ar: 0.0, co2: 0.0, ch4: 0.0, h2o: 0.0, so2: 0.0 };
impl Gases {
    /// In the order of `GASES`.
    pub const fn list(&self) -> [f64; 7] {
        [self.n2, self.o2, self.ar, self.co2, self.ch4, self.h2o, self.so2]
    }
    pub const fn from_list([n2, o2, ar, co2, ch4, h2o, so2]: [f64; 7]) -> Gases {
        Gases { n2, o2, ar, co2, ch4, h2o, so2 }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Atmosphere {
    /// At the ground, bar.
    pub pressure: f64,
    /// Their shares, which need not make 1 (`normalized_gases`).
    pub gases: Gases,
    /// From 0 to 1, as haze and clouds.
    pub dust: f64,
    pub haze: f64,
    pub clouds: f64,
}

const EARTH_AIR: Gases = Gases { n2: 0.78, o2: 0.209, ar: 0.0093, co2: 0.0004, ch4: 0.0000018, h2o: 0.01, so2: 0.0 };

const fn air(pressure: f64, gases: Gases, dust: f64, haze: f64, clouds: f64) -> Atmosphere {
    Atmosphere { pressure, gases, dust, haze, clouds }
}
pub(crate) const EARTH: Atmosphere = air(1.0, EARTH_AIR, 0.03, 0.0, 0.4);
pub(crate) const MARS: Atmosphere = air(0.006, Gases { co2: 0.95, n2: 0.028, ar: 0.02, o2: 0.002, ..NO_GAS }, 0.45, 0.0, 0.05);
pub(crate) const VENUS: Atmosphere = air(92.0, Gases { co2: 0.965, n2: 0.035, so2: 0.00015, ..NO_GAS }, 0.0, 0.2, 1.0);

/// Each biome's usual air.
pub const fn biome_air(biome: Biome) -> Atmosphere {
    const fn damp(h2o: f64) -> Gases {
        Gases { h2o, ..EARTH_AIR }
    }
    match biome {
        Desert => air(0.9, damp(0.002), 0.15, 0.0, 0.05),
        Forest => air(1.0, damp(0.015), 0.03, 0.05, 0.45),
        Jungle => air(1.1, damp(0.03), 0.02, 0.15, 0.6),
        Plains => air(1.0, EARTH_AIR, 0.06, 0.0, 0.35),
        Ice => air(0.8, damp(0.001), 0.01, 0.0, 0.25),
        Beach => air(1.0, damp(0.02), 0.02, 0.05, 0.5),
        Volcanic => air(1.5, Gases { n2: 0.6, co2: 0.3, h2o: 0.04, so2: 0.02, ar: 0.01, o2: 0.03, ch4: 0.0 }, 0.3, 0.25, 0.5),
        Rocky => air(0.4, Gases { n2: 0.9, ar: 0.05, co2: 0.05, ..NO_GAS }, 0.2, 0.0, 0.1),
        Crystal => air(1.2, Gases { n2: 0.7, ar: 0.25, o2: 0.05, ..NO_GAS }, 0.02, 0.15, 0.15),
        Swamp => air(1.2, Gases { n2: 0.75, o2: 0.15, co2: 0.02, ch4: 0.01, h2o: 0.04, ar: 0.01, so2: 0.0 }, 0.02, 0.2, 0.6),
        Savanna => air(1.0, damp(0.012), 0.12, 0.06, 0.25),
        Taiga => air(1.0, damp(0.006), 0.02, 0.04, 0.5),
        Tundra => air(1.0, damp(0.003), 0.02, 0.02, 0.55),
        Mediterranean => air(1.0, damp(0.01), 0.08, 0.04, 0.15),
        Fungal => air(1.2, Gases { co2: 0.006, h2o: 0.03, ..EARTH_AIR }, 0.03, 0.22, 0.6),
        Frond => air(1.1, damp(0.025), 0.02, 0.08, 0.45),
        Lantern => air(1.2, Gases { ch4: 0.00005, h2o: 0.035, ..EARTH_AIR }, 0.02, 0.18, 0.55),
        Heath => air(1.0, damp(0.012), 0.02, 0.08, 0.6),
        Saltflat => air(0.95, damp(0.002), 0.08, 0.04, 0.08),
        Geothermal => air(1.0, Gases { h2o: 0.012, so2: 0.00002, ..EARTH_AIR }, 0.03, 0.12, 0.45),
        Floaters => air(1.4, damp(0.022), 0.02, 0.12, 0.35),
        Spires => air(1.1, damp(0.014), 0.05, 0.05, 0.3),
        Undersea => air(1.0, damp(0.022), 0.01, 0.05, 0.55),
        Cavern => air(1.0, damp(0.01), 0.02, 0.04, 0.4),
        Icecave => air(0.9, damp(0.002), 0.01, 0.03, 0.45),
    }
}

/// Shares that make 1: all nitrogen where none is given.
pub fn normalized_gases(atmosphere: &Atmosphere) -> Gases {
    let list = atmosphere.gases.list();
    let total = list.iter().fold(0.0, |sum, v| sum + v);
    if total <= 0.0 { Gases { n2: 1.0, ..NO_GAS } } else { Gases::from_list(list.map(|v| v / total)) }
}
/// g/mol.
pub fn mean_molar_mass(atmosphere: &Atmosphere) -> f64 {
    normalized_gases(atmosphere).list().iter().zip(MOLAR_MASS).fold(0.0, |sum, (x, m)| sum + x * m)
}

/// The mean at the ground, °C: its star's light, less what its clouds send back, kept in by its air.
pub fn surface_temperature(environment: &Environment) -> f64 {
    warmth_under(&environment.atmosphere, environment.star.insolation)
}
pub(crate) fn warmth_under(atmosphere: &Atmosphere, insolation: f64) -> f64 {
    Warmth::of(atmosphere).at(insolation)
}
/// Fitted on the solar system's bodies with air (the owner, 2026-12-22: "we can use them as a benchmark"; docs/terrain/4.10): the Earth 14.5 °C
/// [S253], Mars -63, Venus 464, Titan -179, each under the Sun's light at its real distance.
/// A black body's warmth under the Earth's sunlight, 1361 W/m² [S254], K. How much of the light its clouds send back, so that the Earth's air sends
/// back 0.29 of it [S255]; its dust, a dusty world's bright ground (Mars's 0.25).
const SUNLIT: f64 = 278.3;
const CLOUDS_BACK: f64 = 0.598;
const DUST_BACK: f64 = 0.4;
/// What keeps its warmth in: its carbon dioxide by the root of its share (some 1.25 at Venus's 92 bar, not more), its nitrogen by the square of its own
/// pressure (molecules that only hold heat as they meet: the Earth's 0.19, Titan's 0.65).
const CO2_KEEPS: f64 = 1.25;
const N2_KEEPS: f64 = 0.32;
/// What an air does to the light on it: the share it lets in, how much warmer it keeps what came.
pub(crate) struct Warmth {
    open: f64,
    kept: f64,
}
impl Warmth {
    pub(crate) fn of(atmosphere: &Atmosphere) -> Warmth {
        let x = normalized_gases(atmosphere);
        let p = atmosphere.pressure;
        let albedo = 0.08 + DUST_BACK * atmosphere.dust + CLOUDS_BACK * pow(atmosphere.clouds * 1f64.min(p * 2.0), 1.2) + 0.1 * atmosphere.haze;
        let tau = p * (CO2_KEEPS * x.co2.sqrt() + 2.0 * x.ch4.sqrt() + 60.0 * x.h2o) + N2_KEEPS * pow(x.n2 * p, 2.0) - 0.5 * atmosphere.haze * 1f64.min(p);
        Warmth { open: pow(1.0 - 0.9f64.min(albedo), 0.25), kept: pow(1.0 + 0.75 * 0f64.max(tau), 0.25) }
    }
    /// °C.
    pub(crate) fn at(&self, insolation: f64) -> f64 {
        SUNLIT * pow(insolation, 0.25) * self.open * self.kept - 273.15
    }
}

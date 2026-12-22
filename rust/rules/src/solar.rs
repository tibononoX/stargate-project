use base::sums::{pow, precise};

use crate::calendar::Year;
use crate::color::Hex;
use crate::environment::{Biome, Day, EARTH, Environment, Light, Made, Mount, No, OrNone, Rock, SkyFrom};
use crate::ephemeris::EARTH_PACE;
use crate::geology::Regime;
use crate::sky::BodyAir;
use crate::stars::{SpectralClass, Star, StarLayout, StellarKind};
use crate::system::{Core, Life, Orbit, Oval, PlanetBody, PlanetKind, StarSystem, SystemPlanet};

/// Where its gate stands: under Cheyenne Mountain. Its day and its year at the game's pace.
pub fn earth_environment() -> Environment {
    Environment {
        biome: Biome::Forest,
        rock: Some(Rock::Granite),
        variant: None,
        detail: 0.6,
        sky: SkyFrom::Atmosphere,
        atmosphere: EARTH,
        star: Light { temperature: 5772.0, insolation: 1.0 },
        day: Day { minutes: 1440.0 / EARTH_PACE, offset: 0.70875, latitude: EARTH_LATITUDE, locked: None },
        moons: 1,
        mount: Mount::Buried,
        world: Some(Made::Earth),
        giant: Some(OrNone::No(No::None)),
        year: Some(Year { hours: 8766.0 / EARTH_PACE, tilt: 23.44, offset: 0.82515, round: (0.0, 0.0) }),
        body: None,
        stars: None,
    }
}
/// The gate's, degrees.
pub(crate) const EARTH_LATITUDE: f64 = 38.7;

pub const SOLAR_ID: &str = "system-sol";
pub const SUN_ID: &str = "sun";

pub fn sun() -> Star {
    Star {
        id: SUN_ID.into(),
        kind: StellarKind::Main,
        spectral: SpectralClass::G,
        temperature: 5772.0,
        mass: 1.0,
        luminosity: 1.0,
        radius: 1.0,
        age: 4.6,
        activity: 1.0,
        violence: 1.0,
        cycle_hours: 132.0,
        cycle_offset: 0.0,
        disc: None,
        spin: None,
        view: None,
    }
}

pub fn earth_body() -> PlanetBody {
    PlanetBody {
        id: "earth".into(),
        radius: 1.0,
        radius_km: 6371.0,
        mass: 1.0,
        density: 5.51,
        gravity: 1.0,
        escape: 11.19,
        iron: 0.32,
        core: Core::Molten,
        regime: Regime::Plates,
        magnetic: 1.0,
        tectonics: true,
        day_hours: 23.93,
        retrograde: false,
        scale_height: 8.5,
        habitability: 1.0,
        life: Life::Complex,
        oval: Some(Oval { equatorward: 64.0, poleward: 74.0 }),
    }
}

/// A real body from afar: how much of its sunlight it sends back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SolarLook {
    pub air: BodyAir,
    pub color: Hex,
    pub albedo: f64,
}
pub fn solar_look(id: &str) -> Option<SolarLook> {
    let (air, color, albedo) = match id {
        "mercury" => (BodyAir::None, 0x9b8f86, 0.14),
        "venus" => (BodyAir::Thick, 0xead9b0, 0.69),
        "earth" => (BodyAir::Earthlike, 0x4f78a8, 0.43),
        "moon" => (BodyAir::None, 0x9c9890, 0.12),
        "mars" => (BodyAir::Thin, 0xc1703f, 0.17),
        "jupiter" => (BodyAir::Giant, 0xd8b88e, 0.54),
        "saturn" => (BodyAir::Giant, 0xe3cf9a, 0.5),
        "uranus" => (BodyAir::IceGiant, 0xb4dde2, 0.49),
        "neptune" => (BodyAir::IceGiant, 0x5f8fd8, 0.44),
        "pluto" => (BodyAir::None, 0xcdb49a, 0.52),
        _ => return None,
    };
    Some(SolarLook { air, color: Hex(color), albedo })
}

/// AU; Earth's = 1; moons.
const PLANETS: [(&str, &str, PlanetKind, f64, f64, u32); 9] = [
    ("mercury", "Mercury", PlanetKind::Rocky, 0.387, 0.383, 0),
    ("venus", "Venus", PlanetKind::Rocky, 0.723, 0.949, 0),
    ("earth", "Earth", PlanetKind::Rocky, 1.0, 1.0, 1),
    ("mars", "Mars", PlanetKind::Rocky, 1.524, 0.532, 2),
    ("jupiter", "Jupiter", PlanetKind::GasGiant, 5.203, 11.21, 95),
    ("saturn", "Saturn", PlanetKind::GasGiant, 9.537, 9.45, 146),
    ("uranus", "Uranus", PlanetKind::IceGiant, 19.19, 4.01, 28),
    ("neptune", "Neptune", PlanetKind::IceGiant, 30.07, 3.88, 16),
    ("pluto", "Pluto", PlanetKind::Dwarf, 39.48, 0.187, 5),
];

pub fn solar_system() -> StarSystem {
    let planet = |(id, name, kind, distance, radius, moons): (&str, &'static str, PlanetKind, f64, f64, u32)| SystemPlanet {
        id: id.into(),
        kind,
        distance,
        insolation: precise(1.0 / pow(distance, 2.0), 3),
        radius,
        moons,
        gate: id == "earth",
        name: Some(name),
        ringed: Some(id == "saturn"),
    };
    StarSystem {
        id: SOLAR_ID.into(),
        stars: vec![sun()],
        layout: StarLayout::Single,
        separation: 0.0,
        star: sun(),
        orbit: Orbit { distance: 1.0, period_days: 365.25, starlight: 1.0, tides: 0.0, year_hours: 8766.0 / EARTH_PACE, tilt: 23.4, locked: false },
        giant: None,
        planets: PLANETS.into_iter().map(planet).collect(),
        planet: earth_body(),
    }
}

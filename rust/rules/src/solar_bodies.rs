use base::sums::{acos, atan2, cos, log10, pow, precise, sin};

use crate::bodies::{BodyOrbit, BodyWorld, Facing, Role, SkyPlace, SystemBody, Way};
use crate::color::Hex;
use crate::environment::{Atmosphere, EARTH, MARS, VENUS, body_at};
use crate::ephemeris::{EARTH_PACE, ECLIPTIC, Frame, PlanetOrbit, days_of, frame_of, full_moon_after, moon_at, of_sky, over_earth, plane, planet_orbit, solar_time, true_anomaly};
use crate::giant::{RingMaterial, Ringlet, Rings};
use crate::limits::survival;
use crate::moons::{AU_KM, EARTH_KM, MoonSurface, MoonSurface::*, World, bare_environment, moon_world};
use crate::sky::{BodyAir, SUN_RADIUS_AU, solar_flux};
use crate::solar::{EARTH_LATITUDE, SUN_ID, solar_look, solar_system, sun};
use crate::system::SystemPlanet;
use crate::vec3::{Vec3, cross3, unit3};
use crate::{RAD, TURN};

/// km; Earth's = 1; °C (a giant's at one bar); hours (under 0: the other way round); degrees; its pole, degrees.
struct Real {
    km: f64,
    mass: f64,
    temperature: f64,
    day: f64,
    tilt: f64,
    pole: (f64, f64),
    atmosphere: Option<Atmosphere>,
}
fn real_world(id: &str) -> Option<Real> {
    let ([km, mass, temperature, day, tilt], pole, atmosphere) = match id {
        "mercury" => ([2440.0, 0.0553, 167.0, 1408.0, 0.0], (281.01, 61.41), None),
        "venus" => ([6052.0, 0.815, 464.0, -5833.0, 177.0], (92.76, -67.16), Some(VENUS)),
        "earth" => ([6371.0, 1.0, 15.0, 23.934, 23.4], (0.0, 90.0), Some(EARTH)),
        "mars" => ([3390.0, 0.1074, -63.0, 24.623, 25.2], (317.68, 52.89), Some(MARS)),
        "jupiter" => ([69_911.0, 317.8, -108.0, 9.925, 3.1], (268.06, 64.5), None),
        "saturn" => ([58_232.0, 95.2, -139.0, 10.656, 26.7], (40.59, 83.54), None),
        "uranus" => ([25_362.0, 14.54, -197.0, -17.24, 97.8], (77.31, 15.18), None),
        "neptune" => ([24_622.0, 17.15, -201.0, 16.11, 28.3], (299.36, 42.95), None),
        "pluto" => ([1188.0, 0.00218, -229.0, -153.3, 119.6], (132.99, -6.16), None),
        _ => return None,
    };
    Some(Real { km, mass, temperature, day, tilt, pole, atmosphere })
}

fn real_rings(id: &str) -> Option<Rings> {
    let one = |from: f64, to: f64, opacity: f64, shade: f64| Ringlet { from, to, opacity, shade };
    match id {
        "saturn" => Some(Rings {
            inner: 1.24,
            outer: 2.27,
            open: 0.35,
            material: RingMaterial::Icy,
            ringlets: vec![one(0.0, 0.27, 0.28, 0.72), one(0.28, 0.52, 0.86, 0.98), one(0.52, 0.7, 0.95, 1.05), one(0.765, 0.94, 0.68, 0.9), one(0.955, 1.0, 0.6, 0.88)],
        }),
        "uranus" => Some(Rings {
            inner: 1.64,
            outer: 2.01,
            open: 0.3,
            material: RingMaterial::Rocky,
            ringlets: vec![one(0.0, 0.03, 0.16, 0.9), one(0.2, 0.23, 0.18, 0.9), one(0.96, 1.0, 0.34, 1.0)],
        }),
        _ => None,
    }
}

/// km from its planet, days; km, km³/s², °C; its way when it was told: lean, node, nearest point, how far from it (degrees).
struct RealMoon {
    of: &'static str,
    name: &'static str,
    surface: MoonSurface,
    round: (f64, f64),
    figures: (f64, f64, f64),
    way: [f64; 4],
    color: u32,
    /// Where its way is not a circle in its planet's equator's plane.
    own: Own,
}
#[derive(Clone, Copy, PartialEq)]
enum Own {
    No,
    Pole(f64, f64),
    /// In the ecliptic, so oval, told so many days after 2000.
    Oval(f64, f64),
}
const fn moon(of: &'static str, name: &'static str, surface: MoonSurface, round: (f64, f64), figures: (f64, f64, f64), way: [f64; 4], color: u32) -> RealMoon {
    RealMoon { of, name, surface, round, figures, way, color, own: Own::No }
}
#[rustfmt::skip]
const MOONS: [RealMoon; 24] = [
    moon("mars", "Phobos", Dark, (9376.0, 0.3189102), (11.1, 0.000709, -40.0), [1.1, 169.2, 216.3, 189.7], 0x8a7a6c),
    moon("mars", "Deimos", Dark, (23_463.0, 1.2624407), (6.2, 0.0000962, -40.0), [1.8, 54.3, 0.0, 205.0], 0x9a8a78),
    moon("jupiter", "Io", Sulphur, (421_800.0, 1.7691378), (1822.0, 5959.9, -143.0), [0.0, 0.0, 49.1, 330.9], 0xe3cd6a),
    moon("jupiter", "Europa", Ice, (671_100.0, 3.551181), (1561.0, 3202.7, -171.0), [0.0, 184.0, 45.0, 345.4], 0xd9cdb8),
    moon("jupiter", "Ganymede", Ice, (1_070_400.0, 7.154553), (2631.0, 9887.8, -163.0), [0.0, 58.5, 198.3, 324.8], 0xa89c8c),
    moon("jupiter", "Callisto", Dark, (1_882_700.0, 16.6890184), (2410.0, 7179.3, -139.0), [0.0, 309.1, 43.8, 87.4], 0x7c7064),
    moon("saturn", "Mimas", Ice, (186_000.0, 0.9424218), (198.0, 2.503, -209.0), [0.0, 66.2, 160.4, 275.3], 0xcfcfcf),
    moon("saturn", "Enceladus", Ice, (238_400.0, 1.3702179), (252.0, 7.21, -198.0), [0.0, 0.0, 119.5, 57.0], 0xf2f4f6),
    moon("saturn", "Tethys", Ice, (295_000.0, 1.8878022), (531.0, 41.21, -187.0), [0.0, 273.0, 335.3, 0.0], 0xdcdcda),
    moon("saturn", "Dione", Ice, (377_700.0, 2.7369147), (561.0, 73.12, -186.0), [0.0, 0.0, 116.0, 212.0], 0xc9c8c4),
    moon("saturn", "Rhea", Ice, (527_200.0, 4.5175004), (764.0, 153.9, -174.0), [0.0, 133.7, 44.3, 31.5], 0xc4c0ba),
    moon("saturn", "Titan", Haze, (1_221_900.0, 15.9454207), (2575.0, 8978.1, -179.0), [0.0, 78.6, 78.3, 11.7], 0xd99a4e),
    RealMoon { own: Own::Pole(288.7, 78.9), ..moon("saturn", "Iapetus", Ice, (3_561_700.0, 79.3215), (734.0, 120.5, -150.0), [7.6, 86.5, 254.5, 74.8], 0x9d9082) },
    moon("uranus", "Miranda", Ice, (129_846.0, 1.413479), (236.0, 4.3, -213.0), [4.4, 100.9, 154.8, 73.0], 0xb9bcbe),
    moon("uranus", "Ariel", Ice, (190_929.0, 2.520379), (579.0, 83.5, -213.0), [0.0, 0.0, 9.6, 193.5], 0xc4c2be),
    moon("uranus", "Umbriel", Dark, (265_986.0, 4.144177), (585.0, 85.1, -203.0), [0.0, 174.8, 183.4, 253.0], 0x757270),
    moon("uranus", "Titania", Ice, (436_298.0, 8.705872), (789.0, 226.9, -203.0), [0.0, 29.5, 184.0, 68.1], 0xaea69c),
    moon("uranus", "Oberon", Ice, (583_511.0, 13.463239), (761.0, 205.3, -203.0), [0.0, 76.8, 132.2, 143.6], 0x9c8e84),
    moon("neptune", "Proteus", Dark, (117_647.0, 1.122315), (210.0, 2.6, -222.0), [0.6, 355.5, 357.2, 297.4], 0x6e6a68),
    moon("neptune", "Triton", Ice, (354_800.0, 5.876854), (1353.0, 1428.5, -235.0), [157.3, 177.7, 0.0, 63.0], 0xd8c4bc),
    RealMoon { own: Own::Oval(0.751, 7304.5), ..moon("neptune", "Nereid", Dark, (5_513_900.0, 360.133), (178.0, 1.5, -223.0), [5.1, 319.5, 296.8, 318.5], 0x8a8886) },
    moon("pluto", "Charon", Ice, (19_600.0, 6.38723), (606.0, 105.9, -220.0), [0.0, 0.0, 0.0, 304.1], 0xa39c98),
    moon("pluto", "Nix", Ice, (48_690.0, 24.85463), (20.0, 0.003, -230.0), [0.0, 0.0, 31.4, 338.2], 0xc8c4c0),
    moon("pluto", "Hydra", Ice, (64_740.0, 38.20177), (18.0, 0.003, -230.0), [0.3, 114.3, 139.3, 335.0], 0xd0ccc8),
];

/// A real body's way round, as the date has it.
#[derive(Clone, Debug, PartialEq)]
pub enum RealWay {
    Planet(PlanetOrbit),
    EarthMoon,
    /// On a circle: degrees from its node in 2000, days a round.
    Round {
        from: f64,
        days: f64,
    },
    Oval {
        from: f64,
        days: f64,
        e: f64,
        epoch: f64,
    },
}
impl RealWay {
    pub(crate) fn at(&self, now: f64) -> f64 {
        let date = solar_time(now);
        match self {
            RealWay::Planet(its) => its.at(date),
            RealWay::EarthMoon => moon_at(date).longitude * RAD,
            RealWay::Round { from, days } => {
                let turns = days_of(date) / days;
                (from * RAD + TURN * (turns - turns.floor())) % TURN
            }
            RealWay::Oval { from, days, e, epoch } => true_anomaly(from * RAD + TURN * ((days_of(date) - epoch) / days), *e),
        }
    }
}

fn hours_of(days: f64) -> f64 {
    (days * 24.0) / EARTH_PACE
}

fn world_of(id: &str, w: &Real, insolation: f64) -> World {
    let look = solar_look(id);
    let air = look.map_or(BodyAir::None, |l| l.air);
    let r = w.km / EARTH_KM;
    let gravity = w.mass / pow(r, 2.0);
    let people = match id {
        _ if matches!(air, BodyAir::Giant | BodyAir::IceGiant) => None,
        "earth" => Some(Vec::new()),
        _ => Some(survival(&bare_environment(w.atmosphere, insolation, sun().temperature), gravity, None)),
    };
    World {
        radius_km: w.km,
        mass: w.mass,
        gravity: precise(gravity, 3),
        density: precise((5.51 * w.mass) / pow(r, 3.0), 3),
        insolation,
        temperature: w.temperature,
        air,
        atmosphere: w.atmosphere,
        day: Some(w.day.abs()),
        tilt: w.tilt,
        rings: real_rings(id),
        color: look.map(|l| l.color.rgb()).unwrap_or_default(),
        people,
    }
}

/// When a planet of the Sun is nearest it, as the season it has then (its solar longitude, Ls, degrees from its northern spring): the Earth's on
/// 3 January, Mars's in its southern summer (NASA's fact sheets [S256]). None for the others, whose axes or orbits make no seasons of it.
pub fn nearest_season(id: &str) -> Option<f64> {
    match id {
        "earth" => Some(283.0),
        "mars" => Some(251.0),
        _ => None,
    }
}

/// The Sun, its planets, their great moons.
pub fn solar_bodies() -> Vec<SystemBody> {
    let star = sun();
    let axis = of_sky(286.13, 63.87);
    let mut out = vec![SystemBody { name: Some("The Sun"), star: Some(star), ..SystemBody::bare(SUN_ID.into(), Role::Star, 1, axis) }];
    for (index, planet) in solar_system().planets.into_iter().enumerate() {
        let (Some(w), Some(its)) = (real_world(&planet.id), planet_orbit(&planet.id)) else { continue };
        let frame = frame_of(w.pole.0, w.pole.1);
        let real: Vec<&RealMoon> = MOONS.iter().filter(|m| m.of == planet.id).collect();
        let (id, insolation, gate) = (planet.id.clone(), planet.insolation, planet.gate);
        out.push(planet_body(planet, &w, its, index + 1, real.len() as u32));
        if gate {
            out.push(the_moon(&id));
        }
        for (k, m) in real.into_iter().enumerate() {
            let frame = match m.own {
                Own::No => frame,
                Own::Pole(ra, dec) => frame_of(ra, dec),
                Own::Oval(..) => ECLIPTIC,
            };
            out.push(real_moon(&id, m, &frame, k + 1, insolation));
        }
    }
    out
}
fn planet_body(planet: SystemPlanet, w: &Real, its: PlanetOrbit, order: usize, shown: u32) -> SystemBody {
    let frame = frame_of(w.pole.0, w.pole.1);
    let orbit = BodyOrbit { distance: its.distance, e: its.e, days: its.days, hours: hours_of(its.days), p: its.p, q: its.q, way: Way::Real(RealWay::Planet(its)) };
    let bare = SystemBody::bare(planet.id.clone(), Role::Planet, order, of_sky(w.pole.0, w.pole.1));
    SystemBody {
        name: planet.name,
        gate: planet.gate,
        world: Some(BodyWorld::World(world_of(&planet.id, w, planet.insolation))),
        small: planet.moons.saturating_sub(shown + u32::from(planet.gate)),
        orbit: Some(orbit),
        facing: if planet.gate { Facing::EarthsGate } else { Facing::Real { n: frame.n, y: frame.y, hours: w.day.abs() } },
        planet: Some(planet),
        ..bare
    }
}

/// km, km³/s², °C.
fn moon_figures((km, gm, temperature): (f64, f64, f64), surface: MoonSurface, insolation: f64, color: Hex) -> World {
    let mass = gm / 398_600.4;
    let r = km / EARTH_KM;
    World {
        radius_km: km,
        mass: precise(mass, 3),
        gravity: precise(mass / pow(r, 2.0), 3),
        density: precise((5.51 * mass) / pow(r, 3.0), 3),
        temperature,
        color: color.rgb(),
        ..moon_world(km, surface, insolation, 0.0, sun().temperature)
    }
}

/// One face always to its planet.
fn moon_body(planet: &str, name: &'static str, (world, surface): (World, MoonSurface), order: usize, orbit: BodyOrbit, axis: Vec3) -> SystemBody {
    let id = name.strip_prefix("The ").unwrap_or(name).to_lowercase();
    SystemBody {
        name: Some(name),
        parent: Some(planet.into()),
        world: Some(BodyWorld::World(world)),
        surface: Some(surface),
        orbit: Some(orbit),
        facing: Facing::Locked,
        ..SystemBody::bare(id, Role::Moon, order, axis)
    }
}
fn the_moon(earth: &str) -> SystemBody {
    let (p, q) = plane(0.0, 0.0, 0.0, &ECLIPTIC);
    let days = 27.321661;
    let orbit = BodyOrbit { distance: 384_400.0 / AU_KM, e: 0.0, days, hours: hours_of(days), p, q, way: Way::Real(RealWay::EarthMoon) };
    let world = moon_figures((1737.0, 4902.8, -23.0), Rock, 1.0, Hex(0x9c9890));
    moon_body(earth, "The Moon", (world, Rock), 1, orbit, [0.0, 0.0, 1.0])
}
fn real_moon(planet: &str, m: &RealMoon, frame: &Frame, order: usize, insolation: f64) -> SystemBody {
    let [lean, node, peri, mean] = m.way;
    let (km, days) = m.round;
    let (e, argument, way) = match m.own {
        Own::Oval(e, epoch) => (e, peri, RealWay::Oval { from: mean, days, e, epoch }),
        // (A circle has no nearest point: told from its node.)
        _ => (0.0, 0.0, RealWay::Round { from: peri + mean, days }),
    };
    let (p, q) = plane(lean, node, argument, frame);
    let orbit = BodyOrbit { distance: km / AU_KM, e, days, hours: hours_of(days), p, q, way: Way::Real(way) };
    let world = moon_figures(m.figures, m.surface, insolation, Hex(m.color));
    moon_body(planet, m.name, (world, m.surface), order, orbit, unit3(cross3(p, q)))
}

pub fn next_full_moon(now: f64) -> f64 {
    now + (full_moon_after(solar_time(now)) - solar_time(now)) / EARTH_PACE
}

/// Over Cheyenne Mountain at `now`.
pub fn solar_sky(body: &SystemBody, now: f64) -> SkyPlace {
    let its = over_earth(&body.id, solar_time(now));
    let at = body_at(its.hour, its.declination, EARTH_LATITUDE);
    let the_sun = over_earth("sun", solar_time(now));
    let star = body.star.is_some();
    let radius = body.world().filter(|_| !star).map_or(SUN_RADIUS_AU, |w| w.radius_km / AU_KM);
    let (d0, d1) = (its.declination * RAD, the_sun.declination * RAD);
    let near = sin(d0) * sin(d1) + cos(d0) * cos(d1) * cos(its.east);
    SkyPlace {
        altitude: at.altitude,
        azimuth: (atan2(-at.across, -at.ahead) / RAD + 360.0) % 360.0,
        from_sun: if star { 0.0 } else { acos((-1f64).max(1f64.min(near))) / RAD },
        magnitude: (!star).then(|| -26.74 - 2.5 * log10(solar_flux(&body.id, radius, &its))),
        lit: (!star).then_some(its.lit),
        across: (2.0 * radius) / its.distance / RAD,
    }
}

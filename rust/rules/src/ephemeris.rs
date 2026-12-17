use base::sums::{asin, atan2, cos, round, sin};

use crate::vec3::{Vec3, add3, cross3, dot3, length3, orbit_at, scale3, sub3, unit3};
use crate::{RAD, TURN};

const DAY: f64 = 86_400_000.0;
const AU_KM: f64 = 149_597_870.7;

/// How much faster than life the Solar System goes in the game.
pub const EARTH_PACE: f64 = 60.0;
/// When it is as it really is, ms: 2027 begins.
const EARTH_EPOCH: f64 = 1_798_761_600_000.0;
/// Its date at `now`, ms both.
pub fn solar_time(now: f64) -> f64 {
    EARTH_EPOCH + (now - EARTH_EPOCH) * EARTH_PACE
}
/// Since noon, 2000 January 1.
pub fn days_of(date: f64) -> f64 {
    date / DAY + 2_440_587.5 - 2_451_545.0
}
fn centuries(date: f64) -> f64 {
    days_of(date) / 36_525.0
}

/// A planet's way (JPL's elements): AU, its shape, and in degrees: its lean, its mean longitude, that of its nearest point, of where it crosses the
/// ecliptic; how fast its longitude grows and the others but that one drift, a century.
struct Elements {
    a: f64,
    e: f64,
    i: f64,
    l: f64,
    peri: f64,
    node: f64,
    rate: f64,
    drift: [f64; 5],
}
const fn elements([a, e, i, l, peri, node, rate]: [f64; 7], drift: [f64; 5]) -> Elements {
    Elements { a, e, i, l, peri, node, rate, drift }
}
#[rustfmt::skip]
fn elements_of(id: &str) -> Option<Elements> {
    Some(match id {
        "mercury" => elements([0.38709927, 0.20563593, 7.00497902, 252.2503235, 77.45779628, 48.33076593, 149472.67411175], [0.00000037, 0.00001906, -0.00594749, 0.16047689, -0.12534081]),
        "venus" => elements([0.72333566, 0.00677672, 3.39467605, 181.9790995, 131.60246718, 76.67984255, 58517.81538729], [0.0000039, -0.00004107, -0.0007889, 0.00268329, -0.27769418]),
        "earth" => elements([1.00000261, 0.01671123, -0.00001531, 100.46457166, 102.93768193, 0.0, 35999.37244981], [0.00000562, -0.00004392, -0.01294668, 0.32327364, 0.0]),
        "mars" => elements([1.52371034, 0.0933941, 1.84969142, -4.55343205, -23.94362959, 49.55953891, 19140.30268499], [0.00001847, 0.00007882, -0.00813131, 0.44441088, -0.29257343]),
        "jupiter" => elements([5.202887, 0.04838624, 1.30439695, 34.39644051, 14.72847983, 100.47390909, 3034.74612775], [-0.00011607, -0.00013253, -0.00183714, 0.21252668, 0.20469106]),
        "saturn" => elements([9.53667594, 0.05386179, 2.48599187, 49.95424423, 92.59887831, 113.66242448, 1222.49362201], [-0.0012506, -0.00050991, 0.00193609, -0.41897216, -0.28867794]),
        "uranus" => elements([19.18916464, 0.04725744, 0.77263783, 313.23810451, 170.9542763, 74.01692503, 428.48202785], [-0.00196176, -0.00004397, -0.00242939, 0.40805281, 0.04240589]),
        "neptune" => elements([30.06992276, 0.00859048, 1.77004347, -55.12002969, 44.96476227, 131.78422574, 218.45945325], [0.00026291, 0.00005105, 0.00035372, -0.32241464, -0.00508664]),
        "pluto" => elements([39.48211675, 0.2488273, 17.14001206, 238.92903833, 224.06891629, 110.30393684, 145.20780515], [-0.00031596, 0.0000517, 0.00004818, -0.04062942, -0.01183482]),
        _ => return None,
    })
}
/// The centuries past 2000 their shapes are taken at.
const EPOCH: f64 = 0.27;

/// How far round an oval way a body is, radians, by how far it would be round a circle.
pub fn true_anomaly(mean: f64, e: f64) -> f64 {
    let m = mean - TURN * round(mean / TURN);
    let mut x = if e < 0.8 { m } else { (TURN / 2.0).copysign(if m == 0.0 { 1.0 } else { m }) };
    for _ in 0..12 {
        x -= (x - e * sin(x) - m) / (1.0 - e * cos(x));
    }
    let t = 2.0 * atan2((1.0 + e).sqrt() * sin(x / 2.0), (1.0 - e).sqrt() * cos(x / 2.0));
    if t < 0.0 { t + TURN } else { t }
}

/// Its zero, a quarter turn on, its pole.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub n: Vec3,
    pub y: Vec3,
    pub z: Vec3,
}
pub const ECLIPTIC: Frame = Frame { n: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0] };

/// To a way's nearest point and a quarter turn on; its lean, its node, its nearest point from there, degrees.
pub fn plane(i: f64, node: f64, argument: f64, frame: &Frame) -> (Vec3, Vec3) {
    let up = add3(scale3(frame.n, cos(node * RAD)), scale3(frame.y, sin(node * RAD)));
    let along = cross3(frame.z, up);
    let over = add3(scale3(along, cos(i * RAD)), scale3(frame.z, sin(i * RAD)));
    let (c, s) = (cos(argument * RAD), sin(argument * RAD));
    (add3(scale3(up, c), scale3(over, s)), add3(scale3(up, -s), scale3(over, c)))
}

/// The ecliptic's lean from Earth's equator, degrees.
const OBLIQUITY: f64 = 23.4393;
/// A right ascension and a declination, degrees, as a direction of the ecliptic.
pub fn of_sky(ra: f64, dec: f64) -> Vec3 {
    let v = [cos(dec * RAD) * cos(ra * RAD), cos(dec * RAD) * sin(ra * RAD), sin(dec * RAD)];
    let (c, s) = (cos(OBLIQUITY * RAD), sin(OBLIQUITY * RAD));
    [v[0], v[1] * c + v[2] * s, -v[1] * s + v[2] * c]
}
pub fn to_sky(v: Vec3) -> (f64, f64) {
    let (c, s) = (cos(OBLIQUITY * RAD), sin(OBLIQUITY * RAD));
    let y = v[1] * c - v[2] * s;
    let z = v[1] * s + v[2] * c;
    let l = length3(v);
    let ra = (atan2(y, v[0]) / RAD + 360.0) % 360.0;
    (ra, asin((-1f64).max(1f64.min(z / if l == 0.0 { 1.0 } else { l }))) / RAD)
}
/// Of a pole; its zero where its plane crosses Earth's equator's.
pub fn frame_of(ra: f64, dec: f64) -> Frame {
    let z = of_sky(ra, dec);
    let n = of_sky(ra + 90.0, 0.0);
    Frame { n, y: cross3(z, n), z }
}

/// In the ecliptic, degrees; how far, km.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MoonPlace {
    pub longitude: f64,
    pub latitude: f64,
    pub km: f64,
}
pub fn moon_at(date: f64) -> MoonPlace {
    let t = centuries(date);
    let l = 218.3164477 + 481267.88123421 * t;
    let d = (297.8501921 + 445267.1114034 * t) * RAD;
    let sun = (357.5291092 + 35999.0502909 * t) * RAD;
    let m = (134.9633964 + 477198.8675055 * t) * RAD;
    let f = (93.272095 + 483202.0175233 * t) * RAD;
    let longitude = l + 6.288774 * sin(m) + 1.274027 * sin(2.0 * d - m) + 0.658314 * sin(2.0 * d) + 0.213618 * sin(2.0 * m) - 0.185116 * sin(sun) - 0.114332 * sin(2.0 * f)
        + 0.058793 * sin(2.0 * d - 2.0 * m)
        + 0.057066 * sin(2.0 * d - sun - m)
        + 0.053322 * sin(2.0 * d + m)
        + 0.045758 * sin(2.0 * d - sun);
    let latitude = 5.128122 * sin(f) + 0.280602 * sin(m + f) + 0.277693 * sin(m - f) + 0.173237 * sin(2.0 * d - f);
    let km = 385000.56 - 20905.355 * cos(m) - 3699.111 * cos(2.0 * d - m) - 2955.968 * cos(2.0 * d) - 569.925 * cos(2.0 * m);
    // (Told from where the ecliptic began in 2000, as the planets are.)
    MoonPlace { longitude: (((longitude - 1.397 * t) % 360.0) + 360.0) % 360.0, latitude, km }
}

/// How far Earth has turned under the stars, degrees.
fn greenwich(date: f64) -> f64 {
    360.0 * (0.779057273264 + 1.00273781191135 * days_of(date))
}
pub const EARTH_GATE_LONGITUDE: f64 = -104.85;
pub fn gate_time(date: f64) -> f64 {
    greenwich(date) + EARTH_GATE_LONGITUDE
}

/// AU; one round, days.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlanetOrbit {
    pub distance: f64,
    pub e: f64,
    pub days: f64,
    pub p: Vec3,
    pub q: Vec3,
    /// Degrees: its longitude in 2000, a century's, its nearest point's.
    l: f64,
    rate: f64,
    peri: f64,
}
pub fn planet_orbit(id: &str) -> Option<PlanetOrbit> {
    let o = elements_of(id)?;
    let [da, de, di, dperi, dnode] = o.drift.map(|d| d * EPOCH);
    let (peri, node) = (o.peri + dperi, o.node + dnode);
    let (p, q) = plane(o.i + di, node, peri - node, &ECLIPTIC);
    Some(PlanetOrbit { distance: o.a + da, e: o.e + de, days: 36_525.0 / (o.rate / 360.0), p, q, l: o.l, rate: o.rate, peri })
}
impl PlanetOrbit {
    /// How far round from its nearest point, radians.
    pub fn at(&self, date: f64) -> f64 {
        true_anomaly((self.l + self.rate * centuries(date) - self.peri) * RAD, self.e)
    }
}
/// From the Sun, AU; the Sun itself for one that is none.
pub fn planet_at(id: &str, date: f64) -> Vec3 {
    planet_orbit(id).map_or([0.0; 3], |o| orbit_at(o.distance, o.e, o.p, o.q, o.at(date)))
}
/// From Earth, AU.
pub fn moon_from(date: f64) -> Vec3 {
    let MoonPlace { longitude, latitude, km } = moon_at(date);
    scale3([cos(latitude * RAD) * cos(longitude * RAD), cos(latitude * RAD) * sin(longitude * RAD), sin(latitude * RAD)], km / AU_KM)
}
pub fn full_moon_after(date: f64) -> f64 {
    let month = 29.530589 * DAY;
    let phase = |t: f64| {
        let sun = planet_at("earth", t);
        let x = moon_at(t).longitude / 360.0 - atan2(-sun[1], -sun[0]) / TURN;
        x - x.floor()
    };
    let mut at = date + ((1.5 - phase(date)) % 1.0) * month;
    for _ in 0..8 {
        at += (0.5 - phase(at)) * month;
    }
    if at > date { at } else { full_moon_after(date + month / 2.0) }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EarthSky {
    /// West of the gate's meridian, radians.
    pub hour: f64,
    /// Degrees.
    pub declination: f64,
    /// AU, from the gate and from the Sun.
    pub distance: f64,
    pub from_sun: f64,
    /// Of the Sun along Earth's equator, radians.
    pub east: f64,
    /// The share of its disc.
    pub lit: f64,
}
/// 'sun', 'moon' or a planet over Cheyenne Mountain at a real date.
pub fn over_earth(id: &str, date: f64) -> EarthSky {
    let sun = scale3(planet_at("earth", date), -1.0);
    let from = match id {
        "sun" => sun,
        "moon" => moon_from(date),
        _ => add3(planet_at(id, date), sun),
    };
    let (ra, dec) = to_sky(from);
    let wrap = |a: f64| a - TURN * round(a / TURN);
    let to_sun = sub3(sun, from);
    EarthSky {
        hour: wrap((gate_time(date) - ra) * RAD),
        declination: dec,
        distance: length3(from),
        from_sun: length3(to_sun),
        east: wrap((ra - to_sky(sun).0) * RAD),
        lit: if id == "sun" { 1.0 } else { (1.0 + dot3(unit3(to_sun), unit3(scale3(from, -1.0)))) / 2.0 },
    }
}

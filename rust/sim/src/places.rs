//! A place, written the same way for a mark, a destination, the map's trail and what one tells a friend (docs/rust-plan/31-the-maps/05-marks.md): nested as the map is, a
//! system, a body of it, a spot of that body or a place in space beside it. It may stop at any depth. As text:
//!
//! `system 3000` a system, by its gate's seed; `system *6/1/-2/3/4/120.5/-3000/12` one whose star has no gate; `3000`, `3000,2`, `3000,planet-3000-3-moon-1` a body, as
//! `--world` names it; `3000 12.3456789N 5.6789012E` a spot of it, `+120m` after it if it is over its ground; `3000 space 0.1,0.2,0.97 400000000m` beside it in space.
use core::fmt::{self, Write};

use rules::bodies::{Role, SystemBodies};

pub mod store;

pub type V3 = [f64; 3];

/// A star of the galaxy's that no gate is known by, as the galaxy makes it again: its kind (`rules::galaxy::stars`), its cube, which of that cube it is; and where it is, light
/// years, so that the nearest is taken should the galaxy's rule ever change.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Star {
    pub kind: u8,
    pub cube: [i32; 3],
    pub nth: u32,
    pub at: V3,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum System {
    /// By its gate's seed, as the address book has it.
    Gate(u32),
    Star(Star),
}
/// Which system, to be looked up by.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Key {
    Gate(u32),
    Star(u8, [i32; 3], u32),
}
/// Where on a body, or beside it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    /// Its latitude and longitude, degrees, north and east; how high over the ground there, m. How high the ground is, is never written: it is read where the spot is put.
    On { lat: f64, lon: f64, over: f64 },
    /// The way to it from the body's middle, against the stars, and how far, m.
    Space { way: V3, far: f64 },
}
#[derive(Clone, Debug, PartialEq)]
pub struct Place {
    pub system: System,
    /// What comes after the comma of the world's name: none of it, the gate's world. None: the system alone.
    pub body: Option<Box<str>>,
    pub spot: Option<Spot>,
}

impl System {
    pub fn key(&self) -> Key {
        match self {
            System::Gate(seed) => Key::Gate(*seed),
            System::Star(s) => Key::Star(s.kind, s.cube, s.nth),
        }
    }
    fn read(t: &str) -> Option<System> {
        let Some(star) = t.strip_prefix('*') else { return t.parse().ok().map(System::Gate) };
        let mut p = star.split('/');
        let (kind, mut whole) = (p.next()?.parse().ok()?, || p.next()?.parse::<i32>().ok());
        let cube = [whole()?, whole()?, whole()?];
        let nth = p.next()?.parse().ok()?;
        let mut far = || figure(p.next()?);
        let at = [far()?, far()?, far()?];
        p.next().is_none().then_some(System::Star(Star { kind, cube, nth, at }))
    }
}
impl fmt::Display for System {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            System::Gate(seed) => write!(f, "{seed}"),
            System::Star(Star { kind, cube: [i, j, k], nth, at: [x, y, z] }) => write!(f, "*{kind}/{i}/{j}/{k}/{nth}/{x}/{y}/{z}"),
        }
    }
}
fn figure(t: &str) -> Option<f64> {
    t.parse::<f64>().ok().filter(|v| v.is_finite())
}
/// Degrees and the letter of their side: `12.5S` is -12.5.
fn side(t: &str, [plus, minus]: [char; 2], most: f64) -> Option<f64> {
    let (figures, sign) = t.strip_suffix(plus).map(|v| (v, 1.0)).or(t.strip_suffix(minus).map(|v| (v, -1.0)))?;
    figure(figures).filter(|v| (0.0..=most).contains(v)).map(|v| v * sign)
}

impl Place {
    pub fn system(system: System) -> Place {
        Place { system, body: None, spot: None }
    }
    /// A body as `--world` names it: `3000`, `3000,2`. None: it is no such name.
    pub fn world(named: &str) -> Option<Place> {
        let (system, body) = named.split_once(',').unwrap_or((named, ""));
        let plain = !body.contains(|c: char| c.is_whitespace() || c.is_control());
        Some(Place { system: System::read(system).filter(|_| plain)?, body: Some(body.into()), spot: None })
    }
    pub fn on(self, lat: f64, lon: f64, over: f64) -> Place {
        Place { spot: Some(Spot::On { lat, lon, over }), ..self }
    }
    /// Its body's name as `--world` has it; none, a system alone.
    pub fn named(&self) -> Option<String> {
        let body = self.body.as_deref()?;
        Some(if body.is_empty() { self.system.to_string() } else { format!("{},{body}", self.system) })
    }
    pub fn read(t: &str) -> Option<Place> {
        if let Some(system) = t.strip_prefix("system ") {
            return System::read(system).map(Place::system);
        }
        let mut p = t.split(' ');
        let body = Place::world(p.next()?)?;
        let Some(first) = p.next() else { return Some(body) };
        let spot = if first == "space" {
            let mut v = p.next()?.split(',').map(figure);
            let way = [v.next()??, v.next()??, v.next()??];
            let far = figure(p.next()?.strip_suffix('m')?)?;
            Spot::Space { way, far }
        } else {
            let (lat, lon) = (side(first, ['N', 'S'], 90.0)?, side(p.next()?, ['E', 'W'], 180.0)?);
            let over = p.next().map_or(Some(0.0), |o| figure(o.strip_suffix('m')?))?;
            Spot::On { lat, lon, over }
        };
        p.next().is_none().then_some(Place { spot: Some(spot), ..body })
    }
    /// It as text, its degrees to so many decimals: seven are a centimetre on a world the Earth's size, five a metre, four 11 m, two a km.
    pub fn told(&self, decimals: usize) -> String {
        let Some(mut t) = self.named() else { return format!("system {}", self.system) };
        let _ = match self.spot {
            None => Ok(()),
            Some(Spot::On { lat, lon, over }) => {
                let [ns, ew] = [if lat < 0.0 { 'S' } else { 'N' }, if lon < 0.0 { 'W' } else { 'E' }];
                let _ = write!(t, " {:.decimals$}{ns} {:.decimals$}{ew}", lat.abs(), lon.abs());
                if over == 0.0 { Ok(()) } else { write!(t, " {over:+.1}m") }
            }
            Some(Spot::Space { way: [x, y, z], far }) => write!(t, " space {x},{y},{z} {far:.1}m"),
        };
        t
    }
}
/// As it is kept: to a centimetre.
impl fmt::Display for Place {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.told(7))
    }
}

/// A body of a system's map (its place in the list) as a place has it, after the comma of its world's name (`world::other_world::Which` says the same); a star, by its own name.
pub fn body_in(map: &SystemBodies, i: usize) -> Option<Box<str>> {
    let b = map.bodies.get(i)?;
    Some(match b.role {
        Role::Star => b.id.as_str().into(),
        _ if b.gate => "".into(),
        Role::Planet => {
            let id = &b.planet.as_ref()?.id;
            map.system.planets.iter().position(|p| p.id == *id)?.to_string().into()
        }
        // (A moon of the gate's world is told by that one's name, which is its own where it goes round a giant.)
        Role::Moon => b.id.replacen("-gate-", "-", 1).into(),
    })
}
/// And back: which of the map's it is.
pub fn in_map(map: &SystemBodies, body: &str) -> Option<usize> {
    (0..map.bodies.len()).find(|i| body_in(map, *i).as_deref() == Some(body))
}

/// The way to a spot from its body's middle, on axes of its own: the third to where the equator meets the prime meridian, the second up its north pole.
pub fn way([lat, lon]: [f64; 2]) -> V3 {
    let (a, b) = (lat.to_radians(), lon.to_radians());
    [a.cos() * b.sin(), a.sin(), a.cos() * b.cos()]
}
/// Along the ground from one to the other, m, on a ball so big (its radius, m).
pub fn between(a: V3, b: V3, radius: f64) -> f64 {
    let cross = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let dot = a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
    radius * cross.iter().map(|v| v * v).sum::<f64>().sqrt().atan2(dot)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_place_is_written_and_read_at_every_depth() {
        let star = System::Star(Star { kind: 6, cube: [1, -2, 30], nth: 4, at: [120.5, -3000.25, 12.0] });
        let beside = Spot::Space { way: [0.6, 0.0, -0.8], far: 4.0e8 };
        let all = [
            Place::system(System::Gate(3000)),
            Place::system(star),
            Place::world("3000").unwrap(),
            Place::world("3000,2").unwrap(),
            Place::world("3000,planet-3000-3-moon-1").unwrap(),
            Place { body: Some("planet-2".into()), ..Place::system(star) },
            Place::world("3000").unwrap().on(12.345_678_9, -5.678_901_2, 0.0),
            Place::world("12,1").unwrap().on(-89.999_999_9, 180.0, 120.5),
            Place { spot: Some(beside), ..Place::world("3000,1").unwrap() },
            Place { spot: Some(beside), body: Some("star-1".into()), ..Place::system(star) },
        ];
        for p in &all {
            assert_eq!(Place::read(&p.to_string()).as_ref(), Some(p), "{p}");
        }
        assert_eq!(all[6].told(5), "3000 12.34568N 5.67890W");
        assert_eq!(all[0].to_string(), "system 3000");
        assert_ne!(all[0], all[2], "a system is not its gate's world");
        for wrong in ["", "x", "3000 ", "3000 91.0N 5.0E", "3000 12.0N", "3000 NaNN 5.0E", "3000 1.0N 2.0E 3m more", "system 3000,2", "*6/1/2", "3000 space 1,2 3m"] {
            assert_eq!(Place::read(wrong), None, "{wrong}");
        }
    }

    /// Written and read again, a spot is where it was to a centimetre, on a world the Earth's size.
    #[test]
    fn a_spot_is_kept_to_a_centimetre() {
        const R: f64 = 6_371_000.0;
        for k in 0..2000 {
            let (lat, lon) = (f64::from(k) * 0.089_973_1 - 89.98, f64::from(k * 7919 % 36_000) * 0.010_000_37 - 180.0);
            let p = Place::world("3000").unwrap().on(lat, lon, 0.0);
            let Some(Place { spot: Some(Spot::On { lat: a, lon: b, .. }), .. }) = Place::read(&p.to_string()) else { panic!("{p}") };
            assert!(between(way([lat, lon]), way([a, b]), R) < 0.01, "{p}");
        }
        let quarter = between(way([0.0, 0.0]), way([0.0, 90.0]), R);
        assert!((quarter - R * core::f64::consts::FRAC_PI_2).abs() < 1.0);
    }
}

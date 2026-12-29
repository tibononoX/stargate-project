//! A spot: where the eye is, which way it looks and at what moment, short enough to be read off a frame of a compressed video and typed back
//! (`--spot="…"`, the order `spot`). The developer's panel shows it; the owner's own runs are recorded with it (2026-12-24: "more contextual stuff for
//! debugging purposes, when I'll record runs myself").
//!
//! `3000 5.082912N 29.937443E 1.7m h94.2 d12.0 t29561280 foot c47`: the world (`3000p3`, its planet 3; `3000p3w3`, that planet's moon 3); latitude and
//! longitude; how high over the ground under the eye; the compass's way, how far up or down; the worlds' clock, s; on foot or flying; a check of all the
//! rest, so that a figure read wrong is told and never leads elsewhere. Each says what it is by its letter: their order is free, and no sign can be lost.
use world::moment::At;
use world::other_world::{Body, MoonId, Which};

use crate::flown::Flown;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spot {
    pub which: Which,
    /// Latitude and longitude, degrees; how high over the ground, m.
    pub on: [f64; 2],
    pub high: f64,
    /// The compass's way, and up, degrees.
    pub facing: f64,
    pub up: f64,
    /// The worlds' clock, s.
    pub time: f64,
    pub walks: bool,
}

impl Spot {
    pub fn of(f: &Flown) -> Spot {
        let place = f.over.place();
        let which = place.mapped.facts.which;
        let on = world::other_world::lat_lon_on_planet(place.mapped.facts.seed, place.globe.to_map(f.at.up)).map(f64::to_degrees);
        let facing = crate::whereabouts::heading(f, &f.at);
        Spot { which, on, high: f.high(), facing, up: -f.at.pitch.to_degrees(), time: f.now() / 1000.0, walks: f.walks && !f.seated }
    }

    /// Its two halves, a line of the panel each: where; which way, when and how, and the check.
    pub fn told(&self) -> [String; 2] {
        let ([lat, lon], side) = (self.on, |v: f64, [more, less]: [char; 2]| if v < 0.0 { less } else { more });
        // (From 10 km up a tenth of a metre says nothing.)
        let tenths = usize::from(self.high < 10_000.0);
        let place = format!("{} {:.6}{} {:.6}{} {:.tenths$}m", named(self.which), lat.abs(), side(lat, ['N', 'S']), lon.abs(), side(lon, ['E', 'W']), self.high);
        // (Rounded first: 359.96 is 0.0, not 360.0.)
        let facing = ((self.facing * 10.0).round() / 10.0).rem_euclid(360.0);
        let rest = format!("h{facing:.1} {}{:.1} t{:.0} {}", if self.up < 0.0 { 'd' } else { 'u' }, self.up.abs(), self.time, if self.walks { "foot" } else { "fly" });
        let check = check(place.split(' ').chain(rest.split(' ')));
        [place, format!("{rest} c{check:02}")]
    }

    /// As it was read off a picture: its words in any order, their capitals no matter. Its check may be left out.
    pub fn read(text: &str) -> Result<Spot, String> {
        let wrong = |w: &str| format!("a spot is written 3000 5.082912N 29.937443E 1.7m h94.2 d12.0 t29561280 foot c47: \"{w}\"?");
        let mut s = Spot { which: Which::gate(0), on: [f64::NAN; 2], high: 1.7, facing: 0.0, up: 0.0, time: f64::NAN, walks: false };
        let (mut world, mut said) = (None, None);
        for w in text.split_whitespace() {
            let low = w.to_lowercase();
            let ends = |c: char| low.strip_suffix(c).and_then(|v| v.parse::<f64>().ok());
            let starts = |c: char| low.strip_prefix(c).and_then(|v| v.parse::<f64>().ok());
            if low == "foot" || low == "fly" {
                s.walks = low == "foot";
            } else if let Some(v) = ends('n').or(ends('s').map(|v| -v)) {
                s.on[0] = v;
            } else if let Some(v) = ends('e').or(ends('w').map(|v| -v)) {
                s.on[1] = v;
            } else if let Some(v) = starts('h') {
                s.facing = v;
            } else if let Some(v) = starts('u').or(starts('d').map(|v| -v)) {
                s.up = v;
            } else if let Some(v) = starts('t') {
                s.time = v;
            } else if let Some(v) = starts('c') {
                said = Some(v as u32);
            } else if let (Some(which), None) = (which(&low), world) {
                world = Some(which);
            } else if let Some(v) = ends('m') {
                s.high = v;
            } else {
                return Err(wrong(w));
            }
        }
        s.which = world.ok_or(wrong("which world"))?;
        if s.on.iter().any(|v| v.is_nan()) || s.time.is_nan() {
            return Err(wrong("where, or when"));
        }
        let own = check(text.split_whitespace().map(str::to_lowercase).filter(|w| !w.starts_with('c')));
        match said {
            Some(c) if c != own => Err(format!("that spot was read wrong: its figures make c{own:02}, not c{c:02}; look again at 3 and 8, 5 and 6, 1 and 7")),
            _ => Ok(s),
        }
    }

    /// The eye put there, flying, its world open: it comes down to its ground once that is read (`Flown::landing`); on foot, once it has (`stands`).
    pub fn put(&self, f: &mut Flown) {
        if f.walks {
            f.walk();
        }
        let place = f.over.place();
        let up = place.globe.from_map(world::other_world::way_on_planet(place.mapped.facts.seed, self.on[0], self.on[1]));
        f.at = At { up, y: self.high, yaw: 0.0, pitch: -self.up.to_radians(), roll: 0.0 };
        f.landing = Some(self.high);
        f.over.follow(&mut f.at);
        self.turned(f);
        f.put_at(self.time * 1000.0);
    }
    /// The eye there turned as the spot's: its compass's way is the world's own, known once that is open.
    pub fn turned(&self, f: &mut Flown) {
        f.at.yaw = 0.0;
        f.at.yaw = (crate::whereabouts::heading(f, &f.at) - self.facing).to_radians();
    }
    /// On foot there, if it was.
    pub fn stands(&self, f: &mut Flown) {
        if self.walks != f.walks {
            f.walk();
        }
    }
}

fn named(w: Which) -> String {
    match w.body {
        Body::Gate => w.seed.to_string(),
        Body::Planet(k) => format!("{}p{k}", w.seed),
        Body::Moon(m) => format!("{}p{}{}{}", w.seed, m.planet, if m.own { 'w' } else { 'm' }, m.nth),
    }
}
pub(crate) fn which(text: &str) -> Option<Which> {
    let Some((seed, body)) = text.split_once('p') else { return Some(Which::gate(text.parse().ok()?)) };
    let seed = seed.parse().ok()?;
    let moon = |own: bool, (planet, nth): (&str, &str)| Some(Body::Moon(MoonId { planet: planet.parse().ok()?, own, nth: nth.parse().ok()? }));
    let body = match (body.split_once('w'), body.split_once('m')) {
        (Some(of), _) => moon(true, of)?,
        (_, Some(of)) => moon(false, of)?,
        _ => Body::Planet(body.parse().ok()?),
    };
    Some(Which { seed, body })
}
/// 0 to 96, the same for the same words in any order: any one figure read as another changes it.
fn check(words: impl Iterator<Item = impl AsRef<str>>) -> u32 {
    let of = |w: &str| w.bytes().filter(|b| *b != b'.').fold(0u32, |h, b| (h * 10 + u32::from(b.to_ascii_lowercase())) % 97);
    words.map(|w| of(w.as_ref())).sum::<u32>() % 97
}

#[cfg(test)]
mod tests {
    use super::*;

    fn some() -> [Spot; 4] {
        let moon = |own, nth| Which { seed: 3000, body: Body::Moon(MoonId { planet: 3, own, nth }) };
        let one = Spot { which: Which::gate(3000), on: [5.082912, 29.937443], high: 1.7, facing: 94.2, up: -12.0, time: 29_561_280.0, walks: true };
        [
            one,
            Spot { on: [-45.952, -43.094], high: 1_480_000.0, facing: 0.0, up: 89.9, walks: false, ..one },
            Spot { which: moon(true, 3), on: [-0.000001, 179.999999], ..one },
            Spot { which: moon(false, 2), high: 0.0, ..one },
        ]
    }

    #[test]
    fn a_spot_told_is_read_the_same() {
        for s in some() {
            let told = s.told().join(" ");
            assert_eq!(Spot::read(&told), Ok(s), "{told}");
            assert!(told.len() < 80, "{told}");
            // (Whatever its order, its capitals, its check left out.)
            let mut words: Vec<_> = told.split(' ').filter(|w| !w.starts_with('c')).collect();
            words.reverse();
            assert_eq!(Spot::read(&words.join(" ").to_uppercase()), Ok(s), "{words:?}");
        }
        assert!(Spot { facing: 359.96, ..some()[0] }.told()[1].starts_with("h0.0 "), "never 360");
    }

    #[test]
    fn a_figure_read_wrong_is_told() {
        for s in some() {
            let told = s.told().join(" ");
            for (k, was) in told.char_indices().filter(|(_, c)| c.is_ascii_digit()) {
                for read in ('0'..='9').filter(|c| *c != was) {
                    let mut wrong = told.clone();
                    wrong.replace_range(k..=k, &read.to_string());
                    assert!(Spot::read(&wrong).is_err(), "{wrong} taken for {told}");
                }
            }
        }
    }

    #[test]
    fn what_is_no_spot_is_refused() {
        for wrong in ["", "3000", "5.1N 2.0E t5", "3000 5.1N t5", "3000 5.1N 2.0E", "3000 5.1N 2.0E t5 here", "3000 3001 5.1N 2.0E t5"] {
            assert!(Spot::read(wrong).is_err(), "{wrong}");
        }
    }
}

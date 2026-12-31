//! How far the eye opens by what it sees, and how it settles there.
use base::sums::{acos, exp, log, log10, pow, sin, smooth};
use rules::light::sky_light::SkyLight;
use rules::light::{SUN_CD, V3, lum};
use rules::vec3::dot3;
use std::f64::consts::PI;

use super::hour::{Hour, LightOf, SUN_SIZE};
use super::northern::share;
use super::{Eye, Sky, SkyPlanet};

/// The view's mean is taken to `FROM`, not all the way; between so little and so much.
const FROM: f64 = 0.2;
const POWER: f64 = 0.9;
const LEAST: f64 = 0.005;
const MOST: f64 = 1e7;
/// Of the view on foot, its land; of the sun, what is always in the eye.
const LAND_IN_VIEW: f64 = 0.5;
const SUN_IN_VIEW: f64 = 0.01;
/// A disc out in space counts from so wide to so wide, radians.
const DISC_SEEN: [f64; 2] = [0.1 * (PI / 180.0), 1.5 * (PI / 180.0)];
/// Out past so many radii the planet is no longer under the eye.
const FAR_FROM: f64 = 30.0;
/// High up, the stars at least so much of how bright a dark eye has them; from so high to so high, m.
const STARS_IN_SPACE: f64 = 0.2;
const STARS_RISE: [f64; 2] = [40_000.0, 120_000.0];
/// An eye handed from another world's settles so slowly, for so long, s.
const HANDED_TAU: f64 = 6.0;
const HANDED_FOR: f64 = 20.0;
/// Off what it wants by less than so much, as a logarithm, it is used to what it sees.
const USED: f64 = 0.03;

/// Over this, cd/m², all is seen as by day.
fn weber() -> f64 {
    pow(10.0, 1.9)
}
/// The faintest difference of light an eye used to `la` sees, cd/m².
pub fn sees_from(la: f64) -> f64 {
    let l = log10(la.max(1e-12));
    let cones = if l <= -2.6 {
        -0.72
    } else if l >= 1.9 {
        l - 1.255
    } else {
        pow(0.249 * l + 0.65, 2.7) - 0.72
    };
    let rods = if l <= -3.94 {
        -2.86
    } else if l >= -1.44 {
        l - 0.395
    } else {
        pow(0.405 * l + 1.6, 2.18) - 2.86
    };
    pow(10.0, cones.min(rods))
}
/// What it meters, as for a day's eye: the sky over the horizon; the air under it; the ground far below; the land round it; the sun.
#[derive(Clone, Copy, Debug, Default)]
pub struct Metered {
    pub sky: f64,
    pub below: f64,
    pub ground: f64,
    pub land: f64,
    pub sun: f64,
}
/// How far the eye opens, 1 as by day: so high up, m; `cd`: the cd/m² of a 1 of what it meters.
pub fn eye_for(m: &Metered, high: f64, cd: f64) -> f64 {
    let planet = smooth(500.0, 30_000.0, high);
    let seen = (1.0 - planet) * ((1.0 - LAND_IN_VIEW) * m.sky + LAND_IN_VIEW * m.land) + planet * (m.below + 0.4 * m.ground) + SUN_IN_VIEW * m.sun;
    let day = |s: f64| pow(FROM / s.max(1e-12), POWER);
    let (la, weber) = (seen * cd, weber());
    let eye = if la >= weber { day(seen) } else { (day(weber / cd) * sees_from(weber)) / sees_from(la) };
    eye.max(LEAST).min(MOST)
}
/// Looked at straight, a small sun closes the eye no more than so far beside it, degrees; it is small to so wide, and as it is from so wide, radians (its radius).
const LOOKED_AT: f64 = 20.0;
const SMALL_SUN: [f64; 2] = [4.0 * SUN_SIZE, 20.0 * SUN_SIZE];
/// The veil of the glare of a sun `wide` (its radius) over where the eye looks, so far from it, radians. Held as `LOOKED_AT` says: come over a planet's edge, a sun looked at closed the eye three
/// hundred times over in a second, and the planet, its bright rim and the stars all went black round a white dot (the owner, 2026-12-29: "the sun washes out everything").
fn sun_veil(sun: f64, off: f64, wide: f64) -> f64 {
    let least = LOOKED_AT + (1.0 - LOOKED_AT) * smooth(SMALL_SUN[0], SMALL_SUN[1], wide);
    let deg = ((off * 180.0) / PI).max(least);
    ((10.0 * sun) / (deg * deg)) * smooth(70.0, 50.0, deg)
}

/// The sky's picture's own mean light, its upper half's and its lower half's, as for a day's eye.
#[derive(Clone, Copy, Debug)]
pub struct Read {
    pub sky: f64,
    pub below: f64,
}
/// A room the eye is in: how much of what it sees is the room, to close for it where it is brighter than outside, and to open for it where it is darker
/// (`opens`: less by a window one looks out of); its lamps, lux; the share of the day its openings let in; whether its lamps are on their way up.
#[derive(Clone, Copy, Debug)]
pub struct Room {
    pub share: f64,
    pub opens: f64,
    pub lux: f64,
    pub day: f64,
    pub lighting: bool,
}
/// What else is round the eye: what the land there reflects; lamps' light on it, a share of the Sun's; how much of the sun's disc nothing hides; where it
/// looks, in the sky's ways.
#[derive(Clone, Copy, Debug)]
pub struct Round {
    pub reflects: f64,
    pub lamps: V3,
    pub sun_seen: f64,
    pub look: Option<V3>,
    pub room: Option<Room>,
}
/// How far the eye would open; how much brighter the stars are drawn than it has them; whether it is out in space.
#[derive(Clone, Copy, Debug)]
pub struct Wanted {
    pub open: f64,
    pub stars: f64,
    pub in_space: bool,
}

impl Sky {
    /// `read`: none till the sky's picture has been read: then by its sun's height.
    pub fn wanted(&self, h: &Hour, eye: &Eye, table: &SkyLight, read: Option<Read>, round: &Round) -> Wanted {
        let mu = dot3(eye.up, h.heavens.sun);
        let in_space = h.sun.light != 1.0 && self.radius + eye.y > FAR_FROM * self.radius;
        let Some(read) = read else {
            let altitude = (base::sums::asin(mu.min(1.0).max(-1.0)) * 180.0) / PI;
            let open = 1.0 + 1.5 * (1.0 - smooth(-2.0, 12.0, altitude)) + 4.0 * (1.0 - smooth(-12.0, -1.0, altitude));
            return Wanted { open, stars: 1.0, in_space };
        };
        // (A flare comes on top of what the eye is used to: `Sky::told`.)
        let told = self.told(h, mu);
        let read = Read { sky: read.sky * told, below: read.below * told };
        let (cd, out) = (SUN_CD / self.exposure, h.planets.iter());
        let m = self.metered(h, eye, table, &read, round, mu);
        let mut open = if in_space {
            let ground = out.map(|p| self.disc(h, p)).fold(0.0, f64::max);
            eye_for(&Metered { sky: read.sky + m.aurora, below: 0.0, ground, land: m.land, sun: m.sun * h.sun.light }, eye.high, cd)
        } else {
            let ground = out.filter(|p| p.moon.is_some()).map(|p| self.disc(h, p)).fold(m.ground, f64::max);
            // (From high up the planet no longer fills what is under the horizon: metered by itself, not with the black round it, which opened
            // the eye by half again at 3,000 km and paled it all. Part 11, A1.)
            let fills = if self.from_high { 1.0 - (1.0 - pow(self.radius / (self.radius + eye.y.max(0.0)), 2.0)).max(0.0).sqrt() } else { 1.0 };
            eye_for(&Metered { sky: read.sky + m.giants + m.aurora, below: read.below / fills.max(0.02), ground, land: m.land, sun: m.sun }, eye.high, cd)
        };
        let space = eye.aloft.is_some() && eye.y > super::ORBIT_FROM;
        if let Some(room) = round.room.filter(|r| r.share > 0.0) {
            let day = if space { m.star * h.sun.light } else { m.land_lit };
            let walls = (self.exposure * 0.25 * (room.lux / SUN_CD + room.day * day)) / PI;
            let inside = eye_for(&Metered { sky: walls, land: walls, ..Metered::default() }, 0.0, cd);
            open = exp(log(open) + (log(inside) - log(open)) * if inside > open { room.opens } else { room.share });
        }
        let dark = eye_for(&Metered::default(), eye.high, cd);
        let stars = pow(((STARS_IN_SPACE * dark) / open).max(1.0), smooth(STARS_RISE[0], STARS_RISE[1], eye.high));
        if let Some(look) = round.look.filter(|_| space) {
            let veil = sun_veil(m.sun * h.sun.light * round.sun_seen, acos(dot3(look, h.sun.at).min(1.0).max(-1.0)), h.sun.radius);
            if veil > 0.0 {
                open = open.min(eye_for(&Metered { sky: veil, below: veil, ground: 0.0, land: veil, sun: 0.0 }, eye.high, cd));
            }
        }
        Wanted { open, stars, in_space }
    }
    /// How far the eye would open to a land lit by a lamp alone (the Ascended Editor's, `moment::Lamp`): its light on the land as `Round::lamps`
    /// has it, a share of the Sun's; the sky as bright as the land, as a room's walls are metered.
    pub fn opened_by_lamp(&self, light: V3, high: f64) -> f64 {
        let lit = (self.exposure * 0.25 * lum(light)) / PI;
        eye_for(&Metered { sky: lit, land: lit, ..Metered::default() }, high, SUN_CD / self.exposure)
    }
    /// A planet's or a moon's, as bright as its day side is on the whole.
    fn disc(&self, h: &Hour, p: &SkyPlanet) -> f64 {
        (self.exposure * lum(by_star(h, p.light))) / (PI * pow(sin(p.wide), 2.0)) * smooth(DISC_SEEN[0], DISC_SEEN[1], p.wide)
    }
    fn metered(&self, h: &Hour, eye: &Eye, table: &SkyLight, read: &Read, round: &Round, mu: f64) -> Here {
        debug_assert!(read.sky.is_finite());
        let (a, e, high) = (self.air_now(), self.exposure, (eye.y / self.radius).max(0.0));
        let left = |high: f64, sine: f64| by_star(h, self.turns.left(a, high, sine));
        // (The land far under the eye, in the sun; from very far, its day side as a whole.)
        let lit = (mu + (0.5 - mu) * smooth(100_000.0, 3_000_000.0, eye.high)).max(0.0);
        // (Under an eclipse by what is left of it: told as by day, the eye closed to it from high up, and all was black.)
        let ground = (e * h.over_land() * lum(left(0.0, lit)) * lit * (0.12 + 0.5 * h.cover)) / PI;
        // (Out in space by the very light that comes to what flies there: what is left past the world's edge and what the edge hides, each told, hid it twice, and the eye opened
        // too far as a sun came up: a ship was up to a hundred times as bright as once it was all up.)
        let space = eye.aloft.is_some() && eye.y > super::ORBIT_FROM;
        let others = h.suns.iter().zip(1..h.hides.len()).fold(0.0, |sum, (o, k)| {
            let its = if space { by_star(h, self.sun_out_there(h, k, eye.y)) } else { left(high, dot3(eye.up, o.way)).map(|c| c * (1.0 - h.hides[k])) };
            sum + e * lum(core::array::from_fn(|i| its[i] * o.at_home[i]))
        });
        let past = lum(left(high, mu));
        let star = if space { lum(by_star(h, self.sun_out_there(h, 0, eye.y))).max(past * (1.0 - h.dark)) } else { past * h.left_there() };
        let sun = e * star + others;
        let (through, sky) = (self.turns.left(a, 0.0, mu), table.on(0.0, mu));
        let mut land: V3 = core::array::from_fn(|i| h.star[i] * h.told * ((1.0 - h.eclipsed) * through[i] * mu.max(0.0) + h.over_land() * sky[i]) + self.night[i] * h.clear + round.lamps[i]);
        // (The northern lights by how far under their ring the eye is; today's have the gate's among the bodies'.)
        let north = h.aurora.filter(|a| a.ring.is_some()).map_or(1.0, |a| share(&a.now, eye.up, a.pole, a.night, self.radius / 1000.0));
        if let Some(ring) = h.aurora.and_then(|a| a.ring) {
            (0..3).for_each(|i| land[i] += ring[i] * north * h.clear);
        }
        let mut giants = 0.0;
        for b in &h.lights {
            let up = dot3(eye.up, b.at);
            let sine = up.min(1.0).max(-1.0);
            let (through, sky) = (self.turns.left(a, 0.0, sine), table.on(0.0, sine));
            (0..3).for_each(|i| land[i] += h.star[i] * h.told * b.light[i] * (through[i] * sine.max(0.0) + sky[i]));
            if matches!(b.of, LightOf::Giant | LightOf::Planet(_)) {
                let its = left(high, up);
                giants += (e * lum(core::array::from_fn(|i| its[i] * b.light[i])) * smooth(-0.1, 0.1, up)) / (2.0 * PI);
            }
        }
        let land_lit = lum(land);
        Here { ground, sun, star, land: (e * round.reflects * land_lit) / PI, land_lit, giants, aurora: h.aurora.map_or(0.0, |a| e * lum(a.sky) * north) }
    }
}
/// By its star's light as the eye is told it.
fn by_star(h: &Hour, light: V3) -> V3 {
    core::array::from_fn(|i| light[i] * h.star[i] * h.told)
}
struct Here {
    ground: f64,
    sun: f64,
    star: f64,
    land: f64,
    land_lit: f64,
    giants: f64,
    aurora: f64,
}

/// How far the eye has opened since, 1 as by day: what is told from one beat to the next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Opened {
    pub adapt: f64,
    settling: f64,
    /// Used at once to what it sees: nobody watches it settle.
    pub at_once: bool,
    /// By how much it was off what it wants the last time, as a logarithm.
    off: f64,
}
impl Default for Opened {
    fn default() -> Opened {
        Opened { adapt: 1.0, settling: 0.0, at_once: false, off: 0.0 }
    }
}
/// How long the eye takes to how pale the land under it is, s; it, `s` after it `was`, by how many times: at once where none was.
const PALES: f64 = 0.5;
pub fn settled_to(was: Option<f64>, now: f64, s: f64) -> f64 {
    was.map_or(now, |was| exp(log(was) + (log(now) - log(was)) * (1.0 - exp(-s.max(0.0) / PALES))))
}
impl Opened {
    /// Over to another world's frame: as open as it was, each world's exposure its own.
    pub fn handed(self, was: f64, exposure: f64) -> Opened {
        Opened { adapt: self.adapt * was / exposure, settling: HANDED_FOR, ..self }
    }
    /// Whether it comes from another world's frame, and settles slowly still.
    pub fn from_another(&self) -> bool {
        self.settling > 0.0
    }
    /// Whether it is not used yet to what it sees.
    pub fn settles(&self) -> bool {
        self.off.abs() > USED
    }
    /// How much brighter the stars are drawn, `s` later: as wanted; as slowly as it settles itself, where it comes from another world's frame.
    pub fn stars(&self, was: f64, want: f64, s: f64) -> f64 {
        if self.from_another() && !self.at_once && was > 0.0 && want > 0.0 { exp(log(was) + (log(want) - log(was)) * (1.0 - exp(-s.max(0.0).min(1.0) / HANDED_TAU))) } else { want }
    }
    /// `s` later: fast as the light grows, slowly as it fades.
    pub fn settled(self, want: f64, room: Option<Room>, s: f64) -> Opened {
        let off = log(want) - log(self.adapt);
        if self.at_once {
            return Opened { adapt: want, settling: 0.0, off, ..self };
        }
        let s = s.max(0.0).min(1.0);
        let tau = if self.settling > 0.0 {
            HANDED_TAU
        } else if want < self.adapt {
            if room.is_some_and(|r| r.lighting && r.share > 0.5) { 0.18 } else { 0.3 }
        } else {
            0.9
        };
        let k = if self.adapt == 1.0 && s == 0.0 { 1.0 } else { 1.0 - exp(-s / tau) };
        Opened { adapt: exp(log(self.adapt) + (log(want) - log(self.adapt)) * k), settling: (self.settling - s).max(0.0), off, ..self }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An hour jumped to: watched, it opens in some seconds, and is not used to it till then; with nobody watching, at once.
    #[test]
    fn an_eye_nobody_watches_is_used_to_the_light_at_once() {
        let mut watched = Opened { adapt: 1.0, ..Opened::default() }.settled(30.0, None, 0.6);
        assert!(watched.settles() && watched.adapt < 10.0, "after 0.6 s: {watched:?}");
        let mut took = 0.6;
        while watched.settles() {
            (watched, took) = (watched.settled(30.0, None, 1.0 / 60.0), took + 1.0 / 60.0);
        }
        assert!((29.0..30.1).contains(&watched.adapt) && (2.0..6.0).contains(&took), "{watched:?} after {took} s");
        // (Come from another world too, which else takes it many seconds.)
        let alone = Opened { at_once: true, ..Opened::default().handed(1.0, 2.0) };
        let once = alone.settled(30.0, None, 0.0);
        assert!(once.adapt == 30.0 && once.settles() && !once.from_another(), "there, and told as moving that once: {once:?}");
        assert!(!once.settled(30.0, None, 0.0).settles() && alone.stars(1.0, 5.0, 0.0) == 5.0);
    }

    /// A small sun closes the eye as much looked at straight as 20 degrees beside it, less past that; one that fills the view closes it all the way.
    #[test]
    fn a_small_sun_looked_at_does_not_shut_the_eye() {
        let at = |deg: f64, wide: f64| sun_veil(1.0, deg.to_radians(), wide);
        assert_eq!([at(0.0, SUN_SIZE), at(10.0, SUN_SIZE)], [at(20.0, SUN_SIZE); 2]);
        assert!(at(30.0, SUN_SIZE) < at(20.0, SUN_SIZE) && at(71.0, SUN_SIZE) == 0.0);
        assert!((at(0.0, 0.2) - 10.0).abs() < 1e-9, "a great one, as it was: {}", at(0.0, 0.2));
        let all: Vec<f64> = (0..200).map(|k| at(0.0, 0.0005 * f64::from(k))).collect();
        assert!(all.windows(2).all(|w| w[1] >= w[0]), "one come nearer to closes it more and more");
    }
}

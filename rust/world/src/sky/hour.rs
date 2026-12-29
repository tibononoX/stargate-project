//! A world's sky at a moment, from where an eye is.
use base::sums::{acos, asin, cos, length, pow, sin, smooth};
use rules::heavens::{
    Cover, GiantFace, Heavens, MoonNow, PhaseLaw, Round, SunNow, albedo_of, apart, covered, gate_basis, law_of, lit_share, moon_phase, planetshine, seen_middle, sun_on_moon,
};
use rules::light::air::mist_of;
use rules::light::atmosphere::{night, overcast};
use rules::ephemeris::EARTH_PACE;
use rules::light::aurora::{AuroraNow, aurora_at, aurora_on_land};
use rules::light::{V3, each, lum};
use rules::vec3::{dot3, scale3, sub3};
use rules::weather::{Skies, Weather, WeatherKind, decks_of};
use std::f64::consts::PI;

use super::faces::{Cast, SunFace};
use super::edge::told_from;
use super::{Eye, ORBIT_FROM, Sky, SkyPlanet, UP};

/// The Sun's radius from Earth, radians: what moons' sizes are told in.
pub const SUN_SIZE: f64 = 0.00465;
/// So many moons light a world, so many bodies in all.
const MOONS_LIT: usize = 3;
pub const BODIES_LIT: usize = 6;
/// The sine of the widest a sun is told: from a metre or so over its ground.
const NEAREST: f64 = 1.0 - 1e-9;
/// What a world's sunsets leave of a moon in its shadow: a dim copper.
const COPPER: V3 = [0.11, 0.035, 0.012];
/// All the light of a corona beside its disc's, by how bright it is at the disc's edge (its law, draw/shaders/suns.wgsl, summed out to twelve radii).
const CORONA: f64 = 0.34;
/// Of a night's light, what a sky all overcast keeps from the land.
const CLOUDED: f64 = 0.7;
/// How high the highest clouds are left behind, m over the sea: from none of them to all.
const OVER_CLOUDS: [f64; 2] = [12_000.0, 30_000.0];

/// In the sky's ways: right, up, ahead.
#[derive(Clone, Copy, Debug, Default)]
pub struct Sun {
    pub at: V3,
    /// Where its glare comes from: the middle of what is seen of it, raised by the air as its disc is.
    pub glare: V3,
    /// Radians.
    pub radius: f64,
    /// Beside its light at the planet.
    pub light: f64,
}
/// `light`: by colour, a share of the sun's, unhidden, where the eye is; `at_home`: at the planet. `at` in the sky's ways, `way` in the land's frame.
#[derive(Clone, Copy, Debug)]
pub struct SunOther {
    pub at: V3,
    pub way: V3,
    pub radius: f64,
    pub light: V3,
    pub at_home: V3,
    pub behind: bool,
    pub hidden: f64,
}
/// `at`: the sky's ways; `size`: the Sun's from Earth 1; `lit`: how much of the sun reaches it; `shine`: its planet's light on it, a share of the star's;
/// `from_gate`, `radius`: where it is in the land's frame from the gate's ground, m.
#[derive(Clone, Copy, Debug)]
pub struct ViewedMoon {
    pub at: V3,
    pub size: f64,
    pub tint: f64,
    pub lit: f64,
    pub illumination: f64,
    pub albedo: f64,
    pub law: PhaseLaw,
    pub shine: V3,
    pub from_gate: V3,
    pub radius: f64,
}
/// The giant it goes round, from the eye, in the sky's ways: its radius over its distance; where its world's middle is from the eye, and that one's radius, in
/// its distance.
#[derive(Clone, Copy, Debug)]
pub struct Giant {
    pub at: V3,
    pub wide: f64,
    pub axis: V3,
    pub meridian: V3,
    pub home: [f64; 4],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightOf {
    Moon(usize),
    Giant,
    Sun(usize),
    Aurora,
    Planet(usize),
}
/// Another body's light on the land and the air: its way in the land's frame; by colour, a share of the star's; whether it counts by day.
#[derive(Clone, Copy, Debug)]
pub struct BodyLight {
    pub at: V3,
    pub light: V3,
    pub of: LightOf,
    pub bright: bool,
}
/// The aurora, its pole, the way away from the sun; its light at the gate: on a face turned to where it comes from, a share of the star's; its sky's mean.
#[derive(Clone, Copy, Debug)]
pub struct Aurora {
    pub now: AuroraNow,
    pub pole: V3,
    pub night: V3,
    /// What it gives the land, a share of its star's light now; the same, by itself.
    pub land: V3,
    pub(super) sent: V3,
    pub from: V3,
    pub sky: V3,
    /// Its light on level ground under the middle of its ring at midnight, a share of the Sun's, `sky` its mean there: each place has its part of both
    /// (`northern::share`). None with today's look, which has the gate's for the whole world.
    pub ring: Option<V3>,
}
/// A world's sky and light at a moment. Kept from one to the next: what it holds is filled again.
#[derive(Clone, Debug, Default)]
pub struct Hour {
    pub time: f64,
    /// Its star's light now, its flare in it: `Sky::star` but as it flares. What all here is told a share of.
    pub star: V3,
    /// How much of that the eye is told of (`Sky::told`); how much of it an eclipse takes from the sky at the most.
    pub(super) told: f64,
    pub(super) dark: f64,
    /// Its suns' faces, the sun's first, then as `suns`: none where they are drawn as they were.
    pub faces: Vec<SunFace>,
    /// Every body, from the world's middle.
    pub heavens: Heavens,
    pub sun: Sun,
    pub moons: Vec<ViewedMoon>,
    pub suns: Vec<SunOther>,
    pub giant: Option<Giant>,
    pub planets: Vec<SkyPlanet>,
    /// How much of the sun is hidden.
    pub eclipsed: f64,
    /// How much of each of its suns is hidden from the eye, the sun's first, then as `suns`: from the ground `eclipsed` and theirs; out in space, by the world
    /// flown over too and by every body as it lies from there.
    pub hides: [f64; 3],
    /// What each one's light is on what flies near it, in the same order.
    pub cast: [Cast; 3],
    pub weather: Option<Weather>,
    /// How much it is night; how much of the sky its clouds hide; how much of the planet they cover.
    pub night: f64,
    pub overcast: f64,
    /// How much of its suns' glare and rays its clouds hide: the same, but where its clouds are drawn (`Sky::clouds`).
    pub before: f64,
    /// What its clouds, lit from beneath by a low sun, send down to the land, a share of the star's as `Sky::night` is (`Sky::under_clouds`).
    pub under: V3,
    pub cover: f64,
    /// How much of a night's lights the clouds let down to the land.
    pub clear: f64,
    /// The weather's fog and dust near the ground: what each takes a metre, how high each lies, m.
    pub mist: [f64; 4],
    /// The brightest first.
    pub lights: Vec<BodyLight>,
    pub aurora: Option<Aurora>,
    /// The season of its north, from the middle of its summer, in years.
    pub season: f64,
    /// A moon in this world's shadow: the light its air bends in there.
    pub umbra: V3,
    aurora_of: Option<f64>,
    /// The half minute it is in, and the weather worked out round it.
    round: Option<(f64, [Weather; 4])>,
}

impl Hour {
    /// How much of its star's light an eclipse leaves its sky.
    pub fn left(&self) -> f64 {
        1.0 - self.dark * self.eclipsed
    }
    /// The same, of what comes straight to the eye, wherever it is.
    pub fn left_there(&self) -> f64 {
        1.0 - self.dark * self.hides[0]
    }
    /// How much of the day's sky an eclipse leaves its land: what it leaves in the sky; of its suns as they were, none of it once the sun is wholly hidden.
    pub(super) fn over_land(&self) -> f64 {
        if self.faces.is_empty() { 1.0 - self.eclipsed } else { self.left() }
    }
    /// How much of its sun's light comes straight to the eye, for its glare there: what is not hidden of the disc, or its corona's. (Never what is left in the
    /// sky: a thousand times a corona's, it drew a white sun over the moon before it.) Of its suns as they were, as much as in the sky.
    pub fn straight(&self) -> f64 {
        self.faces.first().map_or(self.left(), |f| (1.0 - self.hides[0]).max(CORONA * f.face.corona.map_or(0.0, |c| c.bright)))
    }
}

/// Out of a frame's ways into them.
pub fn out_of(frame: &[V3; 3], v: V3) -> V3 {
    frame.map(|a| dot3(a, v))
}
/// In a frame, then as the sky has it: right, up, ahead.
pub(super) fn in_sky(frame: &[V3; 3], v: V3) -> V3 {
    let [across, high, back] = out_of(frame, v);
    [across, high, -back]
}

impl Sky {
    /// `forced`: a weather chosen by hand, at all hours.
    pub fn at(&self, time: f64, forced: Option<WeatherKind>, eye: &Eye, out: &mut Hour) {
        out.time = time;
        out.cast = Default::default();
        self.system.at(time, self.latitude, self.facing, self.longitude, &mut out.heavens);
        out.season = self.tones.season(&self.env, self.seed, time);
        out.umbra = if self.airy() { COPPER } else { [0.0; 3] };
        let (from, frame) = eye.sky_from(self.radius);
        self.suns_now(&frame, out);
        self.discs(from, &frame, out);
        self.weather(time, forced, out);
        // (Over its clouds none of them hides the sky: out in space the stars went dim over a world whose weather was dark under one, 2026-12-25.)
        out.overcast *= 1.0 - smooth(OVER_CLOUDS[0], OVER_CLOUDS[1], eye.high);
        out.before = self.clouds.map_or(out.overcast, |c| c[0]);
        out.clear = if self.from_high { 1.0 - CLOUDED * out.before } else { 1.0 };
        if self.clouds.is_some() {
            out.overcast = 0.0;
        }
        self.aurora(time, out);
        self.lights(out);
        let space = eye.aloft.is_some() && eye.y > ORBIT_FROM;
        let at = scale3(eye.up, self.radius + eye.y);
        if space {
            self.seen_from_space(at, &frame, out);
            self.swells(out);
            self.casts(eye.y, out);
        }
        self.planets(space.then_some(at), (eye.up, eye.y), out);
        out.hides = core::array::from_fn(|k| k.checked_sub(1).map_or(out.eclipsed, |k| out.suns.get(k).map_or(0.0, |s| s.hidden)));
        if space {
            self.hidden_in_space(at, told_from(eye.y), &frame, out);
        }
        out.sun.glare = self.raised(out.sun.glare, eye.y);
        out.under = self.under_clouds(out);
    }
    /// How its world is turned at a time and where its sky's bodies are, alone, before the rest of its hour is told (`at`): an eye over another
    /// world is carried over to it by them.
    pub fn turned(&self, time: f64, out: &mut Hour) {
        if out.time != time {
            out.time = time;
            self.system.at(time, self.latitude, self.facing, self.longitude, &mut out.heavens);
        }
    }
    /// An other sun's light, unhidden, a share of the sun's; `k`, its place among them; `now`: their faces, the sun's light with its flare.
    fn sun_tint(&self, (k, s): (usize, &SunNow), share: f64, now: (&[SunFace], V3)) -> V3 {
        self.beside(s.body, k, share, now)
    }
    /// What has a disc, from a place on the ground: as near as they are, they are not quite where they are from the middle.
    fn discs(&self, up: V3, frame: &[V3; 3], out: &mut Hour) {
        let h = &out.heavens;
        let eye = scale3(up, self.radius);
        let mut covers: [Cover; 8] = [Cover { way: UP, radius: 0.0 }; 8];
        let (mut many, mut eclipsed) = (0, 0f64);
        let mut hide = |way: V3, radius: f64| {
            if many < covers.len() {
                covers[many] = Cover { way, radius };
                many += 1;
            }
        };
        out.moons.clear();
        for m in h.moons_of(Round::Home) {
            let to = sub3(m.at, eye);
            let far = length(to);
            let (way, wide) = (to.map(|c| c / far), m.radius / far);
            hide(way, asin(wide.min(0.9999)));
            eclipsed = eclipsed.max(covered(h.sun_radius, wide, apart(way, h.sun)));
            let shine = planetshine(m.at, h.sun, self.radius);
            out.moons.push(ViewedMoon {
                at: in_sky(frame, way),
                size: wide / SUN_SIZE,
                tint: m.tint,
                lit: sun_on_moon(m.at, m.radius, h.sun, h.sun_radius, self.radius),
                illumination: lit_share(m.at, eye, h.sun),
                albedo: albedo_of(m.surface),
                law: law_of(m.surface),
                shine: self.reflects.map(|c| c * shine),
                from_gate: [m.at[0], m.at[1] - self.radius, m.at[2]],
                radius: m.radius,
            });
        }
        out.giant = h.giant.zip(self.system.giant.as_ref()).map(|(g, of)| {
            let to = sub3(g.at, eye);
            let far = length(to);
            let way = to.map(|c| c / far);
            let wide = (of.radius / far).min(0.9999);
            hide(way, asin(wide));
            eclipsed = eclipsed.max(covered(h.sun_radius, asin(wide), apart(way, h.sun)));
            let [x, y, z] = in_sky(frame, eye.map(|c| -c / far));
            Giant { at: in_sky(frame, way), wide, axis: in_sky(frame, g.axis), meridian: in_sky(frame, g.meridian), home: [x, y, z, self.radius / far] }
        });
        out.suns.clear();
        for (k, s) in h.suns.iter().enumerate() {
            eclipsed = eclipsed.max(s.hides);
            let light = self.sun_tint((k, s), s.share, (&out.faces, out.star));
            out.suns.push(SunOther { at: in_sky(frame, s.way), way: s.way, radius: self.wide_from(s.body, s.radius, s.far), light, at_home: light, behind: s.behind, hidden: s.hidden });
        }
        out.eclipsed = eclipsed;
        out.sun = Sun { at: in_sky(frame, h.sun), glare: in_sky(frame, seen_middle(h.sun, h.sun_radius, &covers[..many])), radius: asin((self.sun_across(h) / h.sun_far).min(NEAREST)), light: 1.0 };
    }
    /// Its own, one half minute more worked out as each goes by.
    fn natural(&self, time: f64, round: &mut Option<(f64, [Weather; 4])>) -> Weather {
        let k = Skies::half_minute(time);
        let of = |i: usize| self.skies.worked_out(k + i as f64 - 1.0);
        let its = match *round {
            Some((was, its)) if was == k => its,
            Some((was, its)) if was + 1.0 == k => [its[1], its[2], its[3], of(3)],
            _ => core::array::from_fn(of),
        };
        *round = Some((k, its));
        self.skies.between(&its, time)
    }
    fn weather(&self, time: f64, forced: Option<WeatherKind>, out: &mut Hour) {
        let w = forced.map_or_else(|| self.natural(time, &mut out.round), |kind| self.skies.shown(kind, time));
        let altitude = (asin(out.sun.at[1].min(1.0).max(-1.0)) * 180.0) / PI;
        out.night = night(&self.env, altitude, out.eclipsed);
        let mut air = self.env.atmosphere;
        air.clouds = w.cover.max(w.fog * 0.6).max(0.0).min(1.0);
        out.overcast = overcast(&air).max(if w.dark > 0.001 { 0.6 * w.dark } else { 0.0 });
        let (low, rising) = decks_of(&w, &self.env);
        out.cover = low.max(0.9 * rising).max(self.env.atmosphere.clouds * 0.9).min(1.0);
        out.mist = if self.hazy() { mist_of(&w) } else { [0.0; 4] };
        out.weather = Some(w);
    }
    /// Its light worked out again every two seconds of life (every two of the rules' clock's, sixty times rarer, its flares came in hops); its night's side
    /// where it is.
    fn aurora(&self, time: f64, out: &mut Hour) {
        let (key, night) = ((time * EARTH_PACE / 2000.0).floor(), scale3(out.heavens.sun, -1.0));
        let share = |sent: V3, star: V3| each(|i| sent[i] / star[i].max(1e-9));
        if out.aurora_of == Some(key) {
            if let Some(a) = &mut out.aurora {
                (a.night, a.land) = (night, share(a.sent, out.star));
            }
            return;
        }
        out.aurora_of = Some(key);
        let now = aurora_at(&self.env, self.seed, &self.body, self.by_giant, time, self.winds.at(time));
        out.aurora = now.map(|now| {
            let pole = gate_basis(self.latitude, self.facing)[2];
            let km = self.radius / 1000.0;
            let under = if self.from_high { super::northern::under_the_ring(&now, pole, night, km) } else { UP };
            let on = aurora_on_land(&now, under, pole, night, km);
            // (Told for a midnight that faces straight away from the sun: each place takes off its own, `northern::share`.)
            let whole = if self.from_high { super::northern::by_night(&now, under, pole, night) } else { 1.0 };
            let sent = on.light.map(|c| c / on.from[1].max(1.0 / 3.0));
            Aurora { now, pole, night, land: share(sent, out.star), sent, from: on.from, sky: on.sky.map(|c| c / whole), ring: self.from_high.then(|| on.light.map(|c| c / whole)) }
        });
    }
    /// Every other body's light, the brightest first.
    fn lights(&self, out: &mut Hour) {
        let (h, all, now) = (&out.heavens, &mut out.lights, (&out.faces[..], out.star));
        all.clear();
        for (i, m) in h.moons_of(Round::Home).enumerate() {
            let (way, k) = self.moon_light(h, m);
            if k > 0.0 {
                let light = [0.87, 0.863 - 0.118 * m.tint, 0.839 - 0.29 * m.tint].map(|c| c * k);
                all.push(BodyLight { at: way, light, of: LightOf::Moon(i), bright: false });
            }
        }
        // (The brightest three, by their whole light, their red's.)
        all.sort_unstable_by(|a, b| b.light[0].total_cmp(&a.light[0]));
        all.truncate(MOONS_LIT);
        // (In the game's own look by each place, from its own side: `northern`.)
        if let Some(a) = out.aurora.filter(|a| a.ring.is_none() && a.land[0] + a.land[1] + a.land[2] > 0.0) {
            all.push(BodyLight { at: a.from, light: a.land, of: LightOf::Aurora, bright: false });
        }
        if let Some((g, of)) = h.giant.zip(self.system.giant.as_ref()) {
            let (way, phase, wide) = ball(h, g.at, of.radius);
            let k = (2.0 / 3.0) * pow(wide, 2.0) * phase;
            all.push(BodyLight { at: way, light: of.face.mean.map(|c| c * k), of: LightOf::Giant, bright: false });
        }
        for (i, s) in h.suns.iter().enumerate() {
            all.push(BodyLight { at: s.way, light: self.sun_tint((i, s), s.share, now).map(|c| c * (1.0 - s.hidden)), of: LightOf::Sun(i), bright: false });
        }
        for (p, n) in h.planets.iter().filter_map(|p| Some((p, self.neighbours.iter().find(|n| n.index == p.index)?))) {
            let at = scale3(p.way, p.far);
            let far = length(at);
            let way = at.map(|c| c / far);
            let light = n.drawn.light(apart(scale3(p.sun, -1.0), way), p.light, (p.radius / far).min(0.9999));
            all.push(BodyLight { at: way, light, of: LightOf::Planet(p.index), bright: false });
        }
        // (What cloud keeps from the land: of all that lights a night alike, never of its suns, whose light through the weather is the weather's.)
        if self.from_high {
            all.iter_mut().filter(|b| !matches!(b.of, LightOf::Sun(_))).for_each(|b| b.light = b.light.map(|c| c * out.clear));
        }
        all.retain(|b| lum(b.light) > 0.0);
        all.sort_unstable_by(|a, b| lum(b.light).total_cmp(&lum(a.light)));
        all.truncate(BODIES_LIT);
        all.iter_mut().for_each(|b| b.bright = lum(b.light) > 1e-4);
    }
    /// The way to a moon, and its light, its colour aside.
    fn moon_light(&self, h: &Heavens, m: &MoonNow) -> (V3, f64) {
        let far = length(m.at);
        let way = m.at.map(|c| c / far);
        let alpha = apart(scale3(way, -1.0), h.sun);
        let k = albedo_of(m.surface) * pow(m.radius / far, 2.0) * moon_phase(alpha, law_of(m.surface)) * sun_on_moon(m.at, m.radius, h.sun, h.sun_radius, self.radius);
        (way, k)
    }
    /// From out in space: the sun and the other suns where they are from the eye, as big and as bright.
    fn seen_from_space(&self, at: V3, frame: &[V3; 3], out: &mut Hour) {
        let h = &out.heavens;
        let to = sub3(scale3(h.sun, h.sun_far), at);
        let far = length(to);
        let way = in_sky(frame, unit(to));
        out.sun = Sun { at: way, glare: way, radius: asin((self.sun_across(h) / far).min(NEAREST)), light: pow(h.sun_far / far, 2.0) };
        for ((k, s), shown) in h.suns.iter().enumerate().zip(&mut out.suns) {
            let to = sub3(scale3(s.way, s.far), at);
            let its = length(to);
            shown.at = in_sky(frame, unit(to));
            shown.radius = self.wide_from(s.body, asin(((s.radius * s.far) / its).min(NEAREST)).max(1e-7), its);
            shown.light = self.sun_tint((k, s), s.share * pow(s.far / its, 2.0), (&out.faces, out.star));
            shown.behind = its > far;
        }
    }
    /// How much of each sun is hidden from an eye there: by the world itself (`much`, by degrees from where its ground's edge hid them), its moons, its giant and
    /// its planets, each as it lies from there; and the middle of what is seen of the first.
    fn hidden_in_space(&self, at: V3, much: f64, frame: &[V3; 3], out: &mut Hour) {
        let (h, planets) = (&out.heavens, &out.planets);
        let disc = |to: V3, radius: f64| (unit(to), asin((radius / length(to)).min(0.9999)));
        let high = length(at) - self.radius;
        let world = (unit(scale3(at, -1.0)), PI / 2.0 + self.edge(high)[1]);
        let giant = h.giant.zip(self.system.giant.as_ref()).map(|(g, of)| disc(sub3(g.at, at), of.radius));
        let bodies = || h.moons_of(Round::Home).map(|m| disc(sub3(m.at, at), m.radius)).chain(giant).chain(planets.iter().filter(|p| p.before && !p.home).map(|p| (p.at, p.wide)));
        let suns = core::iter::once((scale3(h.sun, h.sun_far), self.sun_across(h))).chain(h.suns.iter().map(|s| (scale3(s.way, s.far), s.radius * s.far)));
        for (k, (hides, (sun, radius))) in out.hides.iter_mut().zip(suns).enumerate() {
            let (way, wide) = disc(sub3(sun, at), radius);
            let by = |(its, broad): (V3, f64)| covered(wide.max(1e-7), broad, apart(way, its));
            // (The world's by the way its rim bends the light: it hides less than it is wide, and what is seen just over it is pressed flat.)
            let past = self.seen_past_rim(apart(way, world.0) - PI / 2.0, wide.max(1e-7), high);
            *hides = bodies().fold(much * (1.0 - past), |all, b| all.max(by(b)));
            if k == 0 && *hides > 0.0 && *hides < 1.0 {
                let mut covers = [Cover { way: UP, radius: 0.0 }; 8];
                let before = (much > 0.0).then_some(world).into_iter().chain(bodies()).filter(|b| by(*b) > 0.0);
                covers.iter_mut().zip(before).for_each(|(c, (way, radius))| *c = Cover { way, radius });
                out.sun.glare = in_sky(frame, seen_middle(way, wide, &covers));
            }
        }
    }
    /// The giant's face, for who draws it.
    pub fn giant_face(&self) -> Option<&GiantFace> {
        self.system.giant.as_ref().map(|g| &g.face)
    }
}
pub(super) fn unit(v: V3) -> V3 {
    let l = length(v);
    v.map(|c| c * (1.0 / if l == 0.0 { 1.0 } else { l }))
}
/// A far ball lit by the sun: the way to it, its phase as Lambert's, its radius over its distance.
fn ball(h: &Heavens, at: V3, radius: f64) -> (V3, f64, f64) {
    let far = length(at);
    let way = at.map(|c| c / far);
    let alpha = apart(scale3(way, -1.0), h.sun);
    (way, (sin(alpha) + (PI - alpha) * cos(alpha)) / PI, (radius / far).min(0.9999))
}
pub(super) fn phase_angle(sun: V3, way: V3) -> f64 {
    acos((-(sun[0] * way[0] + sun[1] * way[1] + sun[2] * way[2])).min(1.0).max(-1.0))
}

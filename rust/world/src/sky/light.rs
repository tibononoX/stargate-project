//! The light on the land where an eye is: what comes one way, and what the whole sky sends down. As light off a white ground, as open as the eye is.
use base::sums::{asin, cos, length, pow, smooth, tan};
use rules::light::air::{mist_at_eye, mist_veil};
use rules::light::atmosphere::DUST_ALBEDO;
pub use rules::light::sky_light::SkyLight;
use rules::light::{V3, each, lum, reflects};
use std::f64::consts::PI;

use super::hour::{Hour, LightOf, SUN_SIZE};
use super::northern::Here;
use super::seasons::Now;
use super::{Colors, Eye, Sky};
use crate::map::covers::QuickBiome as Q;
use crate::numbers::covers::{COVERS, Cover};

/// `from`: the way of the strongest light, as the land lies (right, up, back); `direct`: its light; `ambient`: the sky's and all the others'.
#[derive(Clone, Copy, Debug, Default)]
pub struct LandLight {
    pub from: V3,
    pub direct: V3,
    pub ambient: V3,
    /// How wide its light's body is seen, half of it, as a length at 1 m: a shadow's edge is as soft as that, as far as what casts it is. Nought: a point.
    pub wide: f64,
    /// The strongest other sun's way, as `from`, and its light, which `ambient` has as it lights level ground: what faces it has more, what is turned from
    /// it less (draw/shaders/falls/suns.wgsl). Noughts: none.
    pub beside: [V3; 2],
    /// That one is no sun but half a sky wide, the northern lights: it goes round what it falls on, and nothing casts a sharp shadow in it.
    pub soft: bool,
}
impl LandLight {
    /// The northern lights' too: over all, and from their side where no other sun is stronger.
    pub fn under_the_northern(&mut self, n: &Here) {
        self.ambient = plus(self.ambient, n.level, 1.0);
        if lum(n.beside[1]) > lum(self.beside[1]) {
            (self.beside, self.soft) = (n.beside, true);
        }
    }
    /// What the sunlit ground round about, which reflects so much, sends up.
    pub fn off_the_ground(&self, around: V3) -> V3 {
        each(|i| around[i] * (self.direct[i] * self.from[1].max(0.0) + self.ambient[i]))
    }
    /// What fog and blown dust give back of it.
    pub fn off_the_mist(&self) -> [V3; 2] {
        let level = each(|i| self.direct[i] * self.from[1].max(0.0) + self.ambient[i]);
        [level, each(|i| level[i] * DUST_ALBEDO[i])]
    }
}
/// Another sun that gives less, a share of all the light there, is not told apart: no slope would show it, and each pixel would ask.
const FAINT: f64 = 0.003;
/// The widest a light is told, half of it, radians: softer still, no picture of what stands could tell it.
const WIDEST: f64 = 0.17;

fn times(a: V3, b: V3) -> V3 {
    each(|i| a[i] * b[i])
}
fn plus(a: V3, b: V3, k: f64) -> V3 {
    each(|i| a[i] + b[i] * k)
}

/// Clouds over a low sun: how much of its light so high up their undersides send down where they cover the whole sky, till which height of it (its sine), and how much deeper
/// its colour is on them than it comes to them. The last two as `pass/clouds.wgsl` draws them.
const UNDER: f64 = 0.17;
const LOW_SUN: f64 = 0.3;
const DEEPER: V3 = [0.0, 0.3, 1.4];

impl Sky {
    /// What the clouds overhead, lit from beneath by each low sun, give the land: its evening's and its morning's colour.
    pub(super) fn under_clouds(&self, h: &Hour) -> V3 {
        let much = UNDER * h.weather.over * h.over_land();
        if much <= 0.0 {
            return [0.0; 3];
        }
        let others = h.lights.iter().enumerate().filter(|(_, b)| b.bright).map(|(k, b)| (self.seen_at(h, k)[1], times(h.star, b.light)));
        core::iter::once((h.sun.at[1], h.star)).chain(others).fold([0.0; 3], |sum, (sine, star)| plus(sum, self.from_beneath(star, sine), much))
    }
    /// The same of one sun, where they cover the whole sky, over `UNDER`: `star` its light, `sine` its height's.
    fn from_beneath(&self, star: V3, sine: f64) -> V3 {
        let evening = 1.0 - smooth(0.0, LOW_SUN, sine);
        if evening <= 0.0 || sine < -0.1 {
            return [0.0; 3];
        }
        let comes = times(star, self.turns.on_land(self.air_now(), super::SHEET / self.radius, sine, self.dry));
        let most = comes.iter().fold(1e-12, |a: f64, b| a.max(*b));
        each(|i| evening * comes[i] * pow(comes[i] / most, DEEPER[i] * evening * evening))
    }
    /// Where the sky has a body that gives light: right, up, ahead.
    pub(super) fn seen_at(&self, h: &Hour, k: usize) -> V3 {
        let b = &h.lights[k];
        let there = match b.of {
            LightOf::Moon(i) => h.moons.get(i).map(|m| m.at),
            LightOf::Giant => h.giant.map(|g| g.at),
            LightOf::Sun(i) => h.suns.get(i).map(|s| s.at),
            LightOf::Aurora | LightOf::Planet(_) => None,
        };
        there.unwrap_or([b.at[0], b.at[1], -b.at[2]])
    }
    /// How wide it is seen, half of it, as a length at 1 m.
    fn wide_at(h: &Hour, of: LightOf) -> f64 {
        let radius = match of {
            LightOf::Moon(i) => h.moons.get(i).map_or(0.0, |m| m.size * SUN_SIZE),
            LightOf::Giant => h.giant.map_or(0.0, |g| asin(g.wide.min(1.0))),
            LightOf::Sun(i) => h.suns.get(i).map_or(0.0, |s| s.radius),
            LightOf::Aurora | LightOf::Planet(_) => 0.0,
        };
        tan(radius.clamp(0.0, WIDEST))
    }
    /// `over_sea`: how high the ground under the eye is over the sea, m; `open`: how open the eye is (`exposure` times how far it has adapted).
    pub fn land_light(&self, h: &Hour, eye: &Eye, table: &SkyLight, over_sea: f64, open: f64) -> LandLight {
        self.light_at(h, eye, table, [over_sea, 0.0], open)
    }
    /// The same on a ship where the eye is, through the air over it alone: its sun goes down later than the land's, and may light it from below (the owner, 2026-12-30: "it
    /// only recieve what it should recieve and have proper coloration").
    pub fn ship_light(&self, h: &Hour, eye: &Eye, table: &SkyLight, over_sea: f64, open: f64) -> LandLight {
        let high = eye.y.max(over_sea);
        self.light_at(h, eye, table, [high, high - over_sea], open)
    }
    /// So high over the sea, and over the ground under that, m.
    fn light_at(&self, h: &Hour, eye: &Eye, table: &SkyLight, at: [f64; 2], open: f64) -> LandLight {
        let ([high, over], flies) = (at.map(|m| m.max(0.0) / self.radius), at[1] > 0.0);
        let through = |sine: f64| self.turns.on_ship(self.air_now(), [high, over], sine, self.dry);
        // (Two lights nearer than 3° cast one shadow.)
        let (k, together) = (open / PI, cos((3.0 * PI) / 180.0));
        let sun = h.sun.at;
        let sunlight = h.star.map(|c| c * ((1.0 - h.eclipsed) * k));
        let mut ambient = times(h.star.map(|c| c * (h.over_land() * k)), table.on(high, sun[1]));
        let (mut direct, mut from) = (times(sunlight, through(sun[1])), sun);
        let (mut beside, mut strong) = ([[0.0; 3]; 2], true);
        let mut wide = tan(h.sun.radius.clamp(0.0, WIDEST));
        let keep = |way: V3, its: V3, beside: &mut [V3; 2]| {
            if lum(its) > lum(beside[1]) {
                *beside = [way, its];
            }
        };
        for (i, body) in h.lights.iter().enumerate() {
            let at = self.seen_at(h, i);
            // (A moon this far down gives nothing; another sun has its own twilight, to its end.)
            if at[1] <= -0.1 && !body.bright {
                continue;
            }
            let light = times(h.star.map(|c| c * k), body.light);
            let its = times(light, through(at[1]));
            ambient = plus(ambient, times(light, table.on(high, at[1])), 1.0);
            if lum(direct) > 0.0 && at[0] * from[0] + at[1] * from[1] + at[2] * from[2] > together {
                direct = plus(direct, its, 1.0);
            } else if lum(its) > lum(direct) {
                ambient = plus(ambient, direct, from[1].max(0.0));
                if strong {
                    keep(from, direct, &mut beside);
                }
                (direct, from, strong) = (its, at, body.bright);
                wide = Self::wide_at(h, body.of);
            } else {
                ambient = plus(ambient, its, at[1].max(0.0));
                if body.bright {
                    keep(at, its, &mut beside);
                }
            }
        }
        ambient = plus(plus(ambient, self.night, k * h.clear), h.under, k);
        // (On high ground a sun shines on from under the level: from the level then, as low as the land's shaders take it. Told from overhead, the snow round the eye was as bright
        // as at noon on a summit at sunset, ticket 277.)
        let from = match lum(direct) > 0.0 {
            _ if from[1] > 0.0 => [from[0], from[1], -from[2]],
            true => [from[0], if flies { from[1] } else { 0.0 }, -from[2]],
            false => [0.0, 1.0, 0.0],
        };
        let n = length(from);
        let from = from.map(|c| c / n);
        let mist = mist_at_eye(h.mist, eye.y);
        let (direct, ambient) = mist_veil(mist, from[1], direct, ambient);
        // (Down to a little under the edge, as a hill's side has it.)
        let [[x, up, ahead], its] = beside;
        let beside = if lum(its) > FAINT * (lum(direct) + lum(ambient)) { [[x, up, -ahead], mist_veil(mist, up, its, [0.0; 3]).0] } else { [[0.0; 3]; 2] };
        LandLight { from, direct, ambient, wide, beside, soft: false }
    }
}

/// How the bare ground of a cover is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lays {
    Litter,
    Grass,
    Rock,
    Snow,
    Soil,
}
/// Today's `foot.ts` `landsGround`.
pub fn lays(c: Cover) -> Lays {
    match c {
        Cover::Map(Q::Ice) => Lays::Snow,
        Cover::Map(Q::BareRock) => Lays::Rock,
        _ if c.wooded() >= 0.5 => Lays::Litter,
        Cover::Map(Q::Meadows | Q::Steppe | Q::Savanna | Q::Tundra | Q::Mediterranean | Q::HeathAndMoor) | Cover::Bog | Cover::SaltMarsh => Lays::Grass,
        _ => Lays::Soil,
    }
}
/// How much of the north's season a place has, 0 to 1, by its latitude's sine: as its covers do (`world/rules/ground.wgsl` `groundCovers`).
pub fn north_of(sine: f32) -> f64 {
    smooth(-0.05, 0.05, f64::from(sine))
}
/// What the land round a place reflects, by colour. `shares`: each cover's there; `north`: how much of the north's season it has; `wooded`: how whole its woods are.
pub fn land_around(shares: &[f64; 32], north: f64, wooded: f64, tones: &Now, colors: &Colors) -> V3 {
    let tone = |cover: usize, t: usize, c: usize| north * f64::from(tones[cover * 3 + t][c]) + (1.0 - north) * f64::from(tones[(COVERS.len() + cover) * 3 + t][c]);
    let (mut ground, mut canopy, mut woods) = ([0.0; 3], [0.0; 3], 0.0);
    for (i, s) in shares.iter().enumerate().filter(|(_, s)| **s > 0.0) {
        let w = s * COVERS[i].wooded();
        woods += w;
        for c in 0..3 {
            let (soil, grass) = (tone(i, 2, c), tone(i, 0, c));
            ground[c] += s * match lays(COVERS[i]) {
                Lays::Litter => 0.6 * colors.floor[c] + 0.4 * soil,
                Lays::Grass => 0.2 * soil + 0.8 * grass,
                Lays::Rock => colors.rock[c],
                Lays::Snow => 0.93,
                Lays::Soil => soil,
            };
            canopy[c] += w * tone(i, 1, c);
        }
    }
    let wooded = wooded.max(0.0).min(1.0);
    each(|c| {
        let g = ground[c];
        reflects((g + (if woods > 0.0 { canopy[c] / woods } else { g } - g) * wooded).max(0.0).min(1.0))
    })
}

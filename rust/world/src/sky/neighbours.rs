//! The system's other planets as they shine: what each reflects, its air, how its light goes with its phase. An estimate of its ground, till that is drawn.
use rules::bodies::SystemBodies;
use rules::calendar::year_of;
use rules::environment::{Biome, Environment};
use rules::giant::GiantKind;
use rules::heavens::{CLOUD_DEPTH, CLOUD_G, PhaseLaw, Veil, giant_albedo, lambert_phase, law_of, moon_phase, planet_over};
use rules::light::air::{AirLayers, air_layers};
use rules::light::atmosphere::night_glow;
use rules::light::planet_air::{PlanetAir, Spread};
use rules::light::{V3, each, lum, reflects};
use rules::moons::{MoonSurface, World, neighbour_world};
use rules::sky::system_motion;
use rules::system::{PlanetBody, PlanetKind};
use std::f64::consts::PI;
use std::sync::{Arc, LazyLock};

use super::colors::of;
use super::ground::ground_of;
use crate::other_world::{Among, NO_AIR, OwnWorld, host_of, own_world};

/// A thick air, bar: a Venus's, its deck so deep, its top where so much of it is left over it.
const THICK_AIR: f64 = 8.0;
const THICK_CLOUDS: f64 = 40.0;
const DECK_TOP: f64 = 0.04;
/// So many steps from full to new its light's spread is kept at.
const SPREADS: usize = 48;

/// What the sky draws a body by: as bright full as it is, by colour; its dust's law, if it has no air; what its ground reflects; its air. `lambert`: a plain ball.
#[derive(Clone, Debug)]
pub struct Drawn {
    pub geometric: V3,
    pub law: Option<PhaseLaw>,
    pub mean: V3,
    pub air: Option<PlanetAir>,
    pub lambert: bool,
    /// How its light lies over its disc, over its ground, from full to new; the same whatever its ground, which it is told from.
    spreads: Vec<V3>,
    by: Spreads,
}
/// Its air's own light at night, a radius of its layer's middle; that middle and half its width, its radii.
#[derive(Clone, Copy, Debug, Default)]
pub struct Glow {
    pub light: V3,
    pub at: [f64; 2],
}
/// How a body's light lies over its disc from full to new, whatever its ground: its air's, some milliseconds to work out; a bare one's, a plain ball's, the
/// same for all.
type Spreads = Arc<[Spread]>;
fn spreads(air: Option<&PlanetAir>, lambert: bool) -> Spreads {
    static BARE: LazyLock<[Spreads; 2]> = LazyLock::new(|| [false, true].map(|lambert| by_phase(None, lambert)));
    match air {
        Some(air) if !lambert => by_phase(Some(air), false),
        _ => BARE[usize::from(lambert)].clone(),
    }
}
fn by_phase(air: Option<&PlanetAir>, lambert: bool) -> Spreads {
    (0..=SPREADS).map(|k| Spread::of(air, lambert, (k as f64 / SPREADS as f64) * PI)).collect()
}
/// `index`: its place among the system's planets.
#[derive(Clone, Debug)]
pub struct Neighbour {
    pub index: usize,
    pub reflects: V3,
    pub drawn: Drawn,
    pub glow: Glow,
    pub airy: bool,
    veil: Option<Veil>,
    /// Its air as it is, its haze, its dust and its clouds with it, and as its own land is seen from high up (`clear`); which of the two it is drawn with.
    airs: [Option<(Veil, Option<PlanetAir>)>; 2],
    /// What its ground reflects on the mean, as its seed estimates it, till its ground is baked.
    estimate: V3,
}

impl Drawn {
    fn new(reflected: V3, airless: Option<PhaseLaw>, mean: V3, air: Option<PlanetAir>) -> Drawn {
        let mut d = Drawn { geometric: reflected, law: airless, mean, lambert: false, spreads: Vec::new(), by: spreads(air.as_ref(), false), air };
        d.over(reflected, mean);
        d
    }
    /// Over a ground that reflects `mean`, `reflected` with its air over it: as it was else (no more than a few sums: its planets' were all worked out
    /// again as each one's ground was baked, 20 ms of a frame, till 2026-12-25).
    fn over(&mut self, reflected: V3, mean: V3) {
        // (Airless, as the Moon is to its ground; with air, a Lambert ball's two thirds.)
        self.geometric = if self.law.is_some() || self.lambert { reflected } else { reflected.map(|c| (2.0 / 3.0) * c) };
        self.mean = mean;
        self.spreads.clear();
        self.spreads.extend(self.by.iter().map(|s| s.over(self.air.as_ref(), self.lambert, mean)));
    }
    /// A moon by what it reflects and its law.
    pub fn moon(albedo: f64, law: PhaseLaw) -> Drawn {
        Drawn::new([albedo; 3], Some(law), [albedo; 3], None)
    }
    /// How its light lies over its disc at a phase (radians, 0 full).
    pub fn spread_at(&self, alpha: f64) -> V3 {
        let at = (alpha.max(0.0).min(PI) / PI) * SPREADS as f64;
        let k = (at.floor() as usize).min(SPREADS - 1);
        let (a, b, t) = (self.spreads[k], self.spreads[k + 1], at - k as f64);
        each(|c| a[c] + (b[c] - a[c]) * t)
    }
    /// Its light at the eye, a share of the star's at home: it gets `light` of that, and looks so wide (its radius over its distance).
    pub fn light(&self, alpha: f64, light: f64, wide: f64) -> V3 {
        if self.air.is_some() {
            let (s, f) = (self.spread_at(alpha), self.spread_at(0.0));
            return each(|i| self.geometric[i] * (s[i] / f[i]) * light * wide * wide);
        }
        let phase = self.law.map_or_else(|| lambert_phase(alpha), |law| moon_phase(alpha, law));
        self.geometric.map(|c| c * phase * light * wide * wide)
    }
}

/// Of the gate's environment and seed, every planet but one (`but`: its place among them): the world one is on.
pub fn neighbours_from(bodies: &SystemBodies, but: Option<usize>) -> Vec<Neighbour> {
    (0..bodies.system.planets.len()).filter(|k| Some(*k) != but).map(|k| neighbour_of(bodies, k)).collect()
}
pub fn neighbour_of(bodies: &SystemBodies, index: usize) -> Neighbour {
    let (system, env, seed) = (&bodies.system, &bodies.env, bodies.seed);
    let planet = &system.planets[index];
    let motion = system_motion(system, env, seed);
    let host = host_of(system, motion.pair.is_some());
    let map = neighbour_world(planet, seed, index, &system.star, host);
    if planet.kind.giant() {
        return giant(index, planet.kind, &map);
    }
    let age = system.star.age;
    if planet.gate {
        let year_days = (year_of(env, seed).hours * 60.0) / env.day.minutes;
        return rocky(index, env, seed, &system.planet, age, year_days);
    }
    let OwnWorld { seed: own, env, body, orbit } = own_world(&Among { seed, gate: env, system, bodies }, index, &map, &motion, host);
    rocky(index, &env, own, &body, age, orbit.year_days)
}
fn rocky(index: usize, env: &Environment, seed: u32, body: &PlanetBody, age: f64, year_days: f64) -> Neighbour {
    let veil = veil_of(env, body);
    let clear = clear(env, &veil);
    let airs = [veil, clear].map(|v| Some((v, air_of(env, &v))));
    let (veil, air) = if super::HAZE_ON_LAND { (veil, air_of(env, &veil)) } else { (clear, air_of(env, &clear)) };
    let mean = ground_of(env, seed, body, age, year_days);
    let albedo = planet_over(&veil, mean);
    let airy = env.atmosphere.pressure >= NO_AIR;
    let drawn = Drawn::new(albedo, (!airy).then(|| dust_law(env)), mean, air);
    Neighbour { index, reflects: albedo, drawn, glow: glow_of(env, &veil.air), airy: env.atmosphere.pressure > NO_AIR, veil: Some(veil), airs, estimate: mean }
}
fn dust_law(env: &Environment) -> PhaseLaw {
    law_of(if env.biome == Biome::Ice { MoonSurface::Ice } else { MoonSurface::Rock })
}
impl Neighbour {
    /// Whether it has a ground: no giant has.
    pub fn solid(&self) -> bool {
        self.veil.is_some()
    }
    /// Drawn with its haze, its dust and its clouds, or without, as its own land is from high up (`Sky::hazy`): its ball is then of the colours one
    /// lands on, no paler (ticket 24).
    pub fn seen_through(&mut self, hazy: bool) {
        if let Some((veil, air)) = self.airs[usize::from(!hazy)] {
            let mean = self.drawn.mean;
            (self.veil, self.drawn.air, self.drawn.by) = (Some(veil), air, spreads(air.as_ref(), false));
            self.grounded(Some(mean));
        }
    }
    /// Its light once its ground is drawn, which reflects `mean` over its whole face (today's groundLight); none, by its estimate again.
    pub fn grounded(&mut self, mean: Option<V3>) {
        let mean = mean.unwrap_or(self.estimate);
        if let Some(veil) = &self.veil {
            self.reflects = planet_over(veil, mean);
            self.drawn.over(self.reflects, mean);
        }
    }
}
/// A giant: as bright full as its kind, of the colour the system's map has it.
fn giant(index: usize, kind: PlanetKind, map: &World) -> Neighbour {
    let kind = match (kind == PlanetKind::GasGiant, map.rings.is_some()) {
        (true, true) => GiantKind::Saturnian,
        (true, false) => GiantKind::Jovian,
        (false, true) => GiantKind::Ice,
        (false, false) => GiantKind::Neptunian,
    };
    let hue = of(map.color, 1.0).map(reflects);
    let geometric = hue.map(|c| (c / lum(hue).max(1e-6)) * giant_albedo(kind));
    let spherical = geometric.map(|c| 1.5 * c);
    let mut drawn = Drawn { geometric, law: None, mean: spherical, air: None, lambert: true, spreads: Vec::new(), by: spreads(None, true) };
    drawn.over(geometric, spherical);
    Neighbour { index, reflects: spherical, drawn, glow: Glow { light: [0.0; 3], at: [0.0, 1.0] }, airy: false, veil: None, airs: [None, None], estimate: spherical }
}

/// Over its ground: its air and its clouds, a thick air's a Venus's.
fn veil_of(env: &Environment, body: &PlanetBody) -> Veil {
    let p = env.atmosphere.pressure;
    let air = air_layers(env, body.scale_height * 1000.0, body.radius_km * 1000.0);
    Veil { air, clouds: if p >= NO_AIR { env.atmosphere.clouds } else { 0.0 }, cloud_depth: if p >= THICK_AIR { THICK_CLOUDS } else { CLOUD_DEPTH } }
}
/// The same as its land is seen from high up for now (`HAZE_ON_LAND`): its gas alone, neither haze, dust nor clouds; a thick one as it is, its deck all one sees of it.
fn clear(env: &Environment, veil: &Veil) -> Veil {
    let mut v = *veil;
    if env.atmosphere.pressure < THICK_AIR {
        let a = &mut v.air;
        (a.dust_scatters, a.dust_takes, a.haze_scatters, a.haze_takes) = ([0.0; 3], [0.0; 3], [0.0; 3], [0.0; 3]);
        v.clouds = 0.0;
    }
    v
}
/// As the sky draws it far off; a thick one's, only what is over its deck.
fn air_of(env: &Environment, veil: &Veil) -> Option<PlanetAir> {
    let p = env.atmosphere.pressure;
    if p < NO_AIR {
        return None;
    }
    let a = &veil.air;
    let over = if p >= THICK_AIR { (DECK_TOP / p).min(1.0) } else { 1.0 };
    let (gas, dust, haze) = (a.gas_scatters[1] * a.gas, a.dust_scatters[1] * a.dust, a.haze_scatters[1] * a.haze);
    let tau = (if p >= THICK_AIR { THICK_CLOUDS } else { CLOUD_DEPTH }) * (1.0 - CLOUD_G);
    Some(PlanetAir {
        height: (gas * a.gas + dust * a.dust + haze * a.haze) / (gas + dust + haze).max(1e-12),
        rayleigh: each(|c| a.gas_scatters[c] * a.gas * over),
        mie: each(|c| (a.dust_scatters[c] * a.dust + a.haze_scatters[c] * a.haze) * over),
        takes: each(|c| (a.gas_takes[c] * a.gas + a.dust_takes[c] * a.dust + a.haze_takes[c] * a.haze + a.ozone_takes[c] * a.ozone[1]) * over),
        g: if dust + haze > 0.0 { (a.dust_g[1] * dust + a.haze_g * haze) / (dust + haze) } else { 0.0 },
        clouds: veil.clouds,
        deck: tau / (2.0 + tau),
    })
}
/// As bright straight up as Earth's: a share of the Sun's light from Earth, a steradian.
const GLOWS: f64 = 8e-10;
pub(super) fn glow_of(env: &Environment, air: &AirLayers) -> Glow {
    if env.atmosphere.pressure <= NO_AIR {
        return Glow { light: [0.0; 3], at: [0.0, 1.0] };
    }
    let k = GLOWS / (air.glow[1] * PI.sqrt());
    Glow { light: night_glow(&env.atmosphere).map(|c| c * k), at: air.glow }
}
/// The world one is on as the others' skies draw it, a planet: its ground's light to tell once baked.
pub fn home_seen(bodies: &SystemBodies, index: usize, moon: Option<MoonSurface>) -> Option<Neighbour> {
    moon.is_none().then(|| neighbour_of(bodies, index))
}
/// The world one is on, as the others' skies draw it: as `home_seen` has it, or a moon.
pub fn home_drawn(seen: Option<&Neighbour>, moon: Option<MoonSurface>) -> Drawn {
    let surface = moon.unwrap_or(MoonSurface::Rock);
    seen.map_or_else(|| Drawn::moon(rules::heavens::albedo_of(surface), law_of(surface)), |n| n.drawn.clone())
}

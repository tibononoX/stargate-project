use base::sums::{acos, asin, atan2, fixed, log10, pow, sin};
use serde::Serialize;

use crate::bodies::{Role, SystemBodies, SystemBody, between};
use crate::environment::{Body, SkyClock, body_at, sky_clock, west_is_right};
use crate::giant::{Eclipses, giant_angular_radius, giant_eclipse, giant_now, giant_phase};
use crate::moons::{AU_KM, MoonSurface};
use crate::sky::{EARTH_RADIUS_AU, SUN_RADIUS_AU, SystemSky, magnitude_of, system_sky};
use crate::system::SystemPlanet;
use crate::solar::SOLAR_ID;
use crate::solar_bodies::{next_full_moon, solar_sky};
use crate::vec3::{Vec3, add3, cross3, dot3, length3, scale3, sub3, unit3};
use crate::{HOUR, MINUTE, RAD, TURN};

/// Where a body stands in the gate's sky.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkyPlace {
    /// Degrees: over the horizon, and from the north through the east; from the sun.
    pub altitude: f64,
    pub azimuth: f64,
    pub from_sun: f64,
    /// None: brighter than any star, or unknown.
    pub magnitude: Option<f64>,
    /// The share of its disc; none: a star.
    pub lit: Option<f64>,
    /// Degrees.
    pub across: f64,
}

fn azimuth_of(b: &Body, latitude: f64) -> f64 {
    let west = b.across * west_is_right(latitude);
    let north = if latitude >= 0.0 { -b.ahead } else { b.ahead };
    (atan2(-west, north) / RAD + 360.0) % 360.0
}
fn seen(b: &Body) -> [f64; 3] {
    [b.across, sin(b.altitude * RAD), b.ahead]
}
const SUN_ACROSS: f64 = (2.0 * SUN_RADIUS_AU) / RAD;

/// The gate's sky at a moment, told once for all the bodies asked of it.
pub struct GateSky<'a> {
    map: &'a SystemBodies,
    now: f64,
    clock: SkyClock,
    sky: SystemSky,
}
impl GateSky<'_> {
    pub fn of(map: &SystemBodies, now: f64) -> GateSky<'_> {
        let mut clock = sky_clock(&map.env, map.seed, now);
        // (Its sun where its bodies have it, as the scene's sky does: at Kepler's pace along its year, its true height. Laid as today's, its clock's.)
        if !map.today_s
            && map.system.id != SOLAR_ID
            && let Some(star) = map.by_id(&map.system.star.id)
        {
            clock.sun = from_gate(map, map.place(star, now), now);
        }
        GateSky { map, now, clock, sky: system_sky(&map.system, &map.env, map.seed, now) }
    }
    /// None: the gate's own world, and its neighbours' moons, which show as their planet does.
    pub fn place(&self, id: &str) -> Option<SkyPlace> {
        let GateSky { map, now, clock, sky } = self;
        let (system, env, now) = (&map.system, &map.env, *now);
        let body = map.by_id(id).filter(|b| !b.gate)?;
        if system.id == SOLAR_ID {
            return (body.role != Role::Moon || body.parent.as_ref() == Some(&map.gate().id)).then(|| solar_sky(body, now));
        }
        let place = |b: &Body, magnitude: Option<f64>, lit: Option<f64>, across: f64| SkyPlace {
            altitude: b.altitude,
            azimuth: azimuth_of(b, env.day.latitude),
            from_sun: between(seen(b), seen(&clock.sun)),
            magnitude,
            lit,
            across,
        };
        if let Some(k) = body.sky_moon {
            let m = clock.moons.get(k)?;
            let albedo = if body.surface == Some(MoonSurface::Ice) { 0.5 } else { 0.12 };
            let flux = albedo * system.orbit.starlight * pow(m.size * SUN_RADIUS_AU, 2.0) * 1e-4f64.max(pow(m.illumination, 1.6));
            return Some(place(&m.body, Some(-26.74 - 2.5 * log10(flux)), Some(m.illumination), m.size * SUN_ACROSS));
        }
        if let Some(giant) = &body.giant {
            let at = giant_now(giant, &env.day, now);
            return Some(place(&at, None, Some(giant_phase(giant, &at, env, map.seed, now).lit), (2.0 * giant_angular_radius(giant)) / RAD));
        }
        if body.id == system.star.id {
            return Some(SkyPlace { from_sun: 0.0, ..place(&clock.sun, None, None, sky.sun_size * SUN_ACROSS) });
        }
        if !map.today_s && body.role != Role::Moon {
            // (Where its orbit has it, as the scene's sky shows it: oval, tilted, at Kepler's pace.)
            let seen = from_gate(map, map.place(body, now), now);
            let Some(p) = &body.planet else {
                let o = sky.others.iter().find(|o| o.id == id)?;
                return Some(place(&seen, Some(o.magnitude), o.lit, o.size * SUN_ACROSS));
            };
            let (magnitude, lit, size) = self.shine(body, p);
            return Some(place(&seen, Some(magnitude), Some(lit), size * SUN_ACROSS));
        }
        let o = sky.others.iter().find(|o| o.id == id)?;
        Some(place(&o.body, Some(o.magnitude), o.lit, o.size * SUN_ACROSS))
    }
    /// A planet's light as the gate sees it where its orbit has it: its magnitude, its lit share, its size (the sun's radius at its distance, 1),
    /// as today's tells it from where today's had it (`sky::system_sky`).
    fn shine(&self, body: &SystemBody, p: &SystemPlanet) -> (f64, f64, f64) {
        let (map, now) = (self.map, self.now);
        let at = map.place(body, now);
        let star = map.by_id(&map.system.star.id).map_or([0.0; 3], |s| map.place(s, now));
        let (to_star, to_gate) = (sub3(star, at), sub3(map.place(map.gate(), now), at));
        let (from_star, distance) = (length3(to_star), length3(to_gate));
        let phase = dot3(to_star, to_gate) / 1e-9f64.max(from_star * distance);
        let albedo = if p.kind.giant() { 0.5 } else { 0.3 };
        let radius = p.radius * EARTH_RADIUS_AU;
        // (Its starlight where it is now, nearer or farther than its mean.)
        let light = p.insolation * pow(p.distance / 1e-9f64.max(from_star), 2.0);
        let flux = (albedo * light * radius * radius * (1.0 + phase)) / 2.0 / 1e-9f64.max(distance * distance);
        (magnitude_of(flux), fixed((1.0 + phase) / 2.0, 4), radius / 1e-9f64.max(distance) / SUN_RADIUS_AU)
    }
}
/// Where a point of the system (AU) stands in the gate's sky, in the frame the scene's sky has (`heavens`: the gate's world's pole and meridian, a
/// giant's moon's its giant's), told
/// as its clock tells the sun: its hour west of the meridian, its height over the equator.
fn from_gate(map: &SystemBodies, at: Vec3, now: f64) -> Body {
    let gate = map.gate();
    let here = map.place(gate, now);
    let way = unit3(sub3(at, here));
    // (A giant's moon's meridian faces its giant, as the scene's sky has it.)
    let (axis, meridian) = match map.parent(gate).filter(|p| p.role != Role::Star) {
        Some(host) => {
            let to = sub3(map.place(host, now), here);
            (host.axis, unit3(add3(to, scale3(host.axis, -dot3(to, host.axis)))))
        }
        None => (gate.axis, gate.facing(now)),
    };
    let east = cross3(axis, meridian);
    let height = asin((-1f64).max(1f64.min(dot3(way, axis))));
    body_at(-atan2(dot3(way, east), dot3(way, meridian)), height / RAD, map.env.day.latitude)
}
pub fn sky_of(map: &SystemBodies, id: &str, now: f64) -> Option<SkyPlace> {
    GateSky::of(map, now).place(id)
}

/// When a planet next passes nearest the gate's world, ms, and how near, AU.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Nearest {
    pub at: f64,
    pub distance: f64,
}
pub fn next_nearest(map: &SystemBodies, id: &str, now: f64) -> Option<Nearest> {
    let body = map.by_id(id)?;
    let home = map.parent(map.gate()).unwrap_or(map.gate());
    let (Some(way), Some(own)) = (&body.orbit, &home.orbit) else { return None };
    if body.role != Role::Planet || body.id == home.id {
        return None;
    }
    let synodic = 1.0 / 1e-12f64.max((1.0 / way.hours - 1.0 / own.hours).abs());
    if !synodic.is_finite() {
        return None;
    }
    let apart = |t: f64| length3(sub3(way.place(t), own.place(t)));
    let step = (synodic * HOUR) / 90.0;
    for k in 1..=110 {
        let t = now + f64::from(k) * step;
        let d = apart(t);
        if d > apart(t - step) || d > apart(t + step) {
            continue;
        }
        let (mut lo, mut hi) = (t - step, t + step);
        for _ in 0..40 {
            let (u, v) = (lo + (hi - lo) / 3.0, hi - (hi - lo) / 3.0);
            if apart(u) < apart(v) { hi = v } else { lo = u }
        }
        let at = (lo + hi) / 2.0;
        return Some(Nearest { at, distance: apart(at) });
    }
    None
}

/// Whether a moon's sun is hidden by its planet. (The gate's world's own never is: its sky shows them lit.)
pub fn in_shadow(map: &SystemBodies, id: &str, now: f64) -> bool {
    let Some(body) = map.by_id(id).filter(|b| b.world.is_some()) else { return false };
    let Some(planet) = map.parent(body).filter(|p| p.id != map.gate().id) else { return false };
    if body.gate {
        return giant_eclipse(&map.env, map.seed, now) > 0.5;
    }
    let (Some(star), Some(world)) = (map.by_id(&map.system.star.id), planet.world()) else { return false };
    let here = map.place(body, now);
    let sun = unit3(sub3(map.place(star, now), here));
    let to_planet = sub3(map.place(planet, now), here);
    let along = dot3(to_planet, sun);
    along > 0.0 && 0f64.max(dot3(to_planet, to_planet) - along * along).sqrt() * AU_KM < world.radius_km
}

/// When a body next crosses the gate's horizon, ms.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Horizon {
    pub at: f64,
    pub rises: bool,
}
/// Within a day and a half there.
pub fn next_horizon(map: &SystemBodies, id: &str, now: f64) -> Option<Horizon> {
    sky_of(map, id, now)?;
    let up = |t: f64| sky_of(map, id, t).is_some_and(|p| p.altitude >= 0.0);
    let was = up(now);
    let step = (map.env.day.minutes * MINUTE) / 40.0;
    let k = (1..=60).find(|k| up(now + f64::from(*k) * step) != was)?;
    let mut lo = now + f64::from(k - 1) * step;
    let mut hi = lo + step;
    for _ in 0..12 {
        let mid = (lo + hi) / 2.0;
        if up(mid) == was { lo = mid } else { hi = mid }
    }
    Some(Horizon { at: hi, rises: !was })
}

/// From when to when its giant hides half the gate's world's sun, ms.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Eclipse {
    pub at: f64,
    pub until: f64,
}
/// The next within so many of its days (today's 6), one going on counted.
pub fn next_eclipse(map: &SystemBodies, now: f64, days: u32) -> Option<Eclipse> {
    let day = &map.env.day;
    if map.gate().parent.is_none() || day.locked.is_some() {
        return None;
    }
    let eclipses = Eclipses::of(&map.env, map.seed)?;
    let day_ms = day.minutes * MINUTE;
    let step = day_ms / 240.0;
    let dark = |t: f64| eclipses.at(t) >= 0.5;
    let k = (0..=days * 240).find(|k| dark(now + f64::from(*k) * step))?;
    let t = now + f64::from(k) * step;
    let mut end = t;
    while dark(end) && end < t + day_ms {
        end += step;
    }
    let edge = |mut inside: f64, mut outside: f64| {
        for _ in 0..16 {
            let mid = (inside + outside) / 2.0;
            if dark(mid) { inside = mid } else { outside = mid }
        }
        inside
    };
    Some(Eclipse { at: if k == 0 { now } else { edge(t, t - step) }, until: if dark(end) { end } else { edge(end - step, end) } })
}

/// When one of the gate's world's moons is next full, ms.
pub fn next_full(map: &SystemBodies, id: &str, now: f64) -> Option<f64> {
    if map.system.id == SOLAR_ID {
        return (id == "moon").then(|| next_full_moon(now));
    }
    let body = map.by_id(id)?;
    let orbit = body.orbit.as_ref()?;
    let moon = *sky_clock(&map.env, map.seed, now).moons.get(body.sky_moon?)?;
    let half = acos((-1f64).max(1f64.min(1.0 - 2.0 * moon.illumination))) / TURN;
    let phase = if moon.waxing { half } else { 1.0 - half };
    let left = if phase <= 0.5 { 0.5 - phase } else { 1.5 - phase };
    Some(now + left * orbit.hours * HOUR)
}

//! A star system as its map lays it out (today's map's own): each body where it is at a moment, its distances and sizes made readable (from what
//! it goes round, as the square root of its distance; a moon a few of its planet's sizes out, by its order), or true (`truth` 1: AU and km as
//! they are), or eased between; its name, its kind, its colour, as the map says them.
use rules::bodies::{Role, SystemBodies, SystemBody};
use rules::giant::GiantKind;
use rules::moons::{AU_KM, EARTH_KM, MoonSurface};
use rules::stars::StellarKind;
use rules::system::PlanetKind;
use rules::vec3::orbit_at;

use super::view::{V, add, dot, length, lerp, scale, sub};

pub const SUN_KM: f64 = 695_700.0;

/// What it goes round, by its place in the list (those come before it).
pub fn parents(b: &SystemBodies) -> Vec<Option<usize>> {
    b.bodies.iter().map(|x| x.parent.as_ref().and_then(|p| b.bodies.iter().position(|y| y.id == *p))).collect()
}

/// Its radius, km.
pub fn radius_km(b: &SystemBody) -> f64 {
    if let Some(s) = &b.star {
        return s.radius * SUN_KM;
    }
    if let Some(w) = b.world() {
        return w.radius_km;
    }
    b.planet.as_ref().map_or(1000.0, |p| p.radius * EARTH_KM)
}
/// So big on the readable map.
fn readable_size(b: &SystemBody) -> f64 {
    match b.role {
        Role::Star => (0.09 * (radius_km(b) / SUN_KM).powf(0.25)).clamp(0.04, 0.25),
        _ => (0.028 * (radius_km(b) / EARTH_KM).sqrt()).clamp(0.006, 0.12),
    }
}
/// Goes round a planet or a moon: laid out as a moon.
fn round_a_world(parent: Option<&SystemBody>) -> bool {
    parent.is_some_and(|p| p.role != Role::Star)
}
/// Where it is from what it goes round, readable: `own` true, AU.
fn readable_from(b: &SystemBody, parent: Option<&SystemBody>, own: V) -> V {
    let d = length(own);
    if d < 1e-15 {
        return own;
    }
    let far = if round_a_world(parent) { readable_size(parent.unwrap_or(b)) * (1.8 + 0.9 * b.order.max(1) as f64) } else { d.sqrt() };
    scale(own, far / d)
}

/// Each body's place and radius on the map, AU.
#[derive(Clone, Debug, Default)]
pub struct Laid {
    pub at: Vec<V>,
    pub size: Vec<f64>,
    /// True, whatever the map shows.
    pub real: Vec<V>,
}
pub fn laid(b: &SystemBodies, up: &[Option<usize>], now: f64, truth: f64) -> Laid {
    let real = b.places(now);
    let mut at: Vec<V> = Vec::with_capacity(real.len());
    for (i, x) in b.bodies.iter().enumerate() {
        let parent = up[i].map(|p| &b.bodies[p]);
        let own = sub(real[i], up[i].map_or([0.0; 3], |p| real[p]));
        let readable = add(up[i].map_or([0.0; 3], |p| at[p]), readable_from(x, parent, own));
        // (The readable parent's place, carried: a moon stays with its planet as the scale eases.)
        let true_at = add(up[i].map_or([0.0; 3], |p| at[p]), own);
        at.push(lerp(readable, true_at, truth));
    }
    let size = b.bodies.iter().map(|x| readable_size(x) + (radius_km(x) / AU_KM - readable_size(x)) * truth).collect();
    Laid { at, size, real }
}
/// A point of its orbit as the map draws it, so far round from its nearest point (radians), from what it goes round (glMap.ts `orbitLine`).
pub fn orbit_point(b: &SystemBodies, up: &[Option<usize>], laid: &Laid, i: usize, truth: f64, a: f64) -> Option<V> {
    let x = &b.bodies[i];
    let o = x.orbit.as_ref()?;
    let parent = up[i].map(|p| &b.bodies[p]);
    let from = up[i].map_or([0.0; 3], |p| laid.at[p]);
    let own = orbit_at(o.distance, o.e, o.p, o.q, a);
    Some(add(from, lerp(readable_from(x, parent, own), own, truth)))
}
/// How far round its orbit it is now, radians from its nearest point.
pub fn angle_now(b: &SystemBodies, up: &[Option<usize>], laid: &Laid, i: usize) -> f64 {
    let Some(o) = &b.bodies[i].orbit else { return 0.0 };
    let own = sub(laid.real[i], up[i].map_or([0.0; 3], |p| laid.real[p]));
    dot(own, o.q).atan2(dot(own, o.p))
}

fn roman(n: usize) -> String {
    let all = ["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII", "XIII", "XIV", "XV", "XVI", "XVII", "XVIII", "XIX", "XX"];
    all.get(n.wrapping_sub(1)).map_or_else(|| n.to_string(), |s| s.to_string())
}
/// Its name: a real one's; the gate's world by the world's own; else by its order.
pub fn name(b: &SystemBodies, up: &[Option<usize>], i: usize, gate_world: &str) -> String {
    let x = &b.bodies[i];
    if x.gate {
        return gate_world.into();
    }
    if let Some(n) = x.name {
        return n.into();
    }
    match x.role {
        Role::Star => {
            let stars = b.bodies.iter().filter(|y| y.role == Role::Star).count();
            if stars == 1 { "The star".into() } else { format!("Star {}", (b'A' + x.order.saturating_sub(1).min(25) as u8) as char) }
        }
        Role::Planet => format!("Planet {}", x.order),
        Role::Moon => format!("{} {}", up[i].map_or_else(String::new, |p| name(b, up, p, gate_world)), roman(x.order)),
    }
}
/// Its kind, in a few words.
pub fn kind(x: &SystemBody) -> String {
    match x.role {
        Role::Star => match x.star.as_ref().map(|s| (s.kind, s.spectral)) {
            Some((StellarKind::Main, c)) => format!("{c:?}-class star"),
            Some((StellarKind::BrownDwarf, _)) => "brown dwarf".into(),
            Some((StellarKind::WhiteDwarf, _)) => "white dwarf".into(),
            Some((StellarKind::Giant, c)) => format!("{c:?}-class giant star"),
            Some((StellarKind::Supergiant, c)) => format!("{c:?}-class supergiant"),
            Some((StellarKind::WolfRayet, _)) => "Wolf-Rayet star".into(),
            Some((StellarKind::NeutronStar, _)) => "neutron star".into(),
            Some((k, _)) => format!("{k:?}").to_lowercase(),
            None => "star".into(),
        },
        Role::Planet => match x.planet.as_ref().map(|p| p.kind) {
            _ if x.gate => "planet".into(),
            Some(PlanetKind::Rocky) => "rocky planet".into(),
            Some(PlanetKind::Dwarf) => "dwarf planet".into(),
            Some(PlanetKind::GasGiant) => "gas giant".into(),
            Some(PlanetKind::IceGiant) => "ice giant".into(),
            None => match x.giant.as_ref().map(|g| g.kind) {
                Some(GiantKind::Ice) => "ice giant".into(),
                Some(_) => "gas giant".into(),
                None => "planet".into(),
            },
        },
        Role::Moon => match x.surface {
            _ if x.gate => "moon".into(),
            Some(MoonSurface::Ice) => "icy moon".into(),
            Some(MoonSurface::Sulphur) => "sulphurous moon".into(),
            Some(MoonSurface::Haze) => "hazy moon".into(),
            Some(MoonSurface::Dark) => "dark moon".into(),
            _ => "rocky moon".into(),
        },
    }
}
/// Its colour, 0 to 1: a star's light, a world's own.
pub fn colour(x: &SystemBody) -> [f32; 3] {
    if let Some(s) = &x.star {
        let c = rules::light::atmosphere::star_color(s.temperature.max(1000.0));
        let top = c.iter().copied().fold(1e-9, f64::max);
        return c.map(|v| (v / top) as f32);
    }
    if let Some(w) = x.world() {
        return [w.color.r, w.color.g, w.color.b].map(|v| (if v > 1.0 { v / 255.0 } else { v }) as f32);
    }
    if let Some(g) = &x.giant {
        let c = rules::giant::giant_color(g);
        return [c.r, c.g, c.b].map(|v| (if v > 1.0 { v / 255.0 } else { v }) as f32);
    }
    match x.planet.as_ref().map(|p| p.kind) {
        Some(PlanetKind::GasGiant) => [0.85, 0.72, 0.55],
        Some(PlanetKind::IceGiant) => [0.6, 0.8, 0.9],
        _ => [0.6, 0.58, 0.55],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn system(seed: u32) -> SystemBodies {
        let env = rules::environment::seeded_planet(seed);
        rules::bodies::system_bodies(&rules::system::star_system(&env, seed), &env, seed)
    }

    #[test]
    fn readable_keeps_the_order_out_from_the_star_and_true_is_the_rules_own() {
        let b = system(3000);
        let up = parents(&b);
        let now = 1.765e12;
        let truth = laid(&b, &up, now, 1.0);
        for (i, p) in truth.real.iter().enumerate() {
            assert!(length(sub(truth.at[i], *p)) < 1e-9 * length(*p).max(1.0), "true scale: where the rules have it");
        }
        let read = laid(&b, &up, now, 0.0);
        let mut planets: Vec<(f64, f64)> = (0..b.bodies.len())
            .filter(|i| b.bodies[*i].role == Role::Planet && up[*i].is_none_or(|p| b.bodies[p].role == Role::Star))
            .map(|i| (length(sub(truth.real[i], truth.real[up[i].unwrap_or(i)])), length(sub(read.at[i], up[i].map_or([0.0; 3], |p| read.at[p])))))
            .collect();
        planets.sort_by(|a, b| a.0.total_cmp(&b.0));
        assert!(planets.len() > 1 && planets.windows(2).all(|w| w[0].1 <= w[1].1), "{planets:?}");
    }

    /// True scale draws each orbit as the rules lay it (docs/planet-plan/03-orbits.md): its ellipse, its tilt, the body on it.
    #[test]
    fn true_scale_draws_each_orbit_as_the_rules_have_it() {
        let (mut tilted, mut oval) = (0, 0);
        for seed in (0..2000).step_by(41) {
            let b = system(seed);
            let up = parents(&b);
            let now = 1.765e12;
            let truth = laid(&b, &up, now, 1.0);
            for (i, x) in b.bodies.iter().enumerate() {
                let Some(o) = &x.orbit else { continue };
                let from = up[i].map_or([0.0; 3], |p| truth.at[p]);
                for k in 0..12 {
                    let a = std::f64::consts::TAU * f64::from(k) / 12.0;
                    let drawn = sub(orbit_point(&b, &up, &truth, i, 1.0, a).expect("an orbit"), from);
                    let ruled = orbit_at(o.distance, o.e, o.p, o.q, a);
                    assert!(length(sub(drawn, ruled)) <= 1e-9 * o.distance, "seed {seed}: {}'s orbit drawn off the rules' at {a}", x.id);
                }
                let on = orbit_point(&b, &up, &truth, i, 1.0, angle_now(&b, &up, &truth, i)).expect("an orbit");
                assert!(length(sub(on, truth.at[i])) <= 1e-9 * o.distance.max(1e-9) + 1e-12, "seed {seed}: {} off its drawn orbit", x.id);
                if x.role == Role::Planet {
                    let north = crate::map::view::cross(o.p, o.q);
                    tilted += usize::from(north[2] < (0.5f64).to_radians().cos());
                    oval += usize::from(o.e > 0.05);
                }
            }
        }
        // (Seeded systems are no longer round and flat.)
        assert!(tilted > 20 && oval > 20, "{tilted} tilted, {oval} oval");
    }
}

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
/// So many of its planet's sizes out is a moon of this order.
fn moon_out(order: f64) -> f64 {
    1.8 + 0.9 * order.max(1.0)
}
/// How big each is on the readable map: as `readable_size` has it where its system has room, as the Earth's has. Round a small star the orbits lie so close that its giants
/// were wider than what is between them, and than the star itself (the owner, 2026-12-30: "gas giants being too huge"; ticket 254). So all that go round it are smaller there,
/// by as much each, so that their sizes still compare: two neighbours fill no more than seven tenths of what is between their orbits, a moon's orbit goes little past the next planet's,
/// Then a giant is held under its star, whichever the system (a Jupiter was as wide as the Sun): what is over a third of it grows less and less, never to two thirds, but
/// round a star truly smaller than they are.
pub fn readable_sizes(b: &SystemBodies, up: &[Option<usize>]) -> Vec<f64> {
    let mut size: Vec<f64> = b.bodies.iter().map(readable_size).collect();
    let is_star = |i: usize| b.bodies[i].role == Role::Star;
    // (Those that go round one star of several, by it; those that go round the middle of all, told of none, by the widest star there.)
    let middle = (0..size.len()).filter(|i| is_star(*i) && up[*i].is_none()).max_by(|x, y| size[*x].total_cmp(&size[*y]));
    for (of, sun) in middle.map(|s| (None, s)).into_iter().chain((0..size.len()).filter(|i| is_star(*i)).map(|i| (Some(i), i))) {
        let mut round: Vec<(f64, usize)> = (0..size.len()).filter(|i| up[*i] == of && !is_star(*i)).filter_map(|i| Some((b.bodies[i].orbit.as_ref()?.distance.sqrt(), i))).collect();
        round.sort_by(|x, y| x.0.total_cmp(&y.0));
        let Some(first) = round.first() else { continue };
        let reach = |i: usize| (0..size.len()).filter(|m| up[*m] == Some(i)).map(|m| moon_out(b.bodies[m].order as f64)).fold(1.0, f64::max) * size[i];
        let star = size[sun].min(0.4 * first.0);
        let mut k: f64 = 1.0;
        for two in round.windows(2) {
            let (apart, [x, y]) = (two[1].0 - two[0].0, [two[0].1, two[1].1]);
            k = k.min(0.7 * apart / (size[x] + size[y])).min(1.5 * apart / reach(x).max(reach(y)));
        }
        k = k.min(0.5 * (first.0 - star) / size[first.1]);
        size[sun] = star;
        // (And all that goes round them.)
        for i in 0..size.len() {
            let mut on = i;
            while let Some(p) = up[on].filter(|p| !is_star(*p)) {
                on = p;
            }
            if !is_star(i) && up[on] == of {
                size[i] *= k;
            }
        }
        for (_, i) in round.iter().filter(|(_, i)| radius_km(&b.bodies[*i]) < radius_km(&b.bodies[sun])) {
            let third = star / 3.0;
            let over = (size[*i] / third - 1.0).max(0.0);
            size[*i] = size[*i].min(third * (2.0 - (-over).exp()));
        }
    }
    size
}
/// Goes round a planet or a moon: laid out as a moon.
fn round_a_world(parent: Option<&SystemBody>) -> bool {
    parent.is_some_and(|p| p.role != Role::Star)
}
/// Where it is from what it goes round, that so big, readable: `own` true, AU.
fn readable_from(b: &SystemBody, (parent, size): (Option<&SystemBody>, f64), own: V) -> V {
    let d = length(own);
    if d < 1e-15 {
        return own;
    }
    let far = if round_a_world(parent) { size * moon_out(b.order as f64) } else { d.sqrt() };
    scale(own, far / d)
}

/// Each body's place and radius on the map, AU.
#[derive(Clone, Debug, Default)]
pub struct Laid {
    pub at: Vec<V>,
    pub size: Vec<f64>,
    /// True, whatever the map shows.
    pub real: Vec<V>,
    /// How big each is where the map is readable.
    readable: Vec<f64>,
}
pub fn laid(b: &SystemBodies, up: &[Option<usize>], now: f64, truth: f64) -> Laid {
    let real = b.places(now);
    let readable = readable_sizes(b, up);
    let size_up = |i: usize| up[i].map_or(0.0, |p: usize| readable[p]);
    let mut at: Vec<V> = Vec::with_capacity(real.len());
    for (i, x) in b.bodies.iter().enumerate() {
        let parent = up[i].map(|p| &b.bodies[p]);
        let own = sub(real[i], up[i].map_or([0.0; 3], |p| real[p]));
        let read_at = add(up[i].map_or([0.0; 3], |p| at[p]), readable_from(x, (parent, size_up(i)), own));
        // (The readable parent's place, carried: a moon stays with its planet as the scale eases.)
        let true_at = add(up[i].map_or([0.0; 3], |p| at[p]), own);
        at.push(lerp(read_at, true_at, truth));
    }
    let size = b.bodies.iter().zip(&readable).map(|(x, r)| r + (radius_km(x) / AU_KM - r) * truth).collect();
    Laid { at, size, real, readable }
}
/// A point of its orbit as the map draws it, so far round from its nearest point (radians), from what it goes round (glMap.ts `orbitLine`).
pub fn orbit_point(b: &SystemBodies, up: &[Option<usize>], laid: &Laid, i: usize, truth: f64, a: f64) -> Option<V> {
    let x = &b.bodies[i];
    let o = x.orbit.as_ref()?;
    let parent = up[i].map(|p| &b.bodies[p]);
    let from = up[i].map_or([0.0; 3], |p| laid.at[p]);
    let own = orbit_at(o.distance, o.e, o.p, o.q, a);
    Some(add(from, lerp(readable_from(x, (parent, up[i].map_or(0.0, |p| laid.readable[p])), own), own, truth)))
}
/// How far round its orbit it is now, radians from its nearest point.
pub fn angle_now(b: &SystemBodies, up: &[Option<usize>], laid: &Laid, i: usize) -> f64 {
    let Some(o) = &b.bodies[i].orbit else { return 0.0 };
    let own = sub(laid.real[i], up[i].map_or([0.0; 3], |p| laid.real[p]));
    dot(own, o.q).atan2(dot(own, o.p))
}

/// So many decimals tell a pull, g: a small moon's would read 0.00.
pub fn decimals(gravity: f64) -> usize {
    if gravity < 0.01 { 4 } else { 2 }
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
            Some((StellarKind::BlackHole, _)) => "black hole".into(),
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
        return super::looks::light_of(s).map(|v| v as f32);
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

    /// None is wider than what is between it and the next, nor than its star, whichever the system; those that have room are as they were, the Sun's among them.
    #[test]
    fn no_planet_is_wider_than_its_room() {
        let (mut all, mut as_were, mut least) = (0, 0, f64::INFINITY);
        for seed in (0..3000).step_by(7).chain([42, 3000]) {
            let b = system(seed);
            let up = parents(&b);
            let (was, now): (Vec<f64>, _) = (b.bodies.iter().map(readable_size).collect(), readable_sizes(&b, &up));
            let sun = (0..now.len()).find(|i| b.bodies[*i].role == Role::Star).expect("a star");
            let of = |i: usize| up[i].filter(|p| b.bodies[*p].role != Role::Star || *p != sun);
            let mut round: Vec<(f64, usize)> = (0..now.len()).filter(|i| of(*i).is_none() && b.bodies[*i].role == Role::Planet).map(|i| (b.bodies[i].orbit.as_ref().expect("an orbit").distance.sqrt(), i)).collect();
            round.sort_by(|x, y| x.0.total_cmp(&y.0));
            for two in round.windows(2) {
                assert!(now[two[0].1] + now[two[1].1] <= 0.71 * (two[1].0 - two[0].0), "seed {seed}: two fill what is between them");
            }
            let k = round.iter().map(|r| now[r.1] / was[r.1]).fold(0.0, f64::max).min(1.0);
            for (x, y) in round.iter().flat_map(|x| round.iter().map(move |y| (x.1, y.1))).filter(|(x, y)| radius_km(&b.bodies[*x]) < radius_km(&b.bodies[*y])) {
                assert!(now[x] <= now[y] * 1.0001, "seed {seed}: the bigger stays the bigger");
            }
            assert!(round.iter().all(|r| now[r.1] < 0.67 * now[sun] || radius_km(&b.bodies[r.1]) >= radius_km(&b.bodies[sun])), "seed {seed}: one as wide as its star");
            (all, as_were, least) = (all + 1, as_were + usize::from(k > 0.999), least.min(k));
            if [42, 3000].contains(&seed) {
                assert!(round.len() > 3, "seed {seed}: its planets");
                println!("seed {seed}: {k:.2} as big, its star {:.3}, its planets {:?}", now[sun], round.iter().map(|r| ((r.0 * 1e3).round() / 1e3, (now[r.1] * 1e4).round() / 1e4)).collect::<Vec<_>>());
            }
        }
        println!("{as_were} of {all} as they were, the least {least:.3}");
        let (env, suns) = crate::map::system_of(crate::map::EARTH, false);
        let earth = rules::bodies::system_bodies(&suns, &env, crate::map::EARTH);
        let up = parents(&earth);
        for (x, now) in earth.bodies.iter().zip(readable_sizes(&earth, &up)) {
            assert!(now >= 0.99 * readable_size(x) || radius_km(x) > 3.0 * EARTH_KM, "{}: the Sun's have room: {now} of {}", x.id, readable_size(x));
        }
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

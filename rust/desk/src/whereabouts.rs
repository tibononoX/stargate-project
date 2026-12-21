//! Where one is, for the screens: the world, its hour, the coordinates or in space; its planet's chart, its star system flattened, its place in
//! the galaxy; the developer's lines.
use rules::vec3::cross3;
use world::other_world::lat_lon_on_planet;

use crate::flown::Flown;

/// The galaxy's radius, light years (rules' `galaxy::place`).
const GALAXY: f64 = 52_000.0;
const AU: f64 = 1.495_978_707e11;

/// Where one is, its world, its system, its galaxy, as the screens tell them; `galaxy` the seed last placed in it, and where.
pub fn here_of(here_is: &mut ui::Here, galaxy: &mut (Option<u32>, Option<[f64; 2]>), f: &Flown, dev: bool) {
    let place = f.over.place();
    let facts = &place.mapped.facts;
    let seed = facts.seed;
    let here = lat_lon_on_planet(seed, place.globe.to_map(f.at.up)).map(f64::to_degrees);
    let gate = lat_lon_on_planet(seed, place.gate.place.up).map(f64::to_degrees);
    let heavens = &f.over.light.hour.heavens;
    let in_space = f.ship.as_ref().is_some_and(|s| s.flying.aloft.is_some());
    here_is.world = match facts.which.body {
        world::other_world::Body::Gate => format!("World {seed}"),
        _ => format!("World {seed}, {}", facts.body.id),
    };
    // (The hour at the gate, and as far again as one is east of it.)
    here_is.hour = Some((heavens.hour + (here[1] - gate[1]) / 15.0).rem_euclid(24.0));
    here_is.on = (!in_space).then_some([here[0], here[1], f.high()]);
    let chart = ui::Chart {
        radius: f.over.radius() / 1000.0,
        day: facts.env.day.minutes / 60.0,
        gravity: facts.body.mass / (facts.body.radius * facts.body.radius),
        gate: Some(gate),
        here: (!in_space).then_some(here),
    };
    let s = &facts.system;
    // (Each planet where it is now, about the star, in the plane of the seat's orbit.)
    let sun = heavens.sun.map(|v| v * heavens.sun_far);
    let seat = sun.map(|v| -v);
    let near = heavens.planets.iter().map(|p| p.way.map(|v| v * p.far)).find(|p| rules::vec3::length3(cross3(*p, sun)) > 1.0).unwrap_or([0.0, 0.0, 1.0]);
    let n = unit(cross3(seat, [near[0] - sun[0], near[1] - sun[1], near[2] - sun[2]]));
    let (u, v) = (unit(seat), unit(cross3(n, unit(seat))));
    let flat = |p: [f64; 3]| [dot(p, u) / AU, dot(p, v) / AU];
    let system = s
        .planets
        .iter()
        .enumerate()
        .map(|(i, p)| {
            let now = heavens.planets.iter().find(|n| n.index == i).map(|n| n.way.map(|w| w * n.far)).map(|w| [w[0] - sun[0], w[1] - sun[1], w[2] - sun[2]]);
            let at = now.map_or_else(|| if p.gate { flat(seat) } else { [p.distance, 0.0] }, flat);
            ui::Body {
                name: p.name.map_or_else(|| format!("Planet {}", i + 1), Into::into),
                at,
                orbit: p.distance,
                here: now.is_none() && p.gate,
                gate: p.gate,
                giant: p.kind.giant(),
                moons: p.moons,
            }
        })
        .collect();
    if galaxy.0 != Some(seed) {
        *galaxy = (Some(seed), rules::galaxy::Galaxy::new().place_of_seed(seed).map(|[x, _, z]| [x, z]));
    }
    let galaxy = galaxy.1.map(|here| ui::Galaxy { here, radius: GALAXY });
    let star = format!("{:.0} K, {:.2} times the Sun's light", s.star.temperature, s.star.luminosity);
    here_is.map = Some(ui::Map { world: here_is.world.clone(), chart: Some(chart), system, star, galaxy });
    here_is.dev = dev.then(|| {
        vec![
            format!("World {seed}, {:?}", facts.which.body),
            format!(
                "{:.1} m up; {}",
                f.high(),
                if f.walks {
                    "on foot"
                } else if f.seated {
                    "in the jumper"
                } else {
                    "flying free"
                }
            ),
            format!("{:.3}° {:.3}°", here[0], here[1]),
            format!("Its clock: {:.0} ms", f.now()),
        ]
    });
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = dot(a, a).sqrt().max(1e-30);
    a.map(|v| v / l)
}

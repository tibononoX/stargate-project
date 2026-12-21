//! Where one is, for the screens: the world, its hour, the coordinates or in space; for the star map, its planet's chart, its system's seed and
//! the body whose pull holds one, the scene's moment, the level that fits; the developer's lines.
use world::other_world::{Body, Which, lat_lon_on_planet};

use crate::flown::Flown;

/// The level of the star map that fits where one is (`ui::MapLevel::fitting`).
pub fn fits(f: &Flown) -> ui::MapLevel {
    ui::MapLevel::fitting(f.walks, f.high(), f.over.radius())
}

/// Where one is, its world, its system, as the screens tell them; `on` the world last named in its system, and the body the rules call it.
pub fn here_of(here_is: &mut ui::Here, on: &mut Option<(Which, Option<String>)>, f: &Flown, dev: bool) {
    let place = f.over.place();
    let facts = &place.mapped.facts;
    let seed = facts.seed;
    let here = lat_lon_on_planet(seed, place.globe.to_map(f.at.up)).map(f64::to_degrees);
    let gate = lat_lon_on_planet(seed, place.gate.place.up).map(f64::to_degrees);
    let heavens = &f.over.light.hour.heavens;
    let in_space = f.ship.as_ref().is_some_and(|s| s.flying.aloft.is_some());
    here_is.world = match facts.which.body {
        Body::Gate => format!("World {seed}"),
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
        high: f.high(),
    };
    // (Its body as the system's map names it: made once a world.)
    let which = facts.which;
    if on.as_ref().is_none_or(|(w, _)| *w != which) {
        let bodies = rules::bodies::system_bodies(&facts.system, &facts.home, which.seed);
        let id = match which.body {
            Body::Gate => Some(bodies.gate().id.clone()),
            Body::Planet(i) => facts.system.planets.get(usize::from(i)).map(|p| p.id.clone()),
            Body::Moon(m) => m.of(&bodies).map(|b| b.id.clone()),
        };
        *on = Some((which, id));
    }
    let book = here_is.map.as_mut().and_then(|m| m.book.take());
    let gate_world = format!("World {}", which.seed);
    here_is.map = Some(ui::Map { world: gate_world, seed: which.seed, on: on.as_ref().and_then(|o| o.1.clone()), now: f.now(), chart: Some(chart), book });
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


//! A world's first stage: what it is, before it has a map.
use std::sync::Arc;

use rules::bodies::{SystemBodies, system_bodies, system_bodies_as_today};
use rules::calendar::Year;
use rules::environment::{Environment, seeded_planet};
use rules::limits::SurvivalProblem;
use rules::system::{PlanetBody, StarSystem, star_system};

use crate::map::place::dangers_of;
use crate::map::climate::today_s_round;
use crate::map::{MapOrbit, gate_orbit};
use crate::other_world::{Body, OwnWorld, Which, system_of_planet, world_of};
use crate::saved::Saved;

/// What a world is, before it has a map.
pub struct Facts {
    pub which: Which,
    /// What its own land, colours and weather are drawn from: its gate's seed is `which.seed`.
    pub seed: u32,
    pub env: Environment,
    pub body: PlanetBody,
    /// What its map reads of its system.
    pub orbit: MapOrbit,
    /// The gate's world of its system, and that system: the same for all its bodies.
    pub home: Environment,
    pub system: StarSystem,
    /// Its new land, the game's own: its mountains' ranges (9b, i), its glaciers (9b, o), its warm seas' banks, reefs and tidal flats (9b, p), its lake districts' smallest lakes near (9b, q); none, today's land, for what is held to today's game (`Worlds::as_today`, `--old-look`).
    pub ranges: bool,
    /// Its system's orbits oval and tilted (docs/planet-plan/03-orbits.md), the game's own; none, today's round and flat ones and its year as today's
    /// climate drew it (`today_s_round`), for what is held to today's game (`Worlds::as_today`, `--old-look`).
    pub orbits: bool,
    /// What its makers read where the Ascended Editor saved over the code's numbers (`world::saved`): the code's alone unless told.
    pub saved: Arc<Saved>,
}
impl Facts {
    /// None where there is no world to stand on: a giant, a body its system has not.
    pub fn new(which: Which) -> Option<Facts> {
        let home = seeded_planet(which.seed);
        let system = star_system(&home, which.seed);
        if which.body == Body::Gate {
            let (env, body, orbit) = (home.clone(), system.planet.clone(), gate_orbit(&home, which.seed));
            return Some(Facts { which, seed: which.seed, env, body, orbit, home, system, ranges: true, orbits: true, saved: Arc::default() });
        }
        let OwnWorld { seed, env, body, orbit } = world_of(which.body, &home, &system, which.seed)?;
        Some(Facts { which, seed, env, body, orbit, home, system, ranges: true, orbits: true, saved: Arc::default() })
    }
    /// The same, its orbits today's (`orbits`): its seasons at an even pace.
    pub fn with_today_s_orbits(self) -> Facts {
        let orbit = MapOrbit { round: today_s_round(self.seed), ..self.orbit };
        let mut env = self.env.clone();
        env.year = env.year.map(|y| Year { round: (0.0, 0.0), ..y });
        Facts { orbits: false, orbit, env, ..self }
    }
    /// Its system's bodies as its gate's world `env` makes them, its orbits as it has them (`orbits`).
    pub fn bodies_of(&self, env: &Environment) -> SystemBodies {
        let system = star_system(env, self.which.seed);
        if self.orbits { system_bodies(&system, env, self.which.seed) } else { system_bodies_as_today(&system, env, self.which.seed) }
    }
    /// Its sky's dangers wherever one stands.
    pub(super) fn dangers(&self) -> Vec<SurvivalProblem> {
        if self.which.body == Body::Gate {
            return dangers_of(&self.env, &self.system);
        }
        dangers_of(&self.env, &system_of_planet(&self.system, &self.body, &self.env))
    }
}

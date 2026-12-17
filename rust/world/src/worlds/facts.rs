//! A world's first stage: what it is, before it has a map.
use rules::environment::{Environment, seeded_planet};
use rules::limits::SurvivalProblem;
use rules::system::{PlanetBody, StarSystem, star_system};

use crate::map::place::dangers_of;
use crate::map::{MapOrbit, gate_orbit};
use crate::other_world::{Body, OwnWorld, ROCK_UNDER, Which, system_of_planet, world_of};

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
}
impl Facts {
    /// None where there is no world to stand on: a giant, a moon so small that it is a rock, a body its system has not.
    pub fn new(which: Which) -> Option<Facts> {
        let home = seeded_planet(which.seed);
        let system = star_system(&home, which.seed);
        if which.body == Body::Gate {
            let (env, body, orbit) = (home.clone(), system.planet.clone(), gate_orbit(&home, which.seed));
            return Some(Facts { which, seed: which.seed, env, body, orbit, home, system });
        }
        let OwnWorld { seed, env, body, orbit } = world_of(which.body, &home, &system, which.seed)?;
        let rock = matches!(which.body, Body::Moon(_)) && body.radius_km < ROCK_UNDER;
        (!rock).then_some(Facts { which, seed, env, body, orbit, home, system })
    }
    /// Its sky's dangers wherever one stands.
    pub(super) fn dangers(&self) -> Vec<SurvivalProblem> {
        if self.which.body == Body::Gate {
            return dangers_of(&self.env, &self.system);
        }
        dangers_of(&self.env, &system_of_planet(&self.system, &self.body, &self.env))
    }
}

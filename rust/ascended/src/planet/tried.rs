//! The Planet Viewer's map made again with its numbers set by hand (docs/ascended-editor-plan/05-the-planet-viewer.md, AV3): a copy of the world's
//! facts with its seed, its star's age, its size, its regime, its turn and its orbit's eccentricity set, its map made from them as the game makes a
//! world's (`Mapped::new`), on the pool. A viewer's: nothing of the game's changes, nothing is saved.
use std::sync::Arc;

use rules::geology::Regime;
use world::worlds::{Facts, Mapped};

/// The numbers set by hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tried {
    pub seed: u32,
    /// Its star's age, 10^9 years; its radius, Earth's; its turn, hours; its orbit's eccentricity.
    pub age: f64,
    pub radius: f64,
    pub regime: Regime,
    pub day_hours: f64,
    pub eccentricity: f64,
}

/// The regimes, as they are named; the bounds of what is set: age, radius, turn, eccentricity.
pub const REGIMES: [(Regime, &str); 6] = [
    (Regime::Plates, "Plates"),
    (Regime::Stagnant, "One lid, stagnant"),
    (Regime::Episodic, "One lid, overturned at times"),
    (Regime::Heatpipe, "Heat pipes, volcanoes all over"),
    (Regime::Ice, "An icy shell"),
    (Regime::Dead, "Dead, its heat gone"),
];
pub const AGE: [f64; 2] = [0.3, 12.0];
pub const RADIUS: [f64; 2] = [0.25, 2.5];
pub const DAY: [f64; 2] = [4.0, 240.0];
pub const ECCENTRICITY: [f64; 2] = [0.0, 0.4];

impl Tried {
    /// A world's own.
    pub fn of(f: &Facts) -> Tried {
        Tried { seed: f.seed, age: f.system.star.age, radius: f.body.radius, regime: f.body.regime, day_hours: f.body.day_hours, eccentricity: f.orbit.round.0 }
    }
    /// Within its bounds.
    pub fn bounded(self) -> Tried {
        Tried {
            age: self.age.clamp(AGE[0], AGE[1]),
            radius: self.radius.clamp(RADIUS[0], RADIUS[1]),
            day_hours: self.day_hours.clamp(DAY[0], DAY[1]),
            eccentricity: self.eccentricity.clamp(ECCENTRICITY[0], ECCENTRICITY[1]),
            ..self
        }
    }
    /// A copy of a world's facts with these: its body as large at the same density (its mass, gravity and escape with it), plates only with
    /// tectonics; all else of it its own.
    pub fn facts(&self, f: &Facts) -> Facts {
        let t = self.bounded();
        let k = t.radius / f.body.radius.max(1e-6);
        let mut body = f.body.clone();
        (body.radius, body.radius_km, body.mass, body.gravity, body.escape) = (t.radius, f.body.radius_km * k, f.body.mass * k * k * k, f.body.gravity * k, f.body.escape * k);
        (body.regime, body.tectonics, body.day_hours) = (t.regime, t.regime == Regime::Plates, t.day_hours);
        let mut system = f.system.clone();
        system.star.age = t.age;
        let mut orbit = f.orbit.clone();
        orbit.round.0 = t.eccentricity;
        Facts { which: f.which, seed: t.seed, env: f.env.clone(), body, orbit, home: f.home.clone(), system, ranges: f.ranges, orbits: f.orbits, saved: f.saved.clone() }
    }
    /// Its map, made as the game makes a world's.
    pub fn made(&self, f: &Facts) -> Mapped {
        Mapped::new(Arc::new(self.facts(f)), world::map::crew::Crew(None))
    }
}

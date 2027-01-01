//! What a world is known for in its sky or on its land, that its gate's point of origin may tell of (the owner, 2027-01-01; docs/GATE_PLAN.md, "Each gate's
//! own point of origin"): the rarest always, the others one time in two or in three, so that some one world in four has such a sign.
use super::pen::Pen;
use super::{Chance, places};
use crate::environment::{Biome, seeded_planet};
use crate::stars::StellarKind;
use crate::system::{star_system, tidal_lock};

pub(super) type Draw = fn(&mut Pen, &mut Chance);

/// What draws it, and how often a world that has it tells of it: the rarest first.
fn known_for(world: u32) -> Vec<(Draw, f64)> {
    let env = seeded_planet(world);
    let sky = star_system(&env, world);
    let paired = sky.layout.paired();
    let near = if paired { &sky.stars[..] } else { &sky.stars[..1] };
    let lit_by = |kinds: &[StellarKind]| near.iter().any(|s| kinds.contains(&s.kind));
    let mut all: Vec<(Draw, f64)> = Vec::new();
    let mut add = |has: bool, draw: Draw, odds: f64| {
        if has {
            all.push((draw, odds));
        }
    };
    add(lit_by(&[StellarKind::BlackHole]), places::hole, 1.0);
    add(lit_by(&[StellarKind::NeutronStar, StellarKind::Pulsar, StellarKind::Magnetar]), places::beating, 1.0);
    add(env.biome == Biome::Undersea, places::under_the_sea, 1.0);
    add(matches!(env.biome, Biome::Cavern | Biome::Icecave), places::cave, 1.0);
    add(env.biome == Biome::Fungal, places::mushrooms, 0.5);
    add(env.biome == Biome::Spires, places::spires, 0.5);
    add(env.biome == Biome::Floaters, places::floaters, 0.5);
    add(env.biome == Biome::Volcanic, places::volcano, THIRD);
    add(env.biome == Biome::Crystal, places::crystals, THIRD);
    add(tidal_lock(&env, world).locked, places::halved, THIRD);
    add(env.moons >= 3, places::moons, THIRD);
    add(paired, if near.len() > 2 { places::three_suns } else { places::suns }, THIRD);
    add(sky.giant.is_some(), if sky.giant.as_ref().is_some_and(|g| g.rings.is_some()) { places::ringed_giant } else { places::giant }, THIRD);
    all
}
const THIRD: f64 = 1.0 / 3.0;
/// What the sign of this world's gate tells of it, by the gate's own run of numbers; none: of nothing of its world.
pub(super) fn told_of(world: u32, r: &mut Chance) -> Option<Draw> {
    known_for(world).into_iter().find(|(_, odds)| r.under(*odds)).map(|k| k.0)
}
/// The run of numbers a gate's own is drawn from for that, by its address.
pub(super) fn run(seed: u32) -> Chance {
    Chance((seed ^ 0x1b87_3593).wrapping_mul(0x9e37_79b1))
}

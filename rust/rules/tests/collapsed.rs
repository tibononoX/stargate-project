//! P3W-451 as the show has it (A Matter of Time): a yellow sun, its companion newly a black hole that stands beside it in the sky, a desert one can breathe on.
use rules::bodies::system_bodies;
use rules::canon::CANON;
use rules::collapsed::{collapsed, from_its_world, out_there};
use rules::environment::{Biome, seeded_planet};
use rules::heavens::{Heavens, Seat, SkySystem};
use rules::limits::gate_survival;
use rules::stars::{HoleView, StellarKind};
use rules::system::star_system;

#[test]
fn its_sun_shines_and_its_other_is_a_hole() {
    let seed = CANON.iter().find(|c| c.name == "P3W-451").expect("in the book").seed;
    let env = seeded_planet(seed);
    let system = star_system(&env, seed);
    let [sun, hole] = &system.stars[..] else { panic!("two stars") };
    assert!(sun.kind == StellarKind::Main && (5300.0..6100.0).contains(&sun.temperature) && system.star.id == sun.id);
    assert_eq!((hole.kind, hole.disc, hole.view), (StellarKind::BlackHole, Some(true), Some(HoleView::Face)));
    assert_eq!((env.biome, env.moons, gate_survival(&env, &system)), (Biome::Desert, 1, vec![]));
    assert!(collapsed(seed) && !collapsed(seed + 1));

    let bodies = system_bodies(&system, &env, seed);
    let hole = bodies.bodies.iter().find(|b| b.star.as_ref().is_some_and(|s| s.kind == StellarKind::BlackHole)).and_then(|b| b.orbit.as_ref()).expect("on its way");
    assert!((hole.distance - out_there(system.orbit.distance)).abs() < 1e-9);
    // (All its year round: as far from its sun, on the same side, as far away; so in the evening's sky.)
    let sky = SkySystem::of(bodies.clone(), Seat::Gate).expect("its sky");
    let mut h = Heavens::default();
    let hour = env.day.minutes * 60_000.0;
    for k in 0..40 {
        let now = 1.765e12 + f64::from(k) * 7.31 * hour;
        sky.at(now, env.day.latitude, 0.0, 0.0, &mut h);
        let s = h.suns.iter().find(|s| s.temperature > 10_000.0).expect("in its sky");
        let dot: f64 = (0..3).map(|c| s.way[c] * h.sun[c]).sum();
        assert!((dot.acos().to_degrees() - 63.8).abs() < 0.5, "{} from its sun", dot.acos().to_degrees());
        assert!((s.share - 0.015).abs() < 1e-3, "its light {}", s.share);
        assert!((s.far / h.sun_far - from_its_world(1.0)).abs() < 0.01);
    }
}

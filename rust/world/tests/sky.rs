//! A world's sky and light: what it asks of memory, its year's pace.
#![allow(clippy::unwrap_used)]

#[path = "common/frame.rs"]
mod frame;

use base::bytemuck::Zeroable;
use base::jobs::Pool;
use frame::world;
use rules::environment::time_at;
use world::weather::AtEye;
use world::given::Frame;
use world::sky::given::Seen;
use world::sky::{Eye, Hour};
use world::worlds::Which;

/// No haze over the land for now (the owner, 2026-12-22: "no haze until weather is being worked on"): from high up, in fog, the near air takes its gas
/// alone, none of its haze or dust, and the weather's fog and dust near the ground are none; today's look keeps them all.
#[test]
fn the_land_is_seen_through_its_gas_alone() {
    let pool = Pool::new(4);
    let (p, mut sky) = world(Which::gate(3000), &pool);
    let time = time_at(&p.gate.env.day, 10.0, 0.0, 1.765e12);
    let eye = Eye { y: 2000.0, high: 2000.0, aloft: Some(2000.0 / sky.radius), ..Eye::GATE };
    let seen = Seen { adapt: 1.0, drawn_at: 1.0, stars: 1.0, suns_seen: [1.0; 3], look: None };
    for from_high in [true, false] {
        sky.from_high = from_high;
        let mut hour = Hour::default();
        sky.at(time, Some(AtEye { fog: 1.0, ..AtEye::CLEAR }), &eye, &mut hour);
        let mut f: Box<Frame> = Box::new(Frame::zeroed());
        sky.give(&hour, &eye, &seen, &mut f);
        let some = |v: [f32; 3]| v.iter().any(|c| *c > 0.0);
        let (gas, haze, dust) = ([f.u_hazeGas.x, f.u_hazeGas.y, f.u_hazeGas.z], [f.u_hazeHaze.x, f.u_hazeHaze.y, f.u_hazeHaze.z], [f.u_hazeDust.x, f.u_hazeDust.y, f.u_hazeDust.z]);
        assert!(some(gas), "its gas always: {gas:?}");
        assert_eq!((some(haze), some(dust), hour.mist[0] > 0.0), (!from_high, !from_high, !from_high), "from high up {from_high}: {haze:?} {dust:?} {:?}", hour.mist);
    }
}

/// Its sky's calendar goes at its orbit's pace, Kepler's, as its system's bodies have it (docs/planet-plan/03-orbits.md).
#[test]
fn its_seasons_go_at_its_orbit_s_pace() {
    let pool = Pool::new(4);
    let (p, sky) = world(Which::gate(3000), &pool);
    let round = sky.env.year.unwrap().round;
    let map = p.mapped.facts.bodies_of(&p.gate.env);
    assert_eq!(round, map.round_of(map.gate()));
    assert!(round.0 > 0.0, "{round:?}");
}

/// A sun by day is left by its air as the light on the land has it: its disc, its glare and its beams are told by the way its light is bent, the land by the straight one,
/// and high in the sky the two are one. (By another air than the sky is drawn with, a noon's glare was a quarter weaker, 2026-12-29.)
#[test]
fn a_high_sun_is_left_as_much_as_the_land_is_lit() {
    let pool = Pool::new(4);
    for seed in [3000, 5, 1_700_000_203] {
        let (_, mut sky) = world(Which::gate(seed), &pool);
        for from_high in [true, false] {
            sky.look_from_high(from_high);
            for up in [20.0f64, 30.0, 60.0] {
                let sun = up.to_radians();
                let (straight, (shows, bent)) = (rules::light::air::sun_left(sky.air_now(), 0.0, sun.sin()), sky.comes(sun, rules::light::air::SUN_WIDE, 1.7));
                assert!(shows > 0.99, "{seed}, {up} degrees up: {shows} of it is seen");
                assert!(straight.iter().zip(bent).all(|(a, b)| (a - b).abs() < 0.035), "{seed}, {up} degrees up, from high {from_high}: {straight:.3?} for the land, {bent:.3?} for its sun");
            }
        }
    }
}

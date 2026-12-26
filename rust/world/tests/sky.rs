//! A world's sky and light into the shaders' numbers, against what today's game gave the card (rust/worlds/<view>/frame.json, tools/today/writeOut.mjs).
#![allow(clippy::unwrap_used)]

#[path = "common/frame.rs"]
mod frame;


use base::bytemuck::Zeroable;
use base::jobs::Pool;
use frame::world;
use rules::environment::time_at;
use rules::weather::WeatherKind;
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
        sky.at(time, Some(WeatherKind::Fog), &eye, &mut hour);
        let mut f: Box<Frame> = Box::new(Frame::zeroed());
        sky.give(&hour, &eye, &seen, &mut f);
        let some = |v: [f32; 3]| v.iter().any(|c| *c > 0.0);
        let (gas, haze, dust) = ([f.u_hazeGas.x, f.u_hazeGas.y, f.u_hazeGas.z], [f.u_hazeHaze.x, f.u_hazeHaze.y, f.u_hazeHaze.z], [f.u_hazeDust.x, f.u_hazeDust.y, f.u_hazeDust.z]);
        assert!(some(gas), "its gas always: {gas:?}");
        assert_eq!((some(haze), some(dust), hour.mist[0] > 0.0), (!from_high, !from_high, !from_high), "from high up {from_high}: {haze:?} {dust:?} {:?}", hour.mist);
    }
}

/// Its sky's calendar goes at its orbit's pace, Kepler's, as its system's bodies have it (docs/planet-plan/03-orbits.md); held to today's, evenly.
#[test]
fn its_seasons_go_at_its_orbit_s_pace() {
    use world::worlds::Facts;
    let pool = Pool::new(4);
    let which = Which::gate(3000);
    let seen = |facts: Facts| {
        let (p, sky) = frame::drawn_with(facts, &pool);
        (sky.env.year.unwrap().round, p)
    };
    let (round, p) = seen(Facts::new(which).unwrap());
    let map = p.mapped.facts.bodies_of(&p.gate.env);
    assert_eq!(round, map.round_of(map.gate()));
    assert!(round.0 > 0.0, "{round:?}");
    assert_eq!(seen(Facts::new(which).unwrap().with_today_s_orbits()).0.0, 0.0);
}

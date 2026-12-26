//! What lights a world's land by night, each in lux on level ground, one beside the other and by what is measured on Earth
//! (docs/rust-plan/15-the-new-light/08-the-nights-light.md): no light from nowhere, none made more than the others.
#![allow(clippy::unwrap_used)]

#[path = "common/frame.rs"]
mod frame;

use std::collections::BTreeMap;
use std::f64::consts::PI;

use base::bytemuck::Zeroable;
use frame::sky_of;
use rules::light::sky_light::SkyLight;
use rules::light::{SUN_CD, V3, lum};
use world::given::Frame;
use world::sky::eye::{Read, Round};
use world::sky::northern::{self, Northern};
use world::sky::{Eye, Hour, LightOf, Sky, frame_at};

/// How a land that gives back a fifth is told to the screen, in the eye's units, the eye used to so much light (a share of the Sun's) and to its sky.
fn shown(sky: &Sky, h: &Hour, table: &SkyLight, light: V3) -> [f64; 2] {
    let read = Read { sky: sky.exposure * lum(sky.night) / PI, below: 0.0 };
    let w = sky.wanted(h, &Eye::GATE, table, Some(read), &Round { reflects: 0.2, lamps: [0.0; 3], sun_seen: 0.0, look: None, room: None });
    [w.open, w.open * sky.exposure * lum(light) * 0.2 / PI]
}

#[test]
fn a_night_s_lights_are_what_they_are_each_beside_the_others() {
    let mut told = 0;
    // (The last a giant's moon.)
    for seed in [128, 3000, 167, 7, 114] {
        let sky = sky_of(seed);
        let table = SkyLight { values: vec![[0.0; 3]; 1024], top: sky.air.top };
        let (mut h, km) = (Hour::default(), sky.radius / 1000.0);
        let own = SUN_CD * lum(sky.night);
        println!("\nworld {seed}: its own night {own:.2e} lux");
        assert!((2e-4..3e-3).contains(&own), "the stars and the air's own glow: 0.0002 to 0.002 lux on Earth");
        // (Each kind's most: lux, how high or how bright it stands, the eye, its land as shown.)
        let (mut brightest, mut greatest) = (0f64, (0f64, 0f64, 0f64));
        let mut most: BTreeMap<String, (f64, f64, [f64; 2])> = BTreeMap::new();
        for n in 0..4000 {
            let time = 1.7972e12 + f64::from(n) * 1.37e6;
            sky.at(time, None, &Eye::GATE, &mut h);
            if h.sun.at[1] > -0.31 {
                continue;
            }
            let mut keep = |name: String, at: f64, light: V3| {
                let lux = SUN_CD * lum(light);
                if most.get(&name).is_none_or(|m| m.0 < lux) {
                    most.insert(name, (lux, at, shown(&sky, &h, &table, light)));
                }
            };
            for b in &h.lights {
                let name = match b.of {
                    LightOf::Moon(_) => "a moon",
                    LightOf::Giant => "the giant",
                    LightOf::Planet(_) => "a planet",
                    LightOf::Sun(_) => "another sun",
                    LightOf::Aurora => panic!("the northern lights fall by each place, not as a body of the gate's sky"),
                };
                keep(name.into(), b.at[1], core::array::from_fn(|k| b.light[k] * h.star[k] * b.at[1].max(0.0)));
            }
            if let Some(a) = &h.aurora {
                // (What the card and the land by the eye are given: no more than they are.)
                let mut f: Box<Frame> = Box::new(Frame::zeroed());
                f.u_auroraOn.x = 1.0;
                let (mut northern, ring) = (Northern::default(), a.ring.unwrap());
                let whole = northern::share(&a.now, northern::under_the_ring(&a.now, a.pole, a.night, km), a.pole, a.night, km);
                northern.beat(&h, 2.0);
                let up = northern::under_the_ring(&a.now, a.pole, a.night, km);
                let here = northern.give(&h, &Eye { up, frame: frame_at(up), ..Eye::GATE }, km, PI, &mut f).unwrap();
                // (As an eye so open has it.)
                let open = sky.exposure * shown(&sky, &h, &table, ring)[0];
                let as_seen = northern.give(&h, &Eye { up, frame: frame_at(up), ..Eye::GATE }, km, open, &mut f).unwrap();
                brightest = brightest.max(0.2 * lum(as_seen.level) / h.clear);
                let given = f64::from(f.u_auroraLand.y) / (ring[1] * h.clear);
                assert!((given - northern::shown(&a.now, open)).abs() < 1e-5 * given && given <= northern::STRONGER, "{given} times what they are");
                assert!(lum(as_seen.level) > 0.98 * whole * given * lum(ring) * h.clear * open / PI, "all of it under them: {whole}");
                assert!(here.beside[0][1] > 0.99, "over it, under them: {:?}", here.beside[0]);
                keep(format!("northern lights, {:.1} of 1", (a.now.activity * 5.0).round() / 5.0), a.now.kr, ring.map(|c| c * northern::share(&a.now, up, a.pole, a.night, km)));
                // (Where to look at them from: by the gate, under a clear sky.)
                let by_the_gate = a.now.kr * northern::share(&a.now, Eye::GATE.up, a.pole, a.night, km) * h.clear;
                if by_the_gate > greatest.0 {
                    greatest = (by_the_gate, time, a.now.activity);
                }
            }
        }
        let moon = most.get("a moon").map(|m| m.0);
        let day = &sky.env.day;
        let hour = (greatest.1 / (day.minutes * 60_000.0) + day.offset).rem_euclid(1.0) * 24.0;
        println!("  at the gate the greatest: {:.0} kR, {:.2} of 1, at {hour:.2} h, --now={:.0}", greatest.0, greatest.2, greatest.1);
        println!("  the northern lights' land, as it is shown, at most {brightest:.4}");
        assert!(brightest < 0.08, "a great display lights its land as a full moon does, no more: {brightest}");
        assert_eq!(most.contains_key("the giant"), seed == 114);
        for (name, (lux, at, [open, land])) in &most {
            println!("  {name}: at most {lux:.2e} lux ({at:.2}); the eye {open:.3e} open, land shown {land:.4}");
            if name.starts_with("northern") {
                told += 1;
                assert!(*lux < 0.2 && moon.is_none_or(|m| *lux < 0.5 * m), "a great display some 0.1 lux, under a full moon's");
                assert!(!name.contains("0.2") || *lux < 1.5 * own, "a quiet one no more than the night's own");
            }
        }
        assert!(moon.is_none_or(|m| (0.05..3.0).contains(&m)), "a full moon some 0.3 lux, a near or a second one more: {moon:?}");
    }
    assert!(told > 8);
}

/// Not a test: when each light is seen the best from a world's gate by night, and which giants' moons are cold enough for snow, for pictures of them
/// (`cargo test --profile live -p world --test night_lights -- --ignored --nocapture`).
#[test]
#[ignore = "told for pictures, holds nothing"]
fn nights_to_look_at() {
    let cold = (1..400).filter_map(|seed| {
        let env = world::worlds::Facts::new(world::worlds::Which::gate(seed))?.env.clone();
        let warm = rules::environment::surface_temperature(&env);
        (env.giant.is_some() && rules::geology::has_water(&env) && warm < 12.0).then(|| format!("{seed} ({warm:.0} °C)"))
    });
    println!("giants' cold moons: {}", cold.collect::<Vec<_>>().join(", "));
    for seed in [128, 167, 114] {
        let sky = sky_of(seed);
        let km = sky.radius / 1000.0;
        let mut h = Hour::default();
        // (How good, the time, the north's season.)
        let mut best = [("the stars alone", 0f64, 0f64, 0f64), ("a moon", 0.0, 0.0, 0.0), ("the giant", 0.0, 0.0, 0.0), ("a quiet display", 0.0, 0.0, 0.0), ("a great one", 0.0, 0.0, 0.0), ("a great one, overcast", 0.0, 0.0, 0.0)];
        for n in 0..12_000 {
            let time = 1.7972e12 + f64::from(n) * 0.77e6;
            sky.at(time, None, &Eye::GATE, &mut h);
            if h.sun.at[1] > -0.31 {
                continue;
            }
            let of = |giant: bool| h.lights.iter().filter(|b| matches!(b.of, LightOf::Giant) == giant).map(|b| SUN_CD * lum(b.light) * b.at[1].max(0.0)).sum::<f64>();
            let (moons, giant) = (of(false), of(true));
            let (much, kr) = h.aurora.as_ref().map_or((0.0, 0.0), |a| (a.now.activity, a.now.kr * northern::share(&a.now, Eye::GATE.up, a.pole, a.night, km)));
            let (clear, dark) = (1.0 - h.overcast, 1.0 / (1.0 + 1000.0 * (moons + giant)));
            let good = [clear * dark / (1.0 + kr), clear * moons / (1.0 + kr), clear * giant, if (0.2..0.4).contains(&much) { clear * dark * kr } else { 0.0 }, clear * dark * kr, if h.overcast > 0.9 { dark * kr } else { 0.0 }];
            for (b, g) in best.iter_mut().zip(good) {
                if g > b.1 {
                    (b.1, b.2, b.3) = (g, time, h.season);
                }
            }
        }
        let day = &sky.env.day;
        println!("world {seed}, its gate's latitude {:.1}, its mean {:.0} °C", day.latitude, rules::environment::surface_temperature(&sky.env));
        for (name, good, time, season) in best {
            let hour = (time / (day.minutes * 60_000.0) + day.offset).rem_euclid(1.0) * 24.0;
            println!("  {name}: {good:.3}, at {hour:.2} h, --now={time:.0}, its north {season:.2} of a year from its summer");
        }
    }
}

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

/// Not a test: for pictures of them, when each light is seen the best by night from the gate of a cold world: one under their ring, one with a bright moon, two
/// giants' moons (`cargo test --profile live -p world --test night_lights -- --ignored --nocapture`).
#[test]
#[ignore = "told for pictures, holds nothing"]
fn nights_to_look_at() {
    const NAMES: [&str; 5] = ["the stars alone", "a moon", "the giant", "a quiet display", "a great one"];
    let cold = |giant: bool| {
        (1..600u32).filter(move |&seed| {
            world::worlds::Facts::new(world::worlds::Which::gate(seed)).is_some_and(|f| {
                f.system.giant.is_some() == giant && rules::geology::has_water(&f.env) && (-15.0..2.0).contains(&rules::environment::surface_temperature(&f.env))
            })
        })
    };
    // (Whether a world under their ring and one with a bright moon were told.)
    let mut told = [false; 2];
    for (seed, giants) in cold(true).take(2).map(|s| (s, true)).chain(cold(false).map(|s| (s, false))) {
        let sky = sky_of(seed);
        let km = sky.radius / 1000.0;
        let mut h = Hour::default();
        // (How good, the time, where its light is from the gate: right, up, ahead.)
        let mut best = [(0f64, 0f64, [0f64; 3]); 5];
        for n in 0..6000 {
            // (Under their ring or not, a few looks tell.)
            if n == 600 && !giants && best[4].0 < 40.0 && best[1].0 < 0.1 {
                break;
            }
            let time = 1.7972e12 + f64::from(n) * 1.57e6;
            sky.at(time, None, &Eye::GATE, &mut h);
            if h.sun.at[1] > -0.31 {
                continue;
            }
            let of = |giant: bool| h.lights.iter().filter(|b| matches!(b.of, LightOf::Giant) == giant).map(|b| (SUN_CD * lum(core::array::from_fn(|k| b.light[k] * h.star[k])) * b.at[1].max(0.0), b.at)).fold((0.0, [0.0; 3]), |a, b| if b.0 > a.0 { b } else { a });
            let ((moons, moon_at), (giant, giant_at)) = (of(false), of(true));
            let (much, kr) = h.aurora.as_ref().map_or((0.0, 0.0), |a| (a.now.activity, a.now.kr * northern::share(&a.now, Eye::GATE.up, a.pole, a.night, km)));
            let dark = 1.0 / (1.0 + 1000.0 * (moons + giant));
            let low = if (0.2..0.6).contains(&giant_at[1]) { 1.0 } else { 0.1 };
            let good = [
                (dark / (1.0 + kr), [0.0; 3]),
                (moons / (1.0 + kr), moon_at),
                (giant * low, giant_at),
                (if (0.2..0.4).contains(&much) { dark * kr } else { 0.0 }, [0.0; 3]),
                (dark * kr, [0.0; 3]),
            ];
            for (b, g) in best.iter_mut().zip(good) {
                if g.0 > b.0 {
                    *b = (g.0, time, g.1);
                }
            }
        }
        let has = [best[4].0 > 40.0, best[1].0 > 0.2 && best[1].0 < 3.0];
        if !giants && !(0..2).any(|k| has[k] && !told[k]) {
            continue;
        }
        let day = &sky.env.day;
        println!("world {seed}, its gate's latitude {:.1}, its mean {:.0} °C", day.latitude, rules::environment::surface_temperature(&sky.env));
        for (name, (good, time, at)) in NAMES.iter().zip(best) {
            let hour = (time / (day.minutes * 60_000.0) + day.offset).rem_euclid(1.0) * 24.0;
            println!("  {name}: {good:.3}, at {hour:.2} h, --now={time:.0}, at {at:.2?}");
        }
        told = if giants { told } else { [told[0] || has[0], told[1] || has[1]] };
        if told == [true; 2] {
            break;
        }
    }
}

/// A moon's light, and the giant's, comes from where its disc is seen: by its glow in the air, a near moon's stood four degrees over it (ticket 272).
#[test]
fn a_moon_s_light_comes_from_its_disc() {
    let (mut told, mut widest) = (0, 0f64);
    // (A near moon; a giant's moon.)
    for seed in [413, 114] {
        let sky = sky_of(seed);
        let mut h = Hour::default();
        for n in 0..200 {
            sky.at(1.7972e12 + f64::from(n) * 1.37e6, None, &Eye::GATE, &mut h);
            for b in &h.lights {
                let (disc, middle) = match b.of {
                    LightOf::Moon(i) => (h.moons[i].at, h.heavens.moons_of(rules::heavens::Round::Home).nth(i).unwrap().at),
                    LightOf::Giant => (h.giant.unwrap().at, h.heavens.giant.unwrap().at),
                    _ => continue,
                };
                // (The sky's ways: ahead where the land's have back.)
                let apart = |a: V3, b: V3| (0..3).map(|k| (a[k] - b[k]).powi(2)).sum::<f64>().sqrt().to_degrees();
                assert!(apart([b.at[0], b.at[1], -b.at[2]], disc) < 1e-6, "world {seed}: {:?} from {:?}, its disc at {disc:?}", b.of, b.at);
                let far = middle.iter().map(|c| c * c).sum::<f64>().sqrt();
                widest = widest.max(apart(middle.map(|c| c / far), b.at));
                told += 1;
            }
        }
    }
    println!("{told} told, up to {widest:.2} degrees from where they are from their world's middle");
    assert!(told > 100 && widest > 3.0, "{told} told, {widest:.2} degrees");
}

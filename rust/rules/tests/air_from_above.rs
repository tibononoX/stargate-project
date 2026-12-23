//! The air looked straight down through, from 5, 37 and 400 km, at noon and at evening: the light it adds and what it lets through, held to what the
//! Earth's air gives (plan, part 11, A1). The sum is the card's own (`world/rules/made/airFar.wgsl`, `airLight`), by the same tables.
#![allow(clippy::unwrap_used)]

use std::f64::consts::PI;

use base::sums::exp;
use rules::environment::seeded_planet;
use rules::light::air::{AirLayers, air_layers, air_layers_everywhere, densities, sun_left, takes_at};
use rules::light::atmosphere::EARTH_DAY;
use rules::light::sky_light::{Many, many_table};

const RADIUS: f64 = 6_371_000.0;
type V3 = [f64; 3];

fn phase_gas(c: f64) -> f64 {
    0.059_683_1 * (1.0 + c * c)
}
fn phase_grain(g: f64, c: f64) -> f64 {
    (0.119_366_2 * (1.0 - g * g) * (1.0 + c * c)) / ((2.0 + g * g) * (1.0 + g * g - 2.0 * g * c).max(1e-4).powf(1.5))
}

/// Straight down from so high, m, the star's height's sine `sun`: the light the air sends up to the eye, as the share of a white ground's under that
/// star (pi L over the star's light on level ground), then of it what comes by one scattering alone; and what the air lets through of the ground's.
fn down(a: &AirLayers, many: &Many, from: f64, sun: f64) -> (V3, V3, V3) {
    down_from(a, many, from, sun, RADIUS)
}
fn down_from(a: &AirLayers, many: &Many, from: f64, sun: f64, radius: f64) -> (V3, V3, V3) {
    const STEPS: usize = 400;
    let top = (from / radius).min(a.top);
    let dt = top / STEPS as f64;
    let (mut thr, mut all, mut once) = ([1.0; 3], [0.0; 3], [0.0; 3]);
    // (Looking down, away from a star overhead: the cosine between the two ways.)
    let c = -sun;
    for k in 0..STEPS {
        let high = top - (k as f64 + 0.5) * dt;
        let n = densities(a, high);
        let (ext, left, by_many) = (takes_at(a, n), sun_left(a, high, sun), many.at(high, sun));
        for i in 0..3 {
            let (gas, dust, haze) = (a.gas_scatters[i] * n[0], a.dust_scatters[i] * n[1], a.haze_scatters[i] * n[2]);
            let first = left[i] * (gas * phase_gas(c) + dust * phase_grain(a.dust_g[i], c) + haze * phase_grain(a.haze_g, c));
            let w = if ext[i] * dt < 1e-3 { 1.0 - 0.5 * ext[i] * dt } else { (1.0 - exp(-ext[i] * dt)) / (ext[i] * dt) } * dt;
            once[i] += thr[i] * first * w;
            all[i] += thr[i] * (first + by_many[i] * (gas + dust + haze)) * w;
            thr[i] *= exp(-ext[i] * dt);
        }
    }
    let share = |l: V3| l.map(|v| PI * v / sun);
    (share(all), share(once), thr)
}

#[test]
fn the_earth_s_air_from_above_is_the_earth_s() {
    let mut env = seeded_planet(3000);
    env.atmosphere = EARTH_DAY;
    let a = air_layers(&env, 8000.0, RADIUS);
    let many = many_table(&a);
    let three = |v: V3| format!("{:.3} {:.3} {:.3}", v[0], v[1], v[2]);
    println!("red 680 nm, green 550, blue 440\nfrom, the star's height: the air's light as a white ground's share (of it, scattered once); let through");
    for (from, name) in [(5000.0, "5 km"), (37_000.0, "37 km"), (400_000.0, "400 km")] {
        for (sun, hour) in [(1.0, "overhead"), (0.5, "30 degrees up"), (0.174, "10 degrees up")] {
            let (all, once, thr) = down(&a, &many, from, sun);
            println!("{name:>7}, {hour:>14}: {} ({}); {}", three(all), three(once), three(thr));
        }
    }
    // From over all of it, its star overhead. What the Earth's gives, measured from orbit over dark water (the ocean colour missions' Rayleigh reflectance,
    // nadir, a high sun): some 0.02 at 670 nm, 0.05 at 555, 0.12 at 443; here at 680, 550 and 440, with a little dust.
    let (all, once, thr) = down(&a, &many, 400_000.0, 1.0);
    for (i, (least, most)) in [(0.012, 0.035), (0.032, 0.07), (0.085, 0.16)].into_iter().enumerate() {
        assert!((least..most).contains(&all[i]), "colour {i}: {} is not between {least} and {most}", all[i]);
        assert!(once[i] <= all[i] && once[i] > 0.5 * all[i], "colour {i}: one scattering gives {} of {}", once[i], all[i]);
    }
    // And what it lets through straight up: the Earth's clear air's some 0.93, 0.86 and 0.75 (its gas's 0.96, 0.91 and 0.79, its ozone and a little dust).
    for (i, (least, most)) in [(0.86, 0.96), (0.8, 0.91), (0.68, 0.8)].into_iter().enumerate() {
        assert!((least..most).contains(&thr[i]), "colour {i}: {} let through", thr[i]);
    }
}

/// The same of a seed's own world, told and not held: what its own air does to its look from above (world 3000's, the plan's pictures).
#[test]
fn a_seed_s_air_from_above_is_told() {
    for seed in [3000, 114, 41, 6] {
        let env = seeded_planet(seed);
        let planet = rules::system::star_system(&env, seed).planet;
        let air = &env.atmosphere;
        let three = |v: V3| format!("{:.3} {:.3} {:.3}", v[0], v[1], v[2]);
        // (Its one air, today's; and the share of its haze that lies over all of it alone, the look from high up's, part 11, B2.)
        for (o, a, which) in [
            (rules::light::atmosphere::optics(air), air_layers(&env, planet.scale_height * 1000.0, planet.radius_km * 1000.0), "all its haze"),
            (rules::light::atmosphere::optics_everywhere(air), air_layers_everywhere(&env, planet.scale_height * 1000.0, planet.radius_km * 1000.0), "its haze everywhere"),
        ] {
            let many = many_table(&a);
            println!(
                "{seed}, {which}: {} bar, dust {}, haze {}; straight up its gas scatters {}, its dust {}, its haze {}",
                air.pressure,
                air.dust,
                air.haze,
                three(o.rayleigh),
                three(o.dust),
                three(o.haze)
            );
            for (sun, hour) in [(1.0, "overhead"), (0.174, "10 degrees up")] {
                let (all, once, thr) = down_from(&a, &many, 400_000.0, sun, planet.radius_km * 1000.0);
                let lit = sun_left(&a, 0.0, sun);
                // (A ground that sends back a tenth of its light, as woods do: what of it reaches the eye, beside the air's own.)
                let ground: V3 = core::array::from_fn(|i| 0.1 * lit[i] * thr[i]);
                println!("  {hour:>14}: the air's light {} (once {}); let through {}; a ground of 0.1 gives {}", three(all), three(once), three(thr), three(ground));
                // (No air sends up more light than falls on it, nor lets through more than comes.)
                assert!((0..3).all(|i| all[i] >= once[i] && all[i] < 1.0 && thr[i] > 0.0 && thr[i] <= 1.0), "{seed}");
            }
        }
    }
}

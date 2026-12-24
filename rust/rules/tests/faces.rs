//! What a star looks like (`rules::face`): no answer of today's has it; held to the science's own figures (docs/render-tricks/09-what-a-sun-looks-like.md).
#![allow(clippy::expect_used, clippy::unwrap_used)]

use rules::bodies::{Role, system_bodies};
use rules::environment::seeded_planet;
use rules::ephemeris::EARTH_PACE;
use rules::face::{Flares, SUN_EDGE, face_of, with_flare};
use rules::light::star_light::{SUN_SURFACE, dwarf_color, eye_share, glow_color, surface};
use rules::light::{V3, lum};
use rules::sky::system_sky;
use rules::solar::sun;
use rules::stars::{Star, StellarKind, main_star};
use rules::system::{SpaceWeather, StarSystem, star_system};

const NOW: f64 = 1.766e12;
const HOUR: f64 = 3_600_000.0;

fn near(ours: f64, theirs: f64, within: f64, what: &str) {
    assert!((ours - theirs).abs() <= within * theirs.abs(), "{what}: {ours} where the table has {theirs}");
}
/// The most of the three 1.
fn full(c: V3) -> V3 {
    let top = c.into_iter().fold(0.0, f64::max);
    c.map(|v| v / top)
}
fn dwarf(kelvin: f64) -> Star {
    main_star("star-1-a".into(), kelvin, &mut base::stream::Stream::new(1, 120))
}
fn systems(count: u32) -> impl Iterator<Item = (u32, StarSystem)> {
    (0..count).map(|seed| (seed, star_system(&seeded_planet(seed), seed)))
}

/// 17.1's table, as printed there: K; the surface beside the Sun's; what an eye gets for the same heat.
#[test]
fn a_star_is_as_bright_to_an_eye_as_the_table_says() {
    for (kelvin, bright, share) in [
        (3000.0, 0.016, 0.22),
        (3900.0, 0.12, 0.56),
        (4500.0, 0.28, 0.76),
        (5778.0, 1.0, 1.0),
        (7500.0, 2.9, 1.01),
        (10_000.0, 7.2, 0.80),
        (30_000.0, 66.0, 0.09),
        (100_000.0, 306.0, 0.0034),
    ] {
        near(surface(kelvin), bright, 0.05, &format!("{kelvin} K's surface"));
        near(eye_share(kelvin), share, 0.05, &format!("{kelvin} K's share for an eye"));
    }
    // (In cd/m², where the table rounds the share away: an L brown dwarf's, the coolest red dwarf's.)
    near(surface(1300.0) * SUN_SURFACE, 650.0, 0.03, "1300 K's surface");
    near(surface(2400.0) * SUN_SURFACE, 3.7e6, 0.03, "2400 K's surface");
    assert!(eye_share(1300.0) < 2e-4 && (eye_share(2400.0) - 0.07).abs() < 0.005);
    assert_eq!([surface(0.0), eye_share(0.0)], [0.0; 2], "one that gives no light");
}

/// 17.2's table: dwarfs' colours by their spectra, a black body's, each with the Sun's made white, as the game has it.
#[test]
fn a_star_s_color_is_the_table_s() {
    let sun = [1.0, 0.93, 0.905];
    for (kelvin, theirs) in [
        (2300.0, [1.0, 0.49, 0.14]),
        (3000.0, [1.0, 0.64, 0.29]),
        (3900.0, [1.0, 0.64, 0.35]),
        (4400.0, [1.0, 0.70, 0.47]),
        (5300.0, [1.0, 0.87, 0.75]),
        (6500.0, [0.87, 0.87, 1.0]),
        (10_000.0, [0.48, 0.59, 1.0]),
        (16_000.0, [0.41, 0.54, 1.0]),
        (55_000.0, [0.36, 0.49, 1.0]),
    ] {
        let (ours, theirs) = (full(dwarf_color(kelvin)), full([0, 1, 2].map(|c| theirs[c] / sun[c])));
        for c in 0..3 {
            near(ours[c], theirs[c], 0.03, &format!("{kelvin} K's color, {c}"));
        }
    }
    // (A black body's, as the table's last column has it beside the Sun's own of 0.88 and 0.82.)
    for (kelvin, theirs) in [(3900.0, [1.0, 0.65, 0.36]), (5300.0, [1.0, 0.83, 0.71]), (6500.0, [1.0, 0.95, 0.99]), (10_000.0, [0.61, 0.69, 1.0])] {
        let (ours, theirs) = (full(glow_color(kelvin)), full([theirs[0], theirs[1] / 0.88, theirs[2] / 0.82]));
        for c in 0..3 {
            near(ours[c], theirs[c], 0.04, &format!("a black body's of {kelvin} K, {c}"));
        }
    }
    for color in [face_of(&dwarf(5778.0), 1, NOW).color, glow_color(5778.0)] {
        assert!(color.iter().all(|v| (v - 1.0).abs() < 1e-9), "the Sun's stays white: {color:?}");
    }
}

/// 17.3 and 17.4: hot stars darken less to their edge and keep neither spots nor corona; cool ones more, and are spotted.
#[test]
fn each_kind_has_the_face_its_warmth_gives() {
    let sun = face_of(&sun(), 0, NOW);
    for (ours, theirs) in sun.edge.powers.into_iter().zip(SUN_EDGE) {
        near(ours, theirs, 0.002, "the Sun's edge");
    }
    let spotted = sun.spots.expect("the Sun has spots").cover;
    assert!(spotted > 0.0 && spotted < 0.005, "the Sun's spots cover under half a hundredth: {spotted}");
    near(sun.cells.expect("the Sun boils").across, 1400.0, 0.01, "its cells");
    let (red, hot) = (face_of(&dwarf(3000.0), 0, NOW), face_of(&dwarf(30_000.0), 0, NOW));
    assert!(red.edge.powers[1] > SUN_EDGE[1] && hot.edge.powers[1] < 0.5 * SUN_EDGE[1]);
    assert!(red.corona.is_some() && hot.spots.is_none() && hot.corona.is_none() && hot.cells.is_none());
    // (A spot 500 K cooler on a star of 3,300 K: a quarter as bright in green.)
    near(face_of(&dwarf(3300.0), 0, NOW).spots.expect("spots").left[1], 0.25, 0.15, "a red dwarf's spot");
    let mut seen = std::collections::HashSet::new();
    for (seed, system) in systems(4000) {
        for star in &system.stars {
            let f = face_of(star, seed, NOW);
            seen.insert(star.kind);
            let fine = f.color.iter().all(|v| v.is_finite() && *v >= 0.0) && f.seen.is_finite() && f.surface.is_finite() && f.edge.powers.iter().all(|p| (0.0..1.0).contains(p));
            assert!(fine && (lum(f.color) - 1.0).abs() < 1e-9, "seed {seed}: {f:?}");
            if let Some(s) = f.spots {
                assert!((0.0..=0.085).contains(&s.cover) && s.left.iter().all(|v| (0.0..0.8).contains(v)) && s.belts[1] < 0.95, "seed {seed}: {s:?}");
            }
            assert_eq!(f.disc.is_some(), star.disc == Some(true), "seed {seed}");
            assert_eq!(f.bands > 0.0, star.kind == StellarKind::BrownDwarf);
            assert!(f.cells.is_none_or(|c| (c.across < 20.0) == matches!(star.kind, StellarKind::Giant | StellarKind::Supergiant)), "seed {seed}: {f:?}");
            // (A supergiant has no sharp edge: its air reaches thirty times higher than the Sun's, beside its size.)
            assert!(star.kind != StellarKind::Supergiant || star.temperature > 5000.0 || f.edge.soft > 1e-3, "seed {seed}: {f:?}");
        }
    }
    assert_eq!(seen.len(), 10, "every kind met: {seen:?}");
}

/// One star, one face: every sun of the gate's sky is, on the map, the very star of the same face. (The sky does not draw it yet: the suns' plan, step 2.)
#[test]
fn a_sun_of_the_sky_has_the_map_s_star_s_face() {
    for (seed, system) in systems(400) {
        let env = seeded_planet(seed);
        let (sky, map) = (system_sky(&system, &env, seed, NOW), system_bodies(&system, &env, seed));
        let on_the_map = |id: &str| map.bodies.iter().find(|b| b.role == Role::Star && b.star.as_ref().is_some_and(|s| s.id == id)).and_then(|b| b.star.as_ref()).expect("on the map");
        assert_eq!(face_of(&sky.sun, seed, NOW), face_of(on_the_map(&sky.sun.id), seed, NOW), "seed {seed}");
        for other in sky.others.iter().filter(|o| o.id.starts_with("star-")) {
            let star = system.stars.iter().find(|s| s.id == other.id).expect("one of the system's");
            assert_eq!(face_of(star, seed, NOW), face_of(on_the_map(&other.id), seed, NOW), "seed {seed}: {}", other.id);
        }
    }
}

/// A flare and the storm it sends are one: the aurora's storm is at its height just as long after the flash as its wind takes, by one clock.
#[test]
fn a_flare_and_the_aurora_s_storm_are_of_one_clock() {
    let (mut met, mut doubled) = (0, 0);
    for (seed, system) in systems(300) {
        let Some(flares) = Flares::of(&system, seed) else { continue };
        let winds = SpaceWeather::of(&system, seed);
        for slot in 0..40 {
            let slot = SpaceWeather::slot(NOW) + slot;
            let Some(storm) = winds.from_its_star(slot) else { continue };
            // (At its height the aurora reads the storm whole, or a stronger one beside it.)
            let read = winds.at(storm.peak);
            assert!(read >= storm.strength - 1e-12, "seed {seed}: the aurora reads {read} of a storm of {}", storm.strength);
            let flash = flares.flash(&storm);
            // (At the flash nothing of it is in the sky yet: under the quiet field's least. It begins once its wind has crossed, in days of life.)
            let yet = |t: f64| storm.strength * (-((t - storm.peak) / storm.width).powi(2)).exp();
            assert!(yet(flash) < 0.142 && yet(storm.begins()) < 0.142, "seed {seed}: {} of it is there at its flash", yet(flash));
            let days = (storm.begins() - flash) * EARTH_PACE / (24.0 * HOUR);
            assert!(days > 0.0, "the flash comes first");
            if (system.orbit.distance - 1.0).abs() < 0.1 {
                assert!(days > 0.9 && days < 3.4, "seed {seed}: some one to three days from a sun as far as ours: {days}");
            }
            // (What the flare adds at its flash, seen or hidden by a greater one.)
            let whole = flares.of_strength(storm.strength);
            let seen = flares.at(flash).map_or(0.0, |f| f.light);
            assert!(whole < 1e-6 || seen >= whole * (1.0 - 1e-9), "seed {seed}: a flare of {whole} seen as {seen}");
            met += 1;
            doubled += i32::from(whole > 1.0);
            if whole > 0.01 {
                assert!(system.stars[flares.star].temperature < 5000.0, "seed {seed}: none as great on a star as the Sun");
            }
        }
    }
    assert!(met > 1000 && doubled > 20, "{met} storms, {doubled} of them flares that double their star's light");
}

/// It rises once and falls once, with no step, over minutes of life: never a flicker (docs/LOOK_RULES.md, "Everything").
#[test]
fn a_flare_rises_once_and_falls_once() {
    let mut watched = 0;
    for (seed, system) in systems(200) {
        let Some(flares) = Flares::of(&system, seed).filter(|f| system.stars[f.star].temperature < 3600.0) else { continue };
        let winds = SpaceWeather::of(&system, seed);
        for slot in 0..60 {
            let Some(storm) = winds.from_its_star(SpaceWeather::slot(NOW) + slot).filter(|s| flares.of_strength(s.strength) > 0.02) else { continue };
            // (Second by second of life, from ten minutes before its flash to an hour and a half after.)
            let flash = flares.flash(&storm);
            let lights: Vec<f64> = (-600..5400).map(|s| flares.at(flash + f64::from(s) * 1000.0 / EARTH_PACE).map_or(0.0, |f| f.light)).collect();
            for k in 1..lights.len() {
                assert!(((1.0 + lights[k]) / (1.0 + lights[k - 1])).ln().abs() < 0.06, "seed {seed}: from {} to {} in a second", lights[k - 1], lights[k]);
            }
            let turns = lights.windows(3).filter(|w| w[1] > w[0] && w[1] >= w[2]).count();
            assert_eq!(turns, 1, "seed {seed}: it burns {turns} times");
            assert!(lights[0] == 0.0 && lights[5999] == 0.0, "seed {seed}: over within the hour and a half");
            // (Minutes over half its height.)
            let half = lights.iter().filter(|l| **l > 0.5 * flares.of_strength(storm.strength)).count();
            assert!((60..900).contains(&half), "seed {seed}: {half} s over half its height");
            // (One a system, a dozen in all: each is some thousands of moments.)
            watched += 1;
            break;
        }
        if watched == 12 {
            return;
        }
    }
    panic!("{watched} flares watched");
}

/// A flare's light is in the star's: whiter and brighter, its patch no wider than asks.
#[test]
fn a_flare_whitens_its_star_s_light() {
    let mut met = 0;
    for (seed, system) in systems(400) {
        let Some(flares) = Flares::of(&system, seed) else { continue };
        let star = &system.stars[flares.star];
        let face = face_of(star, seed, NOW);
        assert_eq!(with_flare(&face, None), (face.color, 1.0));
        let winds = SpaceWeather::of(&system, seed);
        for slot in 0..40 {
            // (A minute of life after a storm's flash.)
            let Some(storm) = winds.from_its_star(SpaceWeather::slot(NOW) + slot) else { continue };
            let Some(f) = flares.at(flares.flash(&storm) + 60_000.0 / EARTH_PACE) else { continue };
            let (color, brighter) = with_flare(&face, Some(&f));
            assert!(brighter > 1.0 && (lum(color) - 1.0).abs() < 1e-9 && color[2] >= face.color[2] - 1e-9, "seed {seed}: {f:?}");
            assert!(f.wide > 0.0 && f.wide < 0.61 && f.at[0].hypot(f.at[1]) < 0.8, "seed {seed}: {f:?}");
            met += 1;
        }
    }
    assert!(met > 100, "{met} met");
}

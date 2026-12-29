//! What a star looks like (`rules::face`): no answer of today's has it; held to the science's own figures (docs/render-tricks/09-what-a-sun-looks-like.md).
#![allow(clippy::expect_used, clippy::unwrap_used)]

use rules::bodies::{Role, system_bodies};
use rules::environment::seeded_planet;
use rules::ephemeris::EARTH_PACE;
use rules::face::{Flare, Flares, QUICKER, SUN_EDGE, SmallFlare, SmallFlares, both, face_of, flare_of, with_flare};
use rules::light::star_light::{SUN_SURFACE, dwarf_color, eye_share, glow_color, surface};
use rules::light::{V3, lum};
use rules::showers::{SHOWER_LASTS, SHOWERS, Shower, showers_on};
use rules::sky::system_sky;
use rules::solar::sun;
use rules::stars::{Star, StellarKind, main_star};
use rules::system::{SpaceWeather, StarSystem, star_system};

const NOW: f64 = 1.766e12;
const HOUR: f64 = 3_600_000.0;
/// Of life, by the rules' clock, ms.
const MINUTE: f64 = 60_000.0 / EARTH_PACE;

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
fn restless(kelvin: f64, activity: f64) -> Star {
    Star { activity, ..dwarf(kelvin) }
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

/// The gas a flare throws is its storm's: it leaves where the flare stands, swells, breaks loose at the flash, only ever rises, and comes to the planet as the storm begins.
#[test]
fn a_flare_s_gas_is_the_storm_the_aurora_reads() {
    let mut met = 0;
    for (seed, system) in systems(120) {
        let Some(flares) = Flares::of(&system, seed) else { continue };
        let winds = SpaceWeather::of(&system, seed);
        for slot in 0..20 {
            let Some(storm) = winds.from_its_star(SpaceWeather::slot(NOW) + slot) else { continue };
            let (flash, takes) = (flares.flash(&storm), storm.begins() - flares.flash(&storm));
            // (The way to the planet, in the star's radii.)
            let whole = flares.gone(storm.strength, takes);
            let far = system.orbit.distance * 215.03 / system.stars[flares.star].radius;
            assert!(system.stars.len() > 1 || (whole / far - 1.0).abs() < 0.01, "seed {seed}: it is {whole} radii out as its storm begins, of {far}");
            let (loose, before) = (flares.gone(storm.strength, 0.0), flares.gone(storm.strength, -0.05 * takes.min(20.0 * takes / whole)));
            assert!((0.2..0.3).contains(&loose) && before < loose, "seed {seed}: {loose} radii high at its flash, {before} before it");
            let Some(seen) = flares.thrown(flash + 2.0 * takes / whole / QUICKER) else { panic!("seed {seed}: none is seen two radii out") };
            // (Another storm's may have left since.)
            if seen.strength == storm.strength {
                assert!((seen.out - 2.0).abs() < 0.01, "seed {seed}: {} radii out", seen.out);
                if let Some(burns) = flares.at(flash).filter(|_| flares.of_strength(storm.strength) > 1e-3) {
                    assert_eq!(burns.at, flares.thrown(flash).unwrap().at, "seed {seed}: it leaves where it burns");
                }
                met += 1;
            }
            assert!(seen.out < rules::face::THROWN_SEEN);
            // (And its loops stand where it left, from its flash on, for ten hours of life.)
            let hours = |h: f64| flares.rained(flash + h * HOUR / EARTH_PACE / QUICKER).filter(|r| r.strength == storm.strength).map(|r| (r.hours, r.at));
            if let (Some((h, at)), Some(gas)) = (hours(1.0), flares.thrown(flash).filter(|g| g.strength == storm.strength)) {
                assert!((h - 1.0).abs() < 1e-6 && at == gas.at, "seed {seed}: {h} h, {at:?}");
            }
            assert!(hours(-0.1).is_none() && hours(10.1).is_none(), "seed {seed}");
        }
    }
    assert!(met > 200, "{met} storms' gas");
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

/// The greatest flare a red dwarf's own light has added to it, to an eye: some 25 times.
#[test]
fn the_greatest_flare_is_some_twenty_five_times_a_red_dwarf_s_light() {
    let mut met = 0;
    for (seed, system) in systems(400) {
        let Some(flares) = Flares::of(&system, seed).filter(|f| system.stars[f.star].temperature <= 3000.0) else { continue };
        near(flares.of_strength(1.0), 25.0, 0.02, &format!("seed {seed}'s greatest"));
        met += 1;
    }
    assert!(met > 5, "{met} met");
}

/// The plan's table (docs/rust-plan/19-the-suns/05-flares-and-ovals.md): how long one waits for a small flare that adds over so much, days of life; over a
/// thousand years, and of a dozen stars where so few come. (The small ones end at 3, where the storms' begin: the table is of these alone.)
#[test]
fn small_flares_are_as_many_as_the_table_says() {
    const SIZES: [f64; 4] = [0.05, 0.1, 0.3, 1.0];
    let year = 365.25;
    for (kelvin, activity, a_day, stars, waits) in [
        (3100.0, 1.2, 0.065 * 0.004, 12, [106.0, 8.0 * year / 12.0, 2.65 * year, 14.4 * year]),
        (3100.0, 3.5, 0.065 * (3.5f64 / 5.4).powi(5), 1, [3.7, 8.5, 34.0, 182.0]),
        (3000.0, 4.7, (0.45f64 * 0.065).sqrt() * (4.7f64 / 5.4).powi(5), 1, [8.0 / 24.0, 18.0 / 24.0, 3.0, 16.0]),
        (3250.0, 15.0, 0.03 * (0.028f64 / 0.03).powf(0.25), 1, [22.0 / 24.0, 2.1, 8.5, 46.0]),
        (2950.0, 15.0, 0.45 * (0.065f64 / 0.45).powf(0.25), 1, [2.4 / 24.0, 5.5 / 24.0, 21.5 / 24.0, 4.9]),
    ] {
        let (first, slots) = (SmallFlares::slot(NOW), (1000.0 * year * 288.0) as i64);
        let mut over = [0u32; 4];
        for seed in 0..stars {
            let small = SmallFlares::of(&restless(kelvin, activity), seed).expect("a red dwarf's");
            for f in (first..first + slots).filter_map(|slot| small.of_slot(slot)) {
                assert!((0.02..=3.0).contains(&f.adds), "{f:?}");
                for (count, size) in over.iter_mut().zip(SIZES) {
                    *count += u32::from(f.adds > size);
                }
            }
        }
        let more = |a: f64| a.powf(-1.2) - 3f64.powf(-1.2);
        for ((count, size), table) in over.into_iter().zip(SIZES).zip(waits) {
            let wait = f64::from(stars) * 1000.0 * year / f64::from(count);
            let what = format!("{kelvin} K, activity {activity}, over {size}: {count} met, days between two");
            near(wait, table, 0.1, &what);
            // (By the rule's own sums, within what chance leaves of so many.)
            near(wait, 1.0 / (a_day * more(size)), 0.005 + 3.5 / f64::from(count).sqrt(), &what);
        }
    }
}

/// Neither its neighbour's slot nor its neighbour star's says when a star flares: no more meet than by chance.
#[test]
fn small_flares_of_neighbours_have_nothing_in_common() {
    let named = |id: &str| Star { id: id.into(), ..restless(2800.0, 15.0) };
    let of = |id: &str, seed: u32| SmallFlares::of(&named(id), seed).expect("a red dwarf's");
    let first = SmallFlares::slot(NOW);
    let has = |small: &SmallFlares| -> Vec<Option<SmallFlare>> { (first..first + 200_000).map(|slot| small.of_slot(slot)).collect() };
    for seed in [0, 1, 2, 3000, 0x7fff_ffff] {
        let own = has(&of("star-1-a", seed));
        let share = |list: &[Option<SmallFlare>]| list.iter().flatten().count() as f64 / list.len() as f64;
        for (other, whose) in [(own.clone(), "its own"), (has(&of("star-1-b", seed)), "its companion's"), (has(&of("star-1-a", seed + 1)), "the next world's")] {
            for later in 0..6 {
                if whose == "its own" && later == 0 {
                    continue;
                }
                let met: Vec<_> = own.iter().zip(&other[later..]).filter_map(|(a, b)| (*a).zip(*b)).collect();
                let by_chance = share(&own) * share(&other) * (own.len() - later) as f64;
                near(met.len() as f64, by_chance, 0.06, &format!("seed {seed}, {whose}, {later} slots later"));
                assert!(met.iter().all(|(a, b)| a.adds != b.adds), "seed {seed}, {whose}: the same flare twice");
                // (Nor how great it is.)
                let greater = met.iter().filter(|(a, b)| a.adds > b.adds).count() as f64;
                near(greater, 0.5 * met.len() as f64, 0.06, &format!("seed {seed}, {whose}, {later} slots later, the greater"));
            }
        }
    }
}

#[test]
fn only_red_dwarfs_flare_by_the_day() {
    assert!(SmallFlares::of(&restless(3900.0, 5.0), 1).is_some() && SmallFlares::of(&restless(3901.0, 5.0), 1).is_none());
    let mut met = 0;
    for (seed, system) in systems(2000) {
        for star in &system.stars {
            let red = star.kind == StellarKind::Main && star.temperature <= 3900.0;
            assert_eq!(SmallFlares::of(star, seed).is_some(), red, "seed {seed}: {star:?}");
            met += i32::from(red);
        }
    }
    assert!(met > 400, "{met} red dwarfs");
}

/// What burns at a moment is one answer, forwards, backwards or by leaps, and it leaves out none that burns still, however long ago it began.
#[test]
fn small_flares_are_the_same_in_any_order() {
    let same = |a: Option<Flare>, b: Option<Flare>, when: f64| assert_eq!(a, b, "at {when}");
    for (kelvin, seed) in [(2400.0, 3), (2900.0, 4), (3850.0, 5)] {
        let star = restless(kelvin, 15.0);
        let fresh = SmallFlares::of(&star, seed).expect("a red dwarf's");
        // (Every seven seconds of life for five days; each asked of one that was asked nothing before.)
        let when: Vec<f64> = (0..61_700).map(|k| NOW + f64::from(k) * 7000.0 / EARTH_PACE).collect();
        let alone: Vec<Option<Flare>> = when.iter().step_by(11).map(|t| fresh.clone().at(*t)).collect();
        let mut kept = fresh.clone();
        let forwards: Vec<Option<Flare>> = when.iter().map(|t| kept.at(*t)).collect();
        for (k, a) in alone.iter().enumerate() {
            same(*a, forwards[k * 11], when[k * 11]);
        }
        for k in (0..when.len()).rev() {
            same(kept.at(when[k]), forwards[k], when[k]);
        }
        let mut leaps = base::stream::Stream::new(9, 9);
        for _ in 0..20_000 {
            let k = leaps.whole() as usize % when.len();
            same(kept.at(when[k]), forwards[k], when[k]);
        }
        // (Beside all the slots of a day and a night, and some to come.)
        let mut most = 0;
        for t in when.iter().step_by(61) {
            let slot = SmallFlares::slot(*t);
            let lights: Vec<f64> = (slot - 300..slot + 10).filter_map(|k| fresh.of_slot(k)).map(|f| f.light(*t)).filter(|l| *l > 0.0).collect();
            let sum: f64 = lights.iter().sum();
            assert_eq!(kept.at(*t).map_or(0.0, |f| f.light), if sum < 1e-6 { 0.0 } else { sum }, "at {t}");
            most = most.max(lights.len());
        }
        assert!(most >= 3 || kelvin > 3000.0, "{kelvin} K: {most} at once at the most");
    }
}

/// Several at once are as one: they add up with no step, second by second of life, by no more of the star's light than a great one's
/// (`a_flare_rises_once_and_falls_once`), though the least star's are the shortest; whiter than the star, their patch on its face, as long as the plan says.
#[test]
fn small_flares_add_up_with_no_step() {
    let blues = [8999.0, 10_001.0].map(|kelvin| glow_color(kelvin)[2]);
    for (kelvin, days) in [(2400.0, 40), (2950.0, 20), (3850.0, 40)] {
        let star = restless(kelvin, 15.0);
        let mut small = SmallFlares::of(&star, 11).expect("a red dwarf's");
        let (mut before, mut steepest, mut brightest) = (small.at(NOW).map_or(0.0, |f| f.light), 0f64, 0f64);
        for second in 1..days * 86_400 {
            let flare = small.at(NOW + f64::from(second) * 1000.0 / EARTH_PACE);
            let light = flare.map_or(0.0, |f| f.light);
            steepest = steepest.max(((1.0 + light) / (1.0 + before)).ln().abs());
            brightest = brightest.max(light);
            before = light;
            if let Some(f) = flare {
                assert!(f.wide > 0.0 && f.at[0].hypot(f.at[1]) + f.wide < 1.0 + 1e-9 && f.light >= 1e-6, "{f:?}");
                assert!((lum(f.color) - 1.0).abs() < 1e-9 && f.color[2] > blues[0] && f.color[2] < blues[1], "{f:?}");
            }
        }
        assert!(steepest < 0.06 && steepest > 0.0, "{kelvin} K: {steepest} in a second");
        for f in (0..40_000).filter_map(|k| small.of_slot(SmallFlares::slot(NOW) + k)) {
            let share = f.lasts / MINUTE / (55.0 * (f.adds * star.luminosity).cbrt()).min(15.0);
            assert!((0.6..=1.6).contains(&share), "{share} of its length: {f:?}");
            assert!((f.light(f.flash) - f.adds).abs() < 1e-9 && f.light(f.flash - f.lasts) < 1e-9 && f.light(f.flash + 12.0 * f.lasts) < 1e-9, "{f:?}");
        }
    }
}

#[test]
fn a_great_flare_and_the_small_ones_are_told_as_one() {
    let flare = |at, wide, light, kelvin| Flare { at, wide, light, color: glow_color(kelvin) };
    let (great, small) = (flare([0.3, -0.2], 0.2, 3.0, 14_000.0), flare([-0.5, 0.1], 0.1, 1.0, 9000.0));
    assert_eq!([both(None, None), both(Some(great), None), both(None, Some(small))], [None, Some(great), Some(small)]);
    for (a, b) in [(great, small), (small, great)] {
        let one = both(Some(a), Some(b)).expect("one of two");
        assert_eq!((one.light, one.at, one.wide), (4.0, great.at, great.wide));
        for c in 0..3 {
            near(one.color[c], 0.75 * great.color[c] + 0.25 * small.color[c], 1e-9, "its color");
        }
        assert!((lum(one.color) - 1.0).abs() < 1e-9);
    }
    // (The star's light with both in it is the same as with one, then the other.)
    let face = face_of(&dwarf(3000.0), 1, NOW);
    let (color, brighter) = with_flare(&face, both(Some(great), Some(small)).as_ref());
    let (with_great, times) = with_flare(&face, Some(&great));
    for c in 0..3 {
        near(color[c] * brighter, with_great[c] * times + small.color[c] * small.light, 1e-9, "the star's light");
    }
}

/// One made to order adds what is asked at its height, is half of it half its length before, and is over after twelve.
#[test]
fn a_flare_made_to_order_is_the_rules_own() {
    for kelvin in [2400.0, 3000.0, 3850.0, 5800.0] {
        let star = dwarf(kelvin);
        let face = face_of(&star, 1, NOW);
        let most = 10f64.powf(1.4 - 5.4 * (star.temperature.max(3000.0) - 3000.0) / 2778.0);
        for adds in [0.02, 0.3, 1.0, 3.0, 3.1, 10.0, 25.0, 60.0] {
            // (Minutes of life: the small ones' length up to 3, a storm's over it.)
            let strength = (1.0 + (adds / most).log10() * 0.65 / 3.0).clamp(0.35, 1.0);
            let lasts = if adds <= 3.0 { (55.0 * (adds * star.luminosity).cbrt()).min(15.0) } else { 1.5 + 4.5 * strength };
            let what = format!("{kelvin} K, one of {adds}");
            let at = |minutes: f64| flare_of(&face, adds, minutes);
            let top = at(0.0).expect("at its height");
            near(top.light, adds, 1e-9, &what);
            near(at(-0.5 * lasts).expect("on its way").light, 0.5 * adds, 1e-3, &what);
            near(at(lasts).expect("on its way down").light, adds * (0.69 * (-1.6f64).exp() + 0.31 * (-0.28f64).exp()), 1e-3, &what);
            assert!(at(-1.001 * lasts).is_none() && at(12.001 * lasts).is_none() && at(-0.9 * lasts).is_some() && at(9.0 * lasts).is_some(), "{what}");
            // (Near its star's edge, where its gas and its loops stand against the dark.)
            assert_eq!(top.at, [0.86, 0.15]);
            assert!(top.wide > 0.0 && top.wide <= 0.6 && (lum(top.color) - 1.0).abs() < 1e-9 && top.color[2] > face.color[2], "{what}: {top:?}");
        }
        assert!([0.0, -1.0, f64::NAN].iter().all(|adds| flare_of(&face, *adds, 0.0).is_none()));
    }
    let dark = Star { temperature: 0.0, kind: StellarKind::BlackHole, ..dwarf(3000.0) };
    assert!(flare_of(&face_of(&dark, 1, NOW), 1.0, 0.0).is_none(), "none on a hole");
}

/// The small rains no flare begins: on the stars that boil alone, more of them and higher ones on a restless star, each standing where it is while it lasts, begun and over by degrees.
#[test]
fn small_rains_come_and_go() {
    let at = |star: &Star, now: f64| {
        let mut all = [Shower::default(); SHOWERS];
        let n = showers_on(star, 7, now, &mut all);
        all[..n].to_vec()
    };
    // (An hour of its life, by the rules' clock.)
    let hour = HOUR / EARTH_PACE / QUICKER;
    let many = |star: &Star| (0..400).map(|k| at(star, NOW + f64::from(k) * 7.0 * hour).len() as f64).sum::<f64>() / 400.0;
    let (quiet, stormy) = (many(&restless(5800.0, 0.5)), many(&restless(3000.0, 20.0)));
    assert!((2.5..5.0).contains(&quiet) && (5.5..9.0).contains(&stormy), "{quiet} on a quiet one, {stormy} on a restless one");
    let star = restless(5800.0, 2.0);
    // (Of every kind in a week or two: some far wider than they are high, some of a few strands, some thick.)
    let seen: Vec<Shower> = (0..60).flat_map(|k| at(&star, NOW + f64::from(k) * 11.0 * hour)).collect();
    let share = |is: fn(&Shower) -> bool| seen.iter().filter(|s| is(s)).count() as f64 / seen.len() as f64;
    let kinds = [share(|s| s.shape[0] > 3.5), share(|s| s.shape[1] > 2.5), share(|s| s.shape[2] < 9.0), share(|s| s.shape[3] > 2.4), share(|s| s.made[1] < 0.55)];
    assert!(kinds.iter().all(|k| (0.05..0.5).contains(k)), "{kinds:?}");
    for k in 0..2000 {
        let now = NOW + f64::from(k) * 0.37 * hour;
        for one in at(&star, now) {
            assert!((lum_of(one.way) - 1.0).abs() < 1e-9 && (0.03..0.27).contains(&one.high) && one.shape[0] * one.high < 0.86 && (4.0..=24.0).contains(&one.shape[2]) && (0.0..SHOWER_LASTS).contains(&one.hours), "{one:?}");
            // (A tenth of an hour on it is the same one, so much older, or it is over.)
            let later = at(&star, now + 0.1 * hour);
            let same = later.iter().find(|l| l.way == one.way && l.high == one.high && l.lies == one.lies);
            assert!(same.map_or(one.hours > SHOWER_LASTS - 0.11, |l| (l.hours - one.hours - 0.1).abs() < 1e-4), "{one:?}, then {later:?}");
        }
    }
    assert!(at(&restless(9000.0, 5.0), NOW).is_empty() && at(&Star { kind: StellarKind::Giant, ..restless(4000.0, 5.0) }, NOW).is_empty());
}
fn lum_of(way: V3) -> f64 {
    way.iter().map(|v| v * v).sum::<f64>().sqrt()
}
